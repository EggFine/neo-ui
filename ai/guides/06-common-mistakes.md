# Common mistakes

What goes wrong most often when code is written for neo-ui, and what to do
instead.

## Using the kit's control where neo-ui has its own

`gpui_kit::component` has a `Button`, `Switch`, `Select`, `Dialog`, `Tooltip`
and more; neo-ui has its own of each, in neo-ui's look and with its keyboard
and screen-reader behavior. Use `neo_ui::Button`, not
`gpui_kit::component::button::Button`. `list_components` shows what neo-ui
has; reach for the kit only for what it does not.

## A trait not imported

Many methods come from traits, and Rust finds them only when the trait is
in scope: `.dropdown_menu(..)` needs `neo_ui::DropdownMenu`,
`.context_menu(..)` `neo_ui::ContextMenuExt`, `cx.theme()` `ActiveTheme`,
`.when(..)` `FluentBuilder`, `.text_caption()` `neo_look::TypeScale`. `use
neo_ui::prelude::*;` brings them all; one alone is imported as
`use neo_ui::DropdownMenu as _;`.

## `Menu` and `MenuItem` from the wrong place

`gpui_kit::*` brings GPUI's application menu types, also called `Menu` and
`MenuItem`. neo-ui's are in `neo_ui::menu` (and at the root); import them by
name so that they win over the glob.

## Deprecated APIs

Items marked deprecated still build, with a warning, until a later minor
release takes them away. 0.3 has none left: the 0.1 names deprecated in 0.2
(the `neo_chrome` and `neo_settings` paths, the kit's `select(..)` and
`slider(..)`) are gone, and so are the last four helpers those paths held:
`neo_chrome::hover_progress`, `track_hover` and
`neo_settings::neo_chrome_row_state` became `HoverRow::new(id, window, cx)`,
and `neo_settings::neo_theme_grid_columns` became `Appearance`'s own
`extra_theme_group`. `get_migration` gives CHANGELOG's migration table,
with the old and the new call side by side, and lists any deprecated item
with what replaces it.

## Ids that change or repeat

An id made from a row's place, or the same id on two siblings, mixes their
state up: a focus jumps, an animation plays on the wrong row, a test finds
the wrong control. Make ids from what the row is, and keep them the same
from frame to frame.

## State in an element builder

An element builder is built again on every frame, so a field set on it is
gone by the next. State belongs in the view, or under the element's id with
`window.use_keyed_state`. And after a view changes its state, `cx.notify()`
draws it again; without it nothing changes on screen.

## Numbers and colors written out

`.h(px(36.))` or `rgb(0x3b82f6)` do not follow the look; `neo_look::CONTROL`
and `cx.theme().primary` do. Corners are `radius_sm`… `radius_xl(cx)`,
durations `FAST`, `BASE`, `SLOW`, `SLOWER`.

## Words written in the code

UI text goes in the locale files, in English and Chinese; the i18n guide
shows the macro that reads them.

## A window that never opens

`gpui_kit::open_window` returns a task: dropping it cancels the window, so
`.detach()` it or await it. And `gpui_kit::init(cx)` comes before anything
else, `.with_assets(gpui_kit::assets::AllAssets)` before `run`, or the
controls draw without their icons.

## A shortcut that panics

`KeyBinding::new("secondary-s", ..)` panics: the kit cannot tell the
platform there. `neo_ui::primary_shortcut("cmd-s", "ctrl-s", action,
context, cx)` picks the modifier.
