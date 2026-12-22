// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Reads the workspace's crates with `syn`: their modules, what each defines,
//! what each `use` brings in, and the `impl` blocks. [`World::public_items`]
//! then walks from each crate's root along `pub mod` and `pub use`, so that
//! an item is known by the paths an app can import it by.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result};
use proc_macro2::{Span, TokenStream};
use syn::spanned::Spanned as _;
use syn::{Attribute, Expr, Item, Lit, Meta, Visibility};

use crate::catalog::{Deprecation, Field, Method, summary_of};

mod resolve;
mod syntax;

use syntax::{
    cfg_of, derives, end_line_of, first_transcriber, flatten_use, is_hidden, is_pub, is_test_only,
    item_attrs, item_vis, join_docs, line_of, macro_rules_arms, method_of, transcribed_methods,
};
pub use syntax::{deprecation_of, docs_of, one_line};

/// A crate the catalog reads.
#[derive(Clone, Copy, Debug)]
pub struct CrateSpec {
    /// Its folder under `crates/`.
    pub dir: &'static str,
    /// As imported.
    pub name: &'static str,
    pub package: &'static str,
    /// Whether its items are described in full.
    pub detailed: bool,
}

/// The library crates of neo-ui, as the catalog reads them.
pub const CRATES: &[CrateSpec] = &[
    CrateSpec {
        dir: "ui",
        name: "neo_ui",
        package: "neo-ui",
        detailed: true,
    },
    CrateSpec {
        dir: "look",
        name: "neo_look",
        package: "neo-look",
        detailed: true,
    },
    CrateSpec {
        dir: "i18n",
        name: "neo_i18n",
        package: "neo-i18n",
        detailed: false,
    },
    CrateSpec {
        dir: "desktop",
        name: "neo_desktop",
        package: "neo-desktop",
        detailed: false,
    },
    CrateSpec {
        dir: "runtime",
        name: "neo_runtime",
        package: "neo-runtime",
        detailed: false,
    },
    CrateSpec {
        dir: "media",
        name: "neo_media",
        package: "neo-media",
        detailed: false,
    },
    CrateSpec {
        dir: "winres",
        name: "neo_winres",
        package: "neo-winres",
        detailed: false,
    },
];

/// A source file, kept to slice signatures out of.
struct Source {
    rel: String,
    text: String,
}

struct Module {
    krate: usize,
    path: Vec<String>,
    parent: Option<usize>,
    docs: String,
    entries: Vec<Entry>,
    globs: Vec<Glob>,
}

/// A name a module holds: something it defines, a child module, or a `use`.
struct Entry {
    name: String,
    public: bool,
    hidden: bool,
    deprecated: Option<Deprecation>,
    docs: String,
    cfg: Option<String>,
    target: Target,
    /// For a `use`: the line as written, and the file it is in.
    written: String,
    file: usize,
}

#[derive(Clone)]
enum Target {
    Def(usize),
    Module(usize),
    Use(Vec<String>),
}

struct Glob {
    public: bool,
    path: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefKind {
    Struct,
    Enum,
    Union,
    Trait,
    Fn,
    Const,
    Static,
    Type,
    Macro,
}

/// Something a module defines.
pub struct Def {
    pub krate: usize,
    pub module: usize,
    pub name: String,
    pub kind: DefKind,
    pub docs: String,
    pub deprecated: Option<Deprecation>,
    pub cfg: Option<String>,
    pub file: usize,
    pub line: usize,
    pub end_line: usize,
    pub signature: String,
    /// A constant's or a static's value, as written.
    pub value: String,
    pub into_element: bool,
    pub fields: Vec<Field>,
    pub trait_methods: Vec<Method>,
}

/// One `impl` block.
struct Impl {
    module: usize,
    /// The self type's path, or `None` when it is one of the impl's own
    /// type parameters (a blanket implementation).
    self_path: Option<Vec<String>>,
    /// The trait's path and its name as written with its arguments.
    trait_path: Option<Vec<String>>,
    trait_written: Option<String>,
    /// `impl<T: ..> Trait for T`, as written.
    header: String,
    methods: Vec<Method>,
}

/// What a path names.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Res {
    Def(usize),
    Module(usize),
    /// Outside the workspace: the full path.
    External(String),
}

/// A public path to something, and how it was reached.
#[derive(Clone, Debug)]
pub struct Export {
    pub path: Vec<String>,
    pub res: Res,
    /// The `use` or the module on the way that is deprecated.
    pub deprecated: Option<Deprecation>,
    /// The doc comment on the `use` that made the path, for a re-export.
    pub docs: String,
    pub written: String,
    pub source: String,
    pub cfg: Option<String>,
}

impl Export {
    pub fn path_text(&self) -> String {
        self.path.join("::")
    }

    pub fn in_prelude(&self) -> bool {
        self.path.iter().any(|segment| segment == "prelude")
    }
}

/// The trait implementations and inherent methods of one type.
#[derive(Default)]
pub struct ImplsOf {
    pub methods: Vec<Method>,
    /// `Trait` or `Trait<Arg>`, by name.
    pub traits: Vec<String>,
    pub events: Vec<String>,
}

/// Every crate of [`CRATES`] that the root holds, read.
pub struct World {
    root: PathBuf,
    pub specs: Vec<CrateSpec>,
    sources: Vec<Source>,
    modules: Vec<Module>,
    pub defs: Vec<Def>,
    impls: Vec<Impl>,
    roots: Vec<usize>,
    /// Each crate's `macro_rules!`, by name, with the arms' bodies: for the
    /// enums a local macro writes (neo-look's `choices!`).
    local_macros: BTreeMap<(usize, String), TokenStream>,
    /// The `use` entries being resolved, by module and entry: a `use` never
    /// stands for itself (`pub use select::{select}` beside `mod select`).
    resolving: std::cell::RefCell<Vec<(usize, usize)>>,
}

impl World {
    /// Reads the crates of `specs` under `root/crates`, each from its
    /// `src/lib.rs`; a crate whose folder is missing is left out.
    pub fn load(root: &Path, specs: &[CrateSpec]) -> Result<World> {
        let mut world = World {
            root: root.to_path_buf(),
            specs: Vec::new(),
            sources: Vec::new(),
            modules: Vec::new(),
            defs: Vec::new(),
            impls: Vec::new(),
            roots: Vec::new(),
            local_macros: BTreeMap::new(),
            resolving: std::cell::RefCell::new(Vec::new()),
        };
        for spec in specs {
            let lib = root
                .join("crates")
                .join(spec.dir)
                .join("src")
                .join("lib.rs");
            if !lib.is_file() {
                continue;
            }
            let krate = world.specs.len();
            world.specs.push(*spec);
            let module = world.load_file(krate, &lib, vec![spec.name.to_string()], None)?;
            world.roots.push(module);
        }
        Ok(world)
    }

    pub fn crate_docs(&self, krate: usize) -> &str {
        &self.modules[self.roots[krate]].docs
    }

    pub fn module_docs(&self, module: usize) -> &str {
        &self.modules[module].docs
    }

    pub fn module_path(&self, module: usize) -> String {
        self.modules[module].path.join("::")
    }

    pub fn source_of(&self, def: &Def) -> String {
        self.sources[def.file].rel.clone()
    }

    fn relative(&self, path: &Path) -> String {
        path.strip_prefix(&self.root)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/")
    }

    /// Reads one file as the module at `path`, and the modules it declares.
    fn load_file(
        &mut self,
        krate: usize,
        file_path: &Path,
        path: Vec<String>,
        parent: Option<usize>,
    ) -> Result<usize> {
        let text = std::fs::read_to_string(file_path)
            .with_context(|| format!("reading {}", file_path.display()))?;
        let syntax =
            syn::parse_file(&text).with_context(|| format!("parsing {}", file_path.display()))?;
        let file = self.sources.len();
        self.sources.push(Source {
            rel: self.relative(file_path),
            text,
        });
        let module = self.modules.len();
        self.modules.push(Module {
            krate,
            path,
            parent,
            docs: docs_of(&syntax.attrs),
            entries: Vec::new(),
            globs: Vec::new(),
        });
        // Where the modules this file declares live: beside `lib.rs` and
        // `mod.rs`, in a folder of the file's own name otherwise.
        let dir = module_dir(file_path);
        self.load_items(krate, module, file, &dir, &syntax.items)?;
        Ok(module)
    }

    fn load_items(
        &mut self,
        krate: usize,
        module: usize,
        file: usize,
        dir: &Path,
        items: &[Item],
    ) -> Result<()> {
        // A constant with no doc comment of its own, written straight after
        // another, shares its doc comment (`CONTROL_SM` under `CONTROL_XS`).
        let mut previous_const: Option<(usize, String)> = None;
        for item in items {
            let attrs = item_attrs(item);
            if is_test_only(attrs) {
                previous_const = None;
                continue;
            }
            let cfg = cfg_of(attrs);
            match item {
                Item::Mod(declared) => {
                    previous_const = None;
                    let name = declared.ident.to_string();
                    let mut path = self.modules[module].path.clone();
                    path.push(name.clone());
                    let child = match &declared.content {
                        Some((_, inner)) => {
                            let child = self.modules.len();
                            self.modules.push(Module {
                                krate,
                                path,
                                parent: Some(module),
                                docs: docs_of(&declared.attrs),
                                entries: Vec::new(),
                                globs: Vec::new(),
                            });
                            self.load_items(krate, child, file, &dir.join(&name), inner)?;
                            child
                        }
                        None => {
                            let Some(child_file) = find_module_file(dir, &name, &declared.attrs)
                            else {
                                continue;
                            };
                            let child = self.load_file(krate, &child_file, path, Some(module))?;
                            let outer = docs_of(&declared.attrs);
                            if !outer.is_empty() {
                                let inner = std::mem::take(&mut self.modules[child].docs);
                                self.modules[child].docs = join_docs(&outer, &inner);
                            }
                            child
                        }
                    };
                    self.modules[module].entries.push(Entry {
                        name,
                        public: is_pub(&declared.vis),
                        hidden: is_hidden(&declared.attrs),
                        deprecated: deprecation_of(&declared.attrs),
                        docs: String::new(),
                        cfg,
                        target: Target::Module(child),
                        written: String::new(),
                        file,
                    });
                }
                Item::Use(used) => {
                    previous_const = None;
                    let mut flat = Vec::new();
                    flatten_use(&used.tree, &mut Vec::new(), &mut flat);
                    let written = self.slice(file, used.span(), None);
                    for (name, path) in flat {
                        match name {
                            Some(name) => self.modules[module].entries.push(Entry {
                                name,
                                public: is_pub(&used.vis),
                                hidden: is_hidden(&used.attrs),
                                deprecated: deprecation_of(&used.attrs),
                                docs: docs_of(&used.attrs),
                                cfg: cfg.clone(),
                                target: Target::Use(path),
                                written: written.clone(),
                                file,
                            }),
                            None => self.modules[module].globs.push(Glob {
                                public: is_pub(&used.vis),
                                path,
                            }),
                        }
                    }
                }
                Item::Impl(block) => {
                    previous_const = None;
                    let collected = self.collect_impl(module, file, block);
                    self.impls.push(collected);
                }
                Item::Macro(mac) => {
                    previous_const = None;
                    if let Some(ident) = &mac.ident {
                        self.local_macros
                            .insert((krate, ident.to_string()), mac.mac.tokens.clone());
                    } else {
                        self.macro_enum(krate, module, file, mac, cfg);
                        continue;
                    }
                    let exported = mac
                        .attrs
                        .iter()
                        .any(|attr| attr.path().is_ident("macro_export"));
                    let (Some(ident), true) = (&mac.ident, exported) else {
                        continue;
                    };
                    // `#[macro_export]` puts a macro at the crate's root,
                    // wherever it is written.
                    let root = self.root_of(module);
                    let rules = macro_rules_arms(&mac.mac.tokens);
                    let def = self.push_def(Def {
                        krate,
                        module: root,
                        name: ident.to_string(),
                        kind: DefKind::Macro,
                        docs: docs_of(&mac.attrs),
                        deprecated: deprecation_of(&mac.attrs),
                        cfg,
                        file,
                        line: line_of(ident.span()),
                        end_line: end_line_of(mac.span()),
                        signature: format!("macro_rules! {ident} {{ {} }}", rules.join("; ")),
                        value: String::new(),
                        into_element: false,
                        fields: Vec::new(),
                        trait_methods: Vec::new(),
                    });
                    self.modules[root].entries.push(Entry {
                        name: ident.to_string(),
                        public: true,
                        hidden: is_hidden(&mac.attrs),
                        deprecated: None,
                        docs: String::new(),
                        cfg: None,
                        target: Target::Def(def),
                        written: String::new(),
                        file,
                    });
                }
                _ => {
                    let Some(mut def) = self.def_of(krate, module, file, item, cfg) else {
                        previous_const = None;
                        continue;
                    };
                    if def.kind == DefKind::Const {
                        if def.docs.is_empty()
                            && let Some((end, docs)) = &previous_const
                            && *end + 1 == def.line
                        {
                            def.docs = docs.clone();
                        }
                        previous_const = Some((def.end_line, def.docs.clone()));
                    } else {
                        previous_const = None;
                    }
                    let public = is_pub(item_vis(item).unwrap_or(&Visibility::Inherited));
                    let entry = Entry {
                        name: def.name.clone(),
                        public,
                        hidden: is_hidden(attrs),
                        deprecated: None,
                        docs: String::new(),
                        cfg: None,
                        target: Target::Def(self.defs.len()),
                        written: String::new(),
                        file,
                    };
                    self.push_def(def);
                    self.modules[module].entries.push(entry);
                }
            }
        }
        Ok(())
    }

    /// An enum a local macro writes: `choices! { /// docs  Mode { Light = "light", .. } }`
    /// where the macro's body is `pub enum $name { .. }` and an `impl $name`.
    /// The invocation gives the name, the docs and the variants; the macro's
    /// `impl` block gives the methods every such enum has.
    fn macro_enum(
        &mut self,
        krate: usize,
        module: usize,
        file: usize,
        mac: &syn::ItemMacro,
        cfg: Option<String>,
    ) {
        let Some(macro_name) = mac
            .mac
            .path
            .segments
            .last()
            .map(|segment| segment.ident.to_string())
        else {
            return;
        };
        let Some(rules) = self.local_macros.get(&(krate, macro_name.clone())).cloned() else {
            return;
        };
        let body = first_transcriber(&rules);
        let written = body.to_string().replace(' ', "");
        if !written.contains("pubenum$") {
            return;
        }
        let parser = |input: syn::parse::ParseStream<'_>| {
            let attrs = input.call(Attribute::parse_outer)?;
            let name: syn::Ident = input.parse()?;
            let content;
            syn::braced!(content in input);
            let mut variants = Vec::new();
            while !content.is_empty() {
                let attrs = content.call(Attribute::parse_outer)?;
                let variant: syn::Ident = content.parse()?;
                if content.peek(syn::Token![=]) {
                    let _: syn::Token![=] = content.parse()?;
                    let _: Expr = content.parse()?;
                }
                variants.push((attrs, variant));
                if content.is_empty() {
                    break;
                }
                let _: syn::Token![,] = content.parse()?;
            }
            Ok((attrs, name, variants))
        };
        let Ok((attrs, name, variants)) =
            syn::parse::Parser::parse2(parser, mac.mac.tokens.clone())
        else {
            return;
        };
        let mut docs = docs_of(&attrs);
        if !docs.is_empty() {
            docs.push_str("\n\n");
        }
        docs.push_str(&format!("Written by the crate's `{macro_name}!` macro."));
        let def = self.push_def(Def {
            krate,
            module,
            name: name.to_string(),
            kind: DefKind::Enum,
            docs,
            deprecated: deprecation_of(&attrs),
            cfg,
            file,
            line: line_of(name.span()),
            end_line: end_line_of(mac.span()),
            signature: format!("pub enum {name}"),
            value: String::new(),
            into_element: false,
            fields: variants
                .iter()
                .map(|(attrs, variant)| Field {
                    name: variant.to_string(),
                    ty: String::new(),
                    summary: summary_of(&docs_of(attrs)),
                })
                .collect(),
            trait_methods: Vec::new(),
        });
        self.modules[module].entries.push(Entry {
            name: name.to_string(),
            public: true,
            hidden: false,
            deprecated: None,
            docs: String::new(),
            cfg: None,
            target: Target::Def(def),
            written: String::new(),
            file,
        });
        let methods = transcribed_methods(&body, &name.to_string());
        self.impls.push(Impl {
            module,
            self_path: Some(vec![name.to_string()]),
            trait_path: None,
            trait_written: None,
            header: format!("impl {name}"),
            methods,
        });
    }

    fn root_of(&self, mut module: usize) -> usize {
        while let Some(parent) = self.modules[module].parent {
            module = parent;
        }
        module
    }

    fn push_def(&mut self, def: Def) -> usize {
        self.defs.push(def);
        self.defs.len() - 1
    }

    /// The text of the file between the start of `from` and the start of
    /// `until` (or the end of `from`), on one line.
    fn slice(&self, file: usize, from: Span, until: Option<Span>) -> String {
        let text = &self.sources[file].text;
        let start = from.byte_range().start;
        let end = match until {
            Some(until) => until.byte_range().start,
            None => from.byte_range().end,
        };
        text.get(start..end.max(start))
            .map(one_line)
            .unwrap_or_default()
    }

    fn def_of(
        &self,
        krate: usize,
        module: usize,
        file: usize,
        item: &Item,
        cfg: Option<String>,
    ) -> Option<Def> {
        let attrs = item_attrs(item);
        let mut def = Def {
            krate,
            module,
            name: String::new(),
            kind: DefKind::Fn,
            docs: docs_of(attrs),
            deprecated: deprecation_of(attrs),
            cfg,
            file,
            line: 0,
            end_line: end_line_of(item.span()),
            signature: String::new(),
            value: String::new(),
            into_element: false,
            fields: Vec::new(),
            trait_methods: Vec::new(),
        };
        let start = |vis: &Visibility, fallback: Span| match vis {
            Visibility::Inherited => fallback,
            vis => vis.span(),
        };
        match item {
            Item::Struct(s) => {
                def.name = s.ident.to_string();
                def.kind = DefKind::Struct;
                def.line = line_of(s.ident.span());
                def.into_element = derives(&s.attrs, "IntoElement");
                let from = start(&s.vis, s.struct_token.span);
                def.signature = match &s.fields {
                    syn::Fields::Named(named) => {
                        self.slice(file, from, Some(named.brace_token.span.open()))
                    }
                    // A tuple or unit struct: the whole of it.
                    _ => self.slice_item_from(file, from, s.span()),
                };
                if let syn::Fields::Named(named) = &s.fields {
                    for field in &named.named {
                        if !is_pub(&field.vis) || is_hidden(&field.attrs) {
                            continue;
                        }
                        let Some(ident) = &field.ident else { continue };
                        def.fields.push(Field {
                            name: ident.to_string(),
                            ty: self.slice(file, field.ty.span(), None),
                            summary: summary_of(&docs_of(&field.attrs)),
                        });
                    }
                }
            }
            Item::Enum(e) => {
                def.name = e.ident.to_string();
                def.kind = DefKind::Enum;
                def.line = line_of(e.ident.span());
                def.into_element = derives(&e.attrs, "IntoElement");
                let from = start(&e.vis, e.enum_token.span);
                def.signature = self.slice(file, from, Some(e.brace_token.span.open()));
                for variant in &e.variants {
                    if is_hidden(&variant.attrs) {
                        continue;
                    }
                    let ty = match &variant.fields {
                        syn::Fields::Unit => String::new(),
                        fields => self.slice(file, fields.span(), None),
                    };
                    def.fields.push(Field {
                        name: variant.ident.to_string(),
                        ty,
                        summary: summary_of(&docs_of(&variant.attrs)),
                    });
                }
            }
            Item::Union(u) => {
                def.name = u.ident.to_string();
                def.kind = DefKind::Union;
                def.line = line_of(u.ident.span());
                let from = start(&u.vis, u.union_token.span);
                def.signature = self.slice(file, from, Some(u.fields.brace_token.span.open()));
            }
            Item::Trait(t) => {
                def.name = t.ident.to_string();
                def.kind = DefKind::Trait;
                def.line = line_of(t.ident.span());
                let from = start(&t.vis, t.trait_token.span);
                def.signature = self.slice(file, from, Some(t.brace_token.span.open()));
                for trait_item in &t.items {
                    let syn::TraitItem::Fn(f) = trait_item else {
                        continue;
                    };
                    if is_hidden(&f.attrs) || is_test_only(&f.attrs) {
                        continue;
                    }
                    let until = match &f.default {
                        Some(body) => body.brace_token.span.open(),
                        None => f
                            .semi_token
                            .as_ref()
                            .map(|semi| semi.span)
                            .unwrap_or(f.sig.span()),
                    };
                    let signature = match &f.default {
                        Some(_) => self.slice(file, f.sig.span(), Some(until)),
                        None => self.slice(file, f.sig.span(), None),
                    };
                    let mut method = method_of(&f.attrs, &f.sig, signature, &def.name);
                    method.provided = f.default.is_some();
                    def.trait_methods.push(method);
                }
            }
            Item::Fn(f) => {
                def.name = f.sig.ident.to_string();
                def.kind = DefKind::Fn;
                def.line = line_of(f.sig.ident.span());
                let from = start(&f.vis, f.sig.span());
                def.signature = self.slice(file, from, Some(f.block.brace_token.span.open()));
            }
            Item::Const(c) => {
                def.name = c.ident.to_string();
                def.kind = DefKind::Const;
                def.line = line_of(c.ident.span());
                let from = start(&c.vis, c.const_token.span);
                def.signature = self.slice(file, from, Some(c.eq_token.span));
                def.value = self.slice(file, c.expr.span(), None);
            }
            Item::Static(s) => {
                def.name = s.ident.to_string();
                def.kind = DefKind::Static;
                def.line = line_of(s.ident.span());
                let from = start(&s.vis, s.static_token.span);
                def.signature = self.slice(file, from, Some(s.eq_token.span));
                def.value = self.slice(file, s.expr.span(), None);
            }
            Item::Type(t) => {
                def.name = t.ident.to_string();
                def.kind = DefKind::Type;
                def.line = line_of(t.ident.span());
                let from = start(&t.vis, t.type_token.span);
                def.signature = self.slice(file, from, Some(t.semi_token.span));
            }
            _ => return None,
        }
        Some(def)
    }

    /// A whole item (a tuple or unit struct), from its visibility on.
    fn slice_item_from(&self, file: usize, from: Span, item: Span) -> String {
        let text = &self.sources[file].text;
        let start = from.byte_range().start;
        let end = item.byte_range().end;
        text.get(start..end.max(start))
            .map(|written| one_line(written.trim_end_matches(';')))
            .unwrap_or_default()
    }

    fn collect_impl(&self, module: usize, file: usize, block: &syn::ItemImpl) -> Impl {
        let params: BTreeSet<String> = block
            .generics
            .type_params()
            .map(|param| param.ident.to_string())
            .collect();
        let self_path = match &*block.self_ty {
            syn::Type::Path(path) if path.qself.is_none() => {
                let segments: Vec<String> = path
                    .path
                    .segments
                    .iter()
                    .map(|segment| segment.ident.to_string())
                    .collect();
                if segments.len() == 1 && params.contains(&segments[0]) {
                    None
                } else {
                    Some(segments)
                }
            }
            _ => None,
        };
        let (trait_path, trait_written) = match &block.trait_ {
            Some((_, path, _)) => (
                Some(
                    path.segments
                        .iter()
                        .map(|segment| segment.ident.to_string())
                        .collect(),
                ),
                path.segments.last().map(|last| {
                    let args = match &last.arguments {
                        syn::PathArguments::None => String::new(),
                        args => self.slice(file, args.span(), None),
                    };
                    format!("{}{args}", last.ident)
                }),
            ),
            None => (None, None),
        };
        let header = self.slice(
            file,
            block.impl_token.span,
            Some(block.brace_token.span.open()),
        );
        let type_name = self_path
            .as_ref()
            .and_then(|path| path.last().cloned())
            .unwrap_or_default();
        let mut methods = Vec::new();
        if !is_test_only(&block.attrs) {
            for impl_item in &block.items {
                let syn::ImplItem::Fn(f) = impl_item else {
                    continue;
                };
                // A trait's methods are as public as the trait.
                if (block.trait_.is_none() && !is_pub(&f.vis))
                    || is_hidden(&f.attrs)
                    || is_test_only(&f.attrs)
                {
                    continue;
                }
                let from = match &f.vis {
                    Visibility::Inherited => f.sig.span(),
                    vis => vis.span(),
                };
                let signature = self.slice(file, from, Some(f.block.brace_token.span.open()));
                let mut method = method_of(&f.attrs, &f.sig, signature, &type_name);
                method.from_trait = trait_written.clone();
                methods.push(method);
            }
        }
        Impl {
            module,
            self_path,
            trait_path,
            trait_written,
            header,
            methods,
        }
    }
}

/// The folder the modules a file declares live in.
fn module_dir(file_path: &Path) -> PathBuf {
    let parent = file_path
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_default();
    match file_path.file_name().and_then(|name| name.to_str()) {
        Some("lib.rs" | "mod.rs" | "main.rs") => parent,
        _ => match file_path.file_stem() {
            Some(stem) => parent.join(stem),
            None => parent,
        },
    }
}

fn find_module_file(dir: &Path, name: &str, attrs: &[Attribute]) -> Option<PathBuf> {
    for attr in attrs {
        if attr.path().is_ident("path")
            && let Meta::NameValue(pair) = &attr.meta
            && let Expr::Lit(lit) = &pair.value
            && let Lit::Str(path) = &lit.lit
        {
            // `#[path]` is relative to the declaring file's own folder.
            let base = dir.parent().unwrap_or(dir);
            let candidate = base.join(path.value());
            return candidate.is_file().then_some(candidate);
        }
    }
    [
        dir.join(format!("{name}.rs")),
        dir.join(name).join("mod.rs"),
    ]
    .into_iter()
    .find(|candidate| candidate.is_file())
}
