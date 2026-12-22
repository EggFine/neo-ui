# Getting started

A whole neo-ui app in one file: the kit initialised, the language and the
look chosen, a window opened with a view that holds a neo-ui `Button`.

## Add the crates

neo-ui is not on crates.io: depend on it by git, pinned to a commit, and on
GPUI Kit with its default features off and `gpui-fast` on, the backend
neo-ui is built on. `rust-i18n` is for the app's own words (see the i18n
guide).

<!-- snippet: cargo.toml -->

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
window holds.

`use gpui_kit::*;` is GPUI itself (elements, `div()`, `Window`, `App`,
`Context`), and `use neo_ui::prelude::*;` brings neo-ui's common controls and
the traits their methods come from (`ActiveTheme` for `cx.theme()`,
`FluentBuilder` for `.when(..)`, `DropdownMenu`, `StyledExt`, `h_flex`,
`v_flex`, `Icon`, `IconName`). The two sit side by side without a clash.

## Where to go next

- Run the gallery, which shows every control with the code that draws it:
  `cargo run -p neo-gallery -- --lang=en --page=button`. Its samples are the
  MCP server's `get_example` answers.
- The patterns guide: views and element builders, ids, keyed state,
  callbacks.
- The look: `neo_look::Look` (mode, accent, tone, roundness, size, density,
  typeface, motion) and the tokens (`get_theme_tokens`).
