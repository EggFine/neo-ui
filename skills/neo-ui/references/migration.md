# Migrating

## Migrating to 0.3

What 0.2 code names (a deprecated item, or a helper that is deprecated with no replacement until now), and what takes its place. Code still on a 0.1 name follows "Migrating to 0.2", under 0.2.0, first.

| before | now |
|---|---|
| `let (progress, hovered) = neo_chrome::hover_progress(&id, window, cx);`, then `neo_chrome::track_hover(row, hovered)` (deprecated) | `let row = HoverRow::new(id, window, cx);` and `row.hover_state().progress`; the row keeps its own hover (`.on_hover(f)` to hear it too), and eases its own fill (`.surface(RowSurface::Page)` or `.hover_fill(colour)` for another one) |
| `let (row, hovered, progress) = neo_settings::neo_chrome_row_state(id, active, window, cx);` (deprecated) | `let row = HoverRow::new(id, window, cx).selected(active);` and `let RowHover { hovered, progress } = row.hover_state();`; `.on_click(f)` makes it a button with the pointer's hand, `.focusable()` a Tab stop |
| `div().grid().grid_cols(neo_settings::neo_theme_grid_columns(content_width, rem))` round the app's own theme cards (deprecated) | `Appearance::extra_theme_group(title, cards)` for a group of their own under the built-in cards, or `Appearance::extra_theme_cards(cards)` among them: both in the built-in cards' columns; give the cards no width |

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
- `neo_ui::neo_chrome::hover_progress`: deprecated since 0.2.0: use `neo_ui::HoverRow::new(id, window, cx)`: `row.hover_state()` has `hovered` and `progress`, and the row keeps its own hover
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
- `neo_ui::neo_chrome::track_hover`: deprecated since 0.2.0: use `neo_ui::HoverRow`, which keeps its own hover; `HoverRow::on_hover` hears it too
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
- `neo_ui::neo_settings::neo_chrome_row_state`: deprecated since 0.2.0: use `neo_ui::HoverRow::new(id, window, cx).selected(active)`, and `row.hover_state()` for `hovered` and `progress`
- `neo_ui::neo_settings::neo_setting_named`: deprecated since 0.2.0: use the element `neo_ui::settings::SettingRow::new(label).note(..)`
- `neo_ui::neo_settings::neo_setting_row`: deprecated since 0.2.0: use the element `neo_ui::settings::SettingRow::new(label).note(..).control(..).wide(wide)`
- `neo_ui::neo_settings::neo_setting_stacked`: deprecated since 0.2.0: use the element `neo_ui::settings::SettingRow::new(label).note(..).control(..).stacked()`
- `neo_ui::neo_settings::neo_theme_grid_columns`: deprecated since 0.2.0: give the cards to `Appearance::extra_theme_cards`, or to `Appearance::extra_theme_group(title, cards)` for a group of their own: either lays them out in the built-in cards' columns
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
