// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The shape of what is still loading (`skeleton.tsx`): a line, a square for
//! a picture, a row, drawn in the muted fill where the real thing will be,
//! so that nothing jumps when it comes.
//!
//! A [`Skeleton`] is one shape, sized and rounded like what it stands for;
//! it pulses gently, the kit's own pulse, and stands still when motion is
//! reduced or off. A screen reader passes the shapes by; the
//! [`SkeletonGroup`] that holds them tells it, once, that this part is
//! loading.

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::skeleton::Skeleton as KitSkeleton;
use gpui_kit::component::v_flex;
use gpui_kit::*;

use crate::ui_text;

/// One shape: a full-width line of text's height until it is sized.
///
/// ```ignore
/// SkeletonGroup::new("recent-loading")
///     .gap_1p5()
///     .child(Skeleton::new().h_3p5().w_32())
///     .child(Skeleton::new().h_3().w_24())
/// ```
#[derive(IntoElement, Default)]
pub struct Skeleton {
    style: StyleRefinement,
}

impl Skeleton {
    pub fn new() -> Self {
        Self::default()
    }
}

impl Styled for Skeleton {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Skeleton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let mut shape = KitSkeleton::new();
        shape.style().refine(&self.style);
        shape
    }
}

/// The part of a page that is loading, made of [`Skeleton`]s: a column
/// unless styled otherwise, which a screen reader calls "Loading".
#[derive(IntoElement)]
pub struct SkeletonGroup {
    id: ElementId,
    said: Option<SharedString>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl SkeletonGroup {
    /// `id` names it among its neighbours: a screen reader gets to it there.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            said: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// What a screen reader says for it: "Loading" without this, or say
    /// what, such as "Loading instances".
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }
}

impl Styled for SkeletonGroup {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for SkeletonGroup {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for SkeletonGroup {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let said = self.said.unwrap_or_else(|| ui_text!("skeleton.loading"));
        let mut group = v_flex()
            .id(self.id)
            .test_support()
            .role(Role::ProgressIndicator)
            .aria_label(said)
            .children(self.children);
        group.style().refine(&self.style);
        group
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::base::TestSupportExt as _;
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, InteractiveElement, IntoElement,
        ParentElement, Render, Role, Styled, TestAppContext, Window, WindowBounds, WindowOptions,
        div, px, rems, size,
    };
    use neo_look::{Look, Motion};

    use super::{Skeleton, SkeletonGroup};
    use crate::ui_text;

    struct Loading;

    impl Render for Loading {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                // Each as wide as it is, not the whole column.
                .items_start()
                .gap_4()
                .child(
                    SkeletonGroup::new("recent")
                        .gap_1p5()
                        .child(
                            div()
                                .id("title-line")
                                .test_support()
                                .child(Skeleton::new().h(rems(0.875)).w(rems(8.))),
                        )
                        .child(Skeleton::new().h_3().w_24()),
                )
                .child(
                    SkeletonGroup::new("rows")
                        .accessibility_label("正在加载实例")
                        .flex_row()
                        .gap_2()
                        .child(Skeleton::new().size_12().rounded_full())
                        .child(Skeleton::new().h_11()),
                )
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
                    |_, cx| cx.new(|_| Loading),
                )
            })
            .await
            .expect("open test window");
        window
    }

    #[gpui_kit::test]
    async fn a_group_is_said_once_as_loading(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("en");
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let recent = window.find("recent");
            assert_eq!(recent.role(), Some(Role::ProgressIndicator));
            assert_eq!(recent.label(), Some(ui_text!("skeleton.loading").as_ref()));
            assert_eq!(window.find("rows").label(), Some("正在加载实例"));
        })
        .expect("window is open");
    }

    #[gpui_kit::test]
    async fn a_shape_keeps_the_size_it_is_given(cx: &mut TestAppContext) {
        let window = open(cx).await;
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let rem = window.rem_size();
            let line = window.find("title-line").bounds();
            assert!((line.size.width - rem * 8.).abs() < px(0.5), "{line:?}");
            assert!((line.size.height - rem * 0.875).abs() < px(0.5), "{line:?}");
            // Laid in a row, the group holds them side by side.
            let rows = window.find("rows").bounds();
            assert!((rows.size.height - rem * 3.).abs() < px(0.5), "{rows:?}");
        })
        .expect("window is open");
    }
}
