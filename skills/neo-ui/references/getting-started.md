# Getting started

A whole neo-ui app in one file: the kit initialized, the language and the
look chosen, a window opened with a view that holds a neo-ui `Button`.

## Add the crates

neo-ui is not on crates.io: depend on it by git, pinned to a commit, and on
GPUI Kit with its default features off and `gpui-fast` on, the backend
neo-ui is built on. `rust-i18n` is for the app's own words (see the i18n
guide).

```toml
[package]
name = "my-app"
version = "0.1.0"
# neo-ui is written in Rust 2024 and needs this Rust or newer.
edition = "2024"
rust-version = "1.100"

[dependencies]
# GPUI Kit without its default features, on gpui-fast, the backend neo-ui is built on.
gpui-kit = { version = "1.1.0", default-features = false, features = ["gpui-fast", "component", "assets", "x11"] }
# Pin neo-ui to a commit: its API still changes with the apps built on it.
neo-ui = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
neo-look = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
neo-i18n = { git = "https://github.com/EggFine/neo-ui", rev = "<commit>" }
# The app's own words, in locales/*.yml.
rust-i18n = "4.2"
```

neo-ui is written in Rust 2024 and needs Rust 1.100 or newer. A
`rust-toolchain.toml` beside the app's `Cargo.toml` has rustup pick it:

```toml
# Beside the app's Cargo.toml: rustup then builds with the Rust neo-ui needs.
[toolchain]
channel = "1.100.0"
components = ["rustfmt", "clippy"]
```

On Linux, building GPUI needs the window, font and graphics libraries that
`CONTRIBUTING.md` lists (`libwayland-dev`, `libxkbcommon-dev`,
`libfontconfig1-dev`, `libvulkan-dev` and the rest); macOS needs Xcode's
Metal compiler, Windows the MSVC build tools and the Windows SDK.

## The app

```rust
use gpui_kit::*;
use neo_look::{Look, Mode};
use neo_ui::prelude::*;

struct Hello {
    clicks: usize,
}

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .p_6()
            .gap_3()
            .child(format!("Pressed {} times", self.clicks))
            .child(
                Button::new("hello")
                    .primary()
                    .label("Press me")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    gpui_kit::application()
        // The icons the controls draw; without them they are blank.
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            // The kit first, then the language and the look.
            gpui_kit::init(cx);
            neo_i18n::set_locale("en");
            neo_look::choose(Look::default().with_mode(Mode::Light), cx);
            // The window opens asynchronously; dropping the task would cancel it.
            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| Hello { clicks: 0 })
            })
            .detach();
        });
}
```

The order in `run` matters: `gpui_kit::init` before anything else, then
`neo_i18n::set_locale` (it sets rust-i18n's locale and the kit's together),
then `neo_look::choose`, which puts the look into the kit's theme. A view is
a struct that implements `Render`; `cx.new` makes it an entity, which the
window holds. `open_window`'s closure is handed the new window
(`&mut Window`) and the app (`&mut App`): a view whose constructor needs the
window, as one holding a `DataGrid` or an input does, is made there with
`cx.new(|cx| View::new(window, cx))`.

`use gpui_kit::*;` is GPUI itself (elements, `div()`, `Window`, `App`,
`Context`), and `use neo_ui::prelude::*;` brings neo-ui's common controls and
the traits their methods come from (`ActiveTheme` for `cx.theme()`,
`FluentBuilder` for `.when(..)`, `DropdownMenu`, `StyledExt`, `h_flex`,
`v_flex`, `Icon`, `IconName`). The two sit side by side without a clash.

## Where to go next

- The gallery shows every control with the code that draws it; its
  samples are the MCP server's `get_example` answers. It runs from a
  checkout of neo-ui, not from an app that depends on it:
  `cargo run -p neo-gallery -- --lang=en --page=button`.
- The data grid guide, for a table.
- The patterns guide: views and element builders, ids, keyed state,
  callbacks.
- The look: `neo_look::Look` (mode, accent, tone, roundness, size, density,
  typeface, motion) and the tokens (`get_theme_tokens`).
