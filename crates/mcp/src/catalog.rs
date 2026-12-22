// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What the generator learns from the source and the server answers from:
//! the public items of each crate, the gallery's samples, neo-look's tokens,
//! the guides and the migration table. `ai/catalog.json` is this, written out.

use serde::{Deserialize, Serialize};

/// The format of `ai/catalog.json`; raised when a field changes meaning.
pub const SCHEMA: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Catalog {
    pub schema: u32,
    /// The workspace's version, from `[workspace.package]`.
    pub version: String,
    /// Where the repository lives, for links.
    pub repository: String,
    pub crates: Vec<CrateInfo>,
    pub items: Vec<Item>,
    pub samples: Vec<Sample>,
    pub tokens: Vec<Token>,
    /// The kit's theme colours neo-ui's own code reads, `cx.theme().<name>`,
    /// with how often.
    pub theme_colours: Vec<ThemeColour>,
    pub guides: Vec<Guide>,
    pub migration: Option<Migration>,
    /// The older releases' "Migrating" sections, newest first: what code
    /// two versions behind follows before [`Catalog::migration`].
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub earlier_migrations: Vec<Migration>,
}

/// One library crate of the workspace.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct CrateInfo {
    /// As it is imported: `neo_ui`.
    pub name: String,
    /// As `Cargo.toml` names it: `neo-ui`.
    pub package: String,
    pub description: String,
    pub summary: String,
    pub docs: String,
    /// Whether its items are described in full (neo-ui, neo-look) or by
    /// their first line.
    pub detailed: bool,
}

/// What an item is, as an app uses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// Built in `render` and handed to `.child(..)`: `IntoElement`, `RenderOnce`.
    Element,
    /// Kept in an `Entity` (`cx.new(..)`), drawn by `Render`, or emitting events.
    Entity,
    Struct,
    Enum,
    Trait,
    Fn,
    Const,
    Static,
    Type,
    Macro,
    Module,
    /// A name a crate passes on from another crate (`pub use gpui_kit::..`).
    Reexport,
}

impl Kind {
    pub const ALL: [Kind; 12] = [
        Kind::Element,
        Kind::Entity,
        Kind::Struct,
        Kind::Enum,
        Kind::Trait,
        Kind::Fn,
        Kind::Const,
        Kind::Static,
        Kind::Type,
        Kind::Macro,
        Kind::Module,
        Kind::Reexport,
    ];

    /// The word for it in the catalog and in the tools' filters.
    pub fn word(self) -> &'static str {
        match self {
            Kind::Element => "element",
            Kind::Entity => "entity",
            Kind::Struct => "struct",
            Kind::Enum => "enum",
            Kind::Trait => "trait",
            Kind::Fn => "fn",
            Kind::Const => "const",
            Kind::Static => "static",
            Kind::Type => "type",
            Kind::Macro => "macro",
            Kind::Module => "module",
            Kind::Reexport => "reexport",
        }
    }

    /// What it is, for a reader.
    pub fn described(self) -> &'static str {
        match self {
            Kind::Element => "element builder",
            Kind::Entity => "entity",
            Kind::Struct => "struct",
            Kind::Enum => "enum",
            Kind::Trait => "trait",
            Kind::Fn => "function",
            Kind::Const => "constant",
            Kind::Static => "static",
            Kind::Type => "type alias",
            Kind::Macro => "macro",
            Kind::Module => "module",
            Kind::Reexport => "re-export",
        }
    }

    pub fn from_word(word: &str) -> Option<Kind> {
        let word = word.trim().to_ascii_lowercase();
        let word = match word.as_str() {
            "builder" | "element builder" | "elements" => "element",
            "view" | "entities" => "entity",
            "function" | "functions" => "fn",
            "re-export" => "reexport",
            "constant" => "const",
            other => other,
        };
        Kind::ALL.into_iter().find(|kind| kind.word() == word)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Deprecation {
    pub since: Option<String>,
    pub note: Option<String>,
}

/// A public item, at the path an app imports it by.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub name: String,
    /// `neo_ui::Button`.
    pub path: String,
    /// The other paths it is reachable at, the prelude's left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub also: Vec<String>,
    /// Paths it is still reachable at that are deprecated, such as a
    /// module's old name.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub old_paths: Vec<OldPath>,
    /// The crate, as imported: `neo_ui`.
    #[serde(rename = "crate")]
    pub krate: String,
    /// The module of [`Self::path`]: `neo_ui` or `neo_ui::ribbon`.
    pub module: String,
    pub kind: Kind,
    /// `crates/ui/src/button.rs`, the file it is written in. No line: a line
    /// moves with every edit above it, and the catalog would go stale with it.
    pub source: String,
    /// The line, for ordering while the catalog is made; not written out.
    #[serde(skip)]
    pub line: usize,
    /// Only built for some platforms: the `cfg` it carries.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cfg: Option<String>,
    pub summary: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    /// Its declaration, without a body: `pub struct Button`, a function's
    /// signature, a constant's type and value.
    pub signature: String,
    /// A constant's value, as written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deprecated: Option<Deprecation>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub in_prelude: bool,
    /// For a re-export, what it passes on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub constructors: Vec<Method>,
    /// Its own methods, builder methods and callbacks among them (see
    /// [`Method::builder`], [`Method::callback`]); a trait's own methods.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub methods: Vec<Method>,
    /// The event types it emits (`EventEmitter<E>`), for `cx.subscribe`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub events: Vec<String>,
    /// The traits it implements, by name (`RenderOnce`, `Selectable`…).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub traits: Vec<String>,
    /// For a trait: the types of this crate that implement it, and
    /// blanket implementations (`impl<T: ..> Trait for T`).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub implementors: Vec<String>,
    /// A struct's public fields or an enum's variants.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub fields: Vec<Field>,
    /// The gallery samples whose code names it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub samples: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OldPath {
    pub path: String,
    pub deprecated: Deprecation,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Method {
    pub name: String,
    pub signature: String,
    pub summary: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub docs: String,
    /// `self`, `&self`, `&mut self`, or empty for an associated function.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub receiver: String,
    /// Takes `self` and gives it back: a step of a builder chain.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub builder: bool,
    /// Takes a closure the item calls later (`on_click`, `on_change`).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub callback: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deprecated: Option<Deprecation>,
    /// From a trait implementation rather than the item's own `impl`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from_trait: Option<String>,
    /// A trait's method with a body of its own, which an implementation may
    /// leave out.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub provided: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Field {
    pub name: String,
    /// A field's type, or a variant's fields as written.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub ty: String,
    pub summary: String,
}

/// One sample of the gallery: `crates/gallery/src/pages/samples/<id>.rs`.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Sample {
    pub id: String,
    pub title: Localized,
    pub note: Localized,
    /// The gallery page that shows it (`--page=<id>`) and that page's title.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<String>,
    #[serde(default)]
    pub page_title: Localized,
    /// The page's source file, which `include!`s it.
    pub page_file: String,
    /// The `use` lines of that file: what the sample's names come from.
    pub imports: Vec<String>,
    /// The view's fields the code reads as `self.<name>`, with their types.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub state: Vec<Field>,
    pub code: String,
    /// The catalog items it names, by path.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub uses: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Localized {
    pub en: String,
    #[serde(rename = "zh-CN")]
    pub zh_cn: String,
}

/// One of neo-look's design tokens.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Token {
    pub name: String,
    pub path: String,
    /// `sizes`, `durations`, `radii`, `colours`, `easing`, `look` or `limits`.
    pub group: String,
    /// Its type, or for a function what it returns.
    pub ty: String,
    /// What it is set to (`Rems(2.25)`), or how it is called (`radius_lg(cx)`).
    pub value: String,
    pub summary: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeColour {
    pub name: String,
    pub uses: usize,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guide {
    /// `getting-started`.
    pub topic: String,
    pub title: String,
    pub summary: String,
    /// Markdown, its code taken in from the compiled snippets.
    pub body: String,
}

/// CHANGELOG's newest "Migrating" section: Unreleased's, or the latest
/// release's.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Migration {
    pub title: String,
    pub intro: String,
    pub rows: Vec<MigrationRow>,
    /// The paragraphs under the table, one string each.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub notes: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MigrationRow {
    pub from: String,
    pub to: String,
}

impl Catalog {
    /// The catalog this binary was built with.
    pub fn embedded() -> anyhow::Result<Catalog> {
        let catalog: Catalog = serde_json::from_str(EMBEDDED)?;
        if catalog.schema != SCHEMA {
            anyhow::bail!(
                "ai/catalog.json has schema {}, this build reads {SCHEMA}; run `neo-ui-mcp generate`",
                catalog.schema
            );
        }
        Ok(catalog)
    }

    pub fn crate_info(&self, name: &str) -> Option<&CrateInfo> {
        self.crates.iter().find(|krate| krate.name == name)
    }

    pub fn item(&self, path: &str) -> Option<&Item> {
        self.items.iter().find(|item| item.path == path)
    }

    pub fn sample(&self, id: &str) -> Option<&Sample> {
        self.samples.iter().find(|sample| sample.id == id)
    }

    pub fn guide(&self, topic: &str) -> Option<&Guide> {
        self.guides.iter().find(|guide| guide.topic == topic)
    }

    /// Items an app reaches for by name: `Button`, `neo_ui::Button`,
    /// `button`, `neo_ui::menu::Menu` (another path of it). The closest come
    /// first: the path itself, then the name, then the name in any case.
    pub fn find_items(&self, name: &str) -> Vec<&Item> {
        let name = name.trim().trim_start_matches("::").trim_matches('`');
        let exact: Vec<&Item> = self
            .items
            .iter()
            .filter(|item| {
                item.path == name
                    || item.also.iter().any(|path| path == name)
                    || item.old_paths.iter().any(|old| old.path == name)
            })
            .collect();
        if !exact.is_empty() {
            return exact;
        }
        let named: Vec<&Item> = self.items.iter().filter(|item| item.name == name).collect();
        if !named.is_empty() {
            return named;
        }
        let lower = name.to_ascii_lowercase();
        self.items
            .iter()
            .filter(|item| item.name.to_ascii_lowercase() == lower)
            .collect()
    }

    /// The samples that name the item at `path`.
    pub fn samples_using(&self, path: &str) -> Vec<&Sample> {
        self.samples
            .iter()
            .filter(|sample| sample.uses.iter().any(|used| used == path))
            .collect()
    }
}

/// `ai/catalog.json`, as it was when this binary was built.
const EMBEDDED: &str = include_str!("../../../ai/catalog.json");

/// The first paragraph of a doc comment, on one line.
pub fn summary_of(docs: &str) -> String {
    let mut lines = Vec::new();
    for line in docs.lines() {
        let line = line.trim();
        if line.is_empty() {
            if lines.is_empty() {
                continue;
            }
            break;
        }
        if line.starts_with("```") || line.starts_with('#') && lines.is_empty() {
            break;
        }
        lines.push(line);
    }
    lines.join(" ")
}
