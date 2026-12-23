// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Reads the gallery's samples: each is one file under
//! `crates/gallery/src/pages/samples/`, an expression a page runs with
//! `include!` and shows with `include_str!`, so it is code that compiles. Its
//! title and note come from `gallery.yml`, its imports from the page that
//! includes it, and the state it reads (`self.clicks`) from `Gallery`'s fields.
//! The words it says, `say!("sample_text.…")`, are written out in English, as
//! the English gallery shows them.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context as _, Result};
use syn::visit::Visit;

use crate::catalog::{Field, Localized, Sample};
use crate::scan::one_line;

/// The gallery's own rewriting of a sample's `say!` calls, so that the code
/// published is the code the English gallery shows.
#[path = "../../gallery/src/shown.rs"]
mod shown;

const PAGES: &str = "crates/gallery/src/pages";
const SAMPLES: &str = "crates/gallery/src/pages/samples";
const LOCALE: &str = "crates/gallery/locales/gallery.yml";
const NAV: &str = "crates/gallery/src/nav.rs";
const STATE: &str = "crates/gallery/src/gallery.rs";

/// Every sample of the gallery under `root`, by id; none if it has no gallery.
pub fn samples(root: &Path) -> Result<Vec<Sample>> {
    let dir = root.join(SAMPLES);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let words = match std::fs::read_to_string(root.join(LOCALE)) {
        Ok(text) => flat_yaml(&text),
        Err(_) => BTreeMap::new(),
    };
    let includes = page_includes(root)?;
    let pages_by_fn = pages_by_fn(root);
    let page_ids = page_ids(root);
    let state = gallery_state(root);

    let mut ids: Vec<String> = std::fs::read_dir(&dir)
        .with_context(|| format!("listing {}", dir.display()))?
        .filter_map(|entry| entry.ok())
        .filter_map(|entry| {
            let path = entry.path();
            (path.extension().is_some_and(|ext| ext == "rs"))
                .then(|| {
                    path.file_stem()
                        .map(|stem| stem.to_string_lossy().into_owned())
                })
                .flatten()
        })
        .collect();
    ids.sort();

    let mut samples = Vec::new();
    for id in ids {
        let path = dir.join(format!("{id}.rs"));
        let code = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        // The words a sample says, in English, as the string literals an
        // app would write; the gallery shows them so too.
        let code = shown::shown(code.trim_end(), |key| {
            words.get(&format!("{key}.en")).cloned()
        });
        let local = |key: &str| Localized {
            en: words.get(&format!("{key}.en")).cloned().unwrap_or_default(),
            zh_cn: words
                .get(&format!("{key}.zh-CN"))
                .cloned()
                .unwrap_or_default(),
        };
        let included = includes.get(&id);
        let page = included
            .and_then(|(_, function, _)| pages_by_fn.get(function))
            .and_then(|variant| page_ids.get(variant))
            .cloned();
        let page_title = page
            .as_ref()
            .map(|page| local(&format!("page.{page}.title")))
            .unwrap_or_default();
        let fields = self_fields(&code)
            .into_iter()
            .map(|name| Field {
                ty: state.get(&name).cloned().unwrap_or_default(),
                summary: String::new(),
                name,
            })
            .collect();
        samples.push(Sample {
            title: local(&format!("sample.{id}.title")),
            note: local(&format!("sample.{id}.note")),
            page,
            page_title,
            page_file: included
                .map(|(file, _, _)| file.clone())
                .unwrap_or_default(),
            imports: included
                .map(|(_, _, imports)| imports.clone())
                .unwrap_or_default(),
            state: fields,
            code,
            uses: Vec::new(),
            id,
        });
    }
    Ok(samples)
}

/// Where a sample is included: the page file, the function and that file's
/// own `use` lines.
type Included = (String, String, Vec<String>);

/// For each sample id, where it is included.
fn page_includes(root: &Path) -> Result<BTreeMap<String, Included>> {
    let mut found = BTreeMap::new();
    let dir = root.join(PAGES);
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .with_context(|| format!("listing {}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "rs"))
        .collect();
    files.sort();
    for path in files {
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(syntax) = syn::parse_file(&text) else {
            continue;
        };
        let rel = format!(
            "{PAGES}/{}",
            path.file_name()
                .map(|name| name.to_string_lossy())
                .unwrap_or_default()
        );
        let imports: Vec<String> = syntax
            .items
            .iter()
            .filter_map(|item| match item {
                syn::Item::Use(used) => {
                    let range = syn::spanned::Spanned::span(used).byte_range();
                    text.get(range).map(one_line)
                }
                _ => None,
            })
            .filter(|line| !line.starts_with("use crate::") && !line.starts_with("use super::"))
            .collect();
        let mut functions = Vec::new();
        for item in &syntax.items {
            match item {
                syn::Item::Fn(f) => functions.push((
                    f.sig.ident.to_string(),
                    syn::spanned::Spanned::span(f).byte_range(),
                )),
                syn::Item::Impl(block) => {
                    for inner in &block.items {
                        if let syn::ImplItem::Fn(f) = inner {
                            functions.push((
                                f.sig.ident.to_string(),
                                syn::spanned::Spanned::span(f).byte_range(),
                            ));
                        }
                    }
                }
                _ => {}
            }
        }
        let needle = "include!(\"samples/";
        let mut from = 0;
        while let Some(at) = text[from..].find(needle) {
            let start = from + at + needle.len();
            from = start;
            let Some(end) = text[start..].find(".rs\"") else {
                break;
            };
            let id = text[start..start + end].to_string();
            let function = functions
                .iter()
                .find(|(_, range)| range.contains(&start))
                .map(|(name, _)| name.clone())
                .unwrap_or_default();
            found
                .entry(id)
                .or_insert_with(|| (rel.clone(), function, imports.clone()));
        }
    }
    Ok(found)
}

/// Which page each `*_samples` function draws: the arms of `render`'s match
/// in `pages/mod.rs` (`Page::Button => gallery.button_samples(cx)`).
fn pages_by_fn(root: &Path) -> BTreeMap<String, String> {
    struct Arms(BTreeMap<String, String>);
    impl<'ast> Visit<'ast> for Arms {
        fn visit_arm(&mut self, arm: &'ast syn::Arm) {
            let variant = match &arm.pat {
                syn::Pat::Path(path) => path.path.segments.last().map(|s| s.ident.to_string()),
                _ => None,
            };
            struct Calls(Vec<String>);
            impl<'ast> Visit<'ast> for Calls {
                fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
                    self.0.push(call.method.to_string());
                    syn::visit::visit_expr_method_call(self, call);
                }
            }
            let mut calls = Calls(Vec::new());
            calls.visit_expr(&arm.body);
            if let (Some(variant), Some(function)) = (variant, calls.0.first()) {
                self.0.entry(function.clone()).or_insert(variant);
            }
            syn::visit::visit_arm(self, arm);
        }
    }
    let Ok(text) = std::fs::read_to_string(root.join(PAGES).join("mod.rs")) else {
        return BTreeMap::new();
    };
    let Ok(syntax) = syn::parse_file(&text) else {
        return BTreeMap::new();
    };
    let mut arms = Arms(BTreeMap::new());
    arms.visit_file(&syntax);
    arms.0
}

/// Each page's id, from `Page::id` in `nav.rs` (`Page::Button => "button"`).
fn page_ids(root: &Path) -> BTreeMap<String, String> {
    struct Ids(BTreeMap<String, String>);
    impl<'ast> Visit<'ast> for Ids {
        fn visit_arm(&mut self, arm: &'ast syn::Arm) {
            if let syn::Pat::Path(path) = &arm.pat
                && let Some(variant) = path.path.segments.last()
                && let syn::Expr::Lit(lit) = &*arm.body
                && let syn::Lit::Str(id) = &lit.lit
            {
                self.0
                    .entry(variant.ident.to_string())
                    .or_insert(id.value());
            }
            syn::visit::visit_arm(self, arm);
        }
    }
    let Ok(text) = std::fs::read_to_string(root.join(NAV)) else {
        return BTreeMap::new();
    };
    let Ok(syntax) = syn::parse_file(&text) else {
        return BTreeMap::new();
    };
    let mut ids = Ids(BTreeMap::new());
    for item in &syntax.items {
        if let syn::Item::Impl(block) = item {
            for inner in &block.items {
                if let syn::ImplItem::Fn(f) = inner
                    && f.sig.ident == "id"
                {
                    ids.visit_impl_item_fn(f);
                }
            }
        }
    }
    ids.0
}

/// The gallery view's fields, by name, with their types as written.
fn gallery_state(root: &Path) -> BTreeMap<String, String> {
    let mut fields = BTreeMap::new();
    let Ok(text) = std::fs::read_to_string(root.join(STATE)) else {
        return fields;
    };
    let Ok(syntax) = syn::parse_file(&text) else {
        return fields;
    };
    for item in &syntax.items {
        if let syn::Item::Struct(s) = item
            && s.ident == "Gallery"
            && let syn::Fields::Named(named) = &s.fields
        {
            for field in &named.named {
                let Some(ident) = &field.ident else { continue };
                let range = syn::spanned::Spanned::span(&field.ty).byte_range();
                fields.insert(
                    ident.to_string(),
                    text.get(range).map(one_line).unwrap_or_default(),
                );
            }
        }
    }
    fields
}

/// The view's fields a sample reads, `self.<name>`, in the order it first
/// names them.
pub fn self_fields(code: &str) -> Vec<String> {
    let mut names = Vec::new();
    let mut rest = code;
    while let Some(at) = rest.find("self.") {
        let before = rest[..at].chars().next_back();
        rest = &rest[at + "self.".len()..];
        if before.is_some_and(|ch| ch.is_alphanumeric() || ch == '_') {
            continue;
        }
        let name: String = rest
            .chars()
            .take_while(|ch| ch.is_alphanumeric() || *ch == '_')
            .collect();
        let after = rest[name.len()..].trim_start();
        // `self.method(..)` calls the view; it reads no field.
        if name.is_empty() || after.starts_with('(') || names.contains(&name) {
            continue;
        }
        names.push(name);
    }
    names
}

/// A locale file of nested keys and plain values, as `a.b.c` to value. Only
/// what the repository's locale files use: `key:` and `key: value`, a value
/// plain or quoted.
pub fn flat_yaml(text: &str) -> BTreeMap<String, String> {
    let mut flat = BTreeMap::new();
    let mut stack: Vec<(usize, String)> = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim_start();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let indent = line.len() - trimmed.len();
        let Some((key, value)) = trimmed.split_once(':') else {
            continue;
        };
        while stack.last().is_some_and(|(at, _)| *at >= indent) {
            stack.pop();
        }
        let key = key.trim().trim_matches('"').to_string();
        let value = value.trim();
        if value.is_empty() {
            stack.push((indent, key));
            continue;
        }
        let mut path: Vec<&str> = stack.iter().map(|(_, key)| key.as_str()).collect();
        path.push(&key);
        flat.insert(path.join("."), unquote(value));
    }
    flat
}

fn unquote(value: &str) -> String {
    if value.starts_with('"') {
        if let Ok(text) = serde_json::from_str::<String>(value) {
            return text;
        }
        return value.trim_matches('"').to_string();
    }
    if let Some(inner) = value
        .strip_prefix('\'')
        .and_then(|rest| rest.strip_suffix('\''))
    {
        return inner.replace("''", "'");
    }
    value.to_string()
}
