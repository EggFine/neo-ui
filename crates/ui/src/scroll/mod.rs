// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Chromium-grade smooth mouse-wheel scrolling for GPUI (`SmoothScroll` and
//! `SmoothUniformScroll`), plus [`SmoothScrollExt`] (`.smooth_y_scrollbar()`),
//! [`SmoothUniformListExt`], and [`observe_scroll_wheel`].
//!
//! GPUI natively applies discrete mouse-wheel notches (`ScrollDelta::Lines`) as
//! single-frame jumps. Here:
//! - Discrete wheel `ScrollDelta::Lines` accumulates additively into `target_top`
//!   clamped to `[0.0, max_offset]` (supporting rapid multi-notch velocity!) and
//!   advances per `window.request_animation_frame()` with frame-rate-independent
//!   exponential smoothing (`alpha = 1.0 - (-dt_secs * 22.0).exp()`), snapping
//!   to `target_top` and **stopping `request_animation_frame` once
//!   `|target_top - current_top| < 0.5px` so idle redraws stay strictly `0` frames**.
//! - Precision touchpad `ScrollDelta::Pixels` passes through 1:1 without lag.
//! - External scrollbar thumb drags or programmatic `set_offset` / `scroll_to_*`
//!   calls automatically synchronize `target_top`.
//! - `Motion::Off` and `Motion::Reduced` step immediately without animation frames.

mod wheel;

use std::cell::RefCell;
use std::ops::Deref;
use std::panic::Location;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::*;

pub use wheel::{ScrollWheelObserver, SmoothScrollable, SmoothWheel};
use wheel::vertical_scrollbar_overlay;

/// Exponential decay rate (`alpha = 1 - exp(-dt * SMOOTH_DECAY_RATE)`).
const SMOOTH_DECAY_RATE: f32 = 22.0;
/// Snap and stop requesting frames once remaining distance is below `0.5px`.
const SNAP_EPSILON_PX: f32 = 0.5;
/// Initial frame step (`~8.3ms`) when waking from idle so frame 1 moves immediately.
pub(super) const INITIAL_DT_SECS: f32 = 1.0 / 120.0;
/// Clamp maximum frame delta (`50ms`) so a hitch never overshoots.
const MAX_DT_SECS: f32 = 0.05;

#[derive(Debug, Default)]
pub(crate) struct SmoothCoreState {
    /// Target downward scroll distance in `[0.0, max_top]` (`offset.y == -current_top`).
    pub(crate) target_top: f32,
    /// Current downward scroll distance in `[0.0, max_top]`.
    pub(crate) current_top: f32,
    /// Last `offset.y` (`<= 0.0`) written by this controller, used to detect external thumb drags.
    pub(crate) last_written_offset_y: Option<f32>,
    pub(crate) last_tick: Option<Instant>,
    pub(crate) animating: bool,
    pub(crate) ongoing_scroll: OngoingScroll,
}

impl SmoothCoreState {
    pub(crate) fn sync_external(&mut self, actual_offset_y: f32, max_top: f32) {
        let clamped_top = (-actual_offset_y).clamp(0.0, max_top.max(0.0));
        match self.last_written_offset_y {
            None => {
                self.current_top = clamped_top;
                self.target_top = clamped_top;
                self.last_written_offset_y = Some(-clamped_top);
            }
            Some(written_y) if (actual_offset_y - written_y).abs() > SNAP_EPSILON_PX => {
                self.current_top = clamped_top;
                self.target_top = clamped_top;
                self.last_written_offset_y = Some(actual_offset_y);
                self.animating = false;
                self.last_tick = None;
            }
            _ => {
                self.current_top = self.current_top.clamp(0.0, max_top.max(0.0));
                self.target_top = self.target_top.clamp(0.0, max_top.max(0.0));
            }
        }
    }

    pub(crate) fn reset_to(&mut self, offset_y: f32) {
        let top = (-offset_y).max(0.0);
        self.current_top = top;
        self.target_top = top;
        self.last_written_offset_y = Some(-top);
        self.animating = false;
        self.last_tick = None;
    }

    pub(crate) fn clear_written(&mut self) {
        self.last_written_offset_y = None;
        self.animating = false;
        self.last_tick = None;
    }

    /// Pure frame-rate-independent smoothing step. Returns `(new_top, keep_animating)`.
    pub(crate) fn step_frame(
        &mut self,
        dt_secs: f32,
        max_top: f32,
        smooth_enabled: bool,
    ) -> (f32, bool) {
        let max_top = max_top.max(0.0);
        self.target_top = self.target_top.clamp(0.0, max_top);
        self.current_top = self.current_top.clamp(0.0, max_top);

        let diff = self.target_top - self.current_top;
        if !smooth_enabled || diff.abs() < SNAP_EPSILON_PX {
            self.current_top = self.target_top;
            self.animating = false;
            self.last_tick = None;
            return (self.current_top, false);
        }

        let dt = dt_secs.clamp(0.0, MAX_DT_SECS);
        let alpha = 1.0 - (-dt * SMOOTH_DECAY_RATE).exp();
        self.current_top += diff * alpha;

        if (self.target_top - self.current_top).abs() < SNAP_EPSILON_PX {
            self.current_top = self.target_top;
            self.animating = false;
            self.last_tick = None;
            (self.current_top, false)
        } else {
            self.animating = true;
            (self.current_top, true)
        }
    }

    /// Accumulate a discrete line-wheel delta (`delta_top > 0` scrolls down).
    /// Returns `(immediate_offset_top_if_instant, started_or_updated)`.
    pub(crate) fn push_wheel_delta(
        &mut self,
        delta_top: f32,
        max_top: f32,
        smooth_enabled: bool,
    ) -> (Option<f32>, bool) {
        let max_top = max_top.max(0.0);
        if max_top <= 0.0 || !delta_top.is_finite() || delta_top == 0.0 {
            return (None, false);
        }
        let next_target = (self.target_top + delta_top).clamp(0.0, max_top);
        if (next_target - self.target_top).abs() < 0.01
            && (next_target - self.current_top).abs() < SNAP_EPSILON_PX
        {
            return (None, false);
        }
        self.target_top = next_target;
        if !smooth_enabled {
            self.current_top = next_target;
            self.animating = false;
            self.last_tick = None;
            return (Some(next_target), true);
        }
        if !self.animating {
            self.animating = true;
            self.last_tick = None;
        }
        (None, true)
    }
}

pub(super) fn max_vertical_extent(handle: &ScrollHandle) -> f32 {
    f32::from(handle.max_offset().y).max(0.0)
}

/// Retained smooth vertical scroll controller wrapping GPUI's [`ScrollHandle`].
#[derive(Clone, Default)]
pub struct SmoothScroll {
    handle: ScrollHandle,
    core: Rc<RefCell<SmoothCoreState>>,
}

impl SmoothScroll {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_handle(handle: ScrollHandle) -> Self {
        Self {
            handle,
            core: Rc::new(RefCell::new(SmoothCoreState::default())),
        }
    }

    pub fn handle(&self) -> &ScrollHandle {
        &self.handle
    }

    pub fn offset(&self) -> Point<Pixels> {
        self.handle.offset()
    }

    pub fn max_offset(&self) -> Point<Pixels> {
        self.handle.max_offset()
    }

    pub fn set_offset(&self, offset: Point<Pixels>) {
        self.core.borrow_mut().reset_to(f32::from(offset.y));
        self.handle.set_offset(offset);
    }

    pub fn scroll_to_top(&self) {
        let x = self.handle.offset().x;
        self.set_offset(point(x, px(0.)));
    }

    pub fn scroll_to_bottom(&self) {
        self.core.borrow_mut().clear_written();
        self.handle.scroll_to_bottom();
    }

    pub fn scroll_to_item(&self, ix: usize) {
        self.core.borrow_mut().clear_written();
        self.handle.scroll_to_item(ix);
    }

    pub fn scroll_to_top_of_item(&self, ix: usize) {
        self.core.borrow_mut().clear_written();
        self.handle.scroll_to_top_of_item(ix);
    }

    pub fn is_animating(&self) -> bool {
        self.core.borrow().animating
    }

    /// Wraps an already-configured scroll viewport that tracks [`Self::handle`]
    /// with Chromium-grade smooth wheel interception.
    pub fn wrap(&self, id: impl Into<ElementId>, child: impl IntoElement) -> SmoothWheel {
        SmoothWheel {
            id: id.into(),
            handle: self.handle.clone(),
            core: self.core.clone(),
            child: Some(child.into_any_element()),
        }
    }

    /// Full drop-in replacement for `.overflow_y_scrollbar()` bound to `self`:
    /// tracks [`Self::handle`], applies smooth wheel scrolling, and overlays a
    /// themed vertical [`Scrollbar`](gpui_kit::base::Scrollbar).
    pub fn scrollable<E>(&self, id: impl Into<ElementId>, element: E) -> SmoothScrollable<E>
    where
        E: InteractiveElement + Styled + ParentElement + Element,
    {
        SmoothScrollable {
            id: id.into(),
            element,
            scroll: Some(self.clone()),
        }
    }
}

impl Deref for SmoothScroll {
    type Target = ScrollHandle;

    fn deref(&self) -> &Self::Target {
        &self.handle
    }
}

/// Retained smooth vertical scroll controller wrapping GPUI's [`UniformListScrollHandle`].
#[derive(Clone, Default)]
pub struct SmoothUniformScroll {
    handle: UniformListScrollHandle,
    core: Rc<RefCell<SmoothCoreState>>,
}

impl SmoothUniformScroll {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_handle(handle: UniformListScrollHandle) -> Self {
        Self {
            handle,
            core: Rc::new(RefCell::new(SmoothCoreState::default())),
        }
    }

    pub fn handle(&self) -> &UniformListScrollHandle {
        &self.handle
    }

    pub fn base_handle(&self) -> ScrollHandle {
        self.handle.0.borrow().base_handle.clone()
    }

    pub fn offset(&self) -> Point<Pixels> {
        self.handle.0.borrow().base_handle.offset()
    }

    pub fn max_offset(&self) -> Point<Pixels> {
        self.handle.0.borrow().base_handle.max_offset()
    }

    pub fn set_offset(&self, offset: Point<Pixels>) {
        self.core.borrow_mut().reset_to(f32::from(offset.y));
        self.handle.0.borrow().base_handle.set_offset(offset);
    }

    pub fn scroll_to_top(&self) {
        let base = self.base_handle();
        let x = base.offset().x;
        self.core.borrow_mut().reset_to(0.0);
        base.set_offset(point(x, px(0.)));
    }

    pub fn scroll_to_bottom(&self) {
        self.core.borrow_mut().clear_written();
        self.handle.scroll_to_bottom();
    }

    pub fn scroll_to_item(&self, ix: usize, strategy: ScrollStrategy) {
        self.core.borrow_mut().clear_written();
        self.handle.scroll_to_item(ix, strategy);
    }

    pub fn scroll_to_item_strict(&self, ix: usize, strategy: ScrollStrategy) {
        self.core.borrow_mut().clear_written();
        self.handle.scroll_to_item_strict(ix, strategy);
    }

    pub fn is_scrolled_to_end(&self) -> Option<bool> {
        self.handle.is_scrolled_to_end()
    }

    pub fn is_animating(&self) -> bool {
        self.core.borrow().animating
    }

    /// Attaches `.track_scroll` to `list` and wraps it in [`SmoothWheel`].
    pub fn wrap(&self, id: impl Into<ElementId>, list: UniformList) -> SmoothWheel {
        let base_handle = self.base_handle();
        let tracked = list.track_scroll(&self.handle);
        SmoothWheel {
            id: id.into(),
            handle: base_handle,
            core: self.core.clone(),
            child: Some(tracked.into_any_element()),
        }
    }

    /// Attaches `.track_scroll` to `list`, wraps it in [`SmoothWheel`], and
    /// overlays a themed vertical [`Scrollbar`](gpui_kit::base::Scrollbar) filling `size_full()`.
    pub fn scrollable(&self, id: impl Into<ElementId>, list: UniformList) -> Div {
        let id = id.into();
        let scrollbar_id = ElementId::from((id.clone(), "scrollbar"));
        div()
            .relative()
            .size_full()
            .min_h_0()
            .min_w_0()
            .flex()
            .flex_col()
            .overflow_hidden()
            .child(self.wrap(id, list))
            .child(vertical_scrollbar_overlay(scrollbar_id, &self.handle))
    }
}

impl Deref for SmoothUniformScroll {
    type Target = UniformListScrollHandle;

    fn deref(&self) -> &Self::Target {
        &self.handle
    }
}

/// Ergonomic extension trait adding `.smooth_y_scrollbar()` and `.smooth_y_scrollbar_with(&scroll)`
/// to `Div` and `Stateful<Div>`, mirroring `.overflow_y_scrollbar()`.
pub trait SmoothScrollExt: InteractiveElement + Styled + ParentElement + Element + Sized {
    /// Makes `self` smoothly wheel-scrollable vertically with a themed scrollbar,
    /// retaining its [`SmoothScroll`] automatically by call-site (or `.id(...)`).
    #[track_caller]
    fn smooth_y_scrollbar(self) -> SmoothScrollable<Self> {
        SmoothScrollable {
            id: ElementId::CodeLocation(*Location::caller()),
            element: self,
            scroll: None,
        }
    }

    /// Makes `self` smoothly wheel-scrollable vertically bound to an explicit [`SmoothScroll`].
    #[track_caller]
    fn smooth_y_scrollbar_with(self, scroll: &SmoothScroll) -> SmoothScrollable<Self> {
        SmoothScrollable {
            id: ElementId::CodeLocation(*Location::caller()),
            element: self,
            scroll: Some(scroll.clone()),
        }
    }
}

impl SmoothScrollExt for Div {}
impl<E> SmoothScrollExt for Stateful<E>
where
    E: ParentElement + Styled + Element,
    Self: InteractiveElement,
{
}

/// Ergonomic extension trait adding `.smooth_scroll(...)` and `.smooth_scrollbar(...)` to [`UniformList`].
pub trait SmoothUniformListExt: Sized {
    fn smooth_scroll(self, id: impl Into<ElementId>, scroll: &SmoothUniformScroll) -> SmoothWheel;
    fn smooth_scrollbar(self, id: impl Into<ElementId>, scroll: &SmoothUniformScroll) -> Div;
}

impl SmoothUniformListExt for UniformList {
    fn smooth_scroll(self, id: impl Into<ElementId>, scroll: &SmoothUniformScroll) -> SmoothWheel {
        scroll.wrap(id, self)
    }

    fn smooth_scrollbar(self, id: impl Into<ElementId>, scroll: &SmoothUniformScroll) -> Div {
        scroll.scrollable(id, self)
    }
}

/// Capture-phase wheel observer for ancestor surfaces (such as `InstanceHeader`
/// collapse-on-scroll) that need to observe wheel deltas inside descendant
/// `SmoothScroll` / `Scrollable` regions before capture-phase scrollers consume them.
pub fn observe_scroll_wheel(
    id: impl Into<ElementId>,
    child: impl IntoElement,
    on_wheel: impl Fn(&ScrollEvent, &mut Window, &mut App) + 'static,
) -> ScrollWheelObserver {
    ScrollWheelObserver {
        id: id.into(),
        child: Some(child.into_any_element()),
        on_wheel: Rc::new(on_wheel),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn additive_wheel_velocity_glides_exponentially_and_snaps_to_zero_idle_frames() {
        let mut core = SmoothCoreState::default();
        let max_top = 1000.0;

        let (instant, changed) = core.push_wheel_delta(102.0, max_top, true);
        assert!(instant.is_none());
        assert!(changed);
        assert!(core.animating);
        assert!((core.target_top - 102.0).abs() < 1e-4);

        let (pos1, keep1) = core.step_frame(1.0 / 120.0, max_top, true);
        assert!(keep1);
        assert!(pos1 > 10.0 && pos1 < 40.0);

        core.push_wheel_delta(204.0, max_top, true);
        assert!((core.target_top - 306.0).abs() < 1e-4);

        let mut frames = 0;
        let mut running = true;
        while running && frames < 120 {
            let (_, keep) = core.step_frame(1.0 / 120.0, max_top, true);
            running = keep;
            frames += 1;
        }
        assert!(
            !running,
            "must stop requesting animation frames once within 0.5px"
        );
        assert!(!core.animating);
        assert!((core.current_top - 306.0).abs() < 1e-4);
    }

    #[::core::prelude::v1::test]
    fn external_scrollbar_drag_syncs_target_and_cancels_wheel_glide() {
        let mut core = SmoothCoreState::default();
        core.sync_external(0.0, 800.0);
        core.push_wheel_delta(200.0, 800.0, true);
        let (pos, _) = core.step_frame(1.0 / 60.0, 800.0, true);
        core.last_written_offset_y = Some(-pos);

        core.sync_external(-520.0, 800.0);
        assert!(!core.animating);
        assert!((core.current_top - 520.0).abs() < 1e-4);
        assert!((core.target_top - 520.0).abs() < 1e-4);
    }

    #[::core::prelude::v1::test]
    fn reduced_or_off_motion_steps_immediately_without_animating() {
        let mut core = SmoothCoreState::default();
        let (instant, changed) = core.push_wheel_delta(120.0, 500.0, false);
        assert!(changed);
        assert_eq!(instant, Some(120.0));
        assert!(!core.animating);
    }

    #[::core::prelude::v1::test]
    fn viewport_or_content_shrink_clamps_without_jump_and_boundary_wheel_is_noop() {
        let mut core = SmoothCoreState::default();
        core.sync_external(0.0, 1000.0);
        core.push_wheel_delta(800.0, 1000.0, true);
        let (pos, _) = core.step_frame(1.0 / 60.0, 1000.0, true);
        core.last_written_offset_y = Some(-pos);

        // Content shrinks so max_top drops below current target; step clamps cleanly.
        let (clamped, keep) = core.step_frame(1.0 / 60.0, 150.0, true);
        assert!(clamped <= 150.0);
        if !keep {
            assert!((clamped - 150.0).abs() < 1e-4);
        }

        // Settled at top boundary (0.0): upward wheel delta must report `changed == false`.
        core.reset_to(0.0);
        let (inst, changed) = core.push_wheel_delta(-100.0, 500.0, true);
        assert!(inst.is_none());
        assert!(!changed);
        assert!(!core.animating);
    }
}

/// UI integration tests: real wheel events dispatched to a `SmoothScroll` pane in a
/// headless window.
#[cfg(test)]
mod wheel_tests {
    use gpui_kit::test::{TestSupportExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, Entity, IntoElement, ParentElement, Pixels,
        Render, ScrollDelta, Styled, TestAppContext, Window, WindowBounds, WindowOptions, div,
        point, prelude::*, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{SmoothScroll, SmoothScrollExt};

    const VIEWPORT: f32 = 200.;
    const ROW: f32 = 50.;
    const ROWS: usize = 20;

    struct Pane {
        scroll: SmoothScroll,
    }

    impl Render for Pane {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            // The wheel is aimed at the frame, which stays in view however far the pane scrolls.
            div().size_full().child(
                div()
                    .id("frame")
                    .w(px(300.))
                    .h(px(VIEWPORT))
                    .child(
                        div()
                            .id("pane")
                            .size_full()
                            .children((0..ROWS).map(|_| div().h(px(ROW))))
                            .smooth_y_scrollbar_with(&self.scroll),
                    )
                    .test_support(),
            )
        }
    }

    /// A window showing a pane with `ROWS * ROW` of content in a `VIEWPORT`-tall view,
    /// with motion off so every wheel step lands at once instead of gliding.
    async fn open_pane(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Pane>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        cx.update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(640.), px(480.)),
                    ))),
                    ..Default::default()
                },
                cx,
                |_, cx| {
                    cx.new(|_| Pane {
                        scroll: SmoothScroll::new(),
                    })
                },
            )
        })
        .await
        .expect("open test window")
    }

    fn offset_y(pane: &Entity<Pane>, cx: &mut TestAppContext) -> Pixels {
        cx.update(|cx| pane.read(cx).scroll.offset().y)
    }

    #[gpui_kit::test]
    async fn page_wheel_steps_one_viewport_height(cx: &mut TestAppContext) {
        let (window, pane) = open_pane(cx).await;
        let wheel = |delta, cx: &mut TestAppContext| {
            cx.update_window(window, |_, window, cx| window.scroll("frame", delta, cx))
                .expect("window is open");
        };

        // "One screen at a time" in the Windows mouse settings: a detent down is a page.
        wheel(ScrollDelta::Pages(point(0., -1.)), cx);
        assert_eq!(offset_y(&pane, cx), px(-VIEWPORT));

        wheel(ScrollDelta::Pages(point(0., 1.)), cx);
        assert_eq!(offset_y(&pane, cx), px(0.));

        // Pages never step past the end of the content.
        let max_top = ROWS as f32 * ROW - VIEWPORT;
        wheel(ScrollDelta::Pages(point(0., -10.)), cx);
        assert_eq!(offset_y(&pane, cx), px(-max_top));
    }

    #[gpui_kit::test]
    async fn line_wheel_still_steps_by_lines(cx: &mut TestAppContext) {
        let (window, pane) = open_pane(cx).await;
        cx.update_window(window, |_, window, cx| {
            window.scroll("frame", ScrollDelta::Lines(point(0., -1.)), cx);
        })
        .expect("window is open");

        let moved = -offset_y(&pane, cx);
        assert!(
            moved > px(0.) && moved < px(VIEWPORT),
            "a line step moves less than a page, moved {moved:?}"
        );
    }
}
