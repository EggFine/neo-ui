// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The fill handle, as Excel has it: a small square at the bottom right of
//! a lone selection's outline. Dragged one way (down, up, right or left),
//! it stretches the selection to the line under the pointer; dragged back
//! inside, it cuts it short; a double click reaches down as far as the
//! column beside holds data. On release the grid selects what was reached
//! and asks the owner to fill it with [`GridEvent::FillRequested`]: what
//! the new cells hold is the owner's to decide.

use gpui_kit::{App, Bounds, Context, Pixels, Point, point, px, size};

use super::delegate::{GridDelegate, is_filled};
use super::hit::{Geometry, Pane};
use super::types::{Direction, GridCell, GridRange};
use super::{DataGrid, Drag, GridEvent, GridSelection};

/// The handle's square at 100%, logical pixels, and the ring of paper
/// round it.
const HANDLE: f32 = 6.;
const HANDLE_RING: f32 = 1.;
/// How far round the handle the pointer still takes it.
const HANDLE_GRAB: f32 = 2.;

/// Where the fill handle is drawn in a frame, in the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct FillHandle {
    /// The ring of paper, and the square in the outline's colour inside it.
    pub(crate) ring: Bounds<Pixels>,
    pub(crate) square: Bounds<Pixels>,
    /// Where the pointer takes it: a little more, kept off the headers.
    pub(crate) grab: Bounds<Pixels>,
}

impl<D: GridDelegate> DataGrid<D> {
    /// The handle for the frame laid out as `geometry`, with `panes`: at the
    /// bottom right of the one selected range, when the grid may be changed
    /// and nothing is edited, and only where that corner is in view in its
    /// own pane (not scrolled away, nor under the frozen part). A whole
    /// column's corner is the sheet's last row, so it is seldom seen.
    pub(crate) fn fill_handle(
        &self,
        geometry: &Geometry,
        panes: &[Pane],
        cx: &App,
    ) -> Option<FillHandle> {
        let [range] = self.selection.ranges() else {
            return None;
        };
        if self.read_only || self.edit.read(cx).is_editing() {
            return None;
        }
        let end = range.end;
        let frozen = self.frozen;
        let pane = panes.iter().find(|pane| {
            (pane.rows.start < frozen.0) == (end.row < frozen.0)
                && (pane.cols.start < frozen.1) == (end.col < frozen.1)
        })?;
        let z = f64::from(geometry.zoom.max(0.01));
        let x = geometry.col_left(&self.cols, end.col) + f64::from(self.cols.size(end.col)) * z;
        let y = geometry.row_top(&self.rows, end.row) + f64::from(self.rows.size(end.row)) * z;
        let corner = geometry.bounds.origin + point(px(x as f32), px(y as f32));
        let clip = pane.clip;
        let half_px = px(0.5);
        let shown = corner.x > clip.left()
            && corner.x <= clip.right() + half_px
            && corner.y > clip.top()
            && corner.y <= clip.bottom() + half_px;
        if !shown {
            return None;
        }
        let side = px((HANDLE * geometry.zoom.clamp(0.5, 2.)).round().max(3.));
        let square = Bounds::centered_at(corner, size(side, side));
        let ring = square.dilate(px(HANDLE_RING));
        Some(FillHandle {
            ring,
            square,
            grab: ring
                .dilate(px(HANDLE_GRAB))
                .intersect(&geometry.cells_area()),
        })
    }

    /// Whether a press at `at` takes the fill handle, as it was last drawn.
    pub(crate) fn on_fill_handle(&self, at: Point<Pixels>, cx: &App) -> bool {
        self.fill_grab.is_some_and(|grab| grab.contains(&at))
            && self.selection.ranges().len() == 1
            && !self.read_only
            && !self.edit.read(cx).is_editing()
    }

    /// A press on the handle: a drag starts from the selection, or, the
    /// second press of a double click, the selection is filled down.
    pub(crate) fn press_fill_handle(&mut self, clicks: usize, cx: &mut Context<Self>) {
        let from = self.selection.last();
        if clicks >= 2 {
            self.drag = None;
            if let Some(to) = self.fill_down_reach(from, cx) {
                self.end_fill(from, to, cx);
            }
            return;
        }
        self.drag = Some(Drag::Fill { from, to: from });
        cx.notify();
    }

    /// A drag of the handle with the pointer at `at`: the range it reaches.
    pub(crate) fn fill_drag_to(&mut self, at: Point<Pixels>, cx: &mut Context<Self>) {
        let Some(Drag::Fill { from, to }) = self.drag else {
            return;
        };
        let reached = self.fill_target(from, at);
        if reached != to {
            self.drag = Some(Drag::Fill { from, to: reached });
            cx.notify();
        }
    }

    /// Escape during a drag of the handle: it ends with nothing filled.
    /// Returns whether one was under way.
    pub(crate) fn cancel_fill(&mut self) -> bool {
        if !matches!(self.drag, Some(Drag::Fill { .. })) {
            return false;
        }
        self.drag = None;
        self.pointer = None;
        self.auto_scroll = None;
        true
    }

    /// Where a drag of the handle from `from` reaches with the pointer at
    /// `at`: `from` stretched one way, down, up, right or left, whichever
    /// the pointer has gone farther past that edge, to the line under it;
    /// with the pointer back inside, cut short to the row (or column) under
    /// it from the bottom (or the right). Merges it touches are taken whole.
    pub(crate) fn fill_target(&self, from: GridRange, at: Point<Pixels>) -> GridRange {
        let geometry = &self.geometry;
        let cell = geometry.nearest_cell(&self.rows, &self.cols, at);
        let edges = geometry.range_bounds(&self.rows, &self.cols, from);
        let past = [
            (f32::from(at.y - edges.bottom()), Direction::Down),
            (f32::from(edges.top() - at.y), Direction::Up),
            (f32::from(at.x - edges.right()), Direction::Right),
            (f32::from(edges.left() - at.x), Direction::Left),
        ];
        let way = past
            .into_iter()
            .filter(|(by, _)| *by > 0.)
            .max_by(|one, other| one.0.total_cmp(&other.0))
            .map(|(_, way)| way);
        let (start, end) = (from.start, from.end);
        let to = match way {
            Some(Direction::Down) => {
                GridRange::new(start, GridCell::new(cell.row.max(end.row), end.col))
            }
            Some(Direction::Up) => {
                GridRange::new(GridCell::new(cell.row.min(start.row), start.col), end)
            }
            Some(Direction::Right) => {
                GridRange::new(start, GridCell::new(end.row, cell.col.max(end.col)))
            }
            Some(Direction::Left) => {
                GridRange::new(GridCell::new(start.row, cell.col.min(start.col)), end)
            }
            None => {
                // Back inside: fewer rows or fewer columns, whichever the
                // pointer has come farther in from the bottom right.
                let row = cell.row.clamp(start.row, end.row);
                let col = cell.col.clamp(start.col, end.col);
                let (rows, cols) = (row < end.row, col < end.col);
                let up = f32::from(edges.bottom() - at.y);
                let left = f32::from(edges.right() - at.x);
                if rows && (!cols || up >= left) {
                    GridRange::new(start, GridCell::new(row, end.col))
                } else if cols {
                    GridRange::new(start, GridCell::new(end.row, col))
                } else {
                    from
                }
            }
        };
        self.merges.expand(to)
    }

    /// A double click on the handle: down from the selection as far as the
    /// run of filled cells beside it goes, the column to the left, or, if
    /// that is empty in the selection's top row, the one to the right.
    /// `None` when neither holds anything there, or the run stops in the
    /// selection.
    pub(crate) fn fill_down_reach(&self, from: GridRange, cx: &App) -> Option<GridRange> {
        let used = self.delegate.used_range(cx);
        let filled = |at: GridCell| is_filled(&self.delegate, used, at, cx);
        let last_row = self.rows.count().checked_sub(1)?;
        let top = from.start.row;
        let beside = [
            from.start.col.checked_sub(1),
            from.end
                .col
                .checked_add(1)
                .filter(|col| *col < self.cols.count()),
        ];
        let col = beside
            .into_iter()
            .flatten()
            .find(|col| filled(GridCell::new(top, *col)))?;
        let start = GridCell::new(top, col);
        let below = GridCell::new(top + 1, col);
        let end = if top < last_row && filled(below) {
            self.delegate
                .data_edge(start, Direction::Down, cx)
                .row
                .clamp(top, last_row)
        } else {
            top
        };
        (end > from.end.row).then(|| {
            self.merges
                .expand(GridRange::new(from.start, GridCell::new(end, from.end.col)))
        })
    }

    /// A fill from `from` to `to` is let go of: `to` is selected, the
    /// active cell kept, and the owner asked to fill it. Nothing when
    /// nothing changed.
    pub(crate) fn end_fill(&mut self, from: GridRange, to: GridRange, cx: &mut Context<Self>) {
        if to == from {
            return;
        }
        let next = self.fill_selection(from, to);
        self.select(next, cx);
        cx.emit(GridEvent::FillRequested { from, to });
    }

    /// `to` as the selection after a fill from `from`: anchored at the
    /// corner nearest where `from` was, the active cell where it was if it
    /// is still in `to`.
    fn fill_selection(&self, from: GridRange, to: GridRange) -> GridSelection {
        let (anchor, active) = (self.selection.anchor(), self.selection.active());
        let near_start =
            |at: u32, low: u32, high: u32| at.saturating_sub(low) <= high.saturating_sub(at);
        let (anchor_row, lead_row) = if near_start(anchor.row, from.start.row, from.end.row) {
            (to.start.row, to.end.row)
        } else {
            (to.end.row, to.start.row)
        };
        let (anchor_col, lead_col) = if near_start(anchor.col, from.start.col, from.end.col) {
            (to.start.col, to.end.col)
        } else {
            (to.end.col, to.start.col)
        };
        let anchor = GridCell::new(anchor_row, anchor_col);
        let anchor_merge = self.merges.at(anchor).map_or(anchor, |merge| merge.start);
        GridSelection::range(anchor, GridCell::new(lead_row, lead_col))
            .with_active(anchor_merge)
            .with_active(active)
    }
}
