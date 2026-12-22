// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Builds the catalog from a checkout and writes, or checks, what is made
//! from it: `ai/catalog.json`, the Skill (`skills/neo-ui/`) and
//! `llms.txt`/`llms-full.txt`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::str::FromStr as _;

use anyhow::{Context as _, Result};
use proc_macro2::{TokenStream, TokenTree};

use crate::catalog::{
    Catalog, CrateInfo, Deprecation, Item, Kind, OldPath, SCHEMA, Sample, ThemeColour, Token,
    summary_of,
};
use crate::scan::{CRATES, CrateSpec, DefKind, Export, Res, World};
use crate::{changelog, gallery, guides, render};

/// Where the Skill lives in the repository.
pub const SKILL_DIR: &str = "skills/neo-ui";

/// Reads the checkout at `root` into a catalog.
pub fn build(root: &Path) -> Result<Catalog> {
    build_with(root, CRATES)
}

/// As [`build`], for the crates of `specs`: a test's fixture names its own.
pub fn build_with(root: &Path, specs: &[CrateSpec]) -> Result<Catalog> {
    let (version, repository) = workspace_package(root);
    let world = World::load(root, specs)?;
    let mut items = items_of(&world);
    items.sort_by(|a, b| a.path.cmp(&b.path));

    let mut samples = gallery::samples(root)?;
    link_samples(&mut samples, &mut items);

    let crates = world
        .specs
        .iter()
        .enumerate()
        .map(|(krate, spec)| {
            let docs = world.crate_docs(krate).to_string();
            CrateInfo {
                name: spec.name.to_string(),
                package: spec.package.to_string(),
                description: manifest_value(
                    &root.join("crates").join(spec.dir).join("Cargo.toml"),
                    "description",
                )
                .unwrap_or_default(),
                summary: summary_of(&docs),
                docs,
                detailed: spec.detailed,
            }
        })
        .collect();

    let tokens = tokens_of(&world, &items);
    let mut migrations = changelog::migrations(root).into_iter();
    Ok(Catalog {
        schema: SCHEMA,
        version,
        repository,
        crates,
        items,
        samples,
        tokens,
        theme_colours: theme_colours(root),
        guides: guides::load(root)?,
        migration: migrations.next(),
        earlier_migrations: migrations.collect(),
    })
}

/// The public items of every crate, at the paths an app imports them by.
fn items_of(world: &World) -> Vec<Item> {
    let (exports, modules) = world.exports();
    let mut by_def: BTreeMap<usize, Vec<&Export>> = BTreeMap::new();
    let mut by_external: BTreeMap<String, Vec<&Export>> = BTreeMap::new();
    for export in &exports {
        match &export.res {
            Res::Def(def) => by_def.entry(*def).or_default().push(export),
            Res::External(target) => by_external.entry(target.clone()).or_default().push(export),
            Res::Module(_) => {}
        }
    }
    let mut items = Vec::new();
    for (def_index, paths) in by_def {
        let def = &world.defs[def_index];
        let Some((canonical, also, old_paths, in_prelude)) = arrange(&paths) else {
            continue;
        };
        let (impls, implementors) = world.impls_of(def_index);
        let kind = world.kind_of(def_index, &impls.traits);
        let mut constructors = Vec::new();
        let mut methods = Vec::new();
        for method in impls.methods {
            // An associated function that makes one: `new(..) -> Self`,
            // `named(..) -> Option<Self>`.
            let returns = method
                .signature
                .contains(" fn ")
                .then(|| {
                    method
                        .signature
                        .rsplit_once("->")
                        .map(|(_, ty)| ty.to_string())
                })
                .flatten()
                .unwrap_or_default();
            let makes = returns.contains("Self")
                || returns
                    .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
                    .any(|word| word == def.name);
            if method.receiver.is_empty() && makes {
                constructors.push(method);
            } else {
                methods.push(method);
            }
        }
        if def.kind == DefKind::Trait {
            methods = def.trait_methods.clone();
        }
        for method in constructors.iter_mut().chain(methods.iter_mut()) {
            trim_docs(&mut method.docs, &method.summary);
        }
        let deprecated = def
            .deprecated
            .clone()
            .or_else(|| canonical.deprecated.clone());
        let mut docs = def.docs.clone();
        let summary = summary_of(&docs);
        trim_docs(&mut docs, &summary);
        let value = (!def.value.is_empty()).then(|| shorten(&def.value, 240));
        items.push(Item {
            name: canonical
                .path
                .last()
                .cloned()
                .unwrap_or_else(|| def.name.clone()),
            module: canonical.path[..canonical.path.len() - 1].join("::"),
            krate: canonical.path[0].clone(),
            path: canonical.path_text(),
            also,
            old_paths,
            kind,
            source: world.source_of(def),
            line: def.line,
            cfg: def.cfg.clone(),
            summary,
            docs,
            signature: def.signature.clone(),
            value,
            deprecated,
            in_prelude,
            target: None,
            constructors,
            methods,
            events: impls.events,
            traits: impls.traits,
            implementors,
            fields: def.fields.clone(),
            samples: Vec::new(),
        });
    }
    for (target, paths) in by_external {
        let Some((canonical, also, old_paths, in_prelude)) = arrange(&paths) else {
            continue;
        };
        let docs = paths
            .iter()
            .map(|export| export.docs.as_str())
            .find(|docs| !docs.is_empty())
            .unwrap_or_default()
            .to_string();
        items.push(Item {
            name: canonical.path.last().cloned().unwrap_or_default(),
            module: canonical.path[..canonical.path.len() - 1].join("::"),
            krate: canonical.path[0].clone(),
            path: canonical.path_text(),
            also,
            old_paths,
            kind: Kind::Reexport,
            source: canonical.source.clone(),
            line: 0,
            cfg: canonical.cfg.clone(),
            summary: summary_of(&docs),
            docs: String::new(),
            signature: format!("pub use {target};"),
            value: None,
            deprecated: canonical.deprecated.clone(),
            in_prelude,
            target: Some(target),
            constructors: Vec::new(),
            methods: Vec::new(),
            events: Vec::new(),
            traits: Vec::new(),
            implementors: Vec::new(),
            fields: Vec::new(),
            samples: Vec::new(),
        });
    }
    for (module, paths) in &modules {
        let paths: Vec<&Export> = paths.iter().collect();
        let Some((canonical, also, old_paths, _)) = arrange(&paths) else {
            continue;
        };
        let mut docs = world.module_docs(*module).to_string();
        let summary = summary_of(&docs);
        trim_docs(&mut docs, &summary);
        let path = canonical.path_text();
        items.push(Item {
            name: canonical.path.last().cloned().unwrap_or_default(),
            module: canonical.path[..canonical.path.len() - 1].join("::"),
            krate: canonical.path[0].clone(),
            signature: format!("pub mod {path}"),
            path,
            also,
            old_paths,
            kind: Kind::Module,
            source: canonical.source.clone(),
            line: 0,
            cfg: canonical.cfg.clone(),
            summary,
            docs,
            value: None,
            deprecated: canonical.deprecated.clone(),
            in_prelude: false,
            target: Some(world.module_path(*module)),
            constructors: Vec::new(),
            methods: Vec::new(),
            events: Vec::new(),
            traits: Vec::new(),
            implementors: Vec::new(),
            fields: Vec::new(),
            samples: Vec::new(),
        });
    }
    items
}

type Arranged<'a> = (&'a Export, Vec<String>, Vec<OldPath>, bool);

/// The path an item is shown under (not deprecated, not the prelude, the
/// shortest), the others, the deprecated ones, and whether the prelude has it.
fn arrange<'a>(paths: &[&'a Export]) -> Option<Arranged<'a>> {
    let mut sorted: Vec<&Export> = paths.to_vec();
    sorted.sort_by_key(|export| {
        (
            export.deprecated.is_some(),
            export.in_prelude(),
            export.path.len(),
            export.path_text(),
        )
    });
    sorted.dedup_by_key(|export| export.path_text());
    let canonical = *sorted.first()?;
    let in_prelude = sorted.iter().any(|export| export.in_prelude());
    let mut also = Vec::new();
    let mut old = Vec::new();
    for export in sorted.iter().skip(1) {
        if export.in_prelude() {
            continue;
        }
        match &export.deprecated {
            Some(deprecated) if canonical.deprecated.is_none() => old.push(OldPath {
                path: export.path_text(),
                deprecated: deprecated.clone(),
            }),
            _ => also.push(export.path_text()),
        }
    }
    Some((canonical, also, old, in_prelude))
}

/// Keeps a doc comment only where it says more than its first paragraph.
fn trim_docs(docs: &mut String, summary: &str) {
    if summary_of(docs) == *summary && docs.split("\n\n").count() <= 1 && !docs.contains("```") {
        docs.clear();
    }
}

fn shorten(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_string();
    }
    let cut: String = text.chars().take(most).collect();
    format!("{cut} …")
}

/// Which catalog items each sample names, and each item's samples.
fn link_samples(samples: &mut [Sample], items: &mut [Item]) {
    let mut by_name: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    let mut by_method: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for item in items.iter() {
        if matches!(item.kind, Kind::Module | Kind::Reexport) || item.name.len() < 3 {
            continue;
        }
        by_name
            .entry(item.name.as_str())
            .or_default()
            .push(item.path.clone());
        // An extension trait's methods (`.dropdown_menu(..)`), not those of
        // a trait an app implements.
        if item.kind == Kind::Trait
            && item
                .implementors
                .iter()
                .any(|implementor| implementor.starts_with("impl"))
        {
            for method in &item.methods {
                by_method
                    .entry(method.name.clone())
                    .or_default()
                    .push(item.path.clone());
            }
        }
    }
    let mut samples_of: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for sample in samples.iter_mut() {
        // The state it reads names types too: `picker: Entity<ColourPicker>`.
        let state: Vec<String> = sample.state.iter().map(|field| field.ty.clone()).collect();
        let tokens = flat_tokens(&format!("{}\n{}", sample.code, state.join("\n")));
        let mut uses: Vec<String> = Vec::new();
        for (at, token) in tokens.iter().enumerate() {
            let Flat::Ident(name) = token else { continue };
            let after_dot = at > 0 && tokens[at - 1] == Flat::Punct('.');
            let found = if after_dot {
                by_method.get(name).cloned().unwrap_or_default()
            } else {
                let lowercase = name.chars().next().is_some_and(|ch| ch.is_lowercase());
                let called = matches!(
                    tokens.get(at + 1),
                    Some(Flat::Open('(')) | Some(Flat::Punct('!'))
                );
                let pathed = at > 0 && tokens[at - 1] == Flat::Punct(':');
                if lowercase && !called && !pathed {
                    Vec::new()
                } else {
                    by_name.get(name.as_str()).cloned().unwrap_or_default()
                }
            };
            for path in found {
                if !uses.contains(&path) {
                    uses.push(path);
                }
            }
        }
        uses.sort();
        for path in &uses {
            samples_of
                .entry(path.clone())
                .or_default()
                .push(sample.id.clone());
        }
        sample.uses = uses;
    }
    for item in items.iter_mut() {
        if let Some(ids) = samples_of.remove(&item.path) {
            item.samples = ids;
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Flat {
    Ident(String),
    Punct(char),
    Open(char),
    Close,
    Literal,
}

/// The code's tokens in order, groups opened and closed in line.
fn flat_tokens(code: &str) -> Vec<Flat> {
    fn walk(stream: TokenStream, out: &mut Vec<Flat>) {
        for tree in stream {
            match tree {
                TokenTree::Ident(ident) => out.push(Flat::Ident(ident.to_string())),
                TokenTree::Punct(punct) => out.push(Flat::Punct(punct.as_char())),
                TokenTree::Literal(_) => out.push(Flat::Literal),
                TokenTree::Group(group) => {
                    let open = match group.delimiter() {
                        proc_macro2::Delimiter::Parenthesis => '(',
                        proc_macro2::Delimiter::Brace => '{',
                        proc_macro2::Delimiter::Bracket => '[',
                        proc_macro2::Delimiter::None => ' ',
                    };
                    out.push(Flat::Open(open));
                    walk(group.stream(), out);
                    out.push(Flat::Close);
                }
            }
        }
    }
    let mut out = Vec::new();
    if let Ok(stream) = TokenStream::from_str(code) {
        walk(stream, &mut out);
    }
    out
}

/// neo-look's tokens: its sizes, durations, limits, radii, colours, easing
/// and the choices a `Look` is made of.
fn tokens_of(world: &World, items: &[Item]) -> Vec<Token> {
    let mut tokens = Vec::new();
    let mut order: Vec<(usize, String, usize)> = Vec::new();
    let look_enums = [
        "Mode",
        "Accent",
        "Tone",
        "Roundness",
        "Scale",
        "Density",
        "Motion",
        "Typeface",
        "BackdropKind",
    ];
    for item in items
        .iter()
        .filter(|item| item.krate == "neo_look" && item.module == "neo_look")
    {
        let (file, line) = (item.source.clone(), item.line);
        let ty_after_colon = |signature: &str| {
            signature
                .split_once(':')
                .map(|(_, ty)| ty.trim().to_string())
                .unwrap_or_default()
        };
        let token = match item.kind {
            Kind::Const => {
                let ty = ty_after_colon(&item.signature);
                let group = match ty.as_str() {
                    "Rems" => "sizes",
                    "Duration" => "durations",
                    _ => "limits",
                };
                Some((group, ty, item.value.clone().unwrap_or_default()))
            }
            Kind::Fn => {
                let returns = item
                    .signature
                    .rsplit_once("->")
                    .map(|(_, ty)| ty.trim().to_string())
                    .unwrap_or_default();
                let takes_cx = item.signature.contains("cx: &App");
                let call = if takes_cx {
                    format!("{}(cx)", item.name)
                } else {
                    format!("{}(..)", item.name)
                };
                if item.name.starts_with("radius_") {
                    Some(("radii", returns, call))
                } else if item.name.starts_with("ease_") {
                    Some(("easing", returns, format!("{}(along)", item.name)))
                } else if ["Hsla", "Background", "Hex"]
                    .iter()
                    .any(|ty| returns.contains(ty))
                {
                    Some(("colours", returns, call))
                } else {
                    None
                }
            }
            Kind::Enum if look_enums.contains(&item.name.as_str()) => {
                let variants: Vec<&str> = item
                    .fields
                    .iter()
                    .map(|field| field.name.as_str())
                    .collect();
                Some(("look", "enum".to_string(), variants.join(" | ")))
            }
            _ => None,
        };
        if let Some((group, ty, value)) = token {
            order.push((group_rank(group), file.clone(), line));
            tokens.push(Token {
                name: item.name.clone(),
                path: item.path.clone(),
                group: group.to_string(),
                ty,
                value,
                summary: item.summary.clone(),
            });
        }
        if item.name == "Look" && item.kind != Kind::Module {
            for method in item
                .methods
                .iter()
                .filter(|method| method.name.starts_with("with_"))
            {
                order.push((group_rank("look"), file.clone(), line + 1));
                tokens.push(Token {
                    name: format!("Look::{}", method.name),
                    path: format!("{}::{}", item.path, method.name),
                    group: "look".to_string(),
                    ty: "Look".to_string(),
                    value: method.signature.clone(),
                    summary: method.summary.clone(),
                });
            }
        }
    }
    let _ = world;
    let mut paired: Vec<((usize, String, usize), Token)> = order.into_iter().zip(tokens).collect();
    paired.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.name.cmp(&b.1.name)));
    paired.into_iter().map(|(_, token)| token).collect()
}

pub const TOKEN_GROUPS: [&str; 7] = [
    "sizes",
    "durations",
    "radii",
    "colours",
    "easing",
    "look",
    "limits",
];

fn group_rank(group: &str) -> usize {
    TOKEN_GROUPS
        .iter()
        .position(|known| *known == group)
        .unwrap_or(TOKEN_GROUPS.len())
}

/// The theme colours neo-ui's controls read, `cx.theme().<name>` and
/// `theme.<name>`, most used first.
fn theme_colours(root: &Path) -> Vec<ThemeColour> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    let mut files = Vec::new();
    collect_rs(&root.join("crates").join("ui").join("src"), &mut files);
    for file in files {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        for needle in ["theme().", "theme."] {
            let mut rest = text.as_str();
            while let Some(at) = rest.find(needle) {
                let before = rest[..at].chars().next_back();
                rest = &rest[at + needle.len()..];
                if needle == "theme." && before.is_some_and(|ch| ch.is_alphanumeric() || ch == '_')
                {
                    continue;
                }
                let name: String = rest
                    .chars()
                    .take_while(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || *ch == '_')
                    .collect();
                let after = rest[name.len()..].trim_start();
                if name.is_empty() || after.starts_with('(') || after.starts_with("::") {
                    continue;
                }
                *counts.entry(name).or_default() += 1;
            }
        }
    }
    let mut colours: Vec<ThemeColour> = counts
        .into_iter()
        .filter(|(name, uses)| {
            *uses >= 2
                && !matches!(
                    name.as_str(),
                    "mode"
                        | "radius"
                        | "radius_lg"
                        | "font_family"
                        | "font_size"
                        | "mono_font_family"
                        | "shadow"
                        | "colors"
                        | "tokens"
                )
        })
        .map(|(name, uses)| ThemeColour { name, uses })
        .collect();
    colours.sort_by(|a, b| b.uses.cmp(&a.uses).then_with(|| a.name.cmp(&b.name)));
    colours
}

fn collect_rs(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            collect_rs(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// The workspace's version and repository, from `[workspace.package]`.
fn workspace_package(root: &Path) -> (String, String) {
    let manifest = root.join("Cargo.toml");
    (
        manifest_value(&manifest, "version").unwrap_or_default(),
        manifest_value(&manifest, "repository").unwrap_or_default(),
    )
}

/// The first `key = "value"` of a manifest.
fn manifest_value(manifest: &Path, key: &str) -> Option<String> {
    let text = std::fs::read_to_string(manifest).ok()?;
    text.lines().find_map(|line| {
        let (name, value) = line.split_once('=')?;
        if name.trim() != key {
            return None;
        }
        let value = value.trim();
        value
            .starts_with('"')
            .then(|| value.trim_matches('"').to_string())
    })
}

/// Every file made from the catalog, by its path under the root.
pub fn outputs(root: &Path, catalog: &Catalog) -> Result<Vec<(String, String)>> {
    let mut json = serde_json::to_string_pretty(catalog).context("writing the catalog")?;
    json.push('\n');
    let mut files = vec![("ai/catalog.json".to_string(), json)];
    if let Some(page) = guides::skill_page(root)? {
        files.push((format!("{SKILL_DIR}/SKILL.md"), page));
    }
    let references = format!("{SKILL_DIR}/references");
    files.push((
        format!("{references}/components.md"),
        render::components_index(catalog),
    ));
    files.push((
        format!("{references}/examples.md"),
        render::examples_index(catalog),
    ));
    files.push((
        format!("{references}/tokens.md"),
        render::tokens(catalog, None),
    ));
    files.push((
        format!("{references}/migration.md"),
        render::migration(catalog),
    ));
    for guide in &catalog.guides {
        files.push((
            format!("{references}/{}.md", guide.topic),
            render::guide(guide),
        ));
    }
    files.push(("llms.txt".to_string(), render::llms_txt(catalog)));
    files.push(("llms-full.txt".to_string(), render::llms_full(catalog)));
    Ok(files)
}

/// What differs between the files on disk and what would be written.
pub struct Drift {
    pub stale: Vec<String>,
}

/// Compares `files` with the root's, and lists references the generator no
/// longer makes.
pub fn check(root: &Path, files: &[(String, String)]) -> Drift {
    let mut stale = Vec::new();
    for (rel, wanted) in files {
        match std::fs::read_to_string(root.join(rel)) {
            Ok(found) if found == *wanted => {}
            Ok(found) => stale.push(format!("{rel}: {}", line_diff(&found, wanted))),
            Err(_) => stale.push(format!("{rel}: missing")),
        }
    }
    let references = root.join(SKILL_DIR).join("references");
    if let Ok(entries) = std::fs::read_dir(&references) {
        let mut extra: Vec<String> = entries
            .filter_map(|entry| entry.ok())
            .map(|entry| {
                format!(
                    "{SKILL_DIR}/references/{}",
                    entry.file_name().to_string_lossy()
                )
            })
            .filter(|rel| !files.iter().any(|(made, _)| made == rel))
            .collect();
        extra.sort();
        stale.extend(
            extra
                .into_iter()
                .map(|rel| format!("{rel}: not made by the generator")),
        );
    }
    Drift { stale }
}

/// Writes `files` under `root`, and takes away references no longer made.
pub fn write(root: &Path, files: &[(String, String)]) -> Result<Vec<String>> {
    let mut written = Vec::new();
    for (rel, content) in files {
        let path = root.join(rel);
        if std::fs::read_to_string(&path).is_ok_and(|found| found == *content) {
            continue;
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating {}", parent.display()))?;
        }
        std::fs::write(&path, content).with_context(|| format!("writing {rel}"))?;
        written.push(rel.clone());
    }
    for line in check(root, files).stale {
        if let Some(rel) = line.strip_suffix(": not made by the generator") {
            std::fs::remove_file(root.join(rel)).with_context(|| format!("removing {rel}"))?;
            written.push(format!("{rel} (removed)"));
        }
    }
    Ok(written)
}

/// How two texts differ, in a few words: the lines added and taken away, and
/// the first line that differs.
pub fn line_diff(found: &str, wanted: &str) -> String {
    let found_lines: Vec<&str> = found.lines().collect();
    let wanted_lines: Vec<&str> = wanted.lines().collect();
    let first = found_lines
        .iter()
        .zip(&wanted_lines)
        .position(|(a, b)| a != b)
        .unwrap_or(found_lines.len().min(wanted_lines.len()));
    let mut counts: BTreeMap<&str, isize> = BTreeMap::new();
    for line in &wanted_lines {
        *counts.entry(line).or_default() += 1;
    }
    for line in &found_lines {
        *counts.entry(line).or_default() -= 1;
    }
    let added: isize = counts.values().filter(|n| **n > 0).sum();
    let removed: isize = -counts.values().filter(|n| **n < 0).sum::<isize>();
    let line = wanted_lines
        .get(first)
        .or_else(|| found_lines.get(first))
        .map(|line| render::clip(line.trim(), 80))
        .unwrap_or_default();
    format!(
        "stale, +{added} -{removed} lines, first at line {}: {line}",
        first + 1
    )
}

/// Deprecation of an item, as one line.
pub fn deprecation_line(deprecated: &Deprecation) -> String {
    match (&deprecated.since, &deprecated.note) {
        (Some(since), Some(note)) => format!("deprecated since {since}: {note}"),
        (None, Some(note)) => format!("deprecated: {note}"),
        (Some(since), None) => format!("deprecated since {since}"),
        (None, None) => "deprecated".to_string(),
    }
}
