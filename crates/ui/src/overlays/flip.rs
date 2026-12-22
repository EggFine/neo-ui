// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Which side of what it drops from a list or a menu opens on: under it
//! while it fits there, over it when it fits there instead, else on the side
//! with more room, cut to fit, so that it never covers what it drops from.
//!
//! [`Measured`] says where an element was laid out before its children are
//! placed, and can move them: a menu that turns out to need the other side
//! is moved there on the frame it is first drawn, not a frame later.

use gpui_kit::*;

/// How far a popup is kept from the edges of the window, as the kit keeps
/// its popups.
pub(crate) const EDGE: Pixels = px(8.);

/// The highest and the lowest a popup may reach, in window coordinates: the
/// window's edges, short of the frame a window with its own decorations
/// draws round its content and of [`EDGE`]. In a layer shown beyond the
/// window, the edges of the room it has there.
pub(crate) fn limits(window: &Window) -> (Pixels, Pixels) {
    if let Some(area) = window.beyond_window_area() {
        return (area.top() + EDGE, area.bottom() - EDGE);
    }
    let inset = window.client_inset().unwrap_or(px(0.));
    let (top, bottom) = match window.window_decorations() {
        Decorations::Server => (px(0.), px(0.)),
        Decorations::Client { tiling } => (
            if tiling.top { px(0.) } else { inset },
            if tiling.bottom { px(0.) } else { inset },
        ),
    };
    (top + EDGE, window.viewport_size().height - bottom - EDGE)
}

/// The room over and under `trigger` for a popup `gap` away from it, kept
/// within `limits`.
pub(crate) fn room(
    trigger: Bounds<Pixels>,
    gap: Pixels,
    (top, bottom): (Pixels, Pixels),
) -> (Pixels, Pixels) {
    (
        (trigger.top() - gap - top).max(px(0.)),
        (bottom - trigger.bottom() - gap).max(px(0.)),
    )
}

/// Whether a popup `height` tall opens over what it drops from, with
/// `above` and `below` of room there: on the side it `prefers_above` or
/// not while it fits, else on the other side if it fits there, else on the
/// side with more room.
pub(crate) fn opens_above(
    height: Pixels,
    above: Pixels,
    below: Pixels,
    prefers_above: bool,
) -> bool {
    let (fits_above, fits_below) = (height <= above, height <= below);
    if prefers_above {
        fits_above || (!fits_below && above >= below)
    } else {
        !fits_below && (fits_above || above > below)
    }
}

/// What a [`Measured`] element is told: where it was laid out. It answers
/// how far to move what it holds.
pub(crate) type OnBounds = Box<dyn FnMut(Bounds<Pixels>, &mut Window, &mut App) -> Point<Pixels>>;

/// An element drawn as it is, which hands where it was laid out to
/// `on_bounds` as it is placed, and moves itself by what that answers.
pub(crate) struct Measured<E> {
    inner: E,
    on_bounds: OnBounds,
}

impl<E: Element> Measured<E> {
    pub(crate) fn new(inner: E, on_bounds: OnBounds) -> Self {
        Self { inner, on_bounds }
    }
}

impl<E: Element> Element for Measured<E> {
    type RequestLayoutState = E::RequestLayoutState;
    type PrepaintState = (E::PrepaintState, Point<Pixels>);

    fn id(&self) -> Option<ElementId> {
        self.inner.id()
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        self.inner.source_location()
    }

    fn request_layout(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        self.inner.request_layout(id, inspector_id, window, cx)
    }

    fn prepaint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let shift = (self.on_bounds)(bounds, window, cx);
        let moved = Bounds::new(bounds.origin + shift, bounds.size);
        let inner = window.with_element_offset(shift, |window| {
            self.inner
                .prepaint(id, inspector_id, moved, state, window, cx)
        });
        (inner, shift)
    }

    fn paint(
        &mut self,
        id: Option<&GlobalElementId>,
        inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        state: &mut Self::RequestLayoutState,
        (inner, shift): &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let moved = Bounds::new(bounds.origin + *shift, bounds.size);
        self.inner
            .paint(id, inspector_id, moved, state, inner, window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::{opens_above, room};
    use gpui_kit::{Bounds, point, px, size};

    #[::core::prelude::v1::test]
    fn a_popup_keeps_the_side_it_prefers_while_it_fits() {
        assert!(!opens_above(px(100.), px(300.), px(100.), false));
        assert!(opens_above(px(100.), px(100.), px(300.), true));
    }

    #[::core::prelude::v1::test]
    fn a_popup_that_does_not_fit_turns_to_the_other_side_where_it_fits() {
        assert!(opens_above(px(200.), px(300.), px(100.), false));
        assert!(!opens_above(px(200.), px(100.), px(300.), true));
    }

    #[::core::prelude::v1::test]
    fn a_popup_that_fits_nowhere_takes_the_side_with_more_room() {
        assert!(opens_above(px(400.), px(300.), px(100.), false));
        assert!(!opens_above(px(400.), px(100.), px(300.), false));
        assert!(!opens_above(px(400.), px(100.), px(300.), true));
        // An even split keeps the side it prefers.
        assert!(!opens_above(px(400.), px(200.), px(200.), false));
        assert!(opens_above(px(400.), px(200.), px(200.), true));
    }

    #[::core::prelude::v1::test]
    fn the_room_leaves_the_gap_and_the_window_edges() {
        let trigger = Bounds::new(point(px(10.), px(300.)), size(px(80.), px(30.)));
        assert_eq!(
            room(trigger, px(4.), (px(8.), px(392.))),
            (px(288.), px(58.))
        );
        // A trigger past the bottom edge has no room under it.
        let low = Bounds::new(point(px(10.), px(380.)), size(px(80.), px(30.)));
        assert_eq!(room(low, px(4.), (px(8.), px(392.))).1, px(0.));
    }
}
