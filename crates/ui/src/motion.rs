// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared motion primitives (`src/lib/motion.tsx`):
//! - Premultiplied-alpha [`SmoothColor`] & [`transition_color`] so hover/active/selected
//!   transitions never flash dark grey or spin around the HSL hue wheel when fading
//!   from `transparent` (`Hsla { a: 0.0, .. }`) to a themed surface color.
//! - [`MotionStage`]: directional view/tab entrance container (`fade` + `6..10px`
//!   horizontal or vertical travel over `BASE = 180ms ease_out_quint`, rapid key-change
//!   guard `< 250ms`, fade-only on `Motion::Reduced`, instant on `Motion::Off`, and
//!   strictly `0` idle frames once settled).
//!
//! The shell's other motion is here too: [`OverlayPhase`] and
//! [`OverlayMotion`] for an overlay that eases in and out, [`SidebarFold`]
//! for a sidebar that folds to a rail of icons, and the kit's
//! [`TransitionId`] and [`Interpolate`] that a transition of one's own is
//! keyed by and eases.

pub use crate::overlay_motion::{OverlayMotion, OverlayPhase};
pub use crate::sidebar_fold::{SidebarFold, SidebarFoldSample};
pub use gpui_kit::base::{Interpolate, TransitionId};

use std::time::{Duration, Instant};

use gpui_kit::base::{ReducedMotion, Transition, transition};
use gpui_kit::*;
use neo_look::{BASE, Motion, ease_out_quint};

/// Rapid key-change window (`RAPID_KEY_CHANGE_MS` in `src/lib/motion.tsx`):
/// key switches closer together than 250ms do not restart from `opacity: 0`.
pub const RAPID_KEY_CHANGE_WINDOW: Duration = Duration::from_millis(250);

/// Default travel distance for tab stages (`TAB_STAGE_MOTION.distance = 10`).
pub const TAB_STAGE_DISTANCE: Pixels = px(10.);

/// Premultiplied sRGB wrapper implementing [`Interpolate`] so fading to/from
/// transparent colors (`a == 0`) preserves target chromaticity without muddy flashes.
#[derive(Clone, Copy, Debug)]
pub struct SmoothColor {
    pr: f32,
    pg: f32,
    pb: f32,
    a: f32,
}

impl SmoothColor {
    pub fn from_hsla(color: Hsla) -> Self {
        let rgba = Rgba::from(color);
        let a = rgba.a.clamp(0.0, 1.0);
        Self {
            pr: rgba.r * a,
            pg: rgba.g * a,
            pb: rgba.b * a,
            a,
        }
    }

    pub fn to_hsla(self) -> Hsla {
        let a = self.a.clamp(0.0, 1.0);
        if a <= 1e-4 {
            return gpui_kit::transparent_black();
        }
        Rgba {
            r: (self.pr / a).clamp(0.0, 1.0),
            g: (self.pg / a).clamp(0.0, 1.0),
            b: (self.pb / a).clamp(0.0, 1.0),
            a,
        }
        .into()
    }
}

impl PartialEq for SmoothColor {
    fn eq(&self, other: &Self) -> bool {
        (self.pr - other.pr).abs() < 1e-4
            && (self.pg - other.pg).abs() < 1e-4
            && (self.pb - other.pb).abs() < 1e-4
            && (self.a - other.a).abs() < 1e-4
    }
}

impl Interpolate for SmoothColor {
    fn interpolate(&self, target: &Self, progress: f32) -> Self {
        let t = progress.clamp(0.0, 1.0);
        Self {
            pr: self.pr + (target.pr - self.pr) * t,
            pg: self.pg + (target.pg - self.pg) * t,
            pb: self.pb + (target.pb - self.pb) * t,
            a: self.a + (target.a - self.a) * t,
        }
    }
}

/// Smoothly transitions an [`Hsla`] color in premultiplied sRGB space over `duration`
/// with `ease_out_quint`, honoring `neo_look::motion(cx)` (`Motion::Reduced` and
/// `Motion::Off` adopt `target` immediately with `0` animation frames).
pub fn transition_color(
    id: impl Into<TransitionId>,
    target: Hsla,
    duration: Duration,
    window: &mut Window,
    cx: &mut App,
) -> Hsla {
    let effective = match neo_look::motion(cx) {
        Motion::Full => duration,
        Motion::Reduced | Motion::Off => Duration::ZERO,
    };
    transition(
        id,
        SmoothColor::from_hsla(target),
        Transition::new(effective)
            .ease(ease_out_quint)
            .reduced_motion(ReducedMotion::Finish),
        window,
        cx,
    )
    .to_hsla()
}

/// Travel axis for [`MotionStage`], matching `MotionStageProps["direction"]` in `src/lib/motion.tsx`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MotionDirection {
    #[default]
    Vertical,
    Horizontal,
    Fade,
}

#[derive(Clone)]
struct StageState {
    rendered_key: Option<SharedString>,
    previous_order: Option<isize>,
    last_key_change_at: Option<Instant>,
    anim_started_at: Option<Instant>,
    anim_duration: Duration,
    from_offset: Point<Pixels>,
    fade_enabled: bool,
}

impl Default for StageState {
    fn default() -> Self {
        Self {
            rendered_key: None,
            previous_order: None,
            last_key_change_at: None,
            anim_started_at: None,
            anim_duration: BASE,
            from_offset: Point::default(),
            fade_enabled: false,
        }
    }
}

struct StageStep<'a> {
    transition_key: &'a SharedString,
    direction: MotionDirection,
    distance: Pixels,
    duration: Duration,
    order: Option<isize>,
    animate_on_mount: bool,
    motion_mode: Motion,
    now: Instant,
}

impl StageState {
    fn step(&mut self, input: StageStep<'_>) -> (f32, Point<Pixels>, bool) {
        let StageStep {
            transition_key,
            direction,
            distance,
            duration,
            order,
            animate_on_mount,
            motion_mode,
            now,
        } = input;
        let is_mount = self.rendered_key.is_none();
        let key_changed = self.rendered_key.as_ref() != Some(transition_key);

        if key_changed {
            let prev_order = self.previous_order;
            self.rendered_key = Some(transition_key.clone());
            self.previous_order = order;

            let rapid = !is_mount
                && self
                    .last_key_change_at
                    .is_some_and(|at| now.saturating_duration_since(at) < RAPID_KEY_CHANGE_WINDOW);

            // Do not stamp `last_key_change_at` on a silent initial mount so the
            // user's very first real switch after page load still animates cleanly.
            if !is_mount || animate_on_mount {
                self.last_key_change_at = Some(now);
            }

            let should_start = (!is_mount || animate_on_mount)
                && !rapid
                && motion_mode != Motion::Off
                && !duration.is_zero();

            if should_start {
                let (dx, dy) = if motion_mode == Motion::Reduced {
                    (0.0, 0.0)
                } else {
                    compute_stage_offset(direction, f32::from(distance), prev_order, order, is_mount)
                };
                self.anim_started_at = Some(now);
                self.anim_duration = duration;
                self.from_offset = point(px(dx), px(dy));
                self.fade_enabled = true;
            } else {
                // Rapid switch (< 250ms), silent mount, Motion::Off, or zero duration:
                // clear any in-flight animation so we never carry a stale wrong-direction
                // offset or dim opacity onto the new view.
                self.anim_started_at = None;
                self.fade_enabled = false;
                self.from_offset = Point::default();
            }
        } else if motion_mode == Motion::Off {
            self.anim_started_at = None;
            self.fade_enabled = false;
            self.from_offset = Point::default();
        }

        if let Some(started) = self.anim_started_at {
            let elapsed = now.saturating_duration_since(started);
            if elapsed >= self.anim_duration || self.anim_duration.is_zero() {
                self.anim_started_at = None;
                self.fade_enabled = false;
                self.from_offset = Point::default();
                (1.0f32, Point::default(), false)
            } else {
                let raw_t = (elapsed.as_secs_f32() / self.anim_duration.as_secs_f32())
                    .clamp(0.0, 1.0);
                let eased = ease_out_quint(raw_t);
                let rem = 1.0 - eased;
                let off = if motion_mode == Motion::Reduced {
                    Point::default()
                } else {
                    point(self.from_offset.x * rem, self.from_offset.y * rem)
                };
                let alpha = if self.fade_enabled { eased } else { 1.0 };
                (alpha, off, true)
            }
        } else {
            (1.0f32, Point::default(), false)
        }
    }
}

/// Pure helper computing `(dx, dy)` entrance start offset for [`MotionStage`],
/// matching `src/lib/motion.tsx:284-296`.
pub(crate) fn compute_stage_offset(
    direction: MotionDirection,
    distance: f32,
    previous_order: Option<isize>,
    next_order: Option<isize>,
    is_mount: bool,
) -> (f32, f32) {
    let dist = distance.max(0.0);
    let ordered = !is_mount && next_order.is_some() && previous_order.is_some();
    let sign = match (ordered, next_order, previous_order) {
        (true, Some(next), Some(prev)) => (next - prev).signum() as f32,
        _ => 1.0,
    };
    match direction {
        MotionDirection::Fade => (0.0, 0.0),
        MotionDirection::Vertical => (0.0, dist * if sign == 0.0 { 1.0 } else { sign }),
        MotionDirection::Horizontal => {
            if sign != 0.0 {
                (dist * sign, 0.0)
            } else {
                (0.0, dist.min(6.0))
            }
        }
    }
}

/// Keyed stage container replicating `MotionStage` from `src/lib/motion.tsx`.
///
/// Replays a short directional entrance (`fade` + `6..10px` offset settling to `0`)
/// whenever `transition_key` changes, skipping restarts when keys change faster
/// than `250ms` (e.g. holding arrow keys). Uses `window.with_element_offset` during
/// `prepaint` so Taffy layout is never dirtied per frame and tree identity stays
/// completely invariant across all `Motion` settings.
pub struct MotionStage {
    id: ElementId,
    transition_key: SharedString,
    direction: MotionDirection,
    distance: Pixels,
    duration: Duration,
    order: Option<isize>,
    animate_on_mount: bool,
    base: Div,
}

impl MotionStage {
    pub fn new(id: impl Into<ElementId>, transition_key: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            transition_key: transition_key.into(),
            direction: MotionDirection::Vertical,
            distance: px(6.),
            duration: BASE,
            order: None,
            animate_on_mount: false,
            base: div(),
        }
    }

    /// Preset matching `TAB_STAGE_MOTION` (`direction = Horizontal`, `distance = 10px`, `duration = BASE`).
    pub fn horizontal(id: impl Into<ElementId>, transition_key: impl Into<SharedString>) -> Self {
        Self::new(id, transition_key)
            .direction(MotionDirection::Horizontal)
            .distance(TAB_STAGE_DISTANCE)
    }

    /// Preset for vertical section switches (`direction = Vertical`, `distance = 6px`, `duration = BASE`).
    pub fn vertical(id: impl Into<ElementId>, transition_key: impl Into<SharedString>) -> Self {
        Self::new(id, transition_key)
            .direction(MotionDirection::Vertical)
            .distance(px(6.))
    }

    pub fn direction(mut self, direction: MotionDirection) -> Self {
        self.direction = direction;
        self
    }

    pub fn distance(mut self, distance: impl Into<Pixels>) -> Self {
        self.distance = distance.into();
        self
    }

    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// Position of `transition_key` within its sibling order (e.g. tab index `0..N`),
    /// so content enters from the side navigated towards.
    pub fn order(mut self, order: isize) -> Self {
        self.order = Some(order);
        self
    }

    pub fn order_opt(mut self, order: Option<isize>) -> Self {
        self.order = order;
        self
    }

    /// Whether the very first mount also plays the entrance (defaults to `false` so
    /// mounting inside an entering page switch never double-stacks motion).
    pub fn animate_on_mount(mut self, animate: bool) -> Self {
        self.animate_on_mount = animate;
        self
    }
}

impl Styled for MotionStage {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl ParentElement for MotionStage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.base.extend(elements);
    }
}

impl IntoElement for MotionStage {
    type Element = MotionStageElement;

    fn into_element(self) -> Self::Element {
        MotionStageElement {
            id: self.id,
            transition_key: self.transition_key,
            direction: self.direction,
            distance: self.distance,
            duration: self.duration,
            order: self.order,
            animate_on_mount: self.animate_on_mount,
            inner: Some(self.base),
            resolved_child: None,
            current_offset: Point::default(),
        }
    }
}

#[doc(hidden)]
pub struct MotionStageElement {
    id: ElementId,
    transition_key: SharedString,
    direction: MotionDirection,
    distance: Pixels,
    duration: Duration,
    order: Option<isize>,
    animate_on_mount: bool,
    inner: Option<Div>,
    resolved_child: Option<AnyElement>,
    current_offset: Point<Pixels>,
}

impl Element for MotionStageElement {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let motion_mode = neo_look::motion(cx);
        let now = Instant::now();

        let (opacity, offset, still_running) = match global_id {
            Some(gid) => window.with_element_state(gid, |prev: Option<StageState>, _| {
                let mut st = prev.unwrap_or_default();
                let sample = st.step(StageStep {
                    transition_key: &self.transition_key,
                    direction: self.direction,
                    distance: self.distance,
                    duration: self.duration,
                    order: self.order,
                    animate_on_mount: self.animate_on_mount,
                    motion_mode,
                    now,
                });
                (sample, st)
            }),
            None => (1.0, Point::default(), false),
        };

        if still_running {
            window.request_animation_frame();
        }

        self.current_offset = offset;
        let mut div_el = self.inner.take().unwrap_or_else(div);
        if opacity < 0.999 {
            div_el = div_el.opacity(opacity);
        }
        let mut any = div_el.into_any_element();
        let layout_id = any.request_layout(window, cx);
        self.resolved_child = Some(any);
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let offset = self.current_offset;
        if let Some(child) = self.resolved_child.as_mut() {
            window.with_element_offset(offset, |window| {
                child.prepaint(window, cx);
            });
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let Some(child) = self.resolved_child.as_mut() {
            child.paint(window, cx);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn premultiplied_smooth_color_fades_from_transparent_without_dark_flash() {
        let from = SmoothColor::from_hsla(gpui_kit::transparent_black());
        let target_hsla: Hsla = Rgba {
            r: 0.90,
            g: 0.92,
            b: 0.95,
            a: 1.0,
        }
        .into();
        let to = SmoothColor::from_hsla(target_hsla);
        let mid = Rgba::from(from.interpolate(&to, 0.5).to_hsla());
        assert!((mid.a - 0.5).abs() < 1e-3);
        assert!((mid.r - 0.90).abs() < 1e-2, "chromaticity preserved: r={}", mid.r);
        assert!((mid.g - 0.92).abs() < 1e-2, "chromaticity preserved: g={}", mid.g);
        assert!((mid.b - 0.95).abs() < 1e-2, "chromaticity preserved: b={}", mid.b);
    }

    #[::core::prelude::v1::test]
    fn directional_stage_offsets_match_web_order_rules() {
        // Horizontal tab forward (0 -> 2): enters from +10px right
        assert_eq!(
            compute_stage_offset(MotionDirection::Horizontal, 10.0, Some(0), Some(2), false),
            (10.0, 0.0)
        );
        // Horizontal tab backward (2 -> 1): enters from -10px left
        assert_eq!(
            compute_stage_offset(MotionDirection::Horizontal, 10.0, Some(2), Some(1), false),
            (-10.0, 0.0)
        );
        // Horizontal same order (different subject): rises vertically by min(distance, 6)
        assert_eq!(
            compute_stage_offset(MotionDirection::Horizontal, 10.0, Some(1), Some(1), false),
            (0.0, 6.0)
        );
        // Vertical section backward (5 -> 1): enters from -6px above
        assert_eq!(
            compute_stage_offset(MotionDirection::Vertical, 6.0, Some(5), Some(1), false),
            (0.0, -6.0)
        );
    }

    #[::core::prelude::v1::test]
    fn stage_state_mounts_without_flash_clears_rapid_switches_and_stops_idle_frames() {
        let t0 = Instant::now();
        let mut st = StageState::default();

        let step_tab = |st: &mut StageState, key: &str, order: isize, now: Instant| {
            let key = SharedString::from(key.to_string());
            st.step(StageStep {
                transition_key: &key,
                direction: MotionDirection::Horizontal,
                distance: px(10.),
                duration: BASE,
                order: Some(order),
                animate_on_mount: false,
                motion_mode: Motion::Full,
                now,
            })
        };

        // 1. Mount without animate_on_mount: instant opacity 1.0, 0 frames.
        let (a0, off0, run0) = step_tab(&mut st, "tab-0", 0, t0);
        assert_eq!((a0, off0, run0), (1.0, Point::default(), false));

        // 2. First real switch 100ms after mount still animates cleanly!
        let t1 = t0 + Duration::from_millis(100);
        let (a1, off1, run1) = step_tab(&mut st, "tab-1", 1, t1);
        assert!(run1);
        assert_eq!(a1, 0.0);
        assert_eq!(off1, point(px(10.), px(0.)));

        // 3. Rapid switch 60ms later (< 250ms): MUST clear in-flight animation, no stale offset/fade!
        let t2 = t1 + Duration::from_millis(60);
        let (a2, off2, run2) = step_tab(&mut st, "tab-2", 2, t2);
        assert_eq!((a2, off2, run2), (1.0, Point::default(), false));

        // 4. Slow switch after 300ms (>= 250ms): animates and settles cleanly to 0 idle frames.
        let t3 = t2 + Duration::from_millis(300);
        let (_, _, run3) = step_tab(&mut st, "tab-0", 0, t3);
        assert!(run3);
        let (a4, off4, run4) = step_tab(&mut st, "tab-0", 0, t3 + BASE);
        assert_eq!((a4, off4, run4), (1.0, Point::default(), false));
    }
}
