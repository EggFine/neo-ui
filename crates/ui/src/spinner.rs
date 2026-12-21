// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Something is loading or under way, for a while of unknown length
//! (`spinner.tsx`). A button at work turns by itself ([`crate::Button::loading`]);
//! this is for the rest: a row that says what it waits for, a part of a page
//! still loading, an icon's place while its task runs.
//!
//! The turning is the kit's spinner, which stands still when motion is
//! reduced or off. Beside a label it takes the label's colour and the
//! gap and size of text that go with its own size, the way the launcher's
//! loading rows always had them; a screen reader hears one "loading" (or the
//! label), as progress under way.

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::spinner::Spinner as KitSpinner;
use gpui_kit::component::{ActiveTheme as _, Sizable as _, Size as KitSize};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION};

use crate::ui_text;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Size {
    Xs,
    Sm,
    Default,
    Lg,
}

/// A spinner, alone or before a label.
#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    size: Size,
    color: Option<Hsla>,
    label: Option<SharedString>,
    said: Option<SharedString>,
    style: StyleRefinement,
}

impl Spinner {
    /// `id` names it among its neighbours: a screen reader gets to it there.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            size: Size::Default,
            color: None,
            label: None,
            said: None,
            style: StyleRefinement::default(),
        }
    }

    /// For a line of small text, such as a caption.
    pub fn xsmall(mut self) -> Self {
        self.size = Size::Xs;
        self
    }

    /// For a line of body text.
    pub fn small(mut self) -> Self {
        self.size = Size::Sm;
        self
    }

    /// For a part of a page loading by itself.
    pub fn large(mut self) -> Self {
        self.size = Size::Lg;
        self
    }

    /// The spinner's own colour. Without it, it takes the colour of the text
    /// around it, or its label's.
    pub fn color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }

    /// What it waits for, after it in quieter text, such as "Loading
    /// versions…". A screen reader says this too.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// What a screen reader says for it, when it has no label: "Loading"
    /// without this.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }
}

impl Styled for Spinner {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Spinner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let (size, gap, text) = match self.size {
            Size::Xs => (KitSize::XSmall, 0.375, CAPTION),
            Size::Sm => (KitSize::Small, 0.5, BODY),
            Size::Default => (KitSize::Medium, 0.5, BODY),
            Size::Lg => (KitSize::Large, 0.625, BODY),
        };
        let said = self
            .label
            .clone()
            .or(self.said)
            .unwrap_or_else(|| ui_text!("spinner.loading"));
        let spinner = KitSpinner::new()
            .with_size(size)
            .when_some(self.color, |spinner, color| spinner.color(color));

        let mut root = div()
            .id(self.id)
            .test_support()
            .role(Role::ProgressIndicator)
            .aria_label(said)
            .flex()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .child(spinner)
            .when_some(self.label, |row, label| {
                row.gap(rems(gap))
                    .text_size(text)
                    .text_color(cx.theme().muted_foreground)
                    .child(label)
            });
        root.style().refine(&self.style);
        root
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Role,
        Styled, TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::Spinner;
    use crate::ui_text;

    struct Spinners;

    impl Render for Spinners {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                // Each as wide as it is, not the whole column.
                .items_start()
                .gap_2()
                .child(Spinner::new("alone"))
                .child(Spinner::new("named").accessibility_label("正在检查更新"))
                .child(Spinner::new("labelled").small().label("正在加载版本…"))
                .child(Spinner::new("caption").xsmall().label("正在排队"))
        }
    }

    async fn open(cx: &mut TestAppContext) -> AnyWindowHandle {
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
                            size(px(400.), px(300.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Spinners),
                )
            })
            .await
            .expect("open test window");
        window
    }

    #[gpui_kit::test]
    async fn a_spinner_is_progress_named_by_its_label_or_as_loading(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let loading = ui_text!("spinner.loading");
            let alone = window.find("alone");
            assert_eq!(alone.role(), Some(Role::ProgressIndicator));
            assert_eq!(alone.label(), Some(loading.as_ref()));
            assert_eq!(window.find("named").label(), Some("正在检查更新"));
            assert_eq!(window.find("labelled").label(), Some("正在加载版本…"));
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn a_label_follows_the_spinner_in_text_that_fits_its_size(cx: &mut TestAppContext) {
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let rem = window.rem_size();
            let alone = window.find("alone").bounds();
            // A spinner alone is only as wide as it is tall.
            assert!(
                (alone.size.width - alone.size.height).abs() < px(0.5),
                "{alone:?}"
            );
            assert!((alone.size.width - rem).abs() < px(0.5));
            let labelled = window.find("labelled").bounds();
            assert!(
                labelled.size.width > rem * 4.,
                "the label is beside it: {labelled:?}"
            );
            let caption = window.find("caption").bounds();
            assert!(
                caption.size.height < labelled.size.height,
                "{caption:?} {labelled:?}"
            );
        })
        .expect("window is open");
    }
}
