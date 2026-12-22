# Migrating

## Migrating to 0.3

What 0.2 code names (a deprecated item, or a helper that is deprecated with no replacement until now), and what takes its place. Code still on a 0.1 name follows "Migrating to 0.2", under 0.2.0, first.

| before | now |
|---|---|
| `let (progress, hovered) = neo_chrome::hover_progress(&id, window, cx);`, then `neo_chrome::track_hover(row, hovered)` (deprecated) | `let row = HoverRow::new(id, window, cx);` and `row.hover_state().progress`; the row keeps its own hover (`.on_hover(f)` to hear it too), and eases its own fill (`.surface(RowSurface::Page)` or `.hover_fill(colour)` for another one) |
| `let (row, hovered, progress) = neo_settings::neo_chrome_row_state(id, active, window, cx);` (deprecated) | `let row = HoverRow::new(id, window, cx).selected(active);` and `let RowHover { hovered, progress } = row.hover_state();`; `.on_click(f)` makes it a button with the pointer's hand, `.focusable()` a Tab stop |
| `div().grid().grid_cols(neo_settings::neo_theme_grid_columns(content_width, rem))` round the app's own theme cards (deprecated) | `Appearance::extra_theme_group(title, cards)` for a group of their own under the built-in cards, or `Appearance::extra_theme_cards(cards)` among them: both in the built-in cards' columns; give the cards no width |
| any other item deprecated in 0.2.0: a 0.1 name under `neo_chrome` or `neo_settings`, `select(&state)`, `select_small`, `select_compact`, `slider(&state)`, `.with_variant(..)`, `PageTabs::on_select`, `LoadErrorState`, `Dialog::width`, `Titlebar::is_dark`, `reveal_centre`, `reveal_clip_bounds` (removed) | what "Migrating to 0.2" gives for it, which builds on 0.2 as well; `Titlebar::is_dark(..)` is dropped, as the bar reads the theme |

## Deprecated in the source

They still build, with a warning; use what each note names instead.

- `neo_ui::neo_chrome`: deprecated since 0.2.0: use `neo_ui::chrome`, whose items lost the `Neo` prefix
- `neo_ui::neo_chrome::hover_progress`: deprecated since 0.2.0: use `neo_ui::HoverRow::new(id, window, cx)`: `row.hover_state()` has `hovered` and `progress`, and the row keeps its own hover
- `neo_ui::neo_chrome::track_hover`: deprecated since 0.2.0: use `neo_ui::HoverRow`, which keeps its own hover; `HoverRow::on_hover` hears it too
- `neo_ui::neo_settings`: deprecated since 0.2.0: use `neo_ui::settings`, whose items lost the `Neo` prefix
- `neo_ui::neo_settings::appearance`: deprecated since 0.2.0: use `neo_ui::settings`, whose items lost the `Neo` prefix
- `neo_ui::neo_settings::chrome`: deprecated since 0.2.0: use `neo_ui::settings`, whose items lost the `Neo` prefix
- `neo_ui::neo_settings::neo_chrome_row_state`: deprecated since 0.2.0: use `neo_ui::HoverRow::new(id, window, cx).selected(active)`, and `row.hover_state()` for `hovered` and `progress`
- `neo_ui::neo_settings::neo_theme_grid_columns`: deprecated since 0.2.0: give the cards to `Appearance::extra_theme_cards`, or to `Appearance::extra_theme_group(title, cards)` for a group of their own: either lays them out in the built-in cards' columns
