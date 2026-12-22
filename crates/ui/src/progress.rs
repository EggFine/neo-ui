// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! How far something has got (`progress.tsx`): a thin bar that fills.

use std::time::Duration;

use gpui_kit::base::{
    Progress as BaseProgress, ProgressIndicator, ProgressTrack, ReducedMotion, Transition,
    transition,
};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{Motion, SLOW, ease_out_quint};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum ProgressTone {
    #[default]
    Primary,
    Danger,
    Muted,
}

#[derive(IntoElement)]
pub struct Progress {
    id: ElementId,
    value: f32,
    loading: bool,
    tone: ProgressTone,
    /// What assistive technology calls it.
    said: Option<SharedString>,
    style: StyleRefinement,
}

impl Progress {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0.,
            loading: false,
            tone: ProgressTone::Primary,
            said: None,
            style: StyleRefinement::default(),
        }
    }

    /// The name a screen reader gives the bar, with how far it has got: what
    /// is under way, such as the name of the file going up. A bar has no text
    /// of its own to be named by.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// How far, out of a hundred. A value that is not a number (a division
    /// by zero upstream, say) counts as none of the way.
    pub fn value(mut self, value: f32) -> Self {
        self.value = if value.is_nan() {
            0.
        } else {
            value.clamp(0., 100.)
        };
        self
    }

    /// At work, with no saying how far: a piece of the bar runs along it.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Semantic danger fill (e.g. failed download/task).
    pub fn danger(mut self) -> Self {
        self.tone = ProgressTone::Danger;
        self
    }

    /// Semantic muted fill (e.g. cancelled task).
    pub fn muted(mut self) -> Self {
        self.tone = ProgressTone::Muted;
        self
    }
}

impl Styled for Progress {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for Progress {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        // The look's quiet shape, as a skeleton's: it reads on any surface.
        let track = theme.skeleton;
        let fill = match self.tone {
            ProgressTone::Primary => theme.primary,
            ProgressTone::Danger => theme.danger,
            ProgressTone::Muted => theme.muted_foreground.opacity(0.6),
        };
        let motion_pref = neo_look::motion(cx);
        let still = cx.reduce_motion() || motion_pref != Motion::Full;
        let fill_dur = if still { Duration::ZERO } else { SLOW };
        // The bar glides to where it should be instead of jumping there.
        let shown = transition(
            (self.id.clone(), "filled"),
            self.value,
            Transition::new(fill_dur)
                .ease(ease_out_quint)
                .reduced_motion(ReducedMotion::Finish),
            window,
            cx,
        );
        let indicator = ProgressIndicator::new().absolute().top_0().left_0().h_full().rounded_full().bg(fill);
        let mut bar = BaseProgress::new(self.id)
            .when_some(self.said, |bar, said| bar.accessibility_label(said))
            .value(self.value)
            .indeterminate(self.loading)
            .relative()
            .w_full()
            .h(rems(0.375))
            .flex_shrink_0()
            .overflow_hidden()
            .rounded_full()
            .child(ProgressTrack::new().absolute().size_full().rounded_full().bg(track))
            .child(if !self.loading {
                indicator.w(relative(shown / 100.)).into_any_element()
            } else if still {
                indicator.left(relative(0.325)).w(relative(0.35)).into_any_element()
            } else {
                indicator
                    .with_animation(
                        "running",
                        Animation::new(Duration::from_millis(1300)).repeat(),
                        |this, along| {
                            // It grows from the start, then lets go of it and
                            // runs off the end.
                            let from = ease_in_out(((along - 0.5) / 0.5).clamp(0., 1.));
                            let to = ease_in_out((along / 0.6).clamp(0., 1.));
                            this.left(relative(from)).w(relative((to - from).max(0.)))
                        },
                    )
                    .into_any_element()
            });
        bar.style().refine(&self.style);
        bar
    }
}

#[cfg(test)]
mod value {
    use super::Progress;

    #[::core::prelude::v1::test]
    fn a_value_that_is_not_a_number_is_none_of_the_way() {
        assert_eq!(Progress::new("p").value(f32::NAN).value, 0.);
        assert_eq!(Progress::new("p").value(f32::INFINITY).value, 100.);
        assert_eq!(Progress::new("p").value(-3.).value, 0.);
        assert_eq!(Progress::new("p").value(42.5).value, 42.5);
    }
}

#[cfg(test)]
mod names {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, ParentElement, Render, Role, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::Progress;

    struct Bars;

    impl Render for Bars {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .w(px(320.))
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    Progress::new("upload")
                        .accessibility_label("上传")
                        .value(40.),
                )
                .child(
                    Progress::new("prepare")
                        .accessibility_label("准备中")
                        .loading(true),
                )
                .child(Progress::new("bare").value(10.))
        }
    }

    #[gpui_kit::test]
    async fn a_bar_says_what_is_under_way_and_how_far(cx: &mut TestAppContext) {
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
                            size(px(480.), px(200.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Bars),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let upload = window.find("upload");
            assert_eq!(upload.role(), Some(Role::ProgressIndicator));
            assert_eq!(upload.label(), Some("上传"));
            assert_eq!(upload.numeric_value(), Some(40.));
            // At work with no saying how far: named, with no number.
            let prepare = window.find("prepare");
            assert_eq!(prepare.label(), Some("准备中"));
            assert_eq!(prepare.numeric_value(), None);
            assert_eq!(window.find("bare").label(), None);
        })
        .expect("window is open");
    }
}
