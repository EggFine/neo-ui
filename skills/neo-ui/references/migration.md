# Migrating

## Migrating to 0.3

What 0.2 code names (a deprecated item, or a helper that is deprecated with no replacement until now), and what takes its place. Code still on a 0.1 name follows "Migrating to 0.2", under 0.2.0, first.

| before | now |
|---|---|
| `let (progress, hovered) = neo_chrome::hover_progress(&id, window, cx);`, then `neo_chrome::track_hover(row, hovered)` (deprecated) | `let row = HoverRow::new(id, window, cx);` and `row.hover_state().progress`; the row keeps its own hover (`.on_hover(f)` to hear it too), and eases its own fill (`.surface(RowSurface::Page)` or `.hover_fill(colour)` for another one) |
| `let (row, hovered, progress) = neo_settings::neo_chrome_row_state(id, active, window, cx);` (deprecated) | `let row = HoverRow::new(id, window, cx).selected(active);` and `let RowHover { hovered, progress } = row.hover_state();`; `.on_click(f)` makes it a button with the pointer's hand, `.focusable()` a Tab stop |
| `div().grid().grid_cols(neo_settings::neo_theme_grid_columns(content_width, rem))` round the app's own theme cards (deprecated) | `Appearance::extra_theme_group(title, cards)` for a group of their own under the built-in cards, or `Appearance::extra_theme_cards(cards)` among them: both in the built-in cards' columns; give the cards no width |
| `ColourMenu::new(id).selected(colour).on_pick(\|colour, alpha, window, cx\| ..)`, told an `Option<Hex>` and an `Option<f32>` (changed) | `.on_pick(\|pick: &ColourPick, window, cx\| ..)` with `pick.colour`, `pick.alpha` and `pick.from`: keep a pick from `ColourSource::Theme { column, row }` as the theme's colour at `rows[row][column]` of the rows given to `theme`, and any other as `pick.colour`; `ColourSource::Automatic` and `ColourSource::NoColour` tell the two rows apart. To mark only the swatch there is, add `.selected_from(Some(source))` beside `.selected(colour)`; a `match` on `ColourSource` needs a `_` arm |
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

## Migrating to 0.2

What 0.1 code names (a kit type, or a shell piece's 0.1 name), and what takes its place. The deprecated rows still build, with a warning, until 0.3.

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
| `NeoAppearanceState::backdrop_strength_slider(&state)`, `backdrop_blur_slider(&state)` (deprecated) | `Appearance::on_backdrop_strength_change(\|strength: &u8, ..\|)`, `on_backdrop_blur_change(\|blur: &u8, ..\|)`; the values come from `.backdrop(kind, strength)` and `.backdrop_image_state(.., blur)` |
| `neo_chrome::render_neo_titlebar(NeoTitlebarProps::new(name, icon).is_dark(dark)…, NeoTitlebarCallbacks::new().on_back(f)…, window, cx)` (deprecated) | `chrome::Titlebar::new(name, icon)….on_back(f)…`, an element: `.child(Titlebar::new(..))`; drop `.is_dark(..)`, which the bar reads from the theme |
| `NeoTitlebarCallbacks::on_toggle_dark(\|at: Option<Point<Pixels>>, window, cx\| ..)` (deprecated) | `Titlebar::on_toggle_dark(\|origin: &RevealOrigin, window, cx\| ..)`; `RevealOrigin::from_point(at)` was the usual first line |
| `.channel_badge(Some(badge))`, `.channel_element(element)`, `.extra_right(vec![a, b])` | `.channel_badge(badge)`, `.channel(element)`, `.push_right(a).push_right(b)` |
| `NeoTitlebarHistory`, `NEO_TITLEBAR_HEIGHT`, `NEO_TITLEBAR_CAPTION_WIDTH`, `NEO_TITLEBAR_CAPTIONS_WIDTH` (deprecated) | `chrome::TitlebarHistory`, `chrome::TITLEBAR_HEIGHT`, `CAPTION_WIDTH`, `CAPTIONS_WIDTH` |
| the kit's `TitleBar::title_bar_options()`, `TitleBar::window_options()` | `neo_ui::chrome::titlebar_options()`, `neo_ui::chrome::window_options()` |
| `neo_settings::render_neo_about(NeoAboutProduct::new(NeoAboutIcon::from_image(icon), name, version)…, NeoAboutActions::new()…, window, cx)` (deprecated) | `settings::About::new(icon, name, version)…`, an element, with the actions' setters on it |
| `NeoAboutProduct::channel_badge(badge, style)`, `NeoAboutActions::on_export_diagnostics(exporting, f)` | `About::channel_badge(badge).channel_style(style)`, `About::on_export_diagnostics(f).exporting_diagnostics(exporting)` |
| `NeoAboutActions::on_copy(\|id: &str, value: &str, window, cx\| ..)` | `About::on_copied(\|copied: &Copied, window, cx\| ..)`, with `copied.id` and `copied.value` |
| `NeoContact::new(id, label, value)`, `NeoAboutLink::new(id, label, url)`, `NeoContact { id: "copy-chat", .. }` | `settings::Contact::new(id, label, value)`, `settings::AboutLink::new(id, label, url)`; their fields are neo-ui's own now |
| `NeoAboutIcon`, `NeoAboutChannelStyle`, `fallback_os_summary()` | `settings::AboutIcon`, `settings::ChannelStyle`, `settings::os_summary()` |
| `neo_settings::render_neo_appearance(NeoAppearanceState::new(look)…, NeoAppearanceCallbacks::new()…, window, cx)` (deprecated) | `settings::Appearance::new(look)…`, an element, with the callbacks' setters on it |
| `.on_select_theme(\|id: &str, at: Option<Point<Pixels>>, window, cx\| ..)`, and the same `(value, at)` for `on_select_mode`, `on_select_accent`, `on_select_tone` | `.on_select_theme(\|picked: &Picked<SharedString>, window, cx\| ..)` with `picked.value` and `picked.origin` (a `RevealOrigin`: `RevealOrigin::from_point(at)` was the usual first line); `Picked<Mode>`, `Picked<Accent>`, `Picked<Tone>` |
| `.on_select_backdrop_kind(\|kind: BackdropKind, ..\|)`, `on_select_scale(Scale)`, `on_select_motion(Motion)`, `on_toggle_follow_system(bool)`, `on_select_locale(\|tag: &'static str, ..\|)` | the same names, handed `&BackdropKind`, `&Scale`, `&Motion`, `&bool` and `&SharedString` |
| `NeoAppearanceCallbacks::wrap_group(f)` | `Appearance::wrap_section(f)` |
| `render_theme_sketch_preview(&look)` | `settings::ThemeSketch::new(&look)`, an element |
| `NeoThemePreset`, `NEO_THEME_CUSTOM_ID`, `neo_theme_presets()`, `neo_theme_presets_slice()`, `find_neo_theme_preset(id)`, `active_neo_theme_preset_id(&look)`, `neo_theme_preset_label(&preset)` | `neo_look::ThemePreset`, `neo_look::THEME_PRESET_CUSTOM`, `neo_look::theme_presets().to_vec()`, `neo_look::theme_presets()`, `neo_look::find_theme_preset(id).copied()`, `neo_look::active_theme_preset_id(&look)`, `settings::theme_label(&preset)` |
| `NEO_SETTINGS_WIDE_REMS`, `neo_available_backdrop_kinds(..)`, `click_reveal_origin(click)`, `pointer_reveal_origin(window)` | `settings::WIDE_REMS`, `settings::backdrop_kinds(..)`, `RevealOrigin::from_click(click)`, `RevealOrigin::from_pointer(window)` (the origin, not its point) |
| `neo_settings::render_settings_sidebar(NeoSettingsSidebar::new(back_label, items, &scroll, on_back, \|id: &str, ..\| ..).search_input(&input), window, cx)` (deprecated) | `settings::Sidebar::new(&scroll).back(back_label, on_back).items(items).on_select(\|id: &SharedString, ..\| ..).search_input(&input)`, an element |
| `NeoSettingsNavItem::new(id, icon, label)`, `NEO_SETTINGS_SIDEBAR_WIDTH`, `settings_search_placeholder()`, `neo_chrome_row(id, active, window, cx)` | `settings::NavItem::new(id, icon, label)`, `settings::SIDEBAR_WIDTH`, `settings::search_placeholder()`, `settings::nav_row(id, active, window, cx)` |
| `render_settings_header(NeoSettingsHeader::new(title)…, cx)` (deprecated) | `settings::Header::new(title)…`, an element |
| `neo_setting_named(label, note, cx)`, `neo_setting_row(label, note, control, wide, cx)`, `neo_setting_stacked(label, note, control, cx)` (deprecated) | `settings::SettingRow::new(label).note(note)`, `….control(control).wide(wide)`, `….control(control).stacked()`, an element (`note` takes the line itself; leave it out for none) |
| `render_channel_popover(ChannelPopoverProps::new("beta", badge, aria_label, title, body).controlled_open(open, \|open: bool, ..\| ..).on_copy_notify(f).contacts(vec![NeoContact::new(..)]))` (deprecated) | `chrome::ChannelPopover::new("beta", badge).accessibility_label(aria_label).title(title).body(body).open(open).on_open_change(\|open: &bool, ..\| ..).on_copied(\|copied: &Copied, ..\| ..).contacts(vec![Contact::new(..)])`, an element |
| `render_neo_hero_banner(NeoHeroBanner::new(headline)…, cx)`, `render_neo_entity_header(NeoEntityHeader::new(title, NeoEntityIcon::monogram(..))…, cx)` (deprecated) | `chrome::HeroBanner::new(headline)…`, `chrome::EntityHeader::new(title, EntityIcon::monogram(..))…`, as elements; reading their fields (`banner.headline`) is no longer possible |
| `NeoBreadcrumbItem::label_only(label)`, `NeoBreadcrumbItem::clickable(label, f)`, `NeoStatusIndicator::new(color)` | `chrome::Breadcrumb::new(label)`, `Breadcrumb::new(label).on_click(f)`, `chrome::StatusIndicator::new(color)` |
| `render_sparkline(id, SparklineProps::new(samples, color).height(h))` (deprecated) | `chrome::Sparkline::new(id, samples, color).height(h)`, an element |
| `render_kpi_strip(vec![NeoKpiItem::new(id, label, value).sparkline(SparklineProps::new(samples, color))], cx)` (deprecated) | `chrome::KpiStrip::new(vec![Kpi::new(id, label, value).sparkline(Sparkline::new(spark_id, samples, color))])`, an element |
| `render_open_section_header(title, Some(subtitle), vec![action.into_any_element()], cx)` (deprecated) | `chrome::SectionHeader::new(title).subtitle(subtitle).action(action)`, an element |
| `render_neo_task_row(NeoTaskRowProps::new(id, NeoTaskStatus::Running, title)….sparkline(SparklineProps::new(..)), cx)` (deprecated) | `chrome::TaskRow::new(id, TaskStatus::Running, title)….sparkline(Sparkline::new(spark_id, ..))`, an element |
| `render_neo_task_status_icon(status, cx)`, `build_neo_task_progress(id, status, value)` (deprecated) | `chrome::TaskStatusIcon::new(id, status)`, `status.progress(id, value)` |
| `.with_variant(PageTabsVariant::Compact)`, `EmptyState::with_variant(..)`, `ErrorState::with_variant(..)` (deprecated) | `.variant(PageTabsVariant::Compact)`, `.variant(..)` |
| `PageTabs::on_select(\|ix: usize, window, cx\| ..)` (deprecated) | `PageTabs::on_click(\|ix: &usize, window, cx\| ..)` |
| `LoadErrorState::new(title)`, `Dialog::width(w)` (deprecated) | `ErrorState::new(title)`, `Dialog::w(w)` |
| `AppIdentity { app_id: "com.example.notes", slug: "notes", display_name: "Example Notes", short_name: "Notes", .. }` | `AppIdentity::new("com.example.notes", "notes", "Example Notes").with_short_name("Notes")…`, all `const fn`; an empty mutex or socket name is made from the identity |
| `CrashConfig { short_name, full_name, version, dialog_title, log_path }` | `CrashConfig::for_identity(&identity, version).with_dialog_title(title).with_log_path(path)`; set another field on what it returns |
| `DesktopShortcutSpec { id, display_name, exe_path, args, .. }` | `DesktopShortcutSpec::new(id, display_name, exe_path).with_args(args)…`, a `with_*` setter for each field |
| `TrayMenuSpec { tooltip, entries }` | `TrayMenuSpec::new(tooltip, entries)` |
| `WindowPlacement { width: 900.0, ..Default::default() }`, `HttpImageCacheConfig { disk_cache_dir: Some(dir), ..Default::default() }` | `let mut placement = WindowPlacement::default(); placement.width = 900.0;`, and the same for `HttpImageCacheConfig` |
| `payload.copydata_tag`, `payload.copydata_bytes`, `payload.unix_line` (`IpcPayload`) | `payload.copydata_tag()`, `payload.copydata_bytes()`, `payload.unix_line()` (a slice) |
| `neo_desktop::ipc::unix::UnixSocketPathQuery`, `resolve_socket_path_from(&query)` | none: `claim_single_instance` finds the socket from the `AppIdentity` |
| `WinResConfig { bin_name, assembly_name, .. }` | `WinResConfig::new(bin_name, assembly_name, product_name, file_description).with_icon_path(path)…`; set `internal_name` or `original_filename` on what it returns |
| `UrlPolicy { allow_http: false, ..UrlPolicy::standard() }`, `ImageDecodeLimits { max_width: 512, ..ImageDecodeLimits::icon() }` | `UrlPolicy::standard().with_allow_http(false)`, `ImageDecodeLimits::icon().with_max_width(512)`, `const fn` both |
| `EventPumpConfig { capacity, max_batch }`, `EventBatch { events, dropped_since_last }` | `EventPumpConfig::new(capacity, max_batch)`, `EventBatch::new(events).with_dropped_since_last(dropped)` |
| `ThemePreset { id, i18n_key, mode, accent, tone, roundness, is_custom: false }`, `ThemeSpec { mode, accent, .. }`, `NeoThemeDocument { name, spec }` | `ThemePreset::new(id, i18n_key, mode, accent, tone, roundness)` (`ThemePreset::custom(id, i18n_key)` for the custom card), `ThemeSpec::from_look(&look)` and its fields set, `NeoThemeDocument::new(&name, spec)` |
| a `match` with one arm for each variant of `IpcEvent`, `TrayEvent`, `MacOsShortcutKind`, `UrlValidationError`, `ImageDecodeError`, `ReadBoundedError`, `PushError`, `ThemeFileError`, `StateVariant`, `PageTabsVariant` or `ChannelStyle` | the same `match` with a `_ =>` arm; a pattern that takes a struct above apart ends in `..` |

**`DropdownMenu` and the kit's menus.** neo-ui's `Button` and `RibbonButton` no longer carry the kit's trait of the same name (`gpui_kit::component::menu::DropdownMenu`): their `.dropdown_menu(..)` is neo-ui's (`use neo_ui::prelude::*`, or `use neo_ui::DropdownMenu as _`), filled with neo-ui's `Menu` and `MenuItem` from `neo_ui::menu`, not the kit's `PopupMenu`. Move an app's menus over together with the buttons: a closure that still takes a `PopupMenu` no longer builds on a neo-ui button, and the kit's own buttons keep the kit's menus, so a window with both opens two kinds of menu. Drop the import of the kit's trait, and write `popup.menu(label, Box::new(action))` as `menu.item(MenuItem::new(label).on_click(move |_, window, cx| window.dispatch_action(action.boxed_clone(), cx)))`; `separator`, `label`, `submenu`, `min_w`, `max_w`, `max_h`, `scrollable` and `check_side` keep their names. Import `Menu` and `MenuItem` by name: `gpui_kit::*` brings GPUI's application menu of the same names.
