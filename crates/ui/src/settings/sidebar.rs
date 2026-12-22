// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The settings pages' navigation: the sidebar ([`Sidebar`], its rows
//! [`NavItem`] and [`nav_row`]) and the sticky page header ([`Header`]),
//! matching NCL's `SettingsSidebar` and `SettingsPage` header
//! pixel-for-pixel.

use std::rc::Rc;

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::base::input::InputState;
use gpui_kit::component::{ActiveTheme as _, Icon, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{FIELD_ICON, HEADING, chrome_hover, mix, radius_lg};

use crate::arrows::{Along, move_focus};
use crate::chrome::{hover_progress, track_hover};
use crate::{Button, Input, SmoothScroll, SmoothScrollExt as _, keyboard_focus, ring_inside};

/// Default width of the expanded Settings navigation sidebar (`16rem`),
/// matching NCL's `SIDEBAR`.
pub const SIDEBAR_WIDTH: Rems = Rems(16.);

/// A press of one of the chrome's buttons.
type Press = Rc<dyn Fn(&mut Window, &mut App)>;
/// Told of a section chosen, by its id.
type SelectSection = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// Localized placeholder text (`common.settings.search_placeholder`) for the
/// optional sidebar search input.
pub fn search_placeholder() -> SharedString {
    neo_i18n::text("common.settings.search_placeholder")
}

/// One section of the settings, as a row of [`Sidebar`]: its id, icon and
/// name, whether it is the one shown and whether it has unsaved changes.
#[derive(Clone, Debug, PartialEq)]
pub struct NavItem {
    pub(crate) id: SharedString,
    pub(crate) icon: Lucide,
    pub(crate) label: SharedString,
    pub(crate) active: bool,
    pub(crate) dirty: bool,
}

impl NavItem {
    /// The section `id`, shown as `icon` and `label`.
    pub fn new(id: impl Into<SharedString>, icon: Lucide, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            active: false,
            dirty: false,
        }
    }

    /// Whether it is the section shown.
    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    /// Whether it has unsaved changes, which a dot shows.
    pub fn dirty(mut self, dirty: bool) -> Self {
        self.dirty = dirty;
        self
    }
}

/// NCL's settings sidebar:
/// - Top `← <back label>` row ([`Self::back`]) with **no horizontal divider
///   line underneath**
/// - Optional cleanable search `Input` ([`Self::search_input`])
/// - Crisp navigation rows inside `SmoothScroll` (exact NCL height, padding,
///   radius, active accent tint, and `120ms` hover transitions), a list of
///   tabs the arrow keys move through
///
/// ```ignore
/// Sidebar::new(&self.scroll)
///     .back(text!("settings.back"), |window, cx| ..)
///     .items(sections)
///     .on_select(|id: &SharedString, window, cx| ..)
/// ```
#[derive(IntoElement)]
pub struct Sidebar {
    scroll: SmoothScroll,
    width: Rems,
    text_opacity: f32,
    back: Option<(SharedString, Press)>,
    search_input: Option<Entity<InputState>>,
    items: Vec<NavItem>,
    on_select: Option<SelectSection>,
    body_override: Option<AnyElement>,
    style: StyleRefinement,
}

impl Sidebar {
    /// A sidebar whose rows scroll with `scroll`.
    pub fn new(scroll: &SmoothScroll) -> Self {
        Self {
            scroll: scroll.clone(),
            width: SIDEBAR_WIDTH,
            text_opacity: 1.0,
            back: None,
            search_input: None,
            items: Vec::new(),
            on_select: None,
            body_override: None,
            style: StyleRefinement::default(),
        }
    }

    /// The row at the top that leaves the settings, called `label`; `on_back`
    /// is called when it is pressed.
    pub fn back(
        mut self,
        label: impl Into<SharedString>,
        on_back: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        self.back = Some((label.into(), Rc::new(on_back)));
        self
    }

    /// The sections, in order.
    pub fn items(mut self, items: Vec<NavItem>) -> Self {
        self.items = items;
        self
    }

    /// Called when a section is chosen, with its id.
    pub fn on_select(mut self, f: impl Fn(&SharedString, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(f));
        self
    }

    /// A search field over `input` between the way back and the sections.
    pub fn search_input(mut self, input: &Entity<InputState>) -> Self {
        self.search_input = Some(input.clone());
        self
    }

    /// Its width ([`SIDEBAR_WIDTH`] until set).
    pub fn width(mut self, width: Rems) -> Self {
        self.width = width;
        self
    }

    /// How strongly its words show (`0..=1`), as it folds.
    pub fn text_opacity(mut self, opacity: f32) -> Self {
        self.text_opacity = opacity.clamp(0.0, 1.0);
        self
    }

    /// What stands in place of the sections, such as search results.
    pub fn body_override(mut self, body: impl IntoElement) -> Self {
        self.body_override = Some(body.into_any_element());
        self
    }
}

impl Styled for Sidebar {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Sidebar {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_sidebar(window, cx)
    }
}

/// A row of the sidebar's kind, for an app's own sidebar: a smooth `120ms
/// ease_out_quint` hover fill and text transition (0 idle frames at rest),
/// and the accent tint when `active`, matching NCL's `chrome_row`. Give it
/// its height, padding and children.
pub fn nav_row(
    id: impl Into<ElementId>,
    active: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    nav_row_state(id, active, window, cx).0
}

/// [`nav_row`], also saying whether the pointer is over it and how far its
/// hover has eased in (`0..=1`), for a row that shows more on hover without
/// a second `on_hover` of its own.
pub(crate) fn nav_row_state(
    id: impl Into<ElementId>,
    active: bool,
    window: &mut Window,
    cx: &mut App,
) -> (Stateful<Div>, bool, f32) {
    let id = id.into();
    let (hover_t, hovered) = hover_progress(&id, window, cx);
    let is_hovered = *hovered.read(cx);

    let theme = cx.theme();
    let hover = chrome_hover(cx);
    let (fill, text, plain) = (
        theme.sidebar_accent,
        theme.sidebar_accent_foreground,
        theme.sidebar_foreground,
    );
    let base = h_flex()
        .id(id)
        .w_full()
        .flex_shrink_0()
        .rounded(radius_lg(cx))
        .text_sm()
        .cursor_pointer();
    let styled = if active {
        base.bg(fill).font_medium().text_color(text)
    } else {
        let fg = mix(plain, hover_t, plain.opacity(0.85));
        base.text_color(fg)
            .when(hover_t > 0.001, |d| d.bg(hover.opacity(hover_t)))
            .active(move |s| s.bg(fill).text_color(plain))
    };
    (track_hover(styled, hovered), is_hovered, hover_t)
}

impl Sidebar {
    /// The sidebar itself, as a [`Div`]: what the deprecated
    /// [`render_settings_sidebar`] returned.
    fn into_sidebar(self, window: &mut Window, cx: &mut App) -> Div {
        let props = self;
        let theme = cx.theme();
        let (primary, muted, warning, sidebar_fg) = (
            theme.primary,
            theme.muted_foreground,
            theme.warning,
            theme.sidebar_foreground,
        );
        let text_opacity = props.text_opacity;

        let ring = cx.theme().ring;
        let back_row = props.back.map(|(back_label, on_back)| {
            let back_id = ElementId::Name("neo-settings-back".into());
            let back_focus = keyboard_focus(&back_id, window, cx).0.tab_stop(true);
            nav_row(back_id, false, window, cx)
                .role(Role::Button)
                .aria_label(back_label.clone())
                .test_support()
                .track_focus(&back_focus)
                .focus_visible(ring_inside(ring))
                .mt(rems(0.125))
                .h(rems(2.125))
                .gap(rems(0.625))
                .px(rems(0.5625))
                .child(
                    Icon::new(Lucide::ArrowLeft)
                        .size(rems(1.125))
                        .text_color(muted),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .opacity(text_opacity)
                        .truncate()
                        .child(back_label),
                )
                .on_click(move |_, window, cx| on_back(window, cx))
        });

        let body: AnyElement = match props.body_override {
            Some(custom) => custom,
            None => {
                let on_select = props.on_select;
                let ids: Vec<ElementId> = props
                    .items
                    .iter()
                    .map(|item| ElementId::Name(format!("neo-settings-nav-{}", item.id).into()))
                    .collect();
                let focuses: Vec<FocusHandle> = ids
                    .iter()
                    .map(|id| keyboard_focus(id, window, cx).0)
                    .collect();
                // One stop for the whole list, as for tabs: the row with the
                // focus, or else the section shown, or else the first. The arrow
                // keys move between the rows.
                let stop = focuses
                    .iter()
                    .position(|focus| focus.is_focused(window))
                    .or_else(|| props.items.iter().position(|item| item.active))
                    .unwrap_or(0);
                let mut rows = Vec::with_capacity(props.items.len());
                for (place, (item, elem_id)) in props.items.into_iter().zip(ids).enumerate() {
                    let item_id = item.id.clone();
                    let select_cb = on_select.clone();
                    let focus = focuses[place].clone().tab_stop(place == stop);
                    let row = nav_row(elem_id, item.active, window, cx)
                    // The sections are tabs of one list: the chosen one is
                    // the section shown.
                    .role(Role::Tab)
                    .aria_label(item.label.clone())
                    .aria_selected(item.active)
                    // The dot says so by colour alone.
                    .when(item.dirty, |d| {
                        d.aria_description(SharedString::from(
                            rust_i18n::t!("save_bar.unsaved").into_owned(),
                        ))
                    })
                    .test_support()
                    .track_focus(&focus)
                    .focus_visible(ring_inside(ring))
                    .h(rems(2.125))
                    .gap(rems(0.625))
                    .px(rems(0.5625))
                    .child(
                        Icon::new(item.icon)
                            .size(rems(1.125))
                            .text_color(if item.active { primary } else { muted }),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .opacity(text_opacity)
                            .truncate()
                            .child(item.label),
                    )
                    .when(item.dirty, |d| {
                        d.child(
                            div()
                                .size(rems(0.45))
                                .flex_shrink_0()
                                .rounded_full()
                                .bg(warning),
                        )
                    })
                    .on_click(move |_, window, cx| {
                        if let Some(select_cb) = &select_cb {
                            select_cb(&item_id, window, cx);
                        }
                    });
                    rows.push(row);
                }
                v_flex()
                    .id("neo-settings-nav")
                    .role(Role::TabList)
                    .aria_orientation(Orientation::Vertical)
                    .on_key_down(move |event, window, cx| {
                        move_focus(&focuses, Along::Column, event, window, cx);
                    })
                    .gap(px(1.))
                    .children(rows)
                    .into_any_element()
            }
        };

        let mut sidebar = v_flex()
            .w(props.width)
            .h_full()
            .flex_shrink_0()
            .px_2()
            .pb_2()
            .gap_2()
            .text_color(sidebar_fg)
            .children(back_row)
            .when_some(props.search_input, |d, input_state| {
                d.child(
                    div().opacity(text_opacity).child(
                        Input::new(&input_state)
                            .small()
                            .cleanable(true)
                            .prefix(Icon::new(Lucide::Search).size(FIELD_ICON).text_color(muted)),
                    ),
                )
            })
            .child(
                div()
                    .id("neo-settings-sidebar-scroll")
                    .flex_1()
                    .min_h_0()
                    .smooth_y_scrollbar_with(&props.scroll)
                    .child(body),
            );
        sidebar.style().refine(&props.style);
        sidebar
    }
}

/// NCL's sticky settings page header: the page's title in bold, aligned to
/// the `48rem` content column, and optional `重新读取配置` / `恢复默认设置`
/// ghost buttons at the right.
#[derive(IntoElement)]
pub struct Header {
    title: SharedString,
    background: Option<Hsla>,
    leading_action: Option<AnyElement>,
    on_reload: Option<Press>,
    reloading: bool,
    just_reloaded: bool,
    on_restore_defaults: Option<Press>,
    extra_actions: Vec<AnyElement>,
    style: StyleRefinement,
}

impl Header {
    /// The header of the page called `title`.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            background: None,
            leading_action: None,
            on_reload: None,
            reloading: false,
            just_reloaded: false,
            on_restore_defaults: None,
            extra_actions: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Its background, under the page's scrolled content.
    pub fn background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    /// An action before the reload and restore buttons.
    pub fn leading_action(mut self, element: impl IntoElement) -> Self {
        self.leading_action = Some(element.into_any_element());
        self
    }

    /// Shows "Reload config", which calls `f`.
    pub fn on_reload(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reload = Some(Rc::new(f));
        self
    }

    /// Whether the config is being read again, which the button shows.
    pub fn reloading(mut self, reloading: bool) -> Self {
        self.reloading = reloading;
        self
    }

    /// Whether the config was just read again, which the button confirms.
    pub fn just_reloaded(mut self, just_reloaded: bool) -> Self {
        self.just_reloaded = just_reloaded;
        self
    }

    /// Shows "Restore defaults", which calls `f`.
    pub fn on_restore_defaults(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_restore_defaults = Some(Rc::new(f));
        self
    }

    /// Puts `element` after the restore button.
    pub fn extra_action(mut self, element: impl IntoElement) -> Self {
        self.extra_actions.push(element.into_any_element());
        self
    }
}

impl Styled for Header {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Header {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        self.into_header(cx)
    }
}

impl Header {
    /// The header itself, as a [`Div`]: what the deprecated
    /// [`render_settings_header`] returned.
    fn into_header(self, cx: &App) -> Div {
        let props = self;
        let theme = cx.theme();
        let (edge, fg, primary, danger) =
            (theme.border, theme.foreground, theme.primary, theme.danger);

        let reload_btn = props.on_reload.map(|on_reload| {
            let icon = if props.just_reloaded {
                Icon::new(Lucide::Check).text_color(primary)
            } else {
                Icon::new(Lucide::RefreshCw)
            };
            let label = if props.just_reloaded {
                neo_i18n::text("common.settings.reloaded")
            } else {
                neo_i18n::text("common.settings.reload_config")
            };
            Button::new("neo-settings-reload-config")
                .ghost()
                .small()
                .icon(icon)
                .label(label)
                .loading(props.reloading)
                .on_click(move |_, window, cx| on_reload(window, cx))
        });

        let restore_btn = props.on_restore_defaults.map(|on_restore| {
            Button::new("neo-settings-restore-defaults")
                .ghost()
                .small()
                .icon(Icon::new(Lucide::RotateCcw).text_color(danger.opacity(0.85)))
                .label(neo_i18n::text("common.settings.restore_defaults"))
                .on_click(move |_, window, cx| on_restore(window, cx))
        });

        let has_actions = props.leading_action.is_some()
            || reload_btn.is_some()
            || restore_btn.is_some()
            || !props.extra_actions.is_empty();

        let header_actions = has_actions.then(|| {
            h_flex()
                .flex_shrink_0()
                .items_center()
                .gap_1()
                .children(props.leading_action)
                .children(reload_btn)
                .children(restore_btn)
                .children(props.extra_actions)
        });

        let mut header = div()
            .h(rems(3.))
            .flex_shrink_0()
            .border_b_1()
            .border_color(edge)
            .when_some(props.background, |d, bg| d.bg(bg))
            .child(
                div()
                    .mx_auto()
                    .w_full()
                    .max_w(rems(48.))
                    .px_6()
                    .h_full()
                    .child(
                        h_flex()
                            .h_full()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .truncate()
                                    .text_size(HEADING)
                                    .font_semibold()
                                    .text_color(fg)
                                    .child(props.title),
                            )
                            .children(header_actions),
                    ),
            );
        header.style().refine(&props.style);
        header
    }
}

// The 0.1 names, kept for one release: `neo_ui::neo_settings` re-exports them.

/// Default width of the expanded Settings navigation sidebar.
#[deprecated(since = "0.2.0", note = "use `neo_ui::settings::SIDEBAR_WIDTH`")]
pub const NEO_SETTINGS_SIDEBAR_WIDTH: Rems = SIDEBAR_WIDTH;

/// Zero-argument UI action callback for Settings chrome buttons.
#[deprecated(
    since = "0.2.0",
    note = "the settings elements' setters take `impl Fn(&mut Window, &mut App)`"
)]
pub type NeoClickCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Selection callback invoked when a Settings sidebar navigation item is clicked.
#[deprecated(
    since = "0.2.0",
    note = "`Sidebar::on_select` takes `impl Fn(&SharedString, &mut Window, &mut App)`"
)]
pub type NeoNavSelectCallback = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Localized placeholder text for the optional sidebar search input.
#[deprecated(since = "0.2.0", note = "use `neo_ui::settings::search_placeholder`")]
pub fn settings_search_placeholder() -> SharedString {
    search_placeholder()
}

/// One navigation entry rendered in [`render_settings_sidebar`].
#[deprecated(
    since = "0.2.0",
    note = "use `neo_ui::settings::NavItem::new(id, icon, label).active(..).dirty(..)`"
)]
#[derive(Clone, Debug)]
pub struct NeoSettingsNavItem {
    pub id: SharedString,
    pub icon: Lucide,
    pub label: SharedString,
    pub active: bool,
    pub dirty: bool,
}

#[allow(deprecated)]
impl NeoSettingsNavItem {
    pub fn new(id: impl Into<SharedString>, icon: Lucide, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            icon,
            label: label.into(),
            active: false,
            dirty: false,
        }
    }

    pub fn active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    pub fn dirty(mut self, dirty: bool) -> Self {
        self.dirty = dirty;
        self
    }
}

#[allow(deprecated)]
impl From<NeoSettingsNavItem> for NavItem {
    fn from(item: NeoSettingsNavItem) -> Self {
        Self {
            id: item.id,
            icon: item.icon,
            label: item.label,
            active: item.active,
            dirty: item.dirty,
        }
    }
}

/// Configuration for [`render_settings_sidebar`].
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::Sidebar::new(&scroll)`: `.back(label, on_back).items(..).on_select(..)`"
)]
#[allow(deprecated)]
pub struct NeoSettingsSidebar<'a> {
    pub width: Rems,
    pub text_opacity: f32,
    pub back_label: SharedString,
    pub on_back: NeoClickCallback,
    pub search_input: Option<&'a Entity<InputState>>,
    pub items: Vec<NeoSettingsNavItem>,
    pub on_select: NeoNavSelectCallback,
    pub scroll: &'a SmoothScroll,
    pub body_override: Option<AnyElement>,
}

#[allow(deprecated)]
impl<'a> NeoSettingsSidebar<'a> {
    pub fn new(
        back_label: impl Into<SharedString>,
        items: Vec<NeoSettingsNavItem>,
        scroll: &'a SmoothScroll,
        on_back: impl Fn(&mut Window, &mut App) + 'static,
        on_select: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            width: SIDEBAR_WIDTH,
            text_opacity: 1.0,
            back_label: back_label.into(),
            on_back: Rc::new(on_back),
            search_input: None,
            items,
            on_select: Rc::new(on_select),
            scroll,
            body_override: None,
        }
    }

    pub fn width(mut self, width: Rems) -> Self {
        self.width = width;
        self
    }

    pub fn text_opacity(mut self, opacity: f32) -> Self {
        self.text_opacity = opacity.clamp(0.0, 1.0);
        self
    }

    pub fn search_input(mut self, input: &'a Entity<InputState>) -> Self {
        self.search_input = Some(input);
        self
    }

    pub fn body_override(mut self, body: impl IntoElement) -> Self {
        self.body_override = Some(body.into_any_element());
        self
    }
}

#[allow(deprecated)]
impl Sidebar {
    /// The sidebar the 0.1 props describe.
    fn from_props(props: NeoSettingsSidebar<'_>) -> Self {
        let on_select = props.on_select;
        Self {
            width: props.width,
            text_opacity: props.text_opacity,
            back: Some((props.back_label, props.on_back)),
            search_input: props.search_input.cloned(),
            items: props.items.into_iter().map(NavItem::from).collect(),
            on_select: Some(Rc::new(
                move |id: &SharedString, window: &mut Window, cx: &mut App| {
                    on_select(id, window, cx)
                },
            )),
            body_override: props.body_override,
            ..Self::new(props.scroll)
        }
    }
}

/// Renders NCL's Settings left sidebar.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::Sidebar::new(&scroll)`: `.back(label, on_back).items(..).on_select(..)`"
)]
#[allow(deprecated)]
pub fn render_settings_sidebar(
    props: NeoSettingsSidebar<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    Sidebar::from_props(props).into_sidebar(window, cx)
}

/// Shared chrome navigation row.
#[deprecated(since = "0.2.0", note = "use `neo_ui::settings::nav_row`")]
pub fn neo_chrome_row(
    id: impl Into<ElementId>,
    active: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    nav_row(id, active, window, cx)
}

/// [`nav_row`], also saying whether the pointer is over it and how far its
/// hover has eased in.
#[deprecated(
    since = "0.2.0",
    note = "use `neo_ui::HoverRow::new(id, window, cx).selected(active)`, and `row.hover_state()` for `hovered` and `progress`"
)]
pub fn neo_chrome_row_state(
    id: impl Into<ElementId>,
    active: bool,
    window: &mut Window,
    cx: &mut App,
) -> (Stateful<Div>, bool, f32) {
    nav_row_state(id, active, window, cx)
}

/// Configuration for [`render_settings_header`].
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::Header::new(title)`, with a setter for each field"
)]
#[allow(deprecated)]
pub struct NeoSettingsHeader {
    pub title: SharedString,
    pub background: Option<Hsla>,
    pub leading_action: Option<AnyElement>,
    pub on_reload: Option<NeoClickCallback>,
    pub reloading: bool,
    pub just_reloaded: bool,
    pub on_restore_defaults: Option<NeoClickCallback>,
    pub extra_actions: Vec<AnyElement>,
}

#[allow(deprecated)]
impl NeoSettingsHeader {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            background: None,
            leading_action: None,
            on_reload: None,
            reloading: false,
            just_reloaded: false,
            on_restore_defaults: None,
            extra_actions: Vec::new(),
        }
    }

    pub fn background(mut self, color: Hsla) -> Self {
        self.background = Some(color);
        self
    }

    pub fn leading_action(mut self, element: impl IntoElement) -> Self {
        self.leading_action = Some(element.into_any_element());
        self
    }

    pub fn on_reload(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reload = Some(Rc::new(f));
        self
    }

    pub fn reloading(mut self, reloading: bool) -> Self {
        self.reloading = reloading;
        self
    }

    pub fn just_reloaded(mut self, just_reloaded: bool) -> Self {
        self.just_reloaded = just_reloaded;
        self
    }

    pub fn on_restore_defaults(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_restore_defaults = Some(Rc::new(f));
        self
    }

    pub fn extra_action(mut self, element: impl IntoElement) -> Self {
        self.extra_actions.push(element.into_any_element());
        self
    }
}

#[allow(deprecated)]
impl Header {
    /// The header the 0.1 props describe.
    fn from_props(props: NeoSettingsHeader) -> Self {
        Self {
            background: props.background,
            leading_action: props.leading_action,
            on_reload: props.on_reload,
            reloading: props.reloading,
            just_reloaded: props.just_reloaded,
            on_restore_defaults: props.on_restore_defaults,
            extra_actions: props.extra_actions,
            ..Self::new(props.title)
        }
    }
}

/// Renders NCL's sticky Settings page header bar.
#[deprecated(
    since = "0.2.0",
    note = "use the element `neo_ui::settings::Header::new(title)`: `.on_reload(..).on_restore_defaults(..)`"
)]
#[allow(deprecated)]
pub fn render_settings_header(props: NeoSettingsHeader, cx: &App) -> Div {
    Header::from_props(props).into_header(cx)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn settings_chrome_i18n_strings_and_nav_items_resolve_cleanly() {
        let locale = crate::test_locale("zh-CN");
        assert_eq!(search_placeholder(), "搜索设置");

        locale.set("en");
        assert_eq!(search_placeholder(), "Search settings");

        let item = NavItem::new("appearance", Lucide::Palette, "外观")
            .active(true)
            .dirty(true);
        assert_eq!(item.id, "appearance");
        assert!(item.active);
        assert!(item.dirty);
    }

    #[::core::prelude::v1::test]
    #[allow(deprecated)]
    fn the_0_1_props_carry_over_to_the_elements() {
        let _locale = crate::test_locale("en");
        assert_eq!(settings_search_placeholder(), search_placeholder());
        assert_eq!(NEO_SETTINGS_SIDEBAR_WIDTH, SIDEBAR_WIDTH);
        let old = NeoSettingsNavItem::new("network", Lucide::Globe, "Network").dirty(true);
        assert_eq!(
            NavItem::from(old),
            NavItem::new("network", Lucide::Globe, "Network").dirty(true)
        );

        let scroll = SmoothScroll::new();
        let props = NeoSettingsSidebar::new(
            "Back",
            vec![NeoSettingsNavItem::new("general", Lucide::Settings, "General").active(true)],
            &scroll,
            |_, _| {},
            |_, _, _| {},
        )
        .width(rems(12.))
        .text_opacity(2.0)
        .body_override(div());
        let sidebar = Sidebar::from_props(props);
        assert_eq!(sidebar.width, rems(12.));
        assert_eq!(sidebar.text_opacity, 1.0);
        assert_eq!(
            sidebar.back.as_ref().map(|(label, _)| label.as_ref()),
            Some("Back")
        );
        assert_eq!(
            sidebar.items,
            [NavItem::new("general", Lucide::Settings, "General").active(true)]
        );
        assert!(sidebar.on_select.is_some() && sidebar.body_override.is_some());

        let header = Header::from_props(
            NeoSettingsHeader::new("Network")
                .on_reload(|_, _| {})
                .reloading(true)
                .just_reloaded(true)
                .extra_action(div()),
        );
        assert_eq!(header.title.as_ref(), "Network");
        assert!(header.on_reload.is_some() && header.reloading && header.just_reloaded);
        assert!(header.on_restore_defaults.is_none());
        assert_eq!(header.extra_actions.len(), 1);
    }
}

// Kept apart from `tests`: its glob import brings in GPUI's `test` attribute,
// so the `#[test]` that `#[gpui_kit::test]` expands to would expand again.
#[cfg(test)]
mod names {
    use gpui_kit::assets::IconName as Lucide;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, ParentElement, Render, Role, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{Header, NavItem, Sidebar};
    use crate::SmoothScroll;

    struct Settings {
        scroll: SmoothScroll,
    }

    impl Render for Settings {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let items = vec![
                NavItem::new("appearance", Lucide::Palette, "外观").active(true),
                NavItem::new("network", Lucide::Globe, "网络").dirty(true),
            ];
            div()
                .h_full()
                .flex()
                .child(
                    Sidebar::new(&self.scroll)
                        .back("返回", |_, _| {})
                        .items(items),
                )
                .child(
                    Header::new("网络")
                        .on_reload(|_, _| {})
                        .on_restore_defaults(|_, _| {}),
                )
        }
    }

    #[gpui_kit::test]
    async fn the_way_back_and_every_section_are_named(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(480.), px(400.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| {
                        cx.new(|_| Settings {
                            scroll: SmoothScroll::new(),
                        })
                    },
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let back = window.find("neo-settings-back");
            assert_eq!(back.role(), Some(Role::Button));
            assert_eq!(back.label(), Some("返回"));

            let shown = window.find("neo-settings-nav-appearance");
            assert_eq!(shown.role(), Some(Role::Tab));
            assert_eq!(shown.label(), Some("外观"));
            assert_eq!(shown.selected(), Some(true));
            assert_eq!(shown.description(), None);

            // Its dot says by colour alone what the description says.
            let unsaved = window.find("neo-settings-nav-network");
            assert_eq!(unsaved.selected(), Some(false));
            assert_eq!(
                unsaved.description(),
                Some(rust_i18n::t!("save_bar.unsaved").as_ref())
            );

            // The header's buttons, named by what they do.
            for (id, key) in [
                (
                    "neo-settings-reload-config",
                    "common.settings.reload_config",
                ),
                (
                    "neo-settings-restore-defaults",
                    "common.settings.restore_defaults",
                ),
            ] {
                let said = neo_i18n::text(key);
                assert_eq!(window.find(id).label(), Some(said.as_ref()), "{id}");
            }
        })
        .expect("window is open");
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod keys {
    use std::cell::RefCell;
    use std::rc::Rc;

    use gpui_kit::assets::IconName as Lucide;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, IntoElement, ParentElement, Render,
        SharedString, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{NavItem, Sidebar};
    use crate::SmoothScroll;

    /// A sidebar with three sections, the second shown, and what was pressed;
    /// drawn by the 0.1 `render_settings_sidebar` when `old`.
    struct Settings {
        scroll: SmoothScroll,
        shown: &'static str,
        pressed: Rc<RefCell<Vec<String>>>,
        old: bool,
    }

    impl Render for Settings {
        fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            if self.old {
                return div().h_full().child(self.old_sidebar(window, cx));
            }
            let items = ["general", "appearance", "network"]
                .map(|id| NavItem::new(id, Lucide::Settings, id).active(id == self.shown))
                .to_vec();
            let (back, chose) = (self.pressed.clone(), self.pressed.clone());
            let sidebar = Sidebar::new(&self.scroll)
                .back("返回", move |_, _| back.borrow_mut().push("back".into()))
                .items(items)
                .on_select(move |id: &SharedString, _, _| chose.borrow_mut().push(id.to_string()));
            div().h_full().child(sidebar)
        }
    }

    impl Settings {
        #[allow(deprecated)]
        fn old_sidebar(&self, window: &mut Window, cx: &mut Context<Self>) -> gpui_kit::Div {
            use super::{NeoSettingsNavItem, NeoSettingsSidebar, render_settings_sidebar};

            let items = ["general", "appearance", "network"]
                .map(|id| {
                    NeoSettingsNavItem::new(id, Lucide::Settings, id).active(id == self.shown)
                })
                .to_vec();
            let (back, chose) = (self.pressed.clone(), self.pressed.clone());
            let props = NeoSettingsSidebar::new(
                "返回",
                items,
                &self.scroll,
                move |_, _| back.borrow_mut().push("back".into()),
                move |id, _, _| chose.borrow_mut().push(id.into()),
            );
            render_settings_sidebar(props, window, cx)
        }
    }

    async fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Rc<RefCell<Vec<String>>>) {
        open_sidebar(false, cx).await
    }

    async fn open_sidebar(
        old: bool,
        cx: &mut TestAppContext,
    ) -> (AnyWindowHandle, Rc<RefCell<Vec<String>>>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let pressed = Rc::new(RefCell::new(Vec::new()));
        let log = pressed.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(480.), px(400.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, cx| {
                        cx.new(|_| Settings {
                            scroll: SmoothScroll::new(),
                            shown: "appearance",
                            pressed: log,
                            old,
                        })
                    },
                )
            })
            .await
            .expect("open test window");
        (window, pressed)
    }

    fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .expect("window is open");
        cx.run_until_parked();
    }

    fn focused(id: &'static str, window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            window.find(id).focused() == Some(true)
        })
        .expect("window is open")
    }

    #[gpui_kit::test]
    async fn the_keyboard_reaches_the_way_back_and_moves_through_the_sections(
        cx: &mut TestAppContext,
    ) {
        let (window, pressed) = open(cx).await;
        press("tab", window, cx);
        assert!(
            focused("neo-settings-back", window, cx),
            "Tab starts on the way back"
        );
        press("tab", window, cx);
        assert!(
            focused("neo-settings-nav-appearance", window, cx),
            "the list is entered on the section shown"
        );
        press("down", window, cx);
        assert!(focused("neo-settings-nav-network", window, cx));
        press("down", window, cx);
        assert!(
            focused("neo-settings-nav-general", window, cx),
            "round from the end"
        );
        press("end", window, cx);
        assert!(focused("neo-settings-nav-network", window, cx));
        assert!(pressed.borrow().is_empty(), "moving chooses nothing");
        press("enter", window, cx);
        press("home", window, cx);
        press("space", window, cx);
        assert_eq!(*pressed.borrow(), ["network", "general"]);
        // The list is one stop: Shift+Tab leaves it for the way back.
        press("shift-tab", window, cx);
        assert!(focused("neo-settings-back", window, cx));
        press("enter", window, cx);
        assert_eq!(pressed.borrow().last().map(String::as_str), Some("back"));
    }

    #[gpui_kit::test]
    async fn the_0_1_render_fn_draws_the_element_and_forwards_its_presses(cx: &mut TestAppContext) {
        let (window, pressed) = open_sidebar(true, cx).await;
        press("tab", window, cx);
        assert!(focused("neo-settings-back", window, cx));
        press("enter", window, cx);
        press("tab", window, cx);
        assert!(focused("neo-settings-nav-appearance", window, cx));
        press("down", window, cx);
        press("space", window, cx);
        assert_eq!(*pressed.borrow(), ["back", "network"]);
    }
}
