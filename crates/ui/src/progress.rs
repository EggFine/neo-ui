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
use gpui_kit::*;
use neo_look::{Motion, SLOW, ease_out_quint};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProgressTone {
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
    style: StyleRefinement,
}

impl Progress {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            value: 0.,
            loading: false,
            tone: ProgressTone::Primary,
            style: StyleRefinement::default(),
        }
    }

    /// How far, out of a hundred.
    pub fn value(mut self, value: f32) -> Self {
        self.value = value.clamp(0., 100.);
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
        let track = theme.muted;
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
