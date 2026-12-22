---
name: neo-ui
description: Building desktop apps in Rust with neo-ui, a UI layer on GPUI Kit 1.1 (gpui-fast). Covers choosing neo-ui's own controls over the kit's, views and element builders, stable ids and window.use_keyed_state, callbacks with cx.listener, menus, dialogs and toasts, neo-look's design tokens and Look, i18n with locale files in en and zh-CN, keyboard and screen-reader rules, and headless tests with #[gpui_kit::test]. Use it when code imports neo_ui, neo_look, neo_i18n or neo_desktop, when a Cargo.toml depends on neo-ui, or when asked to build or change a GPUI Kit desktop interface that uses neo-ui.
license: GPL-3.0-only
metadata:
  source: https://github.com/EggFine/neo-ui
  generated-by: neo-ui-mcp generate
---

# neo-ui

neo-ui is a desktop UI layer for Rust on GPUI Kit 1.1: its own controls
(`neo_ui`: `Button`, `Switch`, `Select`, `Dialog`, `Toast`, menus, a ribbon,
sheet tabs…), the look and its design tokens (`neo_look`), shared words in
English and Chinese (`neo_i18n`), desktop integration (`neo_desktop`) and
runtime helpers (`neo_runtime`, `neo_media`). Everything here is generated
from neo-ui's source by `neo-ui-mcp generate`, and every Rust example
compiles.

## Before writing code

1. Find the component. If the `neo-ui` MCP server is connected, use it:
   `search` (keywords), `get_component` (one item in full: import path,
   constructors, builder methods, callbacks, events, deprecation),
   `get_example` (a gallery sample that compiles, with its imports). Without
   it, read [the component index](references/components.md) and
   [the examples](references/examples.md).
2. Prefer neo-ui's control to the kit's: `neo_ui::Button`, never
   `gpui_kit::component::button::Button`. Reach for `gpui_kit::component`
   only for what neo-ui does not have.
3. Check [migration](references/migration.md) before using anything marked
   deprecated; it says what replaces it.

## The shape of neo-ui code

A **view** is an entity that keeps the state (`impl Render`, made with
`cx.new`); **element builders** are made afresh in `render` from that state
and handed to `.child(..)`. Controls are told their value every frame and
report what the user did through callbacks; `cx.listener` hands the view to
the callback, and `cx.notify()` draws it again.

```rust
use std::rc::Rc;

use gpui_kit::*;
use neo_ui::prelude::*;
use neo_ui::{Select, SelectOption};

/// A view: an entity that keeps its state and draws it. The controls in it
/// are element builders, made afresh on every frame from that state.
pub struct Settings {
    wifi: bool,
    sizes: Rc<[SelectOption<u32>]>,
    size: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            wifi: true,
            sizes: vec![
                SelectOption::new(12, "Small"),
                SelectOption::new(14, "Medium"),
                SelectOption::new(18, "Large"),
            ]
            .into(),
            size: 14,
        }
    }
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_3()
            .child(
                // A stable id: what the control keeps between frames (its
                // focus, its hover) is kept under it.
                Switch::new("wifi")
                    .label("Wi-Fi")
                    .checked(self.wifi)
                    // cx.listener hands the view to the handler.
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.wifi = *on;
                        cx.notify();
                    })),
            )
            .child(
                Select::new("text-size", self.sizes.clone())
                    .selected(Some(self.size))
                    .accessibility_label("Text size")
                    .on_change(cx.listener(|this, size: &u32, _, cx| {
                        this.size = *size;
                        cx.notify();
                    }))
                    .w(rems(12.)),
            )
    }
}

/// Opening it in a window: the window holds the entity.
pub fn open(cx: &mut App) {
    gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
        cx.new(|_| Settings::default())
    })
    .detach();
}
```

- `use gpui_kit::*;` and `use neo_ui::prelude::*;` together: GPUI, the
  common controls, and the traits whose methods they need (`ActiveTheme`
  for `cx.theme()`, `FluentBuilder` for `.when`, `DropdownMenu`,
  `ContextMenuExt`, `StyledExt`, `h_flex`, `v_flex`, `Icon`, `IconName`).
- `Menu` and `MenuItem` come from `neo_ui::menu`: `gpui_kit::*` has app menu
  types of the same names.
- Every control that can be pressed, focused or hovered gets an id that is
  stable from frame to frame and unique among its siblings; in a list, make
  it from the row's own key. An element builder of your own keeps state
  under its id with `window.use_keyed_state((id, "what"), cx, init)`.
- Sizes, corners, type and durations come from `neo_look` (`CONTROL`,
  `radius_lg(cx)`, `BODY`, `FAST`); colours from `cx.theme()` or neo-look's
  colour functions. See [the tokens](references/tokens.md).
- App start-up: `gpui_kit::init(cx)`, then `neo_i18n::set_locale(..)`, then
  `neo_look::choose(Look::default(), cx)`, then `gpui_kit::open_window(..)`
  with the task `.detach()`ed. The whole program is in
  [getting started](references/getting-started.md).

## Words, keyboard, tests

- UI text lives in `locales/*.yml`, every key in `en` and `zh-CN`, read
  through a crate text macro made with `neo_i18n::define_crate_text_macro!`
  (which also reads neo-i18n's shared `common.*` words).
  [i18n](references/i18n.md).
- An icon-only button gets a tooltip and an `accessibility_label`; a button
  that shows and hides something gets `accessibility_expanded`; a control
  drawn from scratch needs Tab, the focus ring (`neo_ui::keyboard_focus`),
  Enter and Space, a role and a name.
  [Keyboard and screen readers](references/accessibility.md).
- Tests run headless with `#[gpui_kit::test]` and the kit's `test-support`
  feature: open a window, draw a frame, `window.find("id")` and read
  `label()`, `checked()`, `role()`. Turn motion off; serialise tests that set
  the locale. [Testing](references/testing.md).

## Checklist before finishing

- [ ] neo-ui controls, not the kit's; nothing deprecated without a reason.
- [ ] Every interactive element has a stable, unique id.
- [ ] No length, duration or colour written out where a token exists.
- [ ] No UI text in the code; every key in both languages.
- [ ] Icon-only buttons are named; the keyboard reaches everything.
- [ ] `cargo clippy --all-targets -- -D warnings` and the tests pass.

[Common mistakes](references/common-mistakes.md) lists what goes wrong most
often, and [patterns](references/patterns.md) covers menus, dialogs,
toasts, keyed state and shortcuts in more depth.

## References

- [components.md](references/components.md): every public item, at the path
  an app imports it by, one line each.
- [examples.md](references/examples.md): the gallery's samples, by page.
- [tokens.md](references/tokens.md): sizes, durations, radii, colours,
  easing, Look options, limits.
- [migration.md](references/migration.md): what changed, and what each
  deprecated item became.
- Guides: [getting-started.md](references/getting-started.md),
  [patterns.md](references/patterns.md), [i18n.md](references/i18n.md),
  [accessibility.md](references/accessibility.md),
  [testing.md](references/testing.md),
  [common-mistakes.md](references/common-mistakes.md),
  [data-grid.md](references/data-grid.md) (a table on `neo_ui::grid`).
