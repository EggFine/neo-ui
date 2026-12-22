# Migrating

## Migrating to 0.2

What names a kit type in 0.1, and what takes its place. The deprecated rows still build, with a warning, until 0.3.

| before | now |
|---|---|
| `Ribbon::app_menu(\|popup: PopupMenu, window, cx: &mut Context<PopupMenu>\| popup.item(PopupMenuItem::new("Open")))` | `Ribbon::app_menu(\|menu: Menu, window, cx: &mut App\| menu.item(MenuItem::new("Open")))` |
| the kit's `dropdown_menu(\|popup: PopupMenu, ..\|)` on a neo-ui `Button` or `RibbonButton` | `neo_ui::DropdownMenu::dropdown_menu(\|menu: Menu, ..\|)` (`use neo_ui::prelude::*`) |
| `ContextMenu<E>`, the type `context_menu` returned | `neo_ui::menu::ContextMenuArea<E>`; chained calls are unchanged |
| `let id: DialogId = Dialog::open(..)`, then `window.close_dialog_by_id(id, cx)` | `let dialog: DialogHandle = Dialog::open(..)`, then `dialog.close(window, cx)` |
| `window.close_dialog(cx)` | `Dialog::close(window, cx)` |
| `window.push_notification(toast, cx)` | `toast.show(window, cx)`; `Toast::dismiss(key, window, cx)` |
| `Popover::content(\|state: &mut PopoverState, window, cx\| .. state.dismiss(window, cx) ..)` | `Popover::content(\|panel: &PopoverPanel, window, cx\| { let panel = panel.clone(); .. panel.dismiss(window, cx) .. })` |
| `select(&state)`, `select_small(&state, cx)`, `select_compact(&state, cx)` over `SelectState`, heard through `SelectEvent::Confirm` (deprecated) | `Select::new(id, options).selected(value).on_change(\|value: &V, ..\|)`, with `.size(SelectSize::Small)` or `.size(SelectSize::Compact)`; `placeholder`, `searchable`, `menu_width`, `disabled` and `accessibility_label` as before |
| `slider(&state)` over `SliderState`, heard through `SliderEvent` (deprecated) | `Slider::new(id, value).range(least, most).step(step).on_change(\|value: &f32, ..\|)`; a zoom slider with 100% in its middle is `ZoomControl` |
| `NeoAppearanceState::backdrop_strength_slider(&state)`, `backdrop_blur_slider(&state)` (deprecated) | `NeoAppearanceCallbacks::on_backdrop_strength_change(\|strength: &u8, ..\|)`, `on_backdrop_blur_change(\|blur: &u8, ..\|)`; the values come from `.backdrop(kind, strength)` and `.backdrop_image_state(.., blur)` |

## Deprecated in the source

They still build, with a warning; use what each note names instead.

- `neo_ui::neo_settings::NeoAppearanceState::backdrop_strength_slider`: deprecated since 0.2.0: use NeoAppearanceCallbacks::on_backdrop_strength_change; the slider stands at `backdrop`'s strength
- `neo_ui::neo_settings::NeoAppearanceState::backdrop_blur_slider`: deprecated since 0.2.0: use NeoAppearanceCallbacks::on_backdrop_blur_change; the slider stands at `backdrop_image_state`'s blur
- `neo_ui::select`: deprecated since 0.2.0: use neo_ui::Select::new(id, options)
- `neo_ui::select_compact`: deprecated since 0.2.0: use neo_ui::Select::new(id, options).size(SelectSize::Compact)
- `neo_ui::select_small`: deprecated since 0.2.0: use neo_ui::Select::new(id, options).size(SelectSize::Small)
- `neo_ui::slider`: deprecated since 0.2.0: use neo_ui::Slider::new(id, value)
