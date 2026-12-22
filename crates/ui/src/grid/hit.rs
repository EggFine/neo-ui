// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Where things are on screen: the headers, the four panes frozen rows and
//! columns make, the cells in them, and what a point is over.
//!
//! Positions along the sheet are logical pixels at 100% in `f64`; the
//! scroll is how far the unfrozen part has moved, from where the frozen
//! lines end. On screen they are the logical size times the zoom.

use std::ops::Range;

use gpui_kit::{Bounds, Pixels, Point, Size, point, px, size};

use super::axis::AxisSizes;
use super::types::{GridCell, GridHit, GridRange};

/// How near a header's edge, either side, the pointer grabs it to resize.
pub(crate) const GRIP: f32 = 4.;

/// The grid as it was laid out: enough to find what is where.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Geometry {
    /// The grid, in the window.
    pub(crate) bounds: Bounds<Pixels>,
    pub(crate) zoom: f32,
    /// How wide the row headers are and how tall the column headers; both
    /// 0 without headers.
    pub(crate) header: Size<Pixels>,
    /// Frozen rows and columns, and how far they reach (logical).
    pub(crate) frozen: (u32, u32),
    pub(crate) frozen_height: f64,
    pub(crate) frozen_width: f64,
    /// How far the unfrozen part is scrolled (logical).
    pub(crate) scroll_x: f64,
    pub(crate) scroll_y: f64,
}

impl Default for Geometry {
    fn default() -> Self {
        Self {
            bounds: Bounds::default(),
            zoom: 1.,
            header: Size::default(),
            frozen: (0, 0),
            frozen_height: 0.,
            frozen_width: 0.,
            scroll_x: 0.,
            scroll_y: 0.,
        }
    }
}

/// A header's edge the pointer is on: the column or row before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Divider {
    Column(u32),
    Row(u32),
}

/// One of the four parts frozen panes make, and the lines it shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Pane {
    pub(crate) rows: Range<u32>,
    pub(crate) cols: Range<u32>,
    /// Where it is drawn, in the window.
    pub(crate) clip: Bounds<Pixels>,
    /// Whether its rows and its columns move with the scroll: the frozen
    /// ones stay.
    pub(crate) scrolled: (bool, bool),
}

/// How far past a pane the edges of a range it draws are kept, on screen:
/// farther ones are brought in, so that those near the view stay exact.
const FAR: f64 = 100_000.;

impl Geometry {
    fn zoom(&self) -> f64 {
        f64::from(self.zoom.max(0.01))
    }

    /// The left of column `col`, from the grid's left, on screen.
    pub(crate) fn col_left(&self, cols: &AxisSizes, col: u32) -> f64 {
        self.col_left_in(cols, col, col >= self.frozen.1)
    }

    /// The left of column `col` as a pane puts it, whichever part the
    /// column is in: unscrolled in the panes of the frozen columns, at the
    /// scroll in those of the others (`scrolled`).
    pub(crate) fn col_left_in(&self, cols: &AxisSizes, col: u32, scrolled: bool) -> f64 {
        let z = self.zoom();
        let header = f64::from(self.header.width);
        if scrolled {
            header
                + self.frozen_width * z
                + (cols.start(col) - self.frozen_width - self.scroll_x) * z
        } else {
            header + cols.start(col) * z
        }
    }

    /// The top of row `row`, from the grid's top, on screen.
    pub(crate) fn row_top(&self, rows: &AxisSizes, row: u32) -> f64 {
        self.row_top_in(rows, row, row >= self.frozen.0)
    }

    /// The top of row `row` as a pane puts it, whichever part the row is
    /// in: unscrolled in the panes of the frozen rows, at the scroll in
    /// those of the others (`scrolled`).
    pub(crate) fn row_top_in(&self, rows: &AxisSizes, row: u32, scrolled: bool) -> f64 {
        let z = self.zoom();
        let header = f64::from(self.header.height);
        if scrolled {
            header
                + self.frozen_height * z
                + (rows.start(row) - self.frozen_height - self.scroll_y) * z
        } else {
            header + rows.start(row) * z
        }
    }

    /// Where `range` is drawn, in the window: the merge or cell as one box.
    pub(crate) fn range_bounds(
        &self,
        rows: &AxisSizes,
        cols: &AxisSizes,
        range: GridRange,
    ) -> Bounds<Pixels> {
        let left = self.col_left(cols, range.start.col);
        let top = self.row_top(rows, range.start.row);
        let right =
            self.col_left(cols, range.end.col) + f64::from(cols.size(range.end.col)) * self.zoom();
        let bottom =
            self.row_top(rows, range.end.row) + f64::from(rows.size(range.end.row)) * self.zoom();
        Bounds::new(
            self.bounds.origin + point(px(left as f32), px(top as f32)),
            size(px((right - left) as f32), px((bottom - top) as f32)),
        )
    }

    /// Where `pane` draws `range`, in the window: every line of it where
    /// that pane puts its lines, so that a range across the freeze has a
    /// part in each pane it reaches, and the parts meet while nothing is
    /// scrolled. Edges more than [`FAR`] past the pane are brought in.
    pub(crate) fn range_bounds_in(
        &self,
        rows: &AxisSizes,
        cols: &AxisSizes,
        range: GridRange,
        pane: &Pane,
    ) -> Bounds<Pixels> {
        let z = self.zoom();
        let (down, across) = pane.scrolled;
        let near = pane.clip;
        let (x0, y0) = (
            f64::from(near.left() - self.bounds.left()) - FAR,
            f64::from(near.top() - self.bounds.top()) - FAR,
        );
        let (x1, y1) = (
            f64::from(near.right() - self.bounds.left()) + FAR,
            f64::from(near.bottom() - self.bounds.top()) + FAR,
        );
        let left = self.col_left_in(cols, range.start.col, across);
        let top = self.row_top_in(rows, range.start.row, down);
        let right =
            self.col_left_in(cols, range.end.col, across) + f64::from(cols.size(range.end.col)) * z;
        let bottom =
            self.row_top_in(rows, range.end.row, down) + f64::from(rows.size(range.end.row)) * z;
        let (left, right) = (left.max(x0).min(x1), right.max(x0).min(x1));
        let (top, bottom) = (top.max(y0).min(y1), bottom.max(y0).min(y1));
        Bounds::new(
            self.bounds.origin + point(px(left as f32), px(top as f32)),
            size(px((right - left) as f32), px((bottom - top) as f32)),
        )
    }

    /// Where the unfrozen part starts, from the grid's top left, on screen.
    pub(crate) fn free_origin(&self) -> Point<Pixels> {
        let z = self.zoom();
        point(
            self.header.width + px((self.frozen_width * z) as f32),
            self.header.height + px((self.frozen_height * z) as f32),
        )
    }

    /// The cells' part of the grid, under the headers, in the window.
    pub(crate) fn cells_area(&self) -> Bounds<Pixels> {
        Bounds::from_corners(
            self.bounds.origin + point(self.header.width, self.header.height),
            self.bounds.bottom_right(),
        )
    }

    /// The unfrozen part that scrolls both ways, in the window.
    pub(crate) fn free_bounds(&self) -> Bounds<Pixels> {
        let origin = self.free_origin();
        let width = (self.bounds.size.width - origin.x).max(px(0.));
        let height = (self.bounds.size.height - origin.y).max(px(0.));
        Bounds::new(self.bounds.origin + origin, size(width, height))
    }

    /// How large the unfrozen part's view is, logical.
    pub(crate) fn free_view(&self) -> (f64, f64) {
        let free = self.free_bounds();
        let z = self.zoom();
        (
            f64::from(free.size.width) / z,
            f64::from(free.size.height) / z,
        )
    }

    /// The column at `x` from the grid's left, if any is there.
    pub(crate) fn col_at(&self, cols: &AxisSizes, x: f64) -> Option<u32> {
        let z = self.zoom();
        let header = f64::from(self.header.width);
        let into = (x - header) / z;
        let logical = if into < self.frozen_width {
            into
        } else {
            self.frozen_width + self.scroll_x + (into - self.frozen_width)
        };
        (logical >= 0. && logical < cols.total()).then(|| cols.index_at(logical))
    }

    /// The row at `y` from the grid's top, if any is there.
    pub(crate) fn row_at(&self, rows: &AxisSizes, y: f64) -> Option<u32> {
        let z = self.zoom();
        let header = f64::from(self.header.height);
        let into = (y - header) / z;
        let logical = if into < self.frozen_height {
            into
        } else {
            self.frozen_height + self.scroll_y + (into - self.frozen_height)
        };
        (logical >= 0. && logical < rows.total()).then(|| rows.index_at(logical))
    }

    /// What the window point `at` is over.
    pub(crate) fn hit(
        &self,
        rows: &AxisSizes,
        cols: &AxisSizes,
        at: Point<Pixels>,
    ) -> Option<GridHit> {
        if !self.bounds.contains(&at) {
            return None;
        }
        let local = at - self.bounds.origin;
        let (x, y) = (f64::from(local.x), f64::from(local.y));
        let in_rows = local.x < self.header.width;
        let in_cols = local.y < self.header.height;
        match (in_rows, in_cols) {
            (true, true) => Some(GridHit::Corner),
            (true, false) => self.row_at(rows, y).map(GridHit::RowHeader),
            (false, true) => self.col_at(cols, x).map(GridHit::ColumnHeader),
            (false, false) => Some(GridHit::Cell(GridCell::new(
                self.row_at(rows, y)?,
                self.col_at(cols, x)?,
            ))),
        }
    }

    /// The cell nearest the window point `at`, inside or not: where a drag
    /// that left the grid reaches.
    pub(crate) fn nearest_cell(
        &self,
        rows: &AxisSizes,
        cols: &AxisSizes,
        at: Point<Pixels>,
    ) -> GridCell {
        let local = at - self.bounds.origin;
        let origin = self.header;
        let x = f64::from(local.x.max(origin.width)).min(f64::from(self.bounds.size.width) - 1.);
        let y = f64::from(local.y.max(origin.height)).min(f64::from(self.bounds.size.height) - 1.);
        let col = self
            .col_at(cols, x)
            .unwrap_or_else(|| cols.last_shown().unwrap_or(0));
        let row = self
            .row_at(rows, y)
            .unwrap_or_else(|| rows.last_shown().unwrap_or(0));
        GridCell::new(row, col)
    }

    /// The header edge the window point `at` is on, if it is near one: the
    /// right edge of a column header or the bottom edge of a row header.
    /// Where hidden lines sit, just past the edge belongs to the last of
    /// them, as in Excel, so a drag there opens it.
    pub(crate) fn divider(
        &self,
        rows: &AxisSizes,
        cols: &AxisSizes,
        at: Point<Pixels>,
    ) -> Option<Divider> {
        if !self.bounds.contains(&at) {
            return None;
        }
        let local = at - self.bounds.origin;
        let (x, y) = (f64::from(local.x), f64::from(local.y));
        let z = self.zoom();
        if local.y < self.header.height && local.x >= self.header.width {
            let along = Along {
                axis: cols,
                zoom: z,
                frozen: self.frozen.1,
                freeze: f64::from(self.header.width) + self.frozen_width * z,
            };
            along
                .edge_at(x, self.col_at(cols, x), |col| self.col_left(cols, col))
                .map(Divider::Column)
        } else if local.x < self.header.width && local.y >= self.header.height {
            let along = Along {
                axis: rows,
                zoom: z,
                frozen: self.frozen.0,
                freeze: f64::from(self.header.height) + self.frozen_height * z,
            };
            along
                .edge_at(y, self.row_at(rows, y), |row| self.row_top(rows, row))
                .map(Divider::Row)
        } else {
            None
        }
    }

    /// The lines one direction of a pane shows: `frozen` of them from the
    /// start, or those of the unfrozen part from `scroll` for `view`.
    fn lines(
        axis: &AxisSizes,
        frozen: u32,
        extent: f64,
        scroll: f64,
        view: f64,
        free: bool,
    ) -> Range<u32> {
        if axis.count() == 0 {
            return 0..0;
        }
        if !free {
            return 0..frozen.min(axis.count());
        }
        if frozen >= axis.count() || view <= 0. {
            return frozen..frozen;
        }
        let first = axis.index_at(extent + scroll).max(frozen);
        let last = axis.index_at(extent + scroll + view);
        first..(last + 1).min(axis.count()).max(first)
    }

    /// The panes on screen, each with the lines it shows: the frozen corner,
    /// the frozen rows, the frozen columns and the rest, those that are
    /// there.
    pub(crate) fn panes(&self, rows: &AxisSizes, cols: &AxisSizes) -> Vec<Pane> {
        let origin = self.bounds.origin;
        let free = self.free_origin();
        let (width, height) = (self.bounds.size.width, self.bounds.size.height);
        let (view_x, view_y) = self.free_view();
        let mut panes = Vec::with_capacity(4);
        for frozen_rows in [true, false] {
            for frozen_cols in [true, false] {
                if (frozen_rows && self.frozen.0 == 0) || (frozen_cols && self.frozen.1 == 0) {
                    continue;
                }
                let (top, bottom) = if frozen_rows {
                    (self.header.height, free.y.min(height))
                } else {
                    (free.y, height)
                };
                let (left, right) = if frozen_cols {
                    (self.header.width, free.x.min(width))
                } else {
                    (free.x, width)
                };
                if bottom <= top || right <= left {
                    continue;
                }
                let pane_rows = Self::lines(
                    rows,
                    self.frozen.0,
                    self.frozen_height,
                    self.scroll_y,
                    view_y,
                    !frozen_rows,
                );
                let pane_cols = Self::lines(
                    cols,
                    self.frozen.1,
                    self.frozen_width,
                    self.scroll_x,
                    view_x,
                    !frozen_cols,
                );
                panes.push(Pane {
                    rows: pane_rows,
                    cols: pane_cols,
                    clip: Bounds::new(origin + point(left, top), size(right - left, bottom - top)),
                    scrolled: (!frozen_rows, !frozen_cols),
                });
            }
        }
        panes
    }

    /// How many rows and columns of the unfrozen part are wholly in view:
    /// a screen for Page Up and Page Down.
    pub(crate) fn page(&self, rows: &AxisSizes, cols: &AxisSizes) -> (u32, u32) {
        let (view_x, view_y) = self.free_view();
        let count = |axis: &AxisSizes, extent: f64, scroll: f64, view: f64| -> u32 {
            if axis.count() == 0 || view <= 0. {
                return 1;
            }
            let first = axis.index_at(extent + scroll);
            let end = extent + scroll + view;
            let mut last = axis.index_at(end);
            if axis.end(last) > end + 0.01 && last > first {
                last -= 1;
            }
            let mut shown = 0;
            let mut at = Some(first);
            while let Some(ix) = at {
                if ix > last {
                    break;
                }
                if !axis.is_hidden(ix) {
                    shown += 1;
                }
                at = axis.next_shown(ix, true);
            }
            shown.max(1)
        };
        (
            count(rows, self.frozen_height, self.scroll_y, view_y),
            count(cols, self.frozen_width, self.scroll_x, view_x),
        )
    }
}

/// One direction of the headers, for finding the edge the pointer is on.
struct Along<'a> {
    axis: &'a AxisSizes,
    zoom: f64,
    /// How many lines are frozen, and where the frozen part ends on screen,
    /// from the grid's top left.
    frozen: u32,
    freeze: f64,
}

impl Along<'_> {
    /// The line whose edge the pointer at `pos` (on screen, from the grid's
    /// top left) grabs, if it is near one: `over` is the line under it, or
    /// none past the last, and `start_of` where a line starts on screen.
    ///
    /// A line's own edge is its end; near its start, the edge is the shown
    /// line's before it, or, just past the start, the last of the hidden
    /// lines between them, which a drag opens.
    fn edge_at(&self, pos: f64, over: Option<u32>, start_of: impl Fn(u32) -> f64) -> Option<u32> {
        let axis = self.axis;
        let grip = f64::from(GRIP);
        let Some(line) = over else {
            // Past the last shown line: the lines hidden after it open from
            // just beyond its end.
            let last = axis.last_shown()?;
            let past = pos - (start_of(last) + f64::from(axis.size(last)) * self.zoom);
            let hidden_after = last + 1 < axis.count();
            return (hidden_after && past > 0. && past <= grip).then(|| axis.count() - 1);
        };
        let start = start_of(line);
        let end = start + f64::from(axis.size(line)) * self.zoom;
        let (from_start, to_end) = (pos - start, end - pos);
        // A start scrolled under the frozen part is no edge.
        let start_shown = line < self.frozen || start >= self.freeze - 0.5;
        let hidden_before = line
            .checked_sub(1)
            .is_some_and(|before| axis.is_hidden(before));
        if start_shown
            && hidden_before
            && from_start > 0.
            && from_start <= grip
            && !(to_end <= grip && to_end < from_start)
        {
            return Some(line - 1);
        }
        // Hidden lines at the end of the frozen part, the rest scrolled on:
        // they open from just past where the frozen part ends.
        let past_freeze = pos - self.freeze;
        if self.frozen > 0
            && line >= self.frozen
            && axis.is_hidden(self.frozen - 1)
            && past_freeze > 0.
            && past_freeze <= grip
            && !(to_end <= grip && to_end < past_freeze)
        {
            return Some(self.frozen - 1);
        }
        if to_end.abs() <= grip {
            return Some(line);
        }
        if start_shown && from_start.abs() <= grip {
            return axis.next_shown(line, false);
        }
        None
    }
}
