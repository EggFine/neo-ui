// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The pointer and the wheel on a grid: clicks and drags that select, a
//! cell's button pressed, the headers and the corner, a header's edge
//! dragged to resize or clicked twice to fit (just past it where lines are
//! hidden, the last of them, which opens), the fill handle dragged or
//! clicked twice (see `fill`), a drag past the edge scrolling on, the
//! wheel.

use std::time::Duration;

use gpui_kit::base::AutoScroll;
use gpui_kit::{
    Bounds, Context, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels, Point,
    ScrollDelta, ScrollEvent, Window, point, px, size,
};
use neo_look::Motion;

use super::delegate::GridDelegate;
use super::hit::Divider;
use super::types::{CommitMove, GridCell, GridHit, GridRange};
use super::{DataGrid, GridEvent, GridSelection};

/// What a held mouse button is doing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Drag {
    /// Selecting cells.
    Cells,
    /// Selecting whole columns or rows from their headers.
    Columns,
    Rows,
    /// Pointing at the cells a formula being typed refers to.
    Point,
    /// The fill handle: the selection it started from, and the range it
    /// reaches now.
    Fill {
        from: GridRange,
        to: GridRange,
    },
    /// A header's edge: the line it follows, where the pointer took it,
    /// the line's size then and now (logical).
    Resize {
        divider: Divider,
        from: Pixels,
        start: f32,
        size: f32,
    },
}

/// Rows a wheel notch scrolls, and columns.
const WHEEL_ROWS: f64 = 3.;
const WHEEL_COLUMNS: f64 = 1.;
/// How far a touchpad's pixels zoom, per notch.
const PIXELS_PER_NOTCH: f32 = 50.;

impl<D: GridDelegate> DataGrid<D> {
    pub(crate) fn mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        // A cell's button opens what it is for, the selection as it was;
        // what was being typed is kept first.
        if event.button == MouseButton::Left
            && let Some(cell) = self.button_at(event.position)
        {
            cx.stop_propagation();
            if self.edit.read(cx).is_editing()
                && self.commit_edit(CommitMove::Stay, window, cx).is_err()
            {
                return;
            }
            window.focus(&self.focus, cx);
            if let Some(bounds) = self.cell_button_bounds(cell) {
                self.press_button(cell, bounds, cx);
            }
            return;
        }
        // While a formula is typed, a press on a cell after an operator
        // points at it, and a drag on from there stretches the range.
        if event.button == MouseButton::Left
            && let Some(GridHit::Cell(at)) =
                self.geometry.hit(&self.rows, &self.cols, event.position)
            && self.point_click(at, event.modifiers.shift, window, cx)
        {
            cx.stop_propagation();
            self.drag = Some(Drag::Point);
            return;
        }
        // A press elsewhere keeps what was being typed, as Enter does but
        // without moving; what the delegate refuses stays in the field.
        if self.edit.read(cx).is_editing()
            && matches!(event.button, MouseButton::Left | MouseButton::Right)
            && self.commit_edit(CommitMove::Stay, window, cx).is_err()
        {
            cx.stop_propagation();
            return;
        }
        window.focus(&self.focus, cx);
        self.tab_from = None;
        let at = event.position;
        let geometry = self.geometry.clone();
        match event.button {
            MouseButton::Left => {}
            MouseButton::Right => {
                let Some(hit) = geometry.hit(&self.rows, &self.cols, at) else {
                    return;
                };
                if !self.hit_selected(hit) {
                    self.press(hit, false, false, cx);
                }
                cx.emit(GridEvent::ContextMenu { hit, position: at });
                cx.stop_propagation();
                return;
            }
            _ => return,
        }
        // The fill handle wins over the cell under it.
        if self.on_fill_handle(at, cx) {
            cx.stop_propagation();
            self.press_fill_handle(event.click_count, cx);
            return;
        }
        if !self.read_only
            && let Some(divider) = geometry.divider(&self.rows, &self.cols, at)
        {
            cx.stop_propagation();
            if event.click_count >= 2 {
                self.drag = None;
                self.fit(divider, window, cx);
                return;
            }
            let (from, start) = match divider {
                Divider::Column(col) => (at.x, self.cols.size(col)),
                Divider::Row(row) => (at.y, self.rows.size(row)),
            };
            self.drag = Some(Drag::Resize {
                divider,
                from,
                start,
                size: start,
            });
            cx.notify();
            return;
        }
        let Some(hit) = geometry.hit(&self.rows, &self.cols, at) else {
            return;
        };
        cx.stop_propagation();
        let shift = event.modifiers.shift;
        let adding = event.modifiers.secondary(cx) && !shift;
        self.press(hit, shift, adding, cx);
        // A double click edits the cell, the caret at the end of its text.
        if event.click_count >= 2
            && !shift
            && !adding
            && matches!(hit, GridHit::Cell(_))
            && self.begin_edit(None, window, cx)
        {
            return;
        }
        self.drag = Some(match hit {
            GridHit::Cell(_) | GridHit::CellButton(_) => Drag::Cells,
            GridHit::ColumnHeader(_) => Drag::Columns,
            GridHit::RowHeader(_) => Drag::Rows,
            GridHit::Corner => return,
        });
    }

    /// Whether what `hit` is over is selected already, so a right click
    /// keeps the selection.
    fn hit_selected(&self, hit: GridHit) -> bool {
        let last_row = self.rows.count().saturating_sub(1);
        let last_col = self.cols.count().saturating_sub(1);
        let ranges = self.selection.ranges();
        match hit {
            GridHit::Cell(at) | GridHit::CellButton(at) => self.selection.contains(at),
            GridHit::ColumnHeader(col) => ranges.iter().any(|range| {
                range.cols().contains(&col) && range.start.row == 0 && range.end.row == last_row
            }),
            GridHit::RowHeader(row) => ranges.iter().any(|range| {
                range.rows().contains(&row) && range.start.col == 0 && range.end.col == last_col
            }),
            GridHit::Corner => ranges.iter().any(|range| {
                range.start == GridCell::default() && range.end == GridCell::new(last_row, last_col)
            }),
        }
    }

    /// A press on `hit`: select it, extend to it (`shift`) or add it
    /// (`adding`, Ctrl).
    fn press(&mut self, hit: GridHit, shift: bool, adding: bool, cx: &mut Context<Self>) {
        let last = GridCell::new(
            self.rows.count().saturating_sub(1),
            self.cols.count().saturating_sub(1),
        );
        let top = self.first_row_in_view();
        let left = self.first_col_in_view();
        let next = match hit {
            GridHit::Cell(at) | GridHit::CellButton(at) => {
                let merge = self.merges.at(at).unwrap_or(GridRange::cell(at));
                if shift {
                    self.selection.extended(at, &self.merges)
                } else if adding {
                    self.selection.adding(merge, merge.start)
                } else {
                    GridSelection::whole(merge)
                }
            }
            GridHit::ColumnHeader(col) => {
                if shift {
                    let anchor = self.selection.anchor();
                    let from = GridCell::new(0, anchor.col);
                    GridSelection::range(from, GridCell::new(last.row, col))
                        .with_earlier(self.earlier())
                        .with_active(self.selection.active())
                } else {
                    let range = GridRange::new(GridCell::new(0, col), GridCell::new(last.row, col));
                    let active = GridCell::new(top, col);
                    let picked = if adding {
                        self.selection.adding(range, active)
                    } else {
                        GridSelection::whole(range).with_active(active)
                    };
                    with_anchor(picked, GridCell::new(0, col), GridCell::new(last.row, col))
                }
            }
            GridHit::RowHeader(row) => {
                if shift {
                    let anchor = self.selection.anchor();
                    let from = GridCell::new(anchor.row, 0);
                    GridSelection::range(from, GridCell::new(row, last.col))
                        .with_earlier(self.earlier())
                        .with_active(self.selection.active())
                } else {
                    let range = GridRange::new(GridCell::new(row, 0), GridCell::new(row, last.col));
                    let active = GridCell::new(row, left);
                    let picked = if adding {
                        self.selection.adding(range, active)
                    } else {
                        GridSelection::whole(range).with_active(active)
                    };
                    with_anchor(picked, GridCell::new(row, 0), GridCell::new(row, last.col))
                }
            }
            GridHit::Corner => {
                GridSelection::range(GridCell::default(), last).with_active(self.selection.active())
            }
        };
        if let GridHit::Cell(at) | GridHit::CellButton(at) = hit {
            self.reveal = Some(at);
        }
        self.select(next, cx);
    }

    /// The ranges before the last, which Shift does not touch.
    fn earlier(&self) -> Vec<GridRange> {
        let ranges = self.selection.ranges();
        ranges[..ranges.len().saturating_sub(1)].to_vec()
    }

    /// The first row and column of the unfrozen part in view.
    fn first_row_in_view(&self) -> u32 {
        let free = self.geometry.free_bounds();
        let y = f64::from(free.top() - self.geometry.bounds.top()) + 0.5;
        self.geometry
            .row_at(&self.rows, y)
            .unwrap_or(self.frozen.0.min(self.rows.count().saturating_sub(1)))
    }

    fn first_col_in_view(&self) -> u32 {
        let free = self.geometry.free_bounds();
        let x = f64::from(free.left() - self.geometry.bounds.left()) + 0.5;
        self.geometry
            .col_at(&self.cols, x)
            .unwrap_or(self.frozen.1.min(self.cols.count().saturating_sub(1)))
    }

    pub(crate) fn mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(drag) = self.drag else {
            return;
        };
        if event.pressed_button != Some(MouseButton::Left) {
            self.end_drag(cx);
            return;
        }
        let at = event.position;
        match drag {
            Drag::Resize {
                divider,
                from,
                start,
                ..
            } => {
                let moved = match divider {
                    Divider::Column(_) => at.x - from,
                    Divider::Row(_) => at.y - from,
                };
                let size = (start + f32::from(moved) / self.zoom.max(0.01)).max(0.);
                self.drag = Some(Drag::Resize {
                    divider,
                    from,
                    start,
                    size,
                });
                cx.notify();
            }
            Drag::Cells | Drag::Columns | Drag::Rows | Drag::Fill { .. } => {
                self.pointer = Some(at);
                self.drag_to(at, cx);
                self.near_edges(at, cx);
            }
            Drag::Point => {
                let cell = self.geometry.nearest_cell(&self.rows, &self.cols, at);
                self.point_drag(cell, window, cx);
            }
        }
    }

    /// The selection a drag reaches with the pointer at `at`.
    fn drag_to(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(drag) = self.drag else {
            return;
        };
        if let Drag::Fill { .. } = drag {
            self.fill_drag_to(at, cx);
            return;
        }
        let cell = self.geometry.nearest_cell(&self.rows, &self.cols, at);
        let last = GridCell::new(
            self.rows.count().saturating_sub(1),
            self.cols.count().saturating_sub(1),
        );
        let next = match drag {
            Drag::Cells => self.selection.extended(cell, &self.merges),
            Drag::Columns => {
                let anchor = self.selection.anchor();
                with_anchor(
                    GridSelection::range(anchor, GridCell::new(last.row, cell.col))
                        .with_earlier(self.earlier())
                        .with_active(self.selection.active()),
                    GridCell::new(0, anchor.col),
                    GridCell::new(last.row, cell.col),
                )
            }
            Drag::Rows => {
                let anchor = self.selection.anchor();
                with_anchor(
                    GridSelection::range(anchor, GridCell::new(cell.row, last.col))
                        .with_earlier(self.earlier())
                        .with_active(self.selection.active()),
                    GridCell::new(anchor.row, 0),
                    GridCell::new(cell.row, last.col),
                )
            }
            Drag::Resize { .. } | Drag::Point | Drag::Fill { .. } => return,
        };
        self.select(next, cx);
    }

    /// Near or past an edge of the unfrozen part, a drag scrolls on that
    /// way, faster the further out; both ways at once at a corner.
    fn near_edges(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let free = self.geometry.free_bounds();
        let speed = edge_speed(at, free, self.drag);
        if speed == (0., 0.) {
            self.auto_scroll = None;
            return;
        }
        if self.auto_scroll.is_some() {
            return;
        }
        self.auto_scroll = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                let going = this
                    .update(cx, |grid, cx| grid.auto_step(cx))
                    .unwrap_or(false);
                if !going {
                    break;
                }
            }
        }));
    }

    /// One step of a drag's scrolling: returns whether to go on.
    fn auto_step(&mut self, cx: &mut Context<Self>) -> bool {
        let (Some(at), Some(drag)) = (self.pointer, self.drag) else {
            self.auto_scroll = None;
            return false;
        };
        let free = self.geometry.free_bounds();
        let (dx, dy) = edge_speed(at, free, Some(drag));
        if (dx, dy) == (0., 0.) {
            self.auto_scroll = None;
            return false;
        }
        let z = f64::from(self.zoom.max(0.01));
        {
            let mut scroll = self.scroll.borrow_mut();
            let (x, y) = (
                scroll.target_x + f64::from(dx) / z,
                scroll.target_y + f64::from(dy) / z,
            );
            scroll.jump(x, y);
            self.geometry.scroll_x = scroll.x;
            self.geometry.scroll_y = scroll.y;
        }
        self.drag_to(at, cx);
        cx.notify();
        true
    }

    pub(crate) fn mouse_up(
        &mut self,
        event: &MouseUpEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.button != MouseButton::Left {
            return;
        }
        let _ = window;
        self.end_drag(cx);
    }

    fn end_drag(&mut self, cx: &mut Context<Self>) {
        let Some(drag) = self.drag.take() else {
            return;
        };
        self.pointer = None;
        self.auto_scroll = None;
        // The name box shows the active cell again, not the range's size.
        self.sync_edit(cx);
        if let Drag::Fill { from, to } = drag {
            self.end_fill(from, to, cx);
        }
        if let Drag::Resize {
            divider,
            start,
            size,
            ..
        } = drag
            && (size - start).abs() >= 0.5
        {
            self.resized(divider, px(size.round()), cx);
        }
        cx.notify();
    }

    /// Tells the owner that the line of `divider`, and the others selected
    /// whole with it, are to be `size`.
    fn resized(&mut self, divider: Divider, size: Pixels, cx: &mut Context<Self>) {
        let ranges = self.selection.ranges();
        let last_row = self.rows.count().saturating_sub(1);
        let last_col = self.cols.count().saturating_sub(1);
        match divider {
            Divider::Column(col) => {
                let whole: Vec<&GridRange> = ranges
                    .iter()
                    .filter(|range| range.start.row == 0 && range.end.row == last_row)
                    .collect();
                let cols = if whole.iter().any(|range| range.cols().contains(&col)) {
                    let mut cols: Vec<u32> = whole.iter().flat_map(|range| range.cols()).collect();
                    cols.sort_unstable();
                    cols.dedup();
                    cols
                } else {
                    vec![col]
                };
                cx.emit(GridEvent::ColumnsResized { cols, size });
            }
            Divider::Row(row) => {
                let whole: Vec<&GridRange> = ranges
                    .iter()
                    .filter(|range| range.start.col == 0 && range.end.col == last_col)
                    .collect();
                let rows = if whole.iter().any(|range| range.rows().contains(&row)) {
                    let mut rows: Vec<u32> = whole.iter().flat_map(|range| range.rows()).collect();
                    rows.sort_unstable();
                    rows.dedup();
                    rows
                } else {
                    vec![row]
                };
                cx.emit(GridEvent::RowsResized { rows, size });
            }
        }
    }

    /// A double click on a header's edge: the delegate fits the line. A
    /// hidden line it gives no size for opens at the default size.
    fn fit(&mut self, divider: Divider, window: &mut Window, cx: &mut Context<Self>) {
        let (fitted, axis, ix) = match divider {
            Divider::Column(col) => (self.delegate.fit_column(col, window, cx), &self.cols, col),
            Divider::Row(row) => (self.delegate.fit_row(row, window, cx), &self.rows, row),
        };
        let default = axis.default_size();
        let fitted = fitted.or_else(|| (axis.is_hidden(ix) && default > 0.).then(|| px(default)));
        if let Some(size) = fitted {
            self.resized(divider, size.max(px(0.)), cx);
        }
    }

    pub(crate) fn wheel(&mut self, event: &ScrollEvent, cx: &mut Context<Self>) {
        let modifiers = event.modifiers;
        if modifiers.secondary(cx) {
            let notches = match event.delta {
                ScrollDelta::Lines(lines) | ScrollDelta::Pages(lines) => lines.y,
                ScrollDelta::Pixels(pixels) => f32::from(pixels.y) / PIXELS_PER_NOTCH,
            };
            if notches != 0. && notches.is_finite() {
                cx.emit(GridEvent::ZoomBy(notches));
            }
            cx.stop_propagation();
            return;
        }
        let z = f64::from(self.zoom.max(0.01));
        let (view_x, view_y) = self.geometry.free_view();
        let smooth = neo_look::motion(cx) == Motion::Full;
        let (mut dx, mut dy, eased) = match event.delta {
            ScrollDelta::Lines(lines) => (
                -f64::from(lines.x) * WHEEL_COLUMNS * f64::from(self.cols.default_size()),
                -f64::from(lines.y) * WHEEL_ROWS * f64::from(self.rows.default_size()),
                smooth,
            ),
            ScrollDelta::Pages(pages) => (
                -f64::from(pages.x) * view_x,
                -f64::from(pages.y) * view_y,
                smooth,
            ),
            ScrollDelta::Pixels(pixels) => {
                (-f64::from(pixels.x) / z, -f64::from(pixels.y) / z, false)
            }
        };
        // Shift turns a wheel that only goes up and down sideways, a column
        // a notch.
        if modifiers.shift && dx == 0. {
            dx = match event.delta {
                ScrollDelta::Lines(lines) => {
                    -f64::from(lines.y) * WHEEL_COLUMNS * f64::from(self.cols.default_size())
                }
                _ => dy,
            };
            dy = 0.;
        }
        // An eased move goes on in the frames drawn from here: the grid
        // asks for each next one as it paints (see `GridElement::paint`),
        // where a frame can be asked for. A handler has no view being drawn
        // to ask for one.
        let moved = self.scroll.borrow_mut().wheel(dx, dy, eased);
        if moved {
            cx.stop_propagation();
            cx.notify();
        }
        // A drag that wheels on keeps selecting where the pointer is.
        if self.drag.is_some()
            && let Some(at) = self.pointer
        {
            self.drag_to(at, cx);
        }
    }
}

/// The selection `selection` with its last range anchored at `anchor` and
/// led from `lead`: how whole rows and columns go on being extended.
fn with_anchor(selection: GridSelection, anchor: GridCell, lead: GridCell) -> GridSelection {
    let active = selection.active();
    let earlier = selection.ranges()[..selection.ranges().len().saturating_sub(1)].to_vec();
    GridSelection::range(anchor, lead)
        .with_earlier(earlier)
        .with_active(active)
}

/// How fast a drag at `at` scrolls each way, pixels a step: from the kit's
/// reckoning along each axis of `free`. Dragging headers scrolls only along
/// them.
fn edge_speed(at: Point<Pixels>, free: Bounds<Pixels>, drag: Option<Drag>) -> (f32, f32) {
    let across = Bounds::new(
        point(free.origin.y, free.origin.x),
        size(free.size.height, free.size.width),
    );
    let dx = match drag {
        Some(Drag::Rows) => None,
        _ => AutoScroll::compute_delta(at.x, across),
    };
    let dy = match drag {
        Some(Drag::Columns) => None,
        _ => AutoScroll::compute_delta(at.y, free),
    };
    (dx.map_or(0., f32::from), dy.map_or(0., f32::from))
}
