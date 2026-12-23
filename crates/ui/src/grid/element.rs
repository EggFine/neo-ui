// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The element that paints a [`DataGrid`] and takes the pointer and the
//! wheel for it: one element for the whole grid, no element per cell.

use gpui_kit::{
    App, Bounds, CursorStyle, DispatchPhase, Element, ElementId, ElementInputHandler, Entity,
    GlobalElementId, Hitbox, HitboxBehavior, InspectorElementId, LayoutId, MouseDownEvent,
    MouseMoveEvent, MouseUpEvent, Pixels, ScrollEvent, Style, Window, relative,
};

use super::delegate::GridDelegate;
use super::floats::{self, Built};
use super::frame::Frame;
use super::{DataGrid, Drag, paint};

/// Paints a [`DataGrid`]: see [`paint`] for what goes on in which order.
pub(crate) struct GridElement<D: GridDelegate> {
    grid: Entity<DataGrid<D>>,
}

impl<D: GridDelegate> GridElement<D> {
    pub(crate) fn new(grid: Entity<DataGrid<D>>) -> Self {
        Self { grid }
    }
}

pub(crate) struct Prepainted {
    frame: Frame,
    hitbox: Hitbox,
    /// The cells' buttons, which a pointer presses, in a grid only read too.
    buttons: Vec<Hitbox>,
    grips: Vec<(Hitbox, CursorStyle)>,
    /// The app's items, over the cells, the buttons and the fill handle.
    floats: Vec<Built>,
}

impl<D: GridDelegate> Element for GridElement<D> {
    type RequestLayoutState = ();
    type PrepaintState = Prepainted;

    fn id(&self) -> Option<ElementId> {
        None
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
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = relative(1.).into();
        (window.request_layout(style, [], cx), ())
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
        let mut frame = self.grid.update(cx, |grid, cx| {
            let frame = grid.prepare(bounds, window, cx);
            grid.asked = frame.asked;
            frame
        });
        let hitbox = window.insert_hitbox(bounds, HitboxBehavior::Normal);
        // The cells' buttons, under the grips: the fill handle is over them.
        let buttons = frame
            .panes
            .iter()
            .flat_map(|pane| pane.buttons.iter())
            .map(|button| window.insert_hitbox(button.clip, HitboxBehavior::Normal))
            .collect();
        let grips = frame
            .grips
            .iter()
            .map(|(bounds, cursor)| {
                (
                    window.insert_hitbox(
                        bounds.intersect(&frame.geometry.bounds),
                        HitboxBehavior::Normal,
                    ),
                    *cursor,
                )
            })
            .collect();
        // The app's items, made once the grid is no longer being updated
        // (one may read it), taking the pointer from the cells under them.
        let placed = std::mem::take(&mut frame.floats);
        let floats = floats::build(placed, window, cx);
        Prepainted {
            frame,
            hitbox,
            buttons,
            grips,
            floats,
        }
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut Self::RequestLayoutState,
        state: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let (read_only, filling) = {
            let grid = self.grid.read(cx);
            (
                grid.is_read_only(),
                matches!(grid.drag, Some(Drag::Fill { .. })),
            )
        };
        for button in &state.buttons {
            window.set_cursor_style(CursorStyle::PointingHand, button);
        }
        if !read_only {
            for (grip, cursor) in &state.grips {
                window.set_cursor_style(*cursor, grip);
            }
        }
        // The fill handle's cross stays while it is dragged.
        if filling {
            window.set_window_cursor_style(CursorStyle::Crosshair);
        }
        if state.frame.animating {
            window.request_animation_frame();
        }
        paint::paint_cells(&state.frame, bounds, window, cx);

        // Text typed, or composed, while the grid has the focus starts
        // editing; while editing, the field takes it.
        let (focus, editing, edit) = {
            let grid = self.grid.read(cx);
            (
                grid.focus.clone(),
                grid.edit.read(cx).is_editing(),
                grid.edit.clone(),
            )
        };
        // The field has been laid out, over the cell or in the bar: where
        // its caret is now is known.
        edit.update(cx, |edit, cx| edit.tell_caret(cx));
        if !editing {
            window.handle_input(
                &focus,
                ElementInputHandler::new(bounds, self.grid.clone()),
                cx,
            );
        }

        let grid = self.grid.clone();
        let hitbox = state.hitbox.clone();
        window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble && hitbox.is_hovered(window) {
                grid.update(cx, |grid, cx| grid.mouse_down(event, window, cx));
            }
        });
        let grid = self.grid.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble {
                grid.update(cx, |grid, cx| grid.mouse_move(event, window, cx));
            }
        });
        let grid = self.grid.clone();
        window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble {
                grid.update(cx, |grid, cx| grid.mouse_up(event, window, cx));
            }
        });
        let grid = self.grid.clone();
        let hitbox = state.hitbox.clone();
        window.on_mouse_event(move |event: &ScrollEvent, phase, window, cx| {
            if phase == DispatchPhase::Bubble && hitbox.should_handle_scroll(window) {
                grid.update(cx, |grid, cx| grid.wheel(event, cx));
            }
        });

        // The app's items over the cells, and over them the headers: the
        // items' own handlers, registered after the grid's, hear the
        // pointer first.
        floats::paint(&mut state.floats, window, cx);
        paint::paint_chrome(&state.frame, bounds, window, cx);
    }
}
