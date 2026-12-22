// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The catalog as Markdown: what the MCP tools answer, the Skill's
//! references and `llms.txt`/`llms-full.txt` all come from here, so they
//! say the same thing.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::catalog::{Catalog, Guide, Item, Kind, Method, Migration, Sample};
use crate::generate::{TOKEN_GROUPS, deprecation_line};

/// At most `most` characters of `text`, with an ellipsis when cut.
pub fn clip(text: &str, most: usize) -> String {
    if text.chars().count() <= most {
        return text.to_string();
    }
    let cut: String = text.chars().take(most.saturating_sub(1)).collect();
    format!("{}…", cut.trim_end())
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|").replace('\n', " ")
}

/// How an item of this kind is used, in a sentence.
fn kind_note(kind: Kind) -> &'static str {
    match kind {
        Kind::Element => {
            "An element builder: make it in `render` and hand it to `.child(..)`. It is built \
             afresh every frame, so what it must remember between frames lives in your view or \
             under its id (`window.use_keyed_state`)."
        }
        Kind::Entity => {
            "An entity: make it once with `cx.new(|cx| ..)`, keep the `Entity<_>` in your view, \
             draw it with `.child(entity.clone())`, and hear it with `cx.subscribe` or \
             `cx.observe`."
        }
        Kind::Trait => "A trait: import it (often `as _`) for its methods to be found.",
        _ => "",
    }
}

/// One line for an item, for lists.
pub fn item_line(item: &Item) -> String {
    let mut line = format!("- `{}` ({})", item.path, item.kind.word());
    if !item.summary.is_empty() {
        let _ = write!(line, " — {}", clip(&item.summary, 160));
    }
    if let Some(deprecated) = &item.deprecated {
        let _ = write!(line, " **[{}]**", deprecation_line(deprecated));
    }
    line
}

fn method_line(method: &Method) -> String {
    let signature = method
        .signature
        .trim_start_matches("pub ")
        .trim_start_matches("fn ")
        .to_string();
    let mut line = format!("- `{signature}`");
    if !method.summary.is_empty() {
        let _ = write!(line, " — {}", method.summary);
    }
    if let Some(deprecated) = &method.deprecated {
        let _ = write!(line, " **[{}]**", deprecation_line(deprecated));
    }
    line
}

/// Everything the catalog knows of one item.
pub fn component(catalog: &Catalog, item: &Item, level: usize) -> String {
    let h = "#".repeat(level);
    let sub = "#".repeat(level + 1);
    let mut out = String::new();
    let _ = writeln!(out, "{h} `{}`\n", item.path);
    let mut facts = vec![item.kind.described().to_string()];
    facts.push(format!("`{}`", item.source));
    if let Some(cfg) = &item.cfg {
        facts.push(format!("only with `cfg({cfg})`"));
    }
    let _ = writeln!(out, "{}\n", facts.join(" · "));
    if let Some(deprecated) = &item.deprecated {
        let _ = writeln!(
            out,
            "> **{}.**\n",
            capitalised(&deprecation_line(deprecated))
        );
    }
    if !item.summary.is_empty() {
        let _ = writeln!(out, "{}\n", item.summary);
    }
    let import = match item.kind {
        Kind::Module => format!("`use {}::..;`", item.path),
        Kind::Macro => format!("`{}::{}!(..)`", item.krate, item.name),
        _ => format!("`use {};`", item.path),
    };
    let mut where_line = format!("Import: {import}");
    if item.in_prelude {
        where_line.push_str(" (also in `neo_ui::prelude`)");
    }
    if !item.also.is_empty() {
        let also: Vec<String> = item.also.iter().map(|path| format!("`{path}`")).collect();
        let _ = write!(where_line, "; also at {}", also.join(", "));
    }
    let _ = writeln!(out, "{where_line}.\n");
    for old in &item.old_paths {
        let _ = writeln!(
            out,
            "- Old path `{}`: {}",
            old.path,
            deprecation_line(&old.deprecated)
        );
    }
    if !item.old_paths.is_empty() {
        out.push('\n');
    }
    let note = kind_note(item.kind);
    if !note.is_empty() {
        let _ = writeln!(out, "{note}\n");
    }
    let _ = writeln!(out, "```rust\n{}\n```\n", item.signature);
    if let Some(value) = &item.value {
        let _ = writeln!(out, "Value: `{value}`\n");
    }
    if let Some(target) = &item.target
        && item.kind == Kind::Reexport
    {
        let _ = writeln!(out, "Passed on from `{target}`.\n");
    }
    if !item.fields.is_empty() {
        let title = if item.kind == Kind::Enum {
            "Variants"
        } else {
            "Fields"
        };
        let _ = writeln!(out, "{sub} {title}\n");
        for field in &item.fields {
            let mut line = format!("- `{}{}`", field.name, typed(&field.ty, item.kind));
            if !field.summary.is_empty() {
                let _ = write!(line, " — {}", field.summary);
            }
            let _ = writeln!(out, "{line}");
        }
        out.push('\n');
    }
    let section = |out: &mut String, title: &str, methods: &[&Method]| {
        if methods.is_empty() {
            return;
        }
        let _ = writeln!(out, "{sub} {title}\n");
        for method in methods {
            let _ = writeln!(out, "{}", method_line(method));
        }
        out.push('\n');
    };
    let constructors: Vec<&Method> = item.constructors.iter().collect();
    section(&mut out, "Constructors", &constructors);
    if item.kind == Kind::Trait {
        let required: Vec<&Method> = item.methods.iter().filter(|m| !m.provided).collect();
        let provided: Vec<&Method> = item.methods.iter().filter(|m| m.provided).collect();
        section(&mut out, "Required methods", &required);
        section(
            &mut out,
            "Provided methods (each has a default: implement one only to change it)",
            &provided,
        );
    } else {
        let callbacks: Vec<&Method> = item.methods.iter().filter(|m| m.callback).collect();
        let builders: Vec<&Method> = item
            .methods
            .iter()
            .filter(|m| m.builder && !m.callback)
            .collect();
        let others: Vec<&Method> = item
            .methods
            .iter()
            .filter(|m| !m.builder && !m.callback)
            .collect();
        section(&mut out, "Builder methods", &builders);
        section(&mut out, "Callbacks", &callbacks);
        section(&mut out, "Methods", &others);
    }
    if !item.events.is_empty() {
        let events: Vec<String> = item
            .events
            .iter()
            .map(|event| format!("`{event}`"))
            .collect();
        let _ = writeln!(
            out,
            "{sub} Events\n\nEmits {} (`cx.subscribe(&entity, |this, _, event: &E, cx| ..)`).\n",
            events.join(", ")
        );
    }
    if !item.traits.is_empty() {
        let traits: Vec<String> = item.traits.iter().map(|name| format!("`{name}`")).collect();
        let _ = writeln!(out, "{sub} Implements\n\n{}\n", traits.join(", "));
    }
    if !item.implementors.is_empty() {
        let _ = writeln!(out, "{sub} Implemented by\n");
        for implementor in &item.implementors {
            let _ = writeln!(out, "- `{implementor}`");
        }
        out.push('\n');
    }
    if item.kind == Kind::Module {
        let children: Vec<&Item> = catalog
            .items
            .iter()
            .filter(|child| child.module == item.path)
            .collect();
        if !children.is_empty() {
            let _ = writeln!(out, "{sub} Items\n");
            for child in children {
                let _ = writeln!(out, "{}", item_line(child));
            }
            out.push('\n');
        }
    }
    if !item.samples.is_empty() {
        let _ = writeln!(out, "{sub} Examples\n");
        for id in item.samples.iter().take(12) {
            if let Some(sample) = catalog.sample(id) {
                let _ = writeln!(out, "- `{id}`: {} — {}", sample.title.en, sample.note.en);
            }
        }
        if item.samples.len() > 12 {
            let _ = writeln!(out, "- and {} more", item.samples.len() - 12);
        }
        out.push('\n');
    }
    if !item.docs.is_empty() {
        let _ = writeln!(
            out,
            "{sub} Documentation\n\n{}\n",
            demote(&item.docs, level + 1)
        );
    }
    out.trim_end().to_string() + "\n"
}

fn typed(ty: &str, kind: Kind) -> String {
    if ty.is_empty() {
        String::new()
    } else if kind == Kind::Enum {
        ty.to_string()
    } else {
        format!(": {ty}")
    }
}

fn capitalised(text: &str) -> String {
    let mut chars = text.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
        None => String::new(),
    }
}

/// Headings in doc comments one level under `level`, so they nest.
fn demote(docs: &str, level: usize) -> String {
    let mut in_fence = false;
    docs.lines()
        .map(|line| {
            if line.trim_start().starts_with("```") {
                in_fence = !in_fence;
            }
            if !in_fence && line.starts_with('#') {
                format!("{}{line}", "#".repeat(level))
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// The items of `crate_name`, grouped by module.
fn crate_index(catalog: &Catalog, crate_name: &str, out: &mut String) {
    let mut by_module: BTreeMap<&str, Vec<&Item>> = BTreeMap::new();
    for item in catalog.items.iter().filter(|item| item.krate == crate_name) {
        if item.kind == Kind::Module {
            by_module.entry(item.path.as_str()).or_default();
            continue;
        }
        by_module
            .entry(item.module.as_str())
            .or_default()
            .push(item);
    }
    for (module, items) in by_module {
        if items.is_empty() {
            continue;
        }
        let summary = catalog
            .items
            .iter()
            .find(|item| item.kind == Kind::Module && item.path == module)
            .map(|item| item.summary.clone())
            .unwrap_or_default();
        let _ = writeln!(out, "### `{module}`\n");
        if !summary.is_empty() {
            let _ = writeln!(out, "{summary}\n");
        }
        for item in items {
            let _ = writeln!(out, "{}", item_line(item));
        }
        out.push('\n');
    }
}

/// `references/components.md`: every public item, one line each.
pub fn components_index(catalog: &Catalog) -> String {
    let mut out = String::from("# neo-ui components\n\n");
    let _ = writeln!(
        out,
        "Every public item of the workspace's library crates (version {}), at the path an app \
         imports it by, generated from the source. Kinds: `element` is an element builder \
         (`.child(Button::new(..))`), `entity` lives in an `Entity` (`cx.new(..)`). Ask the MCP \
         server's `get_component` for one item in full.\n",
        catalog.version
    );
    for krate in &catalog.crates {
        let _ = writeln!(out, "## `{}` ({})\n", krate.name, krate.package);
        let about = if krate.summary.is_empty() {
            &krate.description
        } else {
            &krate.summary
        };
        if !about.is_empty() {
            let _ = writeln!(out, "{about}\n");
        }
        crate_index(catalog, &krate.name, &mut out);
    }
    out.trim_end().to_string() + "\n"
}

/// One sample, ready to copy: its page's imports, the state it reads, the code.
pub fn example(sample: &Sample) -> String {
    let mut out = format!("# Example `{}`: {}\n\n", sample.id, sample.title.en);
    if !sample.note.en.is_empty() {
        let _ = writeln!(out, "{}\n", sample.note.en);
    }
    if !sample.title.zh_cn.is_empty() {
        let _ = writeln!(
            out,
            "zh-CN: {} — {}\n",
            sample.title.zh_cn, sample.note.zh_cn
        );
    }
    if let Some(page) = &sample.page {
        let _ = writeln!(
            out,
            "On the gallery's {} page (in a checkout of neo-ui: \
             `cargo run -p neo-gallery -- --page={page}`).\n",
            sample.page_title.en
        );
    }
    let _ = writeln!(
        out,
        "The code is one expression, as a view's `render` (`cx: &mut Context<Self>`) would \
         hold it{}.\n",
        if sample.state.is_empty() {
            ""
        } else {
            "; `self.<field>` is the view's state"
        }
    );
    if !sample.state.is_empty() {
        let _ = writeln!(out, "State it reads:\n");
        for field in &sample.state {
            let _ = writeln!(out, "- `{}: {}`", field.name, field.ty);
        }
        out.push('\n');
    }
    out.push_str("```rust\n");
    if !sample.imports.is_empty() {
        let _ = writeln!(out, "// The imports of {}:", sample.page_file);
        for line in &sample.imports {
            let _ = writeln!(out, "{line}");
        }
        out.push('\n');
    }
    let _ = writeln!(out, "{}\n```\n", sample.code);
    let _ = writeln!(
        out,
        "In an app: `use gpui_kit::*;` and `use neo_ui::prelude::*;` cover the gallery's \
         `gpui_kit::component` imports (`h_flex`, `v_flex`, `ActiveTheme`…), and the words the \
         sample writes out are the gallery's: an app's come from its own locale files (see \
         `get_guide` `i18n`).\n"
    );
    if !sample.uses.is_empty() {
        let uses: Vec<String> = sample.uses.iter().map(|path| format!("`{path}`")).collect();
        let _ = writeln!(out, "Uses {}.", uses.join(", "));
    }
    out.trim_end().to_string() + "\n"
}

/// `references/examples.md`: every sample, by page.
pub fn examples_index(catalog: &Catalog) -> String {
    let mut out = String::from("# neo-ui examples\n\n");
    let _ = writeln!(
        out,
        "The gallery's samples (`crates/gallery/src/pages/samples/`), which the gallery compiles \
         and draws. Each is one expression inside a view's `render`; `self.<field>` is the \
         view's state. The imports are listed once per page; in an app, `use gpui_kit::*;` and \
         `use neo_ui::prelude::*;` cover them, and the words a sample writes out come from the \
         app's own locale files instead.\n"
    );
    let mut by_page: BTreeMap<String, Vec<&Sample>> = BTreeMap::new();
    for sample in &catalog.samples {
        by_page
            .entry(sample.page_file.clone())
            .or_default()
            .push(sample);
    }
    for (file, samples) in by_page {
        let _ = writeln!(out, "## `{file}`\n");
        if let Some(first) = samples.first()
            && !first.imports.is_empty()
        {
            let _ = writeln!(out, "```rust\n{}\n```\n", first.imports.join("\n"));
        }
        for sample in samples {
            let page = sample
                .page
                .as_ref()
                .map(|page| format!(" (page `{page}`)"))
                .unwrap_or_default();
            let _ = writeln!(out, "### `{}`: {}{page}\n", sample.id, sample.title.en);
            if !sample.note.en.is_empty() {
                let _ = writeln!(out, "{}\n", sample.note.en);
            }
            if !sample.state.is_empty() {
                let state: Vec<String> = sample
                    .state
                    .iter()
                    .map(|field| format!("`{}: {}`", field.name, field.ty))
                    .collect();
                let _ = writeln!(out, "State: {}.\n", state.join(", "));
            }
            let _ = writeln!(out, "```rust\n{}\n```\n", sample.code);
        }
    }
    out.trim_end().to_string() + "\n"
}

/// neo-look's tokens, all of them or one group.
pub fn tokens(catalog: &Catalog, group: Option<&str>) -> String {
    let mut out = String::from("# neo-look tokens\n\n");
    out.push_str(
        "Controls take their sizes, corners, durations and colours from `neo_look`, never as \
         numbers written where they are used: the values follow the chosen `Look` (its size, \
         roundness and motion). Colours come from the theme (`cx.theme().border`, with \
         `gpui_kit::component::ActiveTheme` or `neo_ui::prelude::*`) or from neo-look's \
         functions below.\n\n",
    );
    for name in TOKEN_GROUPS {
        if group.is_some_and(|wanted| wanted != name) {
            continue;
        }
        let tokens: Vec<_> = catalog
            .tokens
            .iter()
            .filter(|token| token.group == name)
            .collect();
        if tokens.is_empty() {
            continue;
        }
        let _ = writeln!(out, "## {name}\n");
        let _ = writeln!(
            out,
            "| name | type | value | what it is |\n|---|---|---|---|"
        );
        for token in tokens {
            let _ = writeln!(
                out,
                "| `{}` | `{}` | `{}` | {} |",
                cell(&token.name),
                cell(&token.ty),
                cell(&clip(&token.value, 120)),
                cell(&clip(&token.summary, 200))
            );
        }
        out.push('\n');
    }
    if (group.is_none() || group == Some("colours")) && !catalog.theme_colours.is_empty() {
        let _ = writeln!(
            out,
            "## Theme colours\n\nThe kit's theme colours neo-ui's controls read \
             (`cx.theme().<name>`), most used first:\n"
        );
        let names: Vec<String> = catalog
            .theme_colours
            .iter()
            .map(|colour| format!("`{}` ({})", colour.name, colour.uses))
            .collect();
        let _ = writeln!(out, "{}\n", names.join(", "));
    }
    out.trim_end().to_string() + "\n"
}

/// One "Migrating" section: its intro, its table and the paragraphs under it.
fn migration_table(out: &mut String, table: &Migration) {
    let _ = writeln!(out, "## {}\n", table.title);
    if !table.intro.is_empty() {
        let _ = writeln!(out, "{}\n", table.intro);
    }
    let _ = writeln!(out, "| before | now |\n|---|---|");
    for row in &table.rows {
        let _ = writeln!(out, "| {} | {} |", cell(&row.from), cell(&row.to));
    }
    out.push('\n');
    for note in &table.notes {
        let _ = writeln!(out, "{note}\n");
    }
}

/// What changed in the API: CHANGELOG's newest table, the deprecated items,
/// then the older releases' tables.
pub fn migration(catalog: &Catalog) -> String {
    let mut out = String::from("# Migrating\n\n");
    match &catalog.migration {
        Some(table) => migration_table(&mut out, table),
        None => out.push_str("CHANGELOG has no migration table.\n\n"),
    }
    let mut lines = Vec::new();
    for item in &catalog.items {
        if let Some(deprecated) = &item.deprecated {
            lines.push(format!(
                "- `{}`: {}",
                item.path,
                deprecation_line(deprecated)
            ));
        }
        for method in item.constructors.iter().chain(&item.methods) {
            if let Some(deprecated) = &method.deprecated {
                lines.push(format!(
                    "- `{}::{}`: {}",
                    item.path,
                    method.name,
                    deprecation_line(deprecated)
                ));
            }
        }
        for old in &item.old_paths {
            lines.push(format!(
                "- `{}` (now `{}`): {}",
                old.path,
                item.path,
                deprecation_line(&old.deprecated)
            ));
        }
    }
    if !lines.is_empty() {
        let _ = writeln!(
            out,
            "## Deprecated in the source\n\nThey still build, with a warning; use what each \
             note names instead.\n\n{}\n",
            lines.join("\n")
        );
    }
    for table in &catalog.earlier_migrations {
        migration_table(&mut out, table);
    }
    out.trim_end().to_string() + "\n"
}

/// A guide as the Skill and the server give it.
pub fn guide(guide: &Guide) -> String {
    guide.body.trim_end().to_string() + "\n"
}

/// Where a file of the repository can be read, for `llms.txt`.
fn raw_url(catalog: &Catalog, path: &str) -> String {
    let repository = catalog.repository.trim_end_matches('/');
    match repository.strip_prefix("https://github.com/") {
        Some(name) => format!("https://raw.githubusercontent.com/{name}/main/{path}"),
        None if repository.is_empty() => path.to_string(),
        None => format!("{repository}/blob/main/{path}"),
    }
}

fn overview(catalog: &Catalog) -> String {
    let mut out = String::new();
    let _ = writeln!(
        out,
        "> neo-ui {} is a desktop UI layer for Rust on GPUI Kit 1.1 (gpui-fast): its own \
         controls (`neo_ui`), the look and design tokens (`neo_look`), desktop integration \
         (`neo_desktop`), shared i18n (`neo_i18n`), runtime helpers (`neo_runtime`), images \
         (`neo_media`) and Windows resources (`neo_winres`). GPL-3.0-only, or a commercial \
         licence.\n",
        catalog.version
    );
    out.push_str(
        "Use neo-ui's own controls (`neo_ui::Button`, `Select`, `Dialog`…) rather than the \
         kit's `gpui_kit::component` ones; import `gpui_kit::*` and `neo_ui::prelude::*`; take \
         sizes, corners and durations from `neo_look`; give every interactive element a stable \
         id; write UI text in locale files (en and zh-CN).\n",
    );
    out
}

/// `llms.txt`: what there is to read, and where.
pub fn llms_txt(catalog: &Catalog) -> String {
    let mut out = String::from("# neo-ui\n\n");
    out.push_str(&overview(catalog));
    out.push_str("\n## Guides\n\n");
    for guide in &catalog.guides {
        let path = format!("skills/neo-ui/references/{}.md", guide.topic);
        let _ = writeln!(
            out,
            "- [{}]({}): {}",
            guide.title,
            raw_url(catalog, &path),
            clip(&guide.summary, 200)
        );
    }
    out.push_str("\n## Reference\n\n");
    for (title, path, about) in [
        (
            "Components",
            "skills/neo-ui/references/components.md",
            "every public item, at the path an app imports it by, one line each",
        ),
        (
            "Examples",
            "skills/neo-ui/references/examples.md",
            "the gallery's samples, code that compiles, by page",
        ),
        (
            "Design tokens",
            "skills/neo-ui/references/tokens.md",
            "neo-look's sizes, durations, radii, colours and Look options",
        ),
        (
            "Migration",
            "skills/neo-ui/references/migration.md",
            "what changed in the API and what deprecated items became",
        ),
        (
            "Agent Skill",
            "skills/neo-ui/SKILL.md",
            "the Skill for coding assistants: when to use neo-ui and how",
        ),
    ] {
        let _ = writeln!(out, "- [{title}]({}): {about}", raw_url(catalog, path));
    }
    out.push_str("\n## Optional\n\n");
    for (title, path, about) in [
        (
            "Everything in one file",
            "llms-full.txt",
            "the guides, every item in full, the tokens, the migration table and the examples",
        ),
        (
            "Catalog",
            "ai/catalog.json",
            "the same as JSON, which the MCP server `neo-ui-mcp` serves",
        ),
        (
            "Architecture",
            "docs/ARCHITECTURE.md",
            "the crates and what each is for (in Chinese)",
        ),
        (
            "Changelog",
            "CHANGELOG.md",
            "what changed, release by release",
        ),
        (
            "Working on neo-ui",
            "AGENTS.md",
            "build, test and guardrail commands for changing neo-ui itself",
        ),
    ] {
        let _ = writeln!(out, "- [{title}]({}): {about}", raw_url(catalog, path));
    }
    out
}

/// `llms-full.txt`: the guides, the API in full, the tokens, the migration
/// table and the examples, in one text.
pub fn llms_full(catalog: &Catalog) -> String {
    let mut out = String::from("# neo-ui\n\n");
    out.push_str(&overview(catalog));
    out.push('\n');
    for guide in &catalog.guides {
        out.push_str(&demote(guide.body.trim_end(), 1));
        out.push_str("\n\n");
    }
    out.push_str("# API\n\n");
    for krate in &catalog.crates {
        let _ = writeln!(out, "## Crate `{}` ({})\n", krate.name, krate.package);
        let about = if krate.summary.is_empty() {
            &krate.description
        } else {
            &krate.summary
        };
        if !about.is_empty() {
            let _ = writeln!(out, "{about}\n");
        }
        for item in catalog.items.iter().filter(|item| item.krate == krate.name) {
            if krate.detailed {
                out.push_str(&component(catalog, item, 3));
                out.push('\n');
            } else {
                let _ = writeln!(out, "{}\n  `{}`", item_line(item), item.signature);
            }
        }
        out.push('\n');
    }
    out.push_str(&demote(tokens(catalog, None).trim_end(), 1));
    out.push_str("\n\n");
    out.push_str(&demote(migration(catalog).trim_end(), 1));
    out.push_str("\n\n");
    out.push_str(&demote(examples_index(catalog).trim_end(), 1));
    out.trim_end().to_string() + "\n"
}
