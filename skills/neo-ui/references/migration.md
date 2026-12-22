# Migrating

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

## Deprecated in the source

They still build, with a warning; use what each note names instead.

- `neo_ui::Dialog::width`: deprecated since 0.2.0: use `Dialog::w`
- `neo_ui::EmptyState::with_variant`: deprecated since 0.2.0: use `variant`
- `neo_ui::ErrorState::with_variant`: deprecated since 0.2.0: use `variant`
- `neo_ui::LoadErrorState`: deprecated since 0.2.0: use `ErrorState`
- `neo_ui::PageTabs::with_variant`: deprecated since 0.2.0: use `PageTabs::variant`
- `neo_ui::PageTabs::on_select`: deprecated since 0.2.0: use `PageTabs::on_click(|ix: &usize, window, cx| ..)`
- `neo_ui::chrome::Breadcrumb::label_only`: deprecated since 0.2.0: use `Breadcrumb::new(label)`
- `neo_ui::chrome::Breadcrumb::clickable`: deprecated since 0.2.0: use `Breadcrumb::new(label).on_click(on_click)`
- `neo_ui::neo_chrome::ChannelPill` (now `neo_ui::chrome::ChannelPill`): deprecated since 0.2.0: use `neo_ui::chrome`, whose items lost the `Neo` prefix
- `neo_ui::neo_chrome::channel_pill::ChannelPill` (now `neo_ui::chrome::ChannelPill`): deprecated since 0.2.0: use `neo_ui::chrome`, whose items lost the `Neo` prefix
- `neo_ui::chrome::Titlebar::is_dark`: deprecated since 0.2.0: the title bar reads `cx.theme().is_dark()` itself: drop the call
- `neo_ui::neo_chrome::monogram_initials` (now `neo_ui::chrome::monogram_initials`): deprecated since 0.2.0: use `neo_ui::chrome`, whose items lost the `Neo` prefix
- `neo_ui::neo_chrome`: deprecated since 0.2.0: use `neo_ui::chrome`, whose items lost the `Neo` prefix
- `neo_ui::neo_chrome::ChannelPopoverProps`: deprecated since 0.2.0: use the element `neo_ui::chrome::ChannelPopover::new(id, badge)`: `.accessibility_label(..).title(..).body(..)`
- `neo_ui::neo_chrome::NEO_TITLEBAR_CAPTIONS_WIDTH`: deprecated since 0.2.0: use `neo_ui::chrome::CAPTIONS_WIDTH`
- `neo_ui::neo_chrome::NEO_TITLEBAR_CAPTION_WIDTH`: deprecated since 0.2.0: use `neo_ui::chrome::CAPTION_WIDTH`
- `neo_ui::neo_chrome::NEO_TITLEBAR_HEIGHT`: deprecated since 0.2.0: use `neo_ui::chrome::TITLEBAR_HEIGHT`
- `neo_ui::neo_chrome::NeoBreadcrumbItem`: deprecated since 0.2.0: use `neo_ui::chrome::Breadcrumb::new(label)`, with `.on_click(..)` for one that leads back
- `neo_ui::neo_chrome::NeoChannelFooterBuilder`: deprecated since 0.2.0: `ChannelPopover::footer` takes `impl Fn(&mut Window, &mut App) -> AnyElement`
- `neo_ui::neo_chrome::NeoChannelOpenChangeCallback`: deprecated since 0.2.0: `ChannelPopover::on_open_change` takes `impl Fn(&bool, &mut Window, &mut App)`
- `neo_ui::neo_chrome::NeoChromeCallback`: deprecated since 0.2.0: the chrome's setters take `impl Fn(&mut Window, &mut App)`
- `neo_ui::neo_chrome::NeoEntityHeader`: deprecated since 0.2.0: use `neo_ui::chrome::EntityHeader`
- `neo_ui::neo_chrome::NeoEntityIcon`: deprecated since 0.2.0: use `neo_ui::chrome::EntityIcon`
- `neo_ui::neo_chrome::NeoHeroBanner`: deprecated since 0.2.0: use `neo_ui::chrome::HeroBanner`
- `neo_ui::neo_chrome::NeoKpiItem`: deprecated since 0.2.0: use `neo_ui::chrome::Kpi::new(id, label, value)`, in a `KpiStrip`
- `neo_ui::neo_chrome::NeoStatusIndicator`: deprecated since 0.2.0: use `neo_ui::chrome::StatusIndicator`
- `neo_ui::neo_chrome::NeoTaskRowProps`: deprecated since 0.2.0: use the element `neo_ui::chrome::TaskRow::new(id, status, title)`, with a setter for each field
- `neo_ui::neo_chrome::NeoTaskStatus`: deprecated since 0.2.0: use `neo_ui::chrome::TaskStatus`
- `neo_ui::neo_chrome::NeoTitlebarCallbacks`: deprecated since 0.2.0: set the callbacks on the element: `Titlebar::on_back`, `on_toggle_dark(&RevealOrigin)`, `on_close`…
- `neo_ui::neo_chrome::NeoTitlebarHistory`: deprecated since 0.2.0: use `neo_ui::chrome::TitlebarHistory`
- `neo_ui::neo_chrome::NeoTitlebarProps`: deprecated since 0.2.0: use the element `neo_ui::chrome::Titlebar::new(app_name, icon)`, with a setter for each field
- `neo_ui::neo_chrome::SparklineProps`: deprecated since 0.2.0: use the element `neo_ui::chrome::Sparkline::new(id, samples, color)`
- `neo_ui::neo_chrome::build_neo_task_progress`: deprecated since 0.2.0: use `TaskStatus::progress(status, id, value)`
- `neo_ui::neo_chrome::channel_pill`: deprecated since 0.2.0: use `neo_ui::chrome`, whose items lost the `Neo` prefix
- `neo_ui::neo_chrome::hero`: deprecated since 0.2.0: use `neo_ui::chrome`, whose items lost the `Neo` prefix
- `neo_ui::neo_chrome::hero::COMPACT_ENTITY_ICON_PX`: deprecated since 0.2.0: neo-ui's own: it leaves the API in 0.3
- `neo_ui::neo_chrome::hover_progress`: deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3
- `neo_ui::neo_chrome::keeps_the_press`: deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3
- `neo_ui::neo_chrome::layout`: deprecated since 0.2.0: use `neo_ui::chrome`, whose items lost the `Neo` prefix
- `neo_ui::neo_chrome::metrics`: deprecated since 0.2.0: use `neo_ui::chrome`, whose items lost the `Neo` prefix
- `neo_ui::neo_chrome::normalize_sparkline_samples`: deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3
- `neo_ui::neo_chrome::render_channel_popover`: deprecated since 0.2.0: use the element `neo_ui::chrome::ChannelPopover::new(id, badge)`: `.accessibility_label(..).title(..).body(..)`
- `neo_ui::neo_chrome::render_kpi_strip`: deprecated since 0.2.0: use the element `neo_ui::chrome::KpiStrip::new(items)`, of `Kpi`s
- `neo_ui::neo_chrome::render_neo_entity_header`: deprecated since 0.2.0: `EntityHeader` is an element: give it to `child` as it is
- `neo_ui::neo_chrome::render_neo_hero_banner`: deprecated since 0.2.0: `HeroBanner` is an element: give it to `child` as it is
- `neo_ui::neo_chrome::render_neo_task_row`: deprecated since 0.2.0: use the element `neo_ui::chrome::TaskRow::new(id, status, title)`
- `neo_ui::neo_chrome::render_neo_task_status_icon`: deprecated since 0.2.0: use the element `neo_ui::chrome::TaskStatusIcon::new(id, status)`
- `neo_ui::neo_chrome::render_neo_titlebar`: deprecated since 0.2.0: use the element `neo_ui::chrome::Titlebar::new(app_name, icon)`: `.history(..).on_back(..).on_close(..)`
- `neo_ui::neo_chrome::render_open_section_header`: deprecated since 0.2.0: use the element `neo_ui::chrome::SectionHeader::new(title).subtitle(..).action(..)`
- `neo_ui::neo_chrome::render_sparkline`: deprecated since 0.2.0: use the element `neo_ui::chrome::Sparkline::new(id, samples, color)`
- `neo_ui::neo_chrome::sparkline_points`: deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3
- `neo_ui::neo_chrome::titlebar`: deprecated since 0.2.0: use `neo_ui::chrome`, whose items lost the `Neo` prefix
- `neo_ui::neo_chrome::titlebar::NeoToggleDarkCallback`: deprecated since 0.2.0: `Titlebar::on_toggle_dark` takes `impl Fn(&RevealOrigin, &mut Window, &mut App)`
- `neo_ui::neo_chrome::track_hover`: deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3
- `neo_ui::neo_settings`: deprecated since 0.2.0: use `neo_ui::settings`, whose items lost the `Neo` prefix
- `neo_ui::neo_settings::NEO_SETTINGS_SIDEBAR_WIDTH`: deprecated since 0.2.0: use `neo_ui::settings::SIDEBAR_WIDTH`
- `neo_ui::neo_settings::NEO_SETTINGS_WIDE_REMS`: deprecated since 0.2.0: use `neo_ui::settings::WIDE_REMS`
- `neo_ui::neo_settings::NEO_THEME_CUSTOM_ID`: deprecated since 0.2.0: use `neo_look::THEME_PRESET_CUSTOM`
- `neo_ui::neo_settings::NeoAboutActionCallback`: deprecated since 0.2.0: `About`'s setters take `impl Fn(&mut Window, &mut App)`
- `neo_ui::neo_settings::NeoAboutActions`: deprecated since 0.2.0: set the slots and callbacks on the element: `About::updates_slot`, `on_open_logs`, `on_copied(&Copied)`…
- `neo_ui::neo_settings::NeoAboutChannelStyle`: deprecated since 0.2.0: use `neo_ui::settings::ChannelStyle`
- `neo_ui::neo_settings::NeoAboutCopyObserver`: deprecated since 0.2.0: use `About::on_copied(|copied: &Copied, window, cx| ..)`
- `neo_ui::neo_settings::NeoAboutIcon`: deprecated since 0.2.0: use `neo_ui::settings::AboutIcon`
- `neo_ui::neo_settings::NeoAboutLink`: deprecated since 0.2.0: use `neo_ui::settings::AboutLink::new(id, label, url)`
- `neo_ui::neo_settings::NeoAboutProduct`: deprecated since 0.2.0: use the element `neo_ui::settings::About::new(icon, name, version)`, with a setter for each field
- `neo_ui::neo_settings::NeoAboutSectionWrapper`: deprecated since 0.2.0: `About::wrap_section` takes `impl Fn(&'static str, Div, &App) -> Div`
- `neo_ui::neo_settings::NeoAccentSelectCallback`: deprecated since 0.2.0: `Appearance::on_select_accent` takes `impl Fn(&Picked<Accent>, &mut Window, &mut App)`
- `neo_ui::neo_settings::NeoAppearanceActionCallback`: deprecated since 0.2.0: `Appearance`'s setters take `impl Fn(&mut Window, &mut App)`
- `neo_ui::neo_settings::NeoAppearanceCallbacks`: deprecated since 0.2.0: set the callbacks on the element: `Appearance::on_select_theme(&Picked<SharedString>)`, `on_select_mode(&Picked<Mode>)`…
- `neo_ui::neo_settings::NeoAppearanceGroupWrapper`: deprecated since 0.2.0: `Appearance::wrap_section` takes `impl Fn(&'static str, Div, &App) -> Div`
- `neo_ui::neo_settings::NeoAppearanceState`: deprecated since 0.2.0: use the element `neo_ui::settings::Appearance::new(look)`, with a setter for each field
- `neo_ui::neo_settings::NeoAppearanceState::backdrop_strength_slider`: deprecated since 0.2.0: use NeoAppearanceCallbacks::on_backdrop_strength_change; the slider stands at `backdrop`'s strength
- `neo_ui::neo_settings::NeoAppearanceState::backdrop_blur_slider`: deprecated since 0.2.0: use NeoAppearanceCallbacks::on_backdrop_blur_change; the slider stands at `backdrop_image_state`'s blur
- `neo_ui::neo_settings::NeoBackdropKindCallback`: deprecated since 0.2.0: `Appearance::on_select_backdrop_kind` takes `impl Fn(&BackdropKind, &mut Window, &mut App)`
- `neo_ui::neo_settings::NeoClickCallback`: deprecated since 0.2.0: the settings elements' setters take `impl Fn(&mut Window, &mut App)`
- `neo_ui::neo_settings::NeoContact`: deprecated since 0.2.0: use `neo_ui::settings::Contact::new(id, label, value).copy_tip(..)`
- `neo_ui::neo_settings::NeoLocaleSelectCallback`: deprecated since 0.2.0: `Appearance::on_select_locale` takes `impl Fn(&SharedString, &mut Window, &mut App)`
- `neo_ui::neo_settings::NeoModeSelectCallback`: deprecated since 0.2.0: `Appearance::on_select_mode` takes `impl Fn(&Picked<Mode>, &mut Window, &mut App)`
- `neo_ui::neo_settings::NeoMotionSelectCallback`: deprecated since 0.2.0: `Appearance::on_select_motion` takes `impl Fn(&Motion, &mut Window, &mut App)`
- `neo_ui::neo_settings::NeoNavSelectCallback`: deprecated since 0.2.0: `Sidebar::on_select` takes `impl Fn(&SharedString, &mut Window, &mut App)`
- `neo_ui::neo_settings::NeoScaleSelectCallback`: deprecated since 0.2.0: `Appearance::on_select_scale` takes `impl Fn(&Scale, &mut Window, &mut App)`
- `neo_ui::neo_settings::NeoSettingsHeader`: deprecated since 0.2.0: use the element `neo_ui::settings::Header::new(title)`, with a setter for each field
- `neo_ui::neo_settings::NeoSettingsNavItem`: deprecated since 0.2.0: use `neo_ui::settings::NavItem::new(id, icon, label).active(..).dirty(..)`
- `neo_ui::neo_settings::NeoSettingsSidebar`: deprecated since 0.2.0: use the element `neo_ui::settings::Sidebar::new(&scroll)`: `.back(label, on_back).items(..).on_select(..)`
- `neo_ui::neo_settings::NeoThemePreset`: deprecated since 0.2.0: use `neo_look::ThemePreset`
- `neo_ui::neo_settings::NeoThemeSelectCallback`: deprecated since 0.2.0: `Appearance::on_select_theme` takes `impl Fn(&Picked<SharedString>, &mut Window, &mut App)`
- `neo_ui::neo_settings::NeoToggleCallback`: deprecated since 0.2.0: `Appearance::on_toggle_follow_system` takes `impl Fn(&bool, &mut Window, &mut App)`
- `neo_ui::neo_settings::NeoToneSelectCallback`: deprecated since 0.2.0: `Appearance::on_select_tone` takes `impl Fn(&Picked<Tone>, &mut Window, &mut App)`
- `neo_ui::neo_settings::about`: deprecated since 0.2.0: use `neo_ui::settings`, whose items lost the `Neo` prefix
- `neo_ui::neo_settings::active_neo_theme_preset_id`: deprecated since 0.2.0: use `neo_look::active_theme_preset_id`
- `neo_ui::neo_settings::appearance`: deprecated since 0.2.0: use `neo_ui::settings`, whose items lost the `Neo` prefix
- `neo_ui::neo_settings::chrome`: deprecated since 0.2.0: use `neo_ui::settings`, whose items lost the `Neo` prefix
- `neo_ui::neo_settings::click_reveal_origin`: deprecated since 0.2.0: use `RevealOrigin::from_click(click)`
- `neo_ui::neo_settings::fallback_os_summary`: deprecated since 0.2.0: use `neo_ui::settings::os_summary`
- `neo_ui::neo_settings::find_neo_theme_preset`: deprecated since 0.2.0: use `neo_look::find_theme_preset(id).copied()`
- `neo_ui::neo_settings::neo_available_backdrop_kinds`: deprecated since 0.2.0: use `neo_ui::settings::backdrop_kinds`
- `neo_ui::neo_settings::neo_chrome_row`: deprecated since 0.2.0: use `neo_ui::settings::nav_row`
- `neo_ui::neo_settings::neo_chrome_row_state`: deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3
- `neo_ui::neo_settings::neo_setting_named`: deprecated since 0.2.0: use the element `neo_ui::settings::SettingRow::new(label).note(..)`
- `neo_ui::neo_settings::neo_setting_row`: deprecated since 0.2.0: use the element `neo_ui::settings::SettingRow::new(label).note(..).control(..).wide(wide)`
- `neo_ui::neo_settings::neo_setting_stacked`: deprecated since 0.2.0: use the element `neo_ui::settings::SettingRow::new(label).note(..).control(..).stacked()`
- `neo_ui::neo_settings::neo_theme_grid_columns`: deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3
- `neo_ui::neo_settings::neo_theme_preset_label`: deprecated since 0.2.0: use `neo_ui::settings::theme_label`
- `neo_ui::neo_settings::neo_theme_presets`: deprecated since 0.2.0: use `neo_look::theme_presets().to_vec()`
- `neo_ui::neo_settings::neo_theme_presets_slice`: deprecated since 0.2.0: use `neo_look::theme_presets`
- `neo_ui::neo_settings::pointer_reveal_origin`: deprecated since 0.2.0: use `RevealOrigin::from_pointer(window)`
- `neo_ui::neo_settings::render_neo_about`: deprecated since 0.2.0: use the element `neo_ui::settings::About::new(icon, name, version)`: `.website_url(..).on_copied(..)`
- `neo_ui::neo_settings::render_neo_appearance`: deprecated since 0.2.0: use the element `neo_ui::settings::Appearance::new(look)`: `.follow_system(..).on_select_theme(..)`
- `neo_ui::neo_settings::render_settings_header`: deprecated since 0.2.0: use the element `neo_ui::settings::Header::new(title)`: `.on_reload(..).on_restore_defaults(..)`
- `neo_ui::neo_settings::render_settings_sidebar`: deprecated since 0.2.0: use the element `neo_ui::settings::Sidebar::new(&scroll)`: `.back(label, on_back).items(..).on_select(..)`
- `neo_ui::neo_settings::render_theme_sketch_preview`: deprecated since 0.2.0: use the element `neo_ui::settings::ThemeSketch::new(&look)`
- `neo_ui::neo_settings::settings_search_placeholder`: deprecated since 0.2.0: use `neo_ui::settings::search_placeholder`
- `neo_ui::neo_settings::website_host`: deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3
- `neo_ui::reveal_centre`: deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3
- `neo_ui::reveal_clip_bounds`: deprecated since 0.2.0: neo-ui's own helper: it leaves the API in 0.3
- `neo_ui::select`: deprecated since 0.2.0: use neo_ui::Select::new(id, options)
- `neo_ui::select_compact`: deprecated since 0.2.0: use neo_ui::Select::new(id, options).size(SelectSize::Compact)
- `neo_ui::select_small`: deprecated since 0.2.0: use neo_ui::Select::new(id, options).size(SelectSize::Small)
- `neo_ui::slider`: deprecated since 0.2.0: use neo_ui::Slider::new(id, value)
