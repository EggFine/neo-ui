# Migrating

## Migrating to 0.3

What 0.2 code names (a deprecated item, or a helper that is deprecated with no replacement until now), and what takes its place. Code still on a 0.1 name follows "Migrating to 0.2", under 0.2.0, first.

| before | now |
|---|---|
| `let (progress, hovered) = neo_chrome::hover_progress(&id, window, cx);`, then `neo_chrome::track_hover(row, hovered)` (deprecated) | `let row = HoverRow::new(id, window, cx);` and `row.hover_state().progress`; the row keeps its own hover (`.on_hover(f)` to hear it too), and eases its own fill (`.surface(RowSurface::Page)` or `.hover_fill(colour)` for another one) |
| `let (row, hovered, progress) = neo_settings::neo_chrome_row_state(id, active, window, cx);` (deprecated) | `let row = HoverRow::new(id, window, cx).selected(active);` and `let RowHover { hovered, progress } = row.hover_state();`; `.on_click(f)` makes it a button with the pointer's hand, `.focusable()` a Tab stop |
| `div().grid().grid_cols(neo_settings::neo_theme_grid_columns(content_width, rem))` round the app's own theme cards (deprecated) | `Appearance::extra_theme_group(title, cards)` for a group of their own under the built-in cards, or `Appearance::extra_theme_cards(cards)` among them: both in the built-in cards' columns; give the cards no width |
| `select(&state)`, `select_small(&state, cx)`, `select_compact(&state, cx)` over `SelectState`, heard through `SelectEvent::Confirm` (removed) | `Select::new(id, options).selected(value).on_change(\|value: &V, ..\|)`, with `.size(SelectSize::Small)` or `.size(SelectSize::Compact)` |
| `slider(&state)` over `SliderState`, heard through `SliderEvent` (removed) | `Slider::new(id, value).range(least, most).step(step).on_change(\|value: &f32, ..\|)` |
| `.with_variant(..)` of `PageTabs`, `EmptyState` and `ErrorState`; `PageTabs::on_select(\|ix: usize, ..\|)` (removed) | `.variant(..)`; `PageTabs::on_click(\|ix: &usize, window, cx\| ..)` |
| `LoadErrorState::new(title)`, `Dialog::width(w)`, `Titlebar::is_dark(dark)` (removed) | `ErrorState::new(title)`, `Dialog::w(w)`; drop `.is_dark(..)`, as the bar reads the theme |
| `reveal_centre(..)`, `reveal_clip_bounds(..)` (removed) | nothing: the theme reveal works out its circle itself |
| any other 0.1 name under `neo_chrome` or `neo_settings` (`render_neo_titlebar`, `NeoAboutProduct`, `render_neo_appearance` and the rest; removed) | what "Migrating to 0.2", under 0.2.0, gives for it, which builds on 0.3 as well |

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
