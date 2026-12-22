// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Smoothly animated expand/collapse container (`CollapsibleSection`) for
//! banners, filter panels, diagnostic sections, and notices.
//!
//! - Adopts its initial `open` state immediately on mount (`0` mount flash,
//!   `0` idle frames).
//! - Smoothly animates height and opacity (`BASE = 180ms ease_out_quint`) on
//!   open, close, and mid-flight reversal without resetting child keyed state.
//! - Drops `ContentMask` clipping completely once settled fully open so the
//!   focus rings drawn outside a control (a `Button`'s) inside expanded
//!   sections are never clipped, and unmounts the hidden body once fully
//!   collapsed (`0` layout cost and `0` idle frames).

use std::time::{Duration, Instant};

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BASE, Motion, ease_out_quint};

use crate::keyboard_focus;

#[derive(Clone, Copy, Debug)]
struct CollapseMemory {
    initialized: bool,
    open: bool,
    from: f32,
    target: f32,
    started_at: Option<Instant>,
    duration: Duration,
}

impl Default for CollapseMemory {
    fn default() -> Self {
        Self {
            initialized: false,
            open: false,
            from: 0.0,
            target: 0.0,
            started_at: None,
            duration: BASE,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct CollapseSample {
    progress: f32,
    running: bool,
    should_render: bool,
    clips_overflow: bool,
}

impl CollapseMemory {
    fn current_progress(&self, now: Instant) -> (f32, bool) {
        let Some(started) = self.started_at else {
            return (self.target, false);
        };
        if self.duration.is_zero() {
            return (self.target, false);
        }
        let elapsed = now.saturating_duration_since(started);
        if elapsed >= self.duration {
            return (self.target, false);
        }
        let raw_t = (elapsed.as_secs_f32() / self.duration.as_secs_f32()).clamp(0.0, 1.0);
        let eased = ease_out_quint(raw_t);
        let value = (self.from + (self.target - self.from) * eased).clamp(0.0, 1.0);
        (value, true)
    }

    fn step(&mut self, open: bool, now: Instant, effective_duration: Duration) -> CollapseSample {
        let target = if open { 1.0 } else { 0.0 };

        if !self.initialized {
            self.initialized = true;
            self.open = open;
            self.from = target;
            self.target = target;
            self.started_at = None;
            self.duration = effective_duration;
            return CollapseSample {
                progress: target,
                running: false,
                should_render: open,
                clips_overflow: false,
            };
        }

        if open != self.open {
            let (sampled_now, _) = self.current_progress(now);
            self.open = open;
            self.from = sampled_now;
            self.target = target;
            if effective_duration.is_zero() || (target - sampled_now).abs() < 1e-4 {
                self.from = target;
                self.started_at = None;
                self.duration = Duration::ZERO;
            } else {
                let frac = (target - sampled_now).abs().clamp(0.25, 1.0);
                self.duration = effective_duration.mul_f32(frac);
                self.started_at = Some(now);
            }
        } else if effective_duration.is_zero() && self.started_at.is_some() {
            self.from = target;
            self.target = target;
            self.started_at = None;
            self.duration = Duration::ZERO;
        }

        let (progress, running) = self.current_progress(now);
        if !running && self.started_at.is_some() {
            self.started_at = None;
            self.from = self.target;
        }
        let should_render = open || running || progress > 0.001;
        let settled_open = open && !running && progress >= 0.999;

        CollapseSample {
            progress,
            running,
            should_render,
            clips_overflow: should_render && !settled_open,
        }
    }
}

#[derive(Clone, Copy, Default)]
struct RevealHeight {
    height: Option<Pixels>,
}

struct CollapsibleReveal {
    id: ElementId,
    progress: f32,
    clips_overflow: bool,
    child: AnyElement,
}

impl Element for CollapsibleReveal {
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
        if !self.clips_overflow {
            // Settled fully open: delegate layout directly to child for natural
            // dynamic height and unclipped focus rings.
            return (self.child.request_layout(window, cx), ());
        }

        let stored_height = global_id.and_then(|gid| {
            window.with_element_state(gid, |prev: Option<RevealHeight>, _| {
                let st = prev.unwrap_or_default();
                (st.height, st)
            })
        });

        let mut style = Style::default();
        style.size.width = relative(1.0).into();
        match stored_height {
            None if self.progress > 0.0 => {}
            None => style.size.height = px(0.0).into(),
            Some(height) => style.size.height = (height * self.progress).into(),
        }
        (window.request_layout(style, None, cx), ())
    }

    fn prepaint(
        &mut self,
        global_id: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        if !self.clips_overflow {
            if let Some(gid) = global_id {
                window.with_element_state(gid, |prev: Option<RevealHeight>, _| {
                    let mut st = prev.unwrap_or_default();
                    st.height = Some(bounds.size.height);
                    ((), st)
                });
            }
            self.child.prepaint(window, cx);
            return;
        }

        let measured = self.child.layout_as_root(
            size(
                AvailableSpace::Definite(bounds.size.width),
                AvailableSpace::MinContent,
            ),
            window,
            cx,
        );
        let changed = global_id.is_some_and(|gid| {
            window.with_element_state(gid, |prev: Option<RevealHeight>, _| {
                let mut st = prev.unwrap_or_default();
                let changed = st.height != Some(measured.height);
                st.height = Some(measured.height);
                (changed, st)
            })
        });
        if changed {
            window.request_animation_frame();
        }
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            self.child.prepaint_at(bounds.origin, window, cx);
        });
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        _: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        if !self.clips_overflow {
            self.child.paint(window, cx);
            return;
        }
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            self.child.paint(window, cx);
        });
    }
}

#[derive(IntoElement)]
pub struct CollapsibleSection {
    id: ElementId,
    open: bool,
    duration: Duration,
    header: Option<AnyElement>,
    /// What assistive technology calls it.
    said: Option<SharedString>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl CollapsibleSection {
    pub fn new(id: impl Into<ElementId>, open: bool) -> Self {
        Self {
            id: id.into(),
            open,
            duration: BASE,
            header: None,
            said: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The name a screen reader gives the section: what is folded away in
    /// it, such as "Advanced options". The header is the caller's to draw, so
    /// the section cannot take a name from it. Whether it is open is said by
    /// the button that opens it, with
    /// [`Button::accessibility_expanded`](crate::Button::accessibility_expanded).
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    pub fn duration(mut self, duration: Duration) -> Self {
        self.duration = duration;
        self
    }

    /// Optional always-visible header above the collapsible body, at its
    /// own width from the left edge (`w_full` to fill the row).
    pub fn header(mut self, header: impl IntoElement) -> Self {
        self.header = Some(header.into_any_element());
        self
    }

    /// Appends an element to the collapsible body (alias for `.child(...)`).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.children.push(content.into_any_element());
        self
    }
}

impl Styled for CollapsibleSection {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for CollapsibleSection {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CollapsibleSection {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let effective_duration = if cx.reduce_motion() {
            Duration::ZERO
        } else {
            match neo_look::motion(cx) {
                Motion::Full => self.duration,
                Motion::Reduced | Motion::Off => Duration::ZERO,
            }
        };

        let now = Instant::now();
        let mem = window.use_keyed_state((self.id.clone(), "collapse"), cx, |_, _| {
            CollapseMemory::default()
        });
        let sample = mem.update(cx, |state, _| state.step(self.open, now, effective_duration));
        if sample.running {
            window.request_animation_frame();
        }

        // Closing with the focus in the body, which goes with it, gives the
        // focus to the section itself, out of the Tab order: the next Tab
        // goes on from there, to its header.
        let (own_id, body_id) = (
            ElementId::from((self.id.clone(), "focus")),
            ElementId::from((self.id.clone(), "body-focus")),
        );
        let own_focus = keyboard_focus(&own_id, window, cx).0.tab_stop(false);
        let body_focus = keyboard_focus(&body_id, window, cx).0.tab_stop(false);
        if !self.open && body_focus.contains_focused(window, cx) {
            let own_focus = own_focus.clone();
            window.defer(cx, move |window, cx| own_focus.focus(window, cx));
        }

        let reveal_id = ElementId::from((self.id.clone(), "reveal"));
        let body = sample.should_render.then(|| {
            let content = div()
                .track_focus(&body_focus)
                .w_full()
                .flex()
                .flex_col()
                .when(sample.progress < 0.999, |d| {
                    d.opacity(sample.progress.clamp(0.0, 1.0))
                })
                .children(self.children);

            CollapsibleReveal {
                id: reveal_id,
                progress: sample.progress,
                clips_overflow: sample.clips_overflow,
                child: content.into_any_element(),
            }
            .into_any_element()
        });

        let mut root = div()
            .id(self.id)
            // What is in it, held together under its name.
            .role(Role::Group)
            .when_some(self.said, |root, said| root.aria_label(said))
            .test_support()
            .track_focus(&own_focus)
            .flex()
            .flex_col()
            // The header keeps its own width, from the left edge: a header
            // drawn as a button is not stretched across with its name
            // centred. One that fills the row says so with `w_full`.
            .children(
                self.header
                    .map(|header| div().flex().flex_row().w_full().min_w_0().child(header)),
            )
            .children(body);
        root.style().refine(&self.style);
        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn collapsible_mounts_already_open_without_flash_or_clipping() {
        let t0 = Instant::now();
        let mut mem = CollapseMemory::default();

        // Already open on initial mount: settles immediately at 1.0, 0 frames, no overflow clip!
        let s0 = mem.step(true, t0, BASE);
        assert_eq!(s0.progress, 1.0);
        assert!(!s0.running);
        assert!(s0.should_render);
        assert!(!s0.clips_overflow, "settled open section must not clip focus rings");
    }

    #[::core::prelude::v1::test]
    fn collapsible_animates_open_drops_clip_when_settled_and_reverses_mid_flight() {
        let t0 = Instant::now();
        let mut mem = CollapseMemory::default();

        // Mount closed: 0 layout, 0 frames.
        let closed = mem.step(false, t0, BASE);
        assert!(!closed.should_render);
        assert!(!closed.running);

        // Open: starts animating and clipping during reveal.
        let open_start = mem.step(true, t0, BASE);
        assert!(open_start.running);
        assert!(open_start.should_render);
        assert!(open_start.clips_overflow);
        assert_eq!(open_start.progress, 0.0);

        let mid = mem.step(true, t0 + Duration::from_millis(60), BASE);
        assert!(mid.running);
        assert!(mid.clips_overflow);
        assert!(mid.progress > 0.4 && mid.progress < 1.0);

        // Reverse closed mid-flight: starts smoothly from `mid.progress` without jumping to 1.0!
        let rev = mem.step(false, t0 + Duration::from_millis(60), BASE);
        assert!(rev.running);
        assert!(rev.clips_overflow);
        assert!((rev.progress - mid.progress).abs() < 1e-4);

        // Settle closed: unmounts body and requests 0 frames.
        let rev_done = mem.step(false, t0 + Duration::from_millis(300), BASE);
        assert!(!rev_done.running);
        assert!(!rev_done.should_render);
        assert_eq!(rev_done.progress, 0.0);

        // Re-open and settle fully open: drops overflow clip so focus rings are unclipped!
        let _ = mem.step(true, t0 + Duration::from_millis(310), BASE);
        let open_done = mem.step(true, t0 + Duration::from_millis(550), BASE);
        assert!(!open_done.running);
        assert!(open_done.should_render);
        assert!(!open_done.clips_overflow);
        assert_eq!(open_done.progress, 1.0);
    }

    #[::core::prelude::v1::test]
    fn collapsible_snaps_immediately_when_duration_is_zero() {
        let t0 = Instant::now();
        let mut mem = CollapseMemory::default();
        let _ = mem.step(false, t0, Duration::ZERO);

        let opened = mem.step(true, t0 + Duration::from_millis(10), Duration::ZERO);
        assert!(!opened.running);
        assert!(opened.should_render);
        assert!(!opened.clips_overflow);
        assert_eq!(opened.progress, 1.0);
    }
}

// Kept apart from `tests`: its glob import brings in GPUI's `test` attribute,
// so the `#[test]` that `#[gpui_kit::test]` expands to would expand again.
#[cfg(test)]
mod names {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AppContext, Bounds, Context, IntoElement, ParentElement, Render, Role, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::CollapsibleSection;
    use crate::Button;

    struct Sections;

    impl Render for Sections {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .child(
                    CollapsibleSection::new("advanced", false)
                        .accessibility_label("高级选项")
                        .header(
                            Button::new("advanced-toggle")
                                .label("高级选项")
                                .accessibility_expanded(false)
                                .on_click(|_, _, _| {}),
                        )
                        .child(div().child("记录详细日志")),
                )
                .child(CollapsibleSection::new("details", true).child(div().child("详情")))
        }
    }

    #[gpui_kit::test]
    async fn a_section_is_named_and_its_button_says_whether_it_is_open(cx: &mut TestAppContext) {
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
                            size(px(480.), px(240.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Sections),
                )
            })
            .await
            .expect("open test window");
        cx.update_window(window, |_, window, cx| {
            window.render_frame(cx);
            let advanced = window.find("advanced");
            assert_eq!(advanced.role(), Some(Role::Group));
            assert_eq!(advanced.label(), Some("高级选项"));
            assert_eq!(window.find("advanced-toggle").expanded(), Some(false));
            let details = window.find("details");
            assert_eq!(details.role(), Some(Role::Group));
            assert_eq!(details.label(), None);
        })
        .expect("window is open");
    }
}

// Kept apart from `tests`, which glob-imports GPUI's `test` attribute.
#[cfg(test)]
mod focus {
    use gpui_kit::test::TestWindowExt;
    use gpui_kit::{
        AnyWindowHandle, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled,
        TestAppContext, Window, WindowBounds, WindowOptions, div, px, size,
    };
    use neo_look::{Look, Motion};

    use super::CollapsibleSection;
    use crate::Button;

    /// A button before a section whose body has a button that closes it.
    struct Page {
        open: bool,
    }

    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .child(Button::new("before").label("之前"))
                .child(
                    CollapsibleSection::new("advanced", self.open)
                        .header(Button::new("advanced-toggle").label("高级选项"))
                        .child(Button::new("done").label("完成").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.open = false;
                                cx.notify();
                            },
                        ))),
                )
        }
    }

    fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.press(key, cx))
            .expect("window is open");
        for _ in 0..3 {
            cx.run_until_parked();
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
        }
    }

    fn focused(id: &'static str, window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
        cx.update_window(window, |_, window, _| {
            window.try_find(id).and_then(|found| found.focused()) == Some(true)
        })
        .expect("window is open")
    }

    #[gpui_kit::test]
    async fn closing_with_the_focus_inside_leaves_it_with_the_section(cx: &mut TestAppContext) {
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
                            size(px(480.), px(240.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Page { open: true }),
                )
            })
            .await
            .expect("open test window");
        for _ in 0..3 {
            press("tab", window, cx);
        }
        assert!(focused("done", window, cx), "Tab reaches the button inside");
        press("enter", window, cx);
        cx.update_window(window, |_, window, cx| {
            assert!(window.try_find("done").is_none(), "the section closed");
            assert!(window.focused(cx).is_some(), "the focus is not lost");
        })
        .expect("window is open");
        assert!(focused("advanced", window, cx), "the section has it");
        // Tab goes on from there, to the section's own header.
        press("tab", window, cx);
        assert!(focused("advanced-toggle", window, cx));
    }

    /// A header drawn as a button keeps its own width, at the left, rather
    /// than being stretched across with its name in the middle.
    #[gpui_kit::test]
    async fn the_header_keeps_its_width_at_the_left(cx: &mut TestAppContext) {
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
                            size(px(480.), px(240.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    |_, cx| cx.new(|_| Page { open: false }),
                )
            })
            .await
            .expect("open test window");
        press("tab", window, cx);
        cx.update_window(window, |_, window, _| {
            let section = window.find("advanced").bounds();
            let header = window.find("advanced-toggle").bounds();
            assert_eq!(header.left(), section.left());
            assert!(
                header.size.width < section.size.width / 2.,
                "{header:?} in {section:?}"
            );
        })
        .expect("window is open");
    }
}
