// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The generator, on a small checkout made for the test: re-exports resolved
//! to the paths an app imports, deprecation notes, kinds, the gallery's
//! samples, tokens, the migration table, guides with their snippets, and
//! `--check` failing once the source moves on.

use std::path::Path;
use std::process::Command;

use neo_ui_mcp::catalog::{Catalog, Item, Kind};
use neo_ui_mcp::generate;

const UI_LIB: &str = r#"//! The fixture's controls.

mod button;
mod picker;
pub mod widgets;
pub mod select;
pub mod prelude;

/// The module's old name.
#[deprecated(since = "0.2.0", note = "use `fixture::widgets`")]
pub mod old_widgets {
    pub use crate::widgets::Thing;
}

pub use button::Button;
pub use picker::{Picked, Picker};
pub use select::{Select, select};

/// What a popover needs of its trigger.
pub use gpui_kit::component::Selectable;

/// A button the old way.
#[deprecated(since = "0.2.0", note = "use Button::new(id)")]
pub fn old_button() -> Button {
    Button::new("old")
}

/// Hidden from apps.
#[doc(hidden)]
pub fn hidden_helper() {}

pub(crate) fn internal() {}

#[cfg(test)]
mod tests {
    pub fn only_in_tests() {}
}
"#;

const UI_BUTTON: &str = r#"use gpui_kit::*;

/// A button.
///
/// It can be pressed.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    /// Shown on it.
    pub label: SharedString,
}

impl Button {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self { id: id.into(), label: SharedString::default() }
    }

    /// What it says.
    pub fn label(
        mut self,
        label: impl Into<SharedString>,
    ) -> Self {
        self.label = label.into();
        self
    }

    /// Runs on a press.
    pub fn on_click(self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        let _ = handler;
        self
    }

    /// Whether it is pressed now.
    pub fn is_pressed(&self) -> bool {
        false
    }

    #[deprecated(since = "0.2.0", note = "use `label`")]
    pub fn text(self, text: &str) -> Self {
        self.label(text.to_string())
    }

    fn private(&self) {}
}

impl RenderOnce for Button {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
    }
}
"#;

const UI_PICKER: &str = r#"use gpui_kit::*;

/// What a picker says when a colour is picked.
pub struct Picked(pub u32);

/// A colour picker, kept in an entity.
pub struct Picker;

impl Picker {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Picker
    }
}

impl EventEmitter<Picked> for Picker {}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}
"#;

const UI_WIDGETS: &str = r#"//! Widgets.

/// A thing.
pub struct Thing;

/// What a table asks of its app.
pub trait Rows {
    /// The text of a row.
    fn row(&self, at: u32) -> String;
    /// A row's label; its number unless the app says otherwise.
    fn label(&self, at: u32) -> String {
        at.to_string()
    }
}
"#;

const UI_SELECT: &str = r#"//! Choosing one of several.

/// A select of the owner's options.
pub struct Select;

/// The old select.
#[deprecated(since = "0.2.0", note = "use neo_ui::Select")]
pub fn select() -> Select {
    Select
}
"#;

const UI_PRELUDE: &str = r#"pub use crate::Button;
pub use gpui_kit::component::Selectable;
"#;

const LOOK_LIB: &str = r#"//! The fixture's look.

/// How tall a control is, in two sizes.
pub const CONTROL_SM: Rems = Rems(2.);
pub const CONTROL: Rems = Rems(2.25);

/// A colour under the pointer.
pub const FAST: Duration = Duration::from_millis(120);

/// The corner of a control.
pub fn radius_lg(cx: &App) -> Pixels {
    px(8.)
}

macro_rules! choices {
    ($(#[$about:meta])* $name:ident { $($(#[$each:meta])* $choice:ident = $id:literal),+ $(,)? }) => {
        $(#[$about])*
        pub enum $name {
            $($(#[$each])* $choice),+
        }

        impl $name {
            /// The name this choice is stored under.
            pub fn id(self) -> &'static str {
                match self {
                    $(Self::$choice => $id),+
                }
            }
        }
    };
}

choices! {
    /// Light or dark.
    Mode {
        /// The default.
        Light = "light",
        Dark = "dark",
    }
}
"#;

const SAMPLE: &str = r#"h_flex()
    .child(
        Button::new("count")
            .label("Press")
            .on_click(cx.listener(|this, _, _, cx| {
                this.clicks += 1;
                cx.notify();
            })),
    )
    .child(format!("{} presses", self.clicks))"#;

const PAGE: &str = r#"use gpui_kit::*;
use neo_ui::Button;

use crate::gallery::Gallery;

impl Gallery {
    pub(super) fn button_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![Sample::new(
            "button_click",
            include_str!("samples/button_click.rs"),
            include!("samples/button_click.rs"),
        )]
    }
}
"#;

const PAGES_MOD: &str = r#"pub fn render(gallery: &mut Gallery, page: Page, cx: &mut Context<Gallery>) -> AnyElement {
    let samples = match page {
        Page::Button => gallery.button_samples(cx),
    };
    todo()
}
"#;

const NAV: &str = r#"impl Page {
    pub fn id(self) -> &'static str {
        match self {
            Page::Button => "button",
        }
    }
}
"#;

const STATE: &str = r#"pub struct Gallery {
    pub(crate) clicks: usize,
}
"#;

const LOCALE: &str = r#"_version: 2

page:
  button:
    title:
      en: Button
      zh-CN: 按钮

sample:
  button_click:
    title:
      en: Handling a click
      zh-CN: 响应点击
    note:
      en: "cx.listener hands the view to the handler."
      zh-CN: cx.listener 把视图交给回调。
"#;

const CHANGELOG: &str = r#"# Changelog

## [Unreleased]

### Added

- Things.

### Migrating to 0.2

What changed.

| 0.1 | 0.2 |
|---|---|
| `old_button()` | `Button::new(id)` |
| `f(\|x\| x)` | `g(\|x\| x)` |

## [0.1.0] - 2026-12-20
"#;

const GUIDE: &str = r#"# Getting started

A whole app.

## The app

<!-- snippet: hello.rs -->
"#;

const SNIPPET: &str = r#"// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

fn main() {}
"#;

fn write(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).expect("make the folder");
    }
    std::fs::write(path, text).expect("write the file");
}

/// A checkout with the parts the generator reads.
fn fixture() -> tempfile::TempDir {
    let dir = tempfile::tempdir().expect("a temporary folder");
    let root = dir.path();
    write(
        root,
        "Cargo.toml",
        "[workspace.package]\nversion = \"9.9.9\"\nrepository = \"https://github.com/example/fixture\"\n",
    );
    write(
        root,
        "crates/ui/Cargo.toml",
        "[package]\nname = \"neo-ui\"\ndescription = \"The fixture's controls\"\n",
    );
    write(root, "crates/ui/src/lib.rs", UI_LIB);
    write(root, "crates/ui/src/button.rs", UI_BUTTON);
    write(root, "crates/ui/src/picker.rs", UI_PICKER);
    write(root, "crates/ui/src/widgets.rs", UI_WIDGETS);
    write(root, "crates/ui/src/select/mod.rs", UI_SELECT);
    write(root, "crates/ui/src/prelude.rs", UI_PRELUDE);
    write(
        root,
        "crates/ui/tests/ai_guides.rs",
        "include!(\"../../../ai/guides/snippets/hello.rs\");\n",
    );
    write(root, "crates/look/src/lib.rs", LOOK_LIB);
    write(
        root,
        "crates/gallery/src/pages/samples/button_click.rs",
        SAMPLE,
    );
    write(root, "crates/gallery/src/pages/input.rs", PAGE);
    write(root, "crates/gallery/src/pages/mod.rs", PAGES_MOD);
    write(root, "crates/gallery/src/nav.rs", NAV);
    write(root, "crates/gallery/src/gallery.rs", STATE);
    write(root, "crates/gallery/locales/gallery.yml", LOCALE);
    write(root, "CHANGELOG.md", CHANGELOG);
    write(root, "ai/guides/01-getting-started.md", GUIDE);
    write(root, "ai/guides/snippets/hello.rs", SNIPPET);
    write(
        root,
        "ai/skill.md",
        "---\nname: neo-ui\ndescription: The fixture.\n---\n\n# neo-ui\n\n<!-- snippet: hello.rs -->\n",
    );
    dir
}

fn catalog(root: &Path) -> Catalog {
    generate::build(root).expect("the fixture builds")
}

fn item<'a>(catalog: &'a Catalog, path: &str, kind: Kind) -> &'a Item {
    catalog
        .items
        .iter()
        .find(|item| item.path == path && item.kind == kind)
        .unwrap_or_else(|| {
            panic!(
                "no {path} ({kind:?}) in {:#?}",
                catalog.items.iter().map(|i| &i.path).collect::<Vec<_>>()
            )
        })
}

fn has(catalog: &Catalog, path: &str) -> bool {
    catalog.items.iter().any(|item| item.path == path)
}

#[test]
fn re_exports_are_known_by_the_path_an_app_imports() {
    let dir = fixture();
    let catalog = catalog(dir.path());
    let button = item(&catalog, "neo_ui::Button", Kind::Element);
    assert!(button.in_prelude, "the prelude has it");
    assert!(
        !has(&catalog, "neo_ui::button::Button"),
        "a private module is no path"
    );
    assert_eq!(button.summary, "A button.");
    assert_eq!(button.docs, "A button.\n\nIt can be pressed.");
    assert_eq!(button.source, "crates/ui/src/button.rs");
    assert_eq!(button.signature, "pub struct Button");
    assert_eq!(button.fields.len(), 1, "only the public field");
    assert_eq!(button.fields[0].ty, "SharedString");

    let constructors: Vec<&str> = button
        .constructors
        .iter()
        .map(|m| m.signature.as_str())
        .collect();
    assert_eq!(
        constructors,
        ["pub fn new(id: impl Into<ElementId>) -> Self"]
    );
    let label = button
        .methods
        .iter()
        .find(|m| m.name == "label")
        .expect("label");
    assert!(label.builder && !label.callback);
    // Written over three lines, shown as one.
    assert_eq!(
        label.signature,
        "pub fn label(mut self, label: impl Into<SharedString>) -> Self"
    );
    let on_click = button
        .methods
        .iter()
        .find(|m| m.name == "on_click")
        .expect("on_click");
    assert!(on_click.callback);
    let pressed = button
        .methods
        .iter()
        .find(|m| m.name == "is_pressed")
        .expect("is_pressed");
    assert_eq!(pressed.receiver, "&self");
    assert!(!pressed.builder);
    assert!(button.methods.iter().all(|m| m.name != "private"));
    assert_eq!(button.traits, ["RenderOnce"]);

    // A module and a function of one name, the function brought up beside
    // the module's own `Select` (`pub use select::{Select, select}`).
    let select = item(&catalog, "neo_ui::Select", Kind::Struct);
    assert_eq!(select.summary, "A select of the owner's options.");
    assert!(has(&catalog, "neo_ui::select"));
    item(&catalog, "neo_ui::select", Kind::Module);
    let select_fn = item(&catalog, "neo_ui::select", Kind::Fn);
    assert_eq!(select_fn.also, ["neo_ui::select::select"]);

    for gone in [
        "neo_ui::hidden_helper",
        "neo_ui::internal",
        "neo_ui::tests::only_in_tests",
    ] {
        assert!(!has(&catalog, gone), "{gone} is not public");
    }
}

#[test]
fn a_name_passed_on_from_another_crate_is_a_re_export() {
    let dir = fixture();
    let catalog = catalog(dir.path());
    let selectable = item(&catalog, "neo_ui::Selectable", Kind::Reexport);
    assert_eq!(
        selectable.target.as_deref(),
        Some("gpui_kit::component::Selectable")
    );
    assert_eq!(selectable.summary, "What a popover needs of its trigger.");
    assert!(selectable.in_prelude);
}

#[test]
fn deprecated_items_methods_and_paths_carry_their_notes() {
    let dir = fixture();
    let catalog = catalog(dir.path());
    let old = item(&catalog, "neo_ui::old_button", Kind::Fn);
    let deprecated = old.deprecated.as_ref().expect("deprecated");
    assert_eq!(deprecated.since.as_deref(), Some("0.2.0"));
    assert_eq!(deprecated.note.as_deref(), Some("use Button::new(id)"));

    let text = item(&catalog, "neo_ui::Button", Kind::Element)
        .methods
        .iter()
        .find(|m| m.name == "text")
        .expect("text");
    assert_eq!(
        text.deprecated.as_ref().and_then(|d| d.note.as_deref()),
        Some("use `label`")
    );

    // Reached both ways: shown at the new path, the old one noted.
    let thing = item(&catalog, "neo_ui::widgets::Thing", Kind::Struct);
    assert!(thing.deprecated.is_none());
    assert_eq!(thing.old_paths.len(), 1);
    assert_eq!(thing.old_paths[0].path, "neo_ui::old_widgets::Thing");
    assert_eq!(
        thing.old_paths[0].deprecated.note.as_deref(),
        Some("use `fixture::widgets`")
    );
    let module = item(&catalog, "neo_ui::old_widgets", Kind::Module);
    assert!(module.deprecated.is_some());

    let migration = neo_ui_mcp::render::migration(&catalog);
    assert!(
        migration.contains("`neo_ui::old_button`: deprecated since 0.2.0: use Button::new(id)")
    );
    assert!(migration.contains("`neo_ui::Button::text`"));
    assert!(migration.contains("`neo_ui::old_widgets::Thing` (now `neo_ui::widgets::Thing`)"));
}

#[test]
fn a_traits_methods_are_required_or_provided() {
    let dir = fixture();
    let catalog = catalog(dir.path());
    let rows = item(&catalog, "neo_ui::widgets::Rows", Kind::Trait);
    let provided = |name: &str| {
        rows.methods
            .iter()
            .find(|m| m.name == name)
            .unwrap_or_else(|| panic!("no method {name}"))
            .provided
    };
    assert!(!provided("row"), "no body: an implementation writes it");
    assert!(provided("label"), "a body of its own: a default");
    let page = neo_ui_mcp::render::component(&catalog, rows, 1);
    let required_at = page
        .find("## Required methods")
        .expect("a required section");
    let provided_at = page
        .find("## Provided methods")
        .expect("a provided section");
    let row_at = page.find("- `row(").expect("row listed");
    let label_at = page.find("- `label(").expect("label listed");
    assert!(
        required_at < row_at && row_at < provided_at && provided_at < label_at,
        "{page}"
    );
}

#[test]
fn entities_say_what_they_emit() {
    let dir = fixture();
    let catalog = catalog(dir.path());
    let picker = item(&catalog, "neo_ui::Picker", Kind::Entity);
    assert_eq!(picker.events, ["Picked"]);
    assert_eq!(picker.constructors.len(), 1);
}

#[test]
fn tokens_come_from_neo_look_with_their_doc_comments() {
    let dir = fixture();
    let catalog = catalog(dir.path());
    let token = |name: &str| {
        catalog
            .tokens
            .iter()
            .find(|token| token.name == name)
            .unwrap_or_else(|| panic!("no token {name}"))
    };
    assert_eq!(token("CONTROL_SM").group, "sizes");
    assert_eq!(token("CONTROL_SM").value, "Rems(2.)");
    // Written straight under CONTROL_SM, it shares its doc comment.
    assert_eq!(
        token("CONTROL").summary,
        "How tall a control is, in two sizes."
    );
    assert_eq!(token("FAST").group, "durations");
    assert_eq!(token("radius_lg").group, "radii");
    assert_eq!(token("radius_lg").value, "radius_lg(cx)");
    // An enum a local macro writes.
    assert_eq!(token("Mode").value, "Light | Dark");
    let mode = item(&catalog, "neo_look::Mode", Kind::Enum);
    assert_eq!(mode.summary, "Light or dark.");
    assert_eq!(mode.fields[0].summary, "The default.");
    let id = mode
        .methods
        .iter()
        .find(|m| m.name == "id")
        .expect("the macro's method");
    assert_eq!(id.signature, "pub fn id(self) -> &'static str");
    assert_eq!(id.summary, "The name this choice is stored under.");
}

#[test]
fn samples_come_with_their_page_imports_state_and_items() {
    let dir = fixture();
    let catalog = catalog(dir.path());
    let sample = catalog.sample("button_click").expect("the sample");
    assert_eq!(sample.title.en, "Handling a click");
    assert_eq!(sample.title.zh_cn, "响应点击");
    assert_eq!(sample.note.en, "cx.listener hands the view to the handler.");
    assert_eq!(sample.page.as_deref(), Some("button"));
    assert_eq!(sample.page_title.en, "Button");
    assert_eq!(sample.page_file, "crates/gallery/src/pages/input.rs");
    assert_eq!(sample.imports, ["use gpui_kit::*;", "use neo_ui::Button;"]);
    assert_eq!(sample.state.len(), 1);
    assert_eq!(
        (sample.state[0].name.as_str(), sample.state[0].ty.as_str()),
        ("clicks", "usize")
    );
    assert_eq!(sample.uses, ["neo_ui::Button"]);
    assert_eq!(
        item(&catalog, "neo_ui::Button", Kind::Element).samples,
        ["button_click"]
    );
}

#[test]
fn the_migration_table_comes_from_the_changelog() {
    let dir = fixture();
    let catalog = catalog(dir.path());
    let migration = catalog.migration.as_ref().expect("a table");
    assert_eq!(migration.title, "Migrating to 0.2");
    assert_eq!(migration.intro, "What changed.");
    assert_eq!(migration.rows.len(), 2);
    assert_eq!(migration.rows[1].from, "`f(|x| x)`");
    assert_eq!(migration.rows[1].to, "`g(|x| x)`");
}

#[test]
fn once_released_the_migration_table_comes_from_the_newest_release() {
    let released = "# Changelog\n\n## [Unreleased]\n\n### Fixed\n\n- A bug.\n\n\
                    ## [0.2.0] - 2026-12-22\n\n### Migrating to 0.2\n\nWhat changed.\n\n\
                    | 0.1 | 0.2 |\n|---|---|\n| `a()` | `b()` |\n\n\
                    ## [0.1.0] - 2026-12-20\n\n### Migrating to 0.1\n\nOlder.\n\n\
                    | 0.0 | 0.1 |\n|---|---|\n| `x()` | `y()` |\n";
    let migration = neo_ui_mcp::changelog::parse(released).expect("a table");
    assert_eq!(
        migration.title, "Migrating to 0.2",
        "the newest, not the oldest"
    );
    assert_eq!(migration.rows.len(), 1);
    assert_eq!(migration.rows[0].from, "`a()`");
    // Unreleased's own table comes first.
    let unreleased = released.replace(
        "### Fixed\n\n- A bug.",
        "### Migrating to 0.3\n\nNext.\n\n| 0.2 | 0.3 |\n|---|---|\n| `b()` | `c()` |",
    );
    let migration = neo_ui_mcp::changelog::parse(&unreleased).expect("a table");
    assert_eq!(migration.title, "Migrating to 0.3");
    assert!(neo_ui_mcp::changelog::parse("# Changelog\n\n## [Unreleased]\n").is_none());
}

#[test]
fn the_older_tables_and_the_paragraphs_under_a_table_come_too() {
    let text = "# Changelog\n\n## [Unreleased]\n\n### Migrating to 0.3\n\nNext.\n\n\
                | 0.2 | 0.3 |\n|---|---|\n| `b()` | `c()` |\n\n\
                ## [0.2.0] - 2026-12-22\n\n### Migrating to 0.2\n\nWhat changed.\n\n\
                | 0.1 | 0.2 |\n|---|---|\n| `a()` | `b()` |\n\n\
                **Menus.** The kit's menus go\nwith the buttons.\n\nA second one.\n\n\
                ### Fixed\n\n- Not a note.\n";
    let all = neo_ui_mcp::changelog::parse_all(text);
    let titles: Vec<&str> = all.iter().map(|table| table.title.as_str()).collect();
    assert_eq!(titles, ["Migrating to 0.3", "Migrating to 0.2"]);
    assert!(all[0].notes.is_empty());
    assert_eq!(
        all[1].notes,
        [
            "**Menus.** The kit's menus go with the buttons.",
            "A second one."
        ]
    );

    let dir = fixture();
    let mut catalog = catalog(dir.path());
    catalog.migration = Some(all[0].clone());
    catalog.earlier_migrations = all[1..].to_vec();
    let text = neo_ui_mcp::render::migration(&catalog);
    let newest = text.find("## Migrating to 0.3").expect("the newest table");
    let older = text.find("## Migrating to 0.2").expect("the older table");
    assert!(newest < older, "newest first: {text}");
    assert!(text.contains("| `a()` | `b()` |"), "{text}");
    assert!(text.contains("**Menus.** The kit's menus go with the buttons.\n\nA second one."));
}

#[test]
fn guides_take_their_code_from_the_compiled_snippets() {
    let dir = fixture();
    let catalog = catalog(dir.path());
    let guide = catalog.guide("getting-started").expect("the guide");
    assert_eq!(guide.title, "Getting started");
    assert_eq!(guide.summary, "A whole app.");
    assert!(
        guide.body.contains("```rust\nfn main() {}\n```"),
        "{}",
        guide.body
    );
    assert!(
        !guide.body.contains("SPDX"),
        "the licence header stays in the file"
    );
}

#[test]
fn rust_written_into_a_guide_is_refused() {
    let dir = fixture();
    write(
        dir.path(),
        "ai/guides/02-patterns.md",
        "# Patterns\n\n```rust\nfn main() {}\n```\n",
    );
    let err = generate::build(dir.path()).expect_err("refused");
    assert!(
        format!("{err:#}").contains("ai/guides/02-patterns.md:3"),
        "{err:#}"
    );
}

#[test]
fn a_snippet_the_compile_test_leaves_out_is_refused() {
    let dir = fixture();
    write(dir.path(), "ai/guides/snippets/stray.rs", "fn stray() {}\n");
    let err = generate::build(dir.path()).expect_err("refused");
    assert!(format!("{err:#}").contains("stray.rs"), "{err:#}");
}

#[test]
fn check_finds_what_drifted_from_the_source() {
    let dir = fixture();
    let root = dir.path();
    let files = generate::outputs(root, &catalog(root)).expect("outputs");
    generate::write(root, &files).expect("written");
    assert!(root.join("skills/neo-ui/SKILL.md").is_file());
    assert!(
        root.join("skills/neo-ui/references/getting-started.md")
            .is_file()
    );
    assert!(root.join("llms.txt").is_file());
    let fresh = generate::outputs(root, &catalog(root)).expect("outputs");
    assert!(
        generate::check(root, &fresh).stale.is_empty(),
        "written, then checked"
    );

    // The source changes; the files made from it no longer match.
    let changed = UI_WIDGETS.replace("/// A thing.", "/// A thing, renamed.");
    write(root, "crates/ui/src/widgets.rs", &changed);
    write(root, "skills/neo-ui/references/stray.md", "left over\n");
    let fresh = generate::outputs(root, &catalog(root)).expect("outputs");
    let stale = generate::check(root, &fresh).stale;
    assert!(
        stale
            .iter()
            .any(|line| line.starts_with("ai/catalog.json: stale")),
        "{stale:?}"
    );
    assert!(
        stale
            .iter()
            .any(|line| line.starts_with("skills/neo-ui/references/components.md")),
        "{stale:?}"
    );
    assert!(
        stale
            .iter()
            .any(|line| line == "skills/neo-ui/references/stray.md: not made by the generator"),
        "{stale:?}"
    );

    // The binary says so with its exit code.
    let checked = Command::new(env!("CARGO_BIN_EXE_neo-ui-mcp"))
        .args(["generate", "--check", "--root"])
        .arg(root)
        .output()
        .expect("run the binary");
    assert!(!checked.status.success());
    let said = String::from_utf8_lossy(&checked.stderr);
    assert!(said.contains("ai/catalog.json: stale"), "{said}");

    // Written again, it passes, and the stray reference is taken away.
    let written = Command::new(env!("CARGO_BIN_EXE_neo-ui-mcp"))
        .args(["generate", "--root"])
        .arg(root)
        .output()
        .expect("run the binary");
    assert!(
        written.status.success(),
        "{}",
        String::from_utf8_lossy(&written.stderr)
    );
    assert!(!root.join("skills/neo-ui/references/stray.md").exists());
    let checked = Command::new(env!("CARGO_BIN_EXE_neo-ui-mcp"))
        .args(["generate", "--check", "--root"])
        .arg(root)
        .output()
        .expect("run the binary");
    assert!(
        checked.status.success(),
        "{}",
        String::from_utf8_lossy(&checked.stderr)
    );
}

/// The catalog this crate is built with is the one the repository's source
/// makes: what CI's `generate --check` holds the repository to.
#[test]
fn the_repository_catalog_is_up_to_date() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let files = generate::outputs(&root, &catalog(&root)).expect("outputs");
    let stale = generate::check(&root, &files).stale;
    assert!(
        stale.is_empty(),
        "run `cargo run -p neo-ui-mcp -- generate`: {stale:#?}"
    );
}
