// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A sidebar that folds to a rail of icons and back, its width and its labels
//! easing over `BASE` (`180ms ease_out_quint`); with motion reduced or off it
//! is at once where it goes.
//!
//! The view keeps one [`SidebarFold`] and asks it every frame for the width
//! to draw ([`SidebarFold::sync`]); while [`SidebarFoldSample::is_animating`]
//! it requests the next frame. A fold reversed mid-way turns back from where
//! it is, and once settled it asks for nothing.

use std::time::{Duration, Instant};

use gpui_kit::{Rems, rems};
use neo_look::{BASE, Motion, ease_out_quint};

/// How the sidebar is to be drawn on this frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SidebarFoldSample {
    width_rems: f32,
    text_opacity: f32,
    renders_open: bool,
    is_animating: bool,
}

impl SidebarFoldSample {
    /// The width to draw, in rem.
    pub fn width_rems(&self) -> f32 {
        self.width_rems
    }

    pub fn width(&self) -> Rems {
        rems(self.width_rems)
    }

    /// How visible the labels are: `1` open, `0` folded.
    pub fn text_opacity(&self) -> f32 {
        self.text_opacity
    }

    /// Whether to lay the sidebar out open (labels and all) rather than as a
    /// rail: it stays open until it has nearly reached the rail's width.
    pub fn renders_open(&self) -> bool {
        self.renders_open
    }

    /// Whether the fold is still moving, so the next frame is needed.
    pub fn is_animating(&self) -> bool {
        self.is_animating
    }
}

/// The fold of one sidebar, between its open width and its rail.
#[derive(Clone, Debug)]
pub struct SidebarFold {
    open: f32,
    folded: f32,
    shown_folded: Option<bool>,
    from_rems: f32,
    to_rems: f32,
    from_opacity: f32,
    to_opacity: f32,
    started_at: Option<Instant>,
    duration: Duration,
}

impl SidebarFold {
    /// A sidebar `open` wide that folds to a rail `folded` wide.
    pub fn new(open: Rems, folded: Rems) -> Self {
        Self {
            open: open.0,
            folded: folded.0,
            shown_folded: None,
            from_rems: open.0,
            to_rems: open.0,
            from_opacity: 1.0,
            to_opacity: 1.0,
            started_at: None,
            duration: BASE,
        }
    }

    fn current_values(&self, now: Instant) -> (f32, f32, bool) {
        let Some(start) = self.started_at else {
            return (self.to_rems, self.to_opacity, false);
        };
        let elapsed = now.saturating_duration_since(start);
        if self.duration.is_zero() || elapsed >= self.duration {
            return (self.to_rems, self.to_opacity, false);
        }
        let raw = (elapsed.as_secs_f32() / self.duration.as_secs_f32()).clamp(0.0, 1.0);
        let eased = ease_out_quint(raw);
        let width = self.from_rems + (self.to_rems - self.from_rems) * eased;
        let opacity =
            (self.from_opacity + (self.to_opacity - self.from_opacity) * eased).clamp(0.0, 1.0);
        (width, opacity, true)
    }

    /// The sidebar for this frame, `folded` or not. The first call takes the
    /// state as it is, with no slide; a change after that eases to it under
    /// [`Motion::Full`] and jumps to it under [`Motion::Reduced`] and
    /// [`Motion::Off`], which also end a fold under way: no frame is drawn
    /// in between.
    pub fn sync(&mut self, folded: bool, now: Instant, motion: Motion) -> SidebarFoldSample {
        let target_rems = if folded { self.folded } else { self.open };
        let target_opacity = if folded { 0.0 } else { 1.0 };

        if self.shown_folded.is_none() {
            self.shown_folded = Some(folded);
            self.from_rems = target_rems;
            self.to_rems = target_rems;
            self.from_opacity = target_opacity;
            self.to_opacity = target_opacity;
            self.started_at = None;
            return SidebarFoldSample {
                width_rems: target_rems,
                text_opacity: target_opacity,
                renders_open: !folded,
                is_animating: false,
            };
        }

        if self.shown_folded != Some(folded) {
            let (current_width, current_opacity, _) = self.current_values(now);
            self.shown_folded = Some(folded);
            match motion {
                Motion::Full => {
                    let span = (self.open - self.folded).abs().max(0.001);
                    let part = ((target_rems - current_width).abs() / span).clamp(0.2, 1.0);
                    self.from_rems = current_width;
                    self.to_rems = target_rems;
                    self.from_opacity = current_opacity;
                    self.to_opacity = target_opacity;
                    self.duration = BASE.mul_f32(part);
                    self.started_at = Some(now);
                }
                Motion::Reduced | Motion::Off => {
                    self.from_rems = target_rems;
                    self.to_rems = target_rems;
                    self.from_opacity = target_opacity;
                    self.to_opacity = target_opacity;
                    self.started_at = None;
                }
            }
        } else if motion != Motion::Full && self.started_at.is_some() {
            self.from_rems = target_rems;
            self.to_rems = target_rems;
            self.from_opacity = target_opacity;
            self.to_opacity = target_opacity;
            self.started_at = None;
        }

        let (width_rems, text_opacity, is_animating) = self.current_values(now);
        if !is_animating && self.started_at.is_some() {
            self.started_at = None;
            self.from_rems = self.to_rems;
            self.from_opacity = self.to_opacity;
        }
        let renders_open = !folded || width_rems > self.folded + 0.75;

        SidebarFoldSample {
            width_rems,
            text_opacity,
            renders_open,
            is_animating,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const OPEN: Rems = Rems(16.);
    const RAIL: Rems = Rems(3.5);

    #[::core::prelude::v1::test]
    fn glides_reverses_mid_way_and_settles() {
        let t0 = Instant::now();
        let mut fold = SidebarFold::new(OPEN, RAIL);

        let first = fold.sync(false, t0, Motion::Full);
        assert_eq!(first.width_rems(), OPEN.0);
        assert!(!first.is_animating());

        assert!(fold.sync(true, t0, Motion::Full).is_animating());

        let mid = fold.sync(true, t0 + Duration::from_millis(60), Motion::Full);
        assert!(mid.is_animating());
        assert!(mid.width_rems() < OPEN.0 && mid.width_rems() > RAIL.0);

        let back = fold.sync(false, t0 + Duration::from_millis(60), Motion::Full);
        assert!(back.is_animating());
        assert!((back.width_rems() - mid.width_rems()).abs() < 0.001);

        let done = fold.sync(false, t0 + Duration::from_millis(300), Motion::Full);
        assert!(!done.is_animating());
        assert_eq!(done.width_rems(), OPEN.0);
        assert!(done.renders_open());
    }

    #[::core::prelude::v1::test]
    fn starts_where_it_is_and_jumps_without_motion() {
        let t0 = Instant::now();
        let mut fold = SidebarFold::new(OPEN, RAIL);
        let first = fold.sync(true, t0, Motion::Full);
        assert_eq!(first.width_rems(), RAIL.0);
        assert!(!first.renders_open());
        assert_eq!(first.text_opacity(), 0.0);

        let opened = fold.sync(false, t0, Motion::Off);
        assert!(!opened.is_animating());
        assert_eq!(opened.width_rems(), OPEN.0);
        assert_eq!(opened.text_opacity(), 1.0);
    }

    #[::core::prelude::v1::test]
    fn reduced_motion_jumps_to_the_end_and_draws_no_frame_between() {
        let t0 = Instant::now();
        let mut fold = SidebarFold::new(OPEN, RAIL);
        fold.sync(false, t0, Motion::Reduced);
        let folded = fold.sync(true, t0 + Duration::from_millis(1), Motion::Reduced);
        assert!(!folded.is_animating());
        assert_eq!(folded.width_rems(), RAIL.0);
        assert_eq!(folded.text_opacity(), 0.0);
        assert!(!folded.renders_open());

        // A fold under way when motion is reduced ends where it was going.
        let opening = fold.sync(false, t0 + Duration::from_millis(2), Motion::Full);
        assert!(opening.is_animating());
        let reduced = fold.sync(false, t0 + Duration::from_millis(3), Motion::Reduced);
        assert!(!reduced.is_animating());
        assert_eq!(reduced.width_rems(), OPEN.0);
        assert_eq!(reduced.text_opacity(), 1.0);
    }
}
