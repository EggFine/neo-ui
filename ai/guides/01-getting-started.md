# Getting started

A whole neo-ui app in one file: the kit initialized, the language and the
look chosen, a window opened with a view that holds a neo-ui `Button`.

## Add the crates

neo-ui is not on crates.io: depend on it by git, pinned to a commit, and on
GPUI Kit with its default features off and `gpui-fast` on, the backend
neo-ui is built on. `rust-i18n` is for the app's own words (see the i18n
guide).

<!-- snippet: cargo.toml -->

neo-ui is written in Rust 2024 and needs Rust 1.100 or newer. A
`rust-toolchain.toml` beside the app's `Cargo.toml` has rustup pick it:

<!-- snippet: rust-toolchain.toml -->

On Linux, building GPUI needs the window, font and graphics libraries that
`CONTRIBUTING.md` lists (`libwayland-dev`, `libxkbcommon-dev`,
`libfontconfig1-dev`, `libvulkan-dev` and the rest); macOS needs Xcode's
Metal compiler, Windows the MSVC build tools and the Windows SDK.

## The app

<!-- snippet: hello.rs#main -->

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
