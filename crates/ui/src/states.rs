// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared list empty, load-error, inline refresh-error, and clear-filter
//! components (`src/components/states.tsx`), eliminating copy-pasted empty/error
//! placeholders across feature crates.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme as _, Icon, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, HEADING, TypeScale as _, radius_lg};
use rust_i18n::t;

use crate::{Button, localize_backend_error};

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Layout variant matching `StateVariant` in `src/components/states.tsx`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum StateVariant {
    /// Whole list, tab, or column; centered with `min-h-72` (`18rem`).
    #[default]
    Page,
    /// Popovers, pickers, and compact side lists; no minimum height.
    Inline,
}

fn render_icon_tile(icon: Icon, variant: StateVariant, cx: &App) -> Div {
    let theme = cx.theme();
    let (box_size, icon_size) = match variant {
        StateVariant::Page => (rems(2.5), rems(1.25)),
        StateVariant::Inline => (rems(2.0), rems(1.0)),
    };
    div()
        .size(box_size)
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(radius_lg(cx))
        .bg(theme.muted)
        .text_color(theme.muted_foreground)
        .when(variant == StateVariant::Inline, |d| d.mb_1())
        .child(icon.size(icon_size))
}

/// Shared empty-list placeholder (`EmptyState` in `src/components/states.tsx`).
#[derive(IntoElement)]
pub struct EmptyState {
    variant: StateVariant,
    icon: Option<Icon>,
    title: SharedString,
    description: Option<SharedString>,
    actions: Vec<AnyElement>,
    style: StyleRefinement,
}

impl EmptyState {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            variant: StateVariant::Page,
            icon: None,
            title: title.into(),
            description: None,
            actions: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn inline(mut self) -> Self {
        self.variant = StateVariant::Inline;
        self
    }

    /// A page's state or a panel's ([`StateVariant`]).
    pub fn variant(mut self, variant: StateVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The same as [`Self::variant`].
    #[deprecated(since = "0.2.0", note = "use `variant`")]
    pub fn with_variant(self, variant: StateVariant) -> Self {
        self.variant(variant)
    }

    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        let s: SharedString = description.into();
        if !s.as_ref().trim().is_empty() {
            self.description = Some(s);
        }
        self
    }

    pub fn description_opt(self, description: Option<impl Into<SharedString>>) -> Self {
        match description {
            Some(d) => self.description(d),
            None => self,
        }
    }

    /// Appends an action button below the text (e.g. [`ClearFiltersButton`] or a create/import [`Button`]).
    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl Styled for EmptyState {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for EmptyState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let variant = self.variant;

        let header = v_flex()
            .items_center()
            .text_center()
            .gap(if variant == StateVariant::Inline {
                rems(0.375)
            } else {
                rems(0.5)
            })
            .max_w(rems(26.))
            .when_some(self.icon, |d, ic| d.child(render_icon_tile(ic, variant, cx)))
            .child(
                div()
                    .text_size(if variant == StateVariant::Inline {
                        BODY
                    } else {
                        HEADING
                    })
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.foreground)
                    .child(self.title),
            )
            .when_some(self.description, |d, desc| {
                d.child(
                    div()
                        .map(|el| {
                            if variant == StateVariant::Inline {
                                el.text_caption()
                            } else {
                                el.text_size(BODY)
                            }
                        })
                        .text_color(theme.muted_foreground)
                        .child(desc),
                )
            });

        let mut root = v_flex()
            .items_center()
            .justify_center()
            .map(|d| match variant {
                StateVariant::Page => d.w_full().h_full().min_h(rems(18.)).p_6().gap_4(),
                StateVariant::Inline => d.w_full().flex_none().px_4().py_6().gap_3(),
            })
            .child(header)
            .when(!self.actions.is_empty(), |d| {
                d.child(
                    h_flex()
                        .flex_wrap()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .children(self.actions),
                )
            });

        root.style().refine(&self.style);
        root
    }
}

/// Standard outline small button for clearing filters or search text (`ClearFiltersButton` in `states.tsx`).
#[derive(IntoElement)]
pub struct ClearFiltersButton {
    id: ElementId,
    search_only: bool,
    label: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl ClearFiltersButton {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            search_only: false,
            label: None,
            on_click: None,
        }
    }

    /// `true`: `"清除搜索" / "Clear Search"` (`SearchX` icon);
    /// `false` (default): `"清除筛选" / "Clear Filters"` (`FunnelX` icon).
    pub fn search_only(mut self, search_only: bool) -> Self {
        self.search_only = search_only;
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl RenderOnce for ClearFiltersButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let icon = if self.search_only {
            IconName::SearchX
        } else {
            IconName::FunnelX
        };
        let label = self.label.unwrap_or_else(|| {
            if self.search_only {
                SharedString::from(t!("states.clear_search").into_owned())
            } else {
                SharedString::from(t!("states.clear_filters").into_owned())
            }
        });
        let mut btn = Button::new(self.id).outline().small().icon(icon).label(label);
        if let Some(cb) = self.on_click {
            btn = btn.on_click(move |ev, w, cx| cb(ev, w, cx));
        }
        btn
    }
}

/// Shared first-load failure state (`LoadErrorState` in `src/components/states.tsx`).
///
/// A screen reader hears it as an alert: its title, then its detail.
#[derive(IntoElement)]
pub struct ErrorState {
    id: Option<ElementId>,
    variant: StateVariant,
    title: SharedString,
    detail: Option<SharedString>,
    retrying: bool,
    retry: Option<(ElementId, ClickHandler)>,
    actions: Vec<AnyElement>,
    style: StyleRefinement,
}

/// Type alias matching the exact Web component name in `src/components/states.tsx`.
#[deprecated(since = "0.2.0", note = "use `ErrorState`")]
pub type LoadErrorState = ErrorState;

impl ErrorState {
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            variant: StateVariant::Page,
            title: title.into(),
            detail: None,
            retrying: false,
            retry: None,
            actions: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    pub fn inline(mut self) -> Self {
        self.variant = StateVariant::Inline;
        self
    }

    /// Its element id, the alert's; without one it is made from the title.
    /// Two error states with the same title side by side need one each.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// A page's state or a panel's ([`StateVariant`]).
    pub fn variant(mut self, variant: StateVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The same as [`Self::variant`].
    #[deprecated(since = "0.2.0", note = "use `variant`")]
    pub fn with_variant(self, variant: StateVariant) -> Self {
        self.variant(variant)
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        let raw: SharedString = detail.into();
        let cleaned = localize_backend_error(raw.as_ref());
        if !cleaned.is_empty() {
            self.detail = Some(cleaned);
        }
        self
    }

    pub fn detail_opt(self, detail: Option<impl Into<SharedString>>) -> Self {
        match detail {
            Some(d) => self.detail(d),
            None => self,
        }
    }

    pub fn retrying(mut self, retrying: bool) -> Self {
        self.retrying = retrying;
        self
    }

    pub fn on_retry(
        mut self,
        id: impl Into<ElementId>,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.retry = Some((id.into(), Rc::new(handler)));
        self
    }

    pub fn action(mut self, action: impl IntoElement) -> Self {
        self.actions.push(action.into_any_element());
        self
    }
}

impl Styled for ErrorState {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ErrorState {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let variant = self.variant;
        let id = self
            .id
            .unwrap_or_else(|| ElementId::from(format!("error-state:{}", self.title)));
        let (said, detail_said) = (self.title.clone(), self.detail.clone());

        let header = v_flex()
            .items_center()
            .text_center()
            .gap(if variant == StateVariant::Inline {
                rems(0.375)
            } else {
                rems(0.5)
            })
            .max_w(rems(30.))
            .child(render_icon_tile(
                Icon::new(IconName::TriangleAlert),
                variant,
                cx,
            ))
            .child(
                div()
                    .text_size(if variant == StateVariant::Inline {
                        BODY
                    } else {
                        HEADING
                    })
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.foreground)
                    .child(self.title),
            )
            .when_some(self.detail, |d, msg| {
                d.child(
                    div()
                        .map(|el| {
                            if variant == StateVariant::Inline {
                                el.text_caption()
                            } else {
                                el.text_size(BODY)
                            }
                        })
                        .text_color(theme.muted_foreground)
                        .child(msg),
                )
            });

        let retry_btn = self.retry.map(|(id, cb)| {
            Button::new(id)
                .outline()
                .small()
                .icon(IconName::RefreshCw)
                .label(SharedString::from(t!("states.retry").into_owned()))
                .loading(self.retrying)
                .on_click(move |ev, w, cx| cb(ev, w, cx))
                .into_any_element()
        });

        let has_buttons = retry_btn.is_some() || !self.actions.is_empty();

        let mut root = v_flex()
            .id(id)
            // What went wrong, said as an alert: its title, then its detail.
            .role(Role::Alert)
            .aria_label(said)
            .when_some(detail_said, |root, detail| root.aria_description(detail))
            .test_support()
            .items_center()
            .justify_center()
            .map(|d| match variant {
                StateVariant::Page => d.w_full().h_full().min_h(rems(18.)).p_6().gap_4(),
                StateVariant::Inline => d.w_full().flex_none().px_4().py_6().gap_3(),
            })
            .child(header)
            .when(has_buttons, |d| {
                d.child(
                    h_flex()
                        .flex_wrap()
                        .items_center()
                        .justify_center()
                        .gap_2()
                        .children(retry_btn)
                        .children(self.actions),
                )
            });

        root.style().refine(&self.style);
        root
    }
}

/// Inline destructive alert shown above preserved rows when a refresh fails
/// (`InlineErrorAlert` in `src/components/states.tsx`).
#[derive(IntoElement)]
pub struct InlineErrorAlert {
    id: ElementId,
    title: Option<SharedString>,
    detail: Option<SharedString>,
    stacked: bool,
    retrying: bool,
    on_retry: Option<ClickHandler>,
    on_dismiss: Option<ClickHandler>,
    style: StyleRefinement,
}

impl InlineErrorAlert {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            title: None,
            detail: None,
            stacked: false,
            retrying: false,
            on_retry: None,
            on_dismiss: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn detail(mut self, detail: impl Into<SharedString>) -> Self {
        let raw: SharedString = detail.into();
        let cleaned = localize_backend_error(raw.as_ref());
        if !cleaned.is_empty() {
            self.detail = Some(cleaned);
        }
        self
    }

    pub fn detail_opt(self, detail: Option<impl Into<SharedString>>) -> Self {
        match detail {
            Some(d) => self.detail(d),
            None => self,
        }
    }

    /// Put Retry below the message instead of in the corner (for narrow sidebars).
    pub fn stacked(mut self, stacked: bool) -> Self {
        self.stacked = stacked;
        self
    }

    pub fn retrying(mut self, retrying: bool) -> Self {
        self.retrying = retrying;
        self
    }

    pub fn on_retry(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_retry = Some(Rc::new(handler));
        self
    }

    pub fn on_dismiss(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_dismiss = Some(Rc::new(handler));
        self
    }
}

impl Styled for InlineErrorAlert {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for InlineErrorAlert {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let dark = theme.is_dark();
        let danger = theme.danger;
        let fill = danger.opacity(if dark { 0.12 } else { 0.07 });
        let edge = danger.opacity(if dark { 0.35 } else { 0.28 });

        let title = self
            .title
            .unwrap_or_else(|| SharedString::from(t!("states.refresh_failed").into_owned()));

        let retry_id = ElementId::from((self.id.clone(), "retry"));
        let dismiss_id = ElementId::from((self.id.clone(), "dismiss"));

        let retry_btn = self.on_retry.map(|cb| {
            Button::new(retry_id)
                .outline()
                .small()
                .icon(IconName::RefreshCw)
                .label(SharedString::from(t!("states.retry").into_owned()))
                .loading(self.retrying)
                .on_click(move |ev, w, cx| cb(ev, w, cx))
        });

        let dismiss_btn = self.on_dismiss.map(|cb| {
            let dismiss_txt = SharedString::from(t!("states.dismiss").into_owned());
            Button::new(dismiss_id)
                .ghost()
                .xsmall()
                .icon(IconName::X)
                .tooltip(dismiss_txt)
                .on_click(move |ev, w, cx| cb(ev, w, cx))
        });

        let (corner_retry, stacked_retry) = if self.stacked {
            (None, retry_btn)
        } else {
            (retry_btn, None)
        };

        let said = title.clone();
        let detail_said = self.detail.clone();
        let mut text_col = v_flex()
            .flex_1()
            .min_w_0()
            .gap_1()
            .child(
                div()
                    .text_size(BODY)
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(danger)
                    .child(title),
            )
            .when_some(self.detail, |d, msg| {
                d.child(div().text_caption().text_color(theme.foreground.opacity(0.85)).child(msg))
            });

        let corner_actions = if self.stacked {
            dismiss_btn.map(|b| h_flex().flex_shrink_0().items_center().child(b))
        } else if corner_retry.is_some() || dismiss_btn.is_some() {
            Some(
                h_flex()
                    .flex_shrink_0()
                    .items_center()
                    .gap_1()
                    .children(corner_retry)
                    .children(dismiss_btn),
            )
        } else {
            None
        };

        if let Some(r_btn) = stacked_retry {
            text_col = text_col.child(div().pt_1().child(r_btn));
        }

        let mut root = h_flex()
            .id(self.id)
            // What went wrong, said as an alert: its title, then its detail.
            .role(Role::Alert)
            .aria_label(said)
            .when_some(detail_said, |root, detail| root.aria_description(detail))
            .test_support()
            .w_full()
            .items_start()
            .gap_2p5()
            .px_3()
            .py_2p5()
            .rounded(radius_lg(cx))
            .border_1()
            .border_color(edge)
            .bg(fill)
            .child(
                Icon::new(IconName::CircleAlert)
                    .size_4()
                    .flex_shrink_0()
                    .mt(rems(0.125))
                    .text_color(danger),
            )
            .child(text_col)
            .children(corner_actions);

        root.style().refine(&self.style);
        root
    }
}

#[cfg(test)]
mod names {
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, ParentElement, Render, Role, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{ErrorState, InlineErrorAlert};

    struct Alerts;

    struct LoadErrors;

    impl Render for LoadErrors {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(480.))
                .child(ErrorState::new("加载失败").detail("连接被目标服务器拒绝"))
                .child(ErrorState::new("加载失败").id("side").inline())
        }
    }

    impl Render for Alerts {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(480.)).child(
                InlineErrorAlert::new("refresh")
                    .title("刷新失败")
                    .detail("连接被目标服务器拒绝")
                    .on_dismiss(|_, _, _| {}),
            )
        }
    }

    #[gpui_kit::test]
    async fn an_inline_error_is_an_alert_with_its_title_and_detail(cx: &mut TestAppContext) {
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
                            size(px(640.), px(200.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Alerts),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let alert = window.find("refresh");
            assert_eq!(alert.role(), Some(Role::Alert));
            assert_eq!(alert.label(), Some("刷新失败"));
            assert!(alert.description().is_some_and(|said| !said.is_empty()));
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn a_load_error_is_an_alert_with_its_title_and_detail(cx: &mut TestAppContext) {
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
                            size(px(640.), px(800.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| LoadErrors),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let alerts = window.find_all_by_role(Role::Alert);
            assert_eq!(alerts.len(), 2, "each error state is an alert");
            let first = window.find("error-state:加载失败");
            assert_eq!(first.label(), Some("加载失败"));
            assert!(first.description().is_some_and(|said| !said.is_empty()));
            let side = window.find("side");
            assert_eq!(side.role(), Some(Role::Alert));
            assert_eq!(side.label(), Some("加载失败"));
            assert_eq!(side.description(), None);
        })
        .expect("window is open");
    }
}

#[cfg(test)]
mod variants {
    use super::{EmptyState, ErrorState, StateVariant};

    #[::core::prelude::v1::test]
    #[allow(deprecated)]
    fn variant_and_the_0_1_with_variant_set_the_same() {
        assert_eq!(
            EmptyState::new("没有内容")
                .variant(StateVariant::Inline)
                .variant,
            StateVariant::Inline
        );
        assert_eq!(
            EmptyState::new("没有内容")
                .with_variant(StateVariant::Inline)
                .variant,
            StateVariant::Inline
        );
        assert_eq!(
            ErrorState::new("加载失败")
                .variant(StateVariant::Inline)
                .variant,
            StateVariant::Inline
        );
        let old: super::LoadErrorState =
            super::LoadErrorState::new("加载失败").with_variant(StateVariant::Inline);
        assert_eq!(old.variant, StateVariant::Inline);
    }
}
