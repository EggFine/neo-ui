// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared Neo Settings navigation chrome (`render_settings_sidebar` and
//! `render_settings_header`), matching NCL's `SettingsSidebar` and
//! `SettingsPage` sticky header pixel-for-pixel.

use std::rc::Rc;

use gpui_kit::assets::IconName as Lucide;
use gpui_kit::base::input::InputState;
use gpui_kit::base::{Transition, transition};
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, StyledExt as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{
    FAST, HEADING, Motion, chrome_hover, ease_out_quint, mix, motion, radius_lg,
};

use crate::{Button, Input, SmoothScroll, SmoothScrollExt as _};

/// Default width of the expanded Settings navigation sidebar (`16rem`),
/// matching NCL's `SIDEBAR`.
pub const NEO_SETTINGS_SIDEBAR_WIDTH: Rems = Rems(16.);

/// Zero-argument UI action callback for Settings chrome buttons.
pub type NeoClickCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Selection callback invoked when a Settings sidebar navigation item is clicked.
pub type NeoNavSelectCallback = Rc<dyn Fn(&str, &mut Window, &mut App)>;

/// Localized placeholder text (`common.settings.search_placeholder`) for the
/// optional sidebar search input.
pub fn settings_search_placeholder() -> SharedString {
    neo_i18n::text("common.settings.search_placeholder")
}

/// One navigation entry rendered in [`render_settings_sidebar`].
#[derive(Clone, Debug)]
pub struct NeoSettingsNavItem {
    pub id: SharedString,
    pub icon: Lucide,
    pub label: SharedString,
    pub active: bool,
    pub dirty: bool,
}

impl NeoSettingsNavItem {
    pub fn new(
        id: impl Into<SharedString>,
        icon: Lucide,
        label: impl Into<SharedString>,
    ) -> Self {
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

/// Configuration for [`render_settings_sidebar`].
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

impl<'a> NeoSettingsSidebar<'a> {
    pub fn new(
        back_label: impl Into<SharedString>,
        items: Vec<NeoSettingsNavItem>,
        scroll: &'a SmoothScroll,
        on_back: impl Fn(&mut Window, &mut App) + 'static,
        on_select: impl Fn(&str, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            width: NEO_SETTINGS_SIDEBAR_WIDTH,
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

/// Shared chrome navigation row with smooth `120ms ease_out_quint` hover fill
/// and text transition (0 idle frames at rest), matching NCL's `chrome_row`.
pub fn neo_chrome_row(
    id: impl Into<ElementId>,
    active: bool,
    window: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    let id = id.into();
    let hovered = window.use_keyed_state((id.clone(), "neo-chrome-hover"), cx, |_, _| false);
    let is_hovered = *hovered.read(cx);
    let target = if is_hovered { 1.0_f32 } else { 0.0_f32 };
    let hover_t = if motion(cx) == Motion::Full {
        transition(
            (id.clone(), "neo-chrome-hover-t"),
            target,
            Transition::new(FAST).ease(ease_out_quint),
            window,
            cx,
        )
        .clamp(0.0, 1.0)
    } else {
        target
    };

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
    styled.on_hover(move |over: &bool, _, cx| {
        if *hovered.read(cx) != *over {
            hovered.update(cx, |s, cx| {
                *s = *over;
                cx.notify();
            });
        }
    })
}

/// Renders NCL's Settings left sidebar:
/// - Top `← <back_label>` button with **NO horizontal divider line underneath**
/// - Optional cleanable search `Input` (`common.settings.search_placeholder`)
/// - Crisp navigation rows inside `SmoothScroll` (exact NCL height, padding,
///   radius, active accent tint, and `120ms` hover transitions)
pub fn render_settings_sidebar(
    props: NeoSettingsSidebar<'_>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let theme = cx.theme();
    let (primary, muted, warning, sidebar_fg) = (
        theme.primary,
        theme.muted_foreground,
        theme.warning,
        theme.sidebar_foreground,
    );
    let text_opacity = props.text_opacity;

    let on_back = props.on_back;
    let back_row = neo_chrome_row("neo-settings-back", false, window, cx)
        .mt(rems(0.125))
        .h(rems(2.125))
        .gap(rems(0.625))
        .px(rems(0.5625))
        .child(Icon::new(Lucide::ArrowLeft).size(rems(1.125)).text_color(muted))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .opacity(text_opacity)
                .truncate()
                .child(props.back_label),
        )
        .on_click(move |_, window, cx| on_back(window, cx));

    let body: AnyElement = match props.body_override {
        Some(custom) => custom,
        None => {
            let on_select = props.on_select;
            let mut rows = Vec::with_capacity(props.items.len());
            for item in props.items {
                let item_id = item.id.clone();
                let select_cb = on_select.clone();
                let elem_id = ElementId::Name(format!("neo-settings-nav-{}", item.id).into());
                let row = neo_chrome_row(elem_id, item.active, window, cx)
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
                    .on_click(move |_, window, cx| select_cb(item_id.as_ref(), window, cx));
                rows.push(row);
            }
            v_flex().gap(px(1.)).children(rows).into_any_element()
        }
    };

    v_flex()
        .w(props.width)
        .h_full()
        .flex_shrink_0()
        .px_2()
        .pb_2()
        .gap_2()
        .text_color(sidebar_fg)
        .child(back_row)
        .when_some(props.search_input, |d, input_state| {
            d.child(
                div().opacity(text_opacity).child(
                    Input::new(input_state)
                        .small()
                        .cleanable(true)
                        .prefix(Icon::new(Lucide::Search).xsmall().text_color(muted)),
                ),
            )
        })
        .child(
            div()
                .id("neo-settings-sidebar-scroll")
                .flex_1()
                .min_h_0()
                .smooth_y_scrollbar_with(props.scroll)
                .child(body),
        )
}

/// Configuration for [`render_settings_header`].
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

/// Renders NCL's sticky Settings page header bar: bold heading aligned to the
/// `48rem` content column on the left + optional `重新读取配置` / `恢复默认设置`
/// ghost buttons on the right.
pub fn render_settings_header(props: NeoSettingsHeader, cx: &App) -> Div {
    let theme = cx.theme();
    let (edge, fg, primary, danger) = (
        theme.border,
        theme.foreground,
        theme.primary,
        theme.danger,
    );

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

    div()
        .h(rems(3.))
        .flex_shrink_0()
        .border_b_1()
        .border_color(edge)
        .when_some(props.background, |d, bg| d.bg(bg))
        .child(
            div().mx_auto().w_full().max_w(rems(48.)).px_6().h_full().child(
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
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn settings_chrome_i18n_strings_and_nav_items_resolve_cleanly() {
        let _guard = crate::TEST_LOCALE_LOCK
            .lock()
            .unwrap_or_else(|p| p.into_inner());

        neo_i18n::set_locale("zh-CN");
        assert_eq!(settings_search_placeholder(), "搜索设置");

        neo_i18n::set_locale("en");
        assert_eq!(settings_search_placeholder(), "Search settings");

        let item = NeoSettingsNavItem::new("appearance", Lucide::Palette, "外观")
            .active(true)
            .dirty(true);
        assert_eq!(item.id, "appearance");
        assert!(item.active);
        assert!(item.dirty);
    }
}
