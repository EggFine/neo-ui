// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Custom GPUI scroll elements (`SmoothWheel`, `SmoothScrollable`, and
//! `ScrollWheelObserver`) backing [`super::SmoothScroll`] and [`super::SmoothUniformScroll`].

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::base::{OngoingScrollExt as _, Scrollbar, ScrollbarAxis, ScrollbarHandle};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::Motion;

use super::{INITIAL_DT_SECS, SmoothCoreState, SmoothScroll, max_vertical_extent};

pub(super) fn vertical_scrollbar_overlay<H: ScrollbarHandle + Clone>(
    id: ElementId,
    handle: &H,
) -> Div {
    div()
        .when(cfg!(test), |this| this.debug_selector(|| "neo-scrollbar".into()))
        .absolute()
        .inset_0()
        .child(
            Scrollbar::new(handle)
                .id(id)
                .axis(ScrollbarAxis::Vertical)
                .viewport_from_layout(),
        )
}

/// Low-level element wrapper that drives smooth `ScrollDelta::Lines` and `Pages` interpolation
/// and 1:1 `ScrollDelta::Pixels` touchpad scrolling on a [`ScrollHandle`].
pub struct SmoothWheel {
    pub(super) id: ElementId,
    pub(super) handle: ScrollHandle,
    pub(super) core: Rc<RefCell<SmoothCoreState>>,
    pub(super) child: Option<AnyElement>,
}

impl Element for SmoothWheel {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let layout_id = match self.child.as_mut() {
            Some(child) => child.request_layout(window, cx),
            None => window.request_layout(Style::default(), None, cx),
        };
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let smooth_enabled = neo_look::motion(cx) == Motion::Full;
        let max_top = max_vertical_extent(&self.handle);
        let current_offset = self.handle.offset();

        {
            let mut st = self.core.borrow_mut();
            st.sync_external(f32::from(current_offset.y), max_top);
            if st.animating {
                let now = Instant::now();
                let dt_secs = st.last_tick.replace(now).map_or(INITIAL_DT_SECS, |prev| {
                    now.saturating_duration_since(prev).as_secs_f32()
                });
                let (new_top, keep_going) = st.step_frame(dt_secs, max_top, smooth_enabled);
                let new_y = -new_top;
                st.last_written_offset_y = Some(new_y);
                drop(st);
                self.handle.set_offset(point(current_offset.x, px(new_y)));
                if keep_going {
                    window.request_animation_frame();
                } else {
                    // Schedule one final render pass so parents observing settled scroll offsets
                    // (e.g. log auto-scroll re-attach) see `is_animating() == false`.
                    window.refresh();
                }
            }
        }

        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        if let Some(child) = self.child.as_mut() {
            child.prepaint(window, cx);
        }
        hitbox
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        hitbox: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let hitbox_id = hitbox.id;
        let line_step = (window.rem_size() * 2.0).max(window.line_height());

        // Register BEFORE painting children so that during `DispatchPhase::Bubble`
        // (which iterates mouse listeners in reverse paint order), every nested
        // scrollable control (`Textarea`, inner `.overflow_y_scroll()`, nested
        // `SmoothScrollable`) runs FIRST and gets first refusal via
        // `cx.stop_propagation()`.
        //
        // In `Capture` we only snapshot `handle.offset()` (never stopping
        // propagation) so that if the wrapped child's native scroll listener
        // applied a single-frame jump right before our `Bubble` handler ran, we
        // can cleanly replace it with smooth interpolation from the true prior
        // offset.
        {
            let handle = self.handle.clone();
            let core = self.core.clone();
            let view = window.current_view();
            let pre_bubble_offset: Cell<Option<Point<Pixels>>> = Cell::new(None);
            window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture {
                    if hitbox_id.should_handle_scroll(window) {
                        pre_bubble_offset.set(Some(handle.offset()));
                    } else {
                        pre_bubble_offset.set(None);
                    }
                    return;
                }

                if phase != DispatchPhase::Bubble || !hitbox_id.should_handle_scroll(window) {
                    pre_bubble_offset.set(None);
                    return;
                }

                let before = pre_bubble_offset.take().unwrap_or_else(|| handle.offset());

                let restore_y = |handle: &ScrollHandle, before_y: Pixels| {
                    let cur = handle.offset();
                    if cur.y != before_y {
                        handle.set_offset(point(cur.x, before_y));
                    }
                };

                if event.modifiers.control || event.modifiers.platform {
                    restore_y(&handle, before.y);
                    return;
                }

                let max_top = max_vertical_extent(&handle);
                if max_top <= 0.0 {
                    restore_y(&handle, before.y);
                    return;
                }

                let smooth_enabled = neo_look::motion(cx) == Motion::Full;

                match event.delta {
                    // `Pages` comes from "one screen at a time" in the Windows mouse
                    // settings: each detent moves one viewport height, eased the same way.
                    ScrollDelta::Lines(steps) | ScrollDelta::Pages(steps) => {
                        if steps.x.abs() > steps.y.abs() || steps.y == 0.0 || !steps.y.is_finite()
                        {
                            restore_y(&handle, before.y);
                            return;
                        }
                        let step = match event.delta {
                            ScrollDelta::Pages(_) => handle.bounds().size.height,
                            _ => line_step,
                        };
                        let delta_top = -steps.y * f32::from(step);
                        let mut st = core.borrow_mut();
                        let was_animating = st.animating;
                        st.sync_external(f32::from(before.y), max_top);
                        let (instant_top, changed) =
                            st.push_wheel_delta(delta_top, max_top, smooth_enabled);
                        if let Some(top) = instant_top {
                            let new_y = -top;
                            st.last_written_offset_y = Some(new_y);
                            drop(st);
                            handle.set_offset(point(before.x, px(new_y)));
                        } else {
                            drop(st);
                            restore_y(&handle, before.y);
                        }
                        if changed || was_animating {
                            cx.stop_propagation();
                        }
                        if changed {
                            cx.notify(view);
                        }
                    }
                    ScrollDelta::Pixels(mut delta) => {
                        let mut st = core.borrow_mut();
                        st.ongoing_scroll.lock_axis(&mut delta, event.touch_phase);
                        if delta.x.abs() > delta.y.abs() || delta.y.is_zero() {
                            drop(st);
                            restore_y(&handle, before.y);
                            return;
                        }
                        let next_y = (before.y + delta.y).clamp(px(-max_top), px(0.));
                        if next_y == before.y {
                            drop(st);
                            restore_y(&handle, before.y);
                            return;
                        }
                        st.reset_to(f32::from(next_y));
                        drop(st);
                        handle.set_offset(point(before.x, next_y));
                        cx.stop_propagation();
                        cx.notify(view);
                    }
                }
            });
        }

        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            if let Some(child) = self.child.as_mut() {
                child.paint(window, cx);
            }
        });
    }
}

/// Drop-in smooth replacement for `gpui_kit::component::scroll::Scrollable`:
/// preserves flex shrinking & outer bounds, tracks a [`SmoothScroll`], and overlays
/// GPUI Kit's vertical [`Scrollbar`].
#[derive(IntoElement)]
pub struct SmoothScrollable<E: InteractiveElement + Styled + ParentElement + Element> {
    pub(super) id: ElementId,
    pub(super) element: E,
    pub(super) scroll: Option<SmoothScroll>,
}

impl<E> SmoothScrollable<E>
where
    E: InteractiveElement + Styled + ParentElement + Element,
{
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = id.into();
        self
    }
}

impl<E> Styled for SmoothScrollable<E>
where
    E: InteractiveElement + Styled + ParentElement + Element,
{
    fn style(&mut self) -> &mut StyleRefinement {
        self.element.style()
    }
}

impl<E> ParentElement for SmoothScrollable<E>
where
    E: InteractiveElement + Styled + ParentElement + Element,
{
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.element.extend(elements);
    }
}

impl<E> InteractiveElement for SmoothScrollable<E>
where
    E: InteractiveElement + Styled + ParentElement + Element,
{
    fn interactivity(&mut self) -> &mut Interactivity {
        self.element.interactivity()
    }

    fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.element = self.element.track_focus(focus);
        self
    }
}

fn extract_outer_style<E: Styled>(element: &mut E) -> StyleRefinement {
    let style = element.style();
    StyleRefinement {
        size: style.size.clone(),
        min_size: style.min_size.clone(),
        max_size: style.max_size.clone(),
        flex_grow: style.flex_grow,
        flex_shrink: style.flex_shrink,
        flex_basis: style.flex_basis,
        align_self: style.align_self,
        overflow: PointRefinement {
            x: None,
            y: Some(Overflow::Hidden),
        },
        ..Default::default()
    }
}

impl<E> RenderOnce for SmoothScrollable<E>
where
    E: InteractiveElement + Styled + ParentElement + Element + 'static,
{
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll = self.scroll.unwrap_or_else(|| {
            window
                .use_keyed_state((self.id.clone(), "smooth-scroll"), cx, |_, _| {
                    SmoothScroll::new()
                })
                .read(cx)
                .clone()
        });

        let root_style = extract_outer_style(&mut self.element);
        let root_id = self.id.clone();
        let wheel_id = ElementId::from((self.id.clone(), "wheel"));
        let area_id = ElementId::from((self.id.clone(), "area"));
        let content_id = ElementId::from((self.id.clone(), "content"));
        let scrollbar_id = ElementId::from((self.id.clone(), "scrollbar"));

        let mut content = self.element.id(content_id).flex_none().h_auto().min_h_full();
        content.style().max_size.height = None;

        let scroll_area = div()
            .id(area_id)
            .size_full()
            .flex()
            .flex_col()
            .overflow_y_scroll()
            .restrict_scroll_to_axis()
            .track_scroll(scroll.handle())
            .child(content);

        let mut root = div()
            .id(root_id)
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .child(scroll.wrap(wheel_id, scroll_area))
            .child(vertical_scrollbar_overlay(scrollbar_id, scroll.handle()));
        root.style().refine(&root_style);
        root
    }
}

pub(super) type WheelHandler = Rc<dyn Fn(&ScrollEvent, &mut Window, &mut App)>;

pub struct ScrollWheelObserver {
    pub(super) id: ElementId,
    pub(super) child: Option<AnyElement>,
    pub(super) on_wheel: WheelHandler,
}

impl Element for ScrollWheelObserver {
    type RequestLayoutState = ();
    type PrepaintState = Hitbox;

    fn id(&self) -> Option<ElementId> {
        Some(self.id.clone())
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let layout_id = match self.child.as_mut() {
            Some(child) => child.request_layout(window, cx),
            None => window.request_layout(Style::default(), None, cx),
        };
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        if let Some(child) = self.child.as_mut() {
            child.prepaint(window, cx);
        }
        hitbox
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        hitbox: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let hitbox_id = hitbox.id;
        let handler = self.on_wheel.clone();
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase == DispatchPhase::Capture && hitbox_id.should_handle_scroll(window) {
                handler(event, window, cx);
            }
        });
        if let Some(child) = self.child.as_mut() {
            child.paint(window, cx);
        }
    }
}
