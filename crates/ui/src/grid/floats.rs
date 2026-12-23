// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What an app draws over a grid's cells, as Excel draws charts and
//! pictures over a sheet: [`GridFloat`]s, each pinned to a cell
//! ([`GridAnchor`]) and drawn by the app's own element.
//!
//! The grid places each one from its anchor on every frame, so that it
//! follows the columns' widths, the rows' heights, hidden lines, the zoom
//! and the scroll. It is drawn over the cells, their gridlines, the
//! selection and the fill handle, and under the headers, the freeze lines,
//! the scroll bars and the field a cell is edited in. An item pinned in
//! the part that scrolls is cut off where it passes under the frozen rows
//! or columns; one pinned in a frozen part stays put as the rest scrolls,
//! drawn whole over the cells it reaches past the freeze line, which is
//! drawn over it.

use std::fmt;
use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, AvailableSpace, Bounds, ContentMask, Context, ElementId, InteractiveElement,
    IntoElement, ParentElement, Pixels, Point, Size, Styled, Window, div, point, px,
};

use super::DataGrid;
use super::delegate::GridDelegate;
use super::hit::Geometry;
use super::types::GridCell;

/// Where a corner of a [`GridFloat`] is pinned: a cell, and how far into it
/// from its top left, in logical pixels at 100% zoom, as Excel pins a
/// drawing to a cell (the column, row and their offsets of `xdr:from`).
///
/// The offset is kept as given: a column made narrower than it leaves the
/// corner past the cell's right edge. [`DataGrid::anchor_at`] gives one
/// inside its cell.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GridAnchor {
    pub cell: GridCell,
    pub offset: Point<Pixels>,
}

impl GridAnchor {
    /// `offset` into `cell`, from its top left.
    pub const fn new(cell: GridCell, offset: Point<Pixels>) -> Self {
        Self { cell, offset }
    }

    /// The top left of `cell`.
    pub fn at(cell: GridCell) -> Self {
        Self {
            cell,
            offset: Point::default(),
        }
    }
}

/// How far a [`GridFloat`] reaches from its top left.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Reach {
    /// This large, logical pixels at 100%.
    Size(Size<Pixels>),
    /// To this bottom right corner.
    Corner(GridAnchor),
}

/// What draws a [`GridFloat`].
type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;

/// Something of the app's drawn over a [`DataGrid`]'s cells and pinned to
/// them, such as a chart or a picture: an id, where it is pinned, how large
/// it is, and what draws it. [`DataGrid::set_floats`] gives them to the
/// grid.
///
/// The grid places each one from its anchor on every frame, so that it
/// follows the columns' widths, the rows' heights, hidden lines, the zoom
/// and the scroll. It is drawn over the cells, their gridlines, the
/// selection and the fill handle, as Excel draws objects, and under the
/// headers, the freeze lines, the scroll bars and the field a cell is
/// edited in. An item pinned in the part that scrolls is cut off where it
/// passes under the frozen rows or columns or the headers; one pinned in a
/// frozen part stays put as the rest scrolls, and is drawn whole over the
/// cells it reaches past the freeze line (which is drawn over it), not cut
/// there as Excel cuts it.
///
/// The element `draw` makes is laid out in the item's box, as large as the
/// item is on screen (`size_full()` fills it), and takes the pointer there:
/// a click, a drag, the right button and hovering over it are its, and the
/// grid does nothing with them (it selects no cell, keeps what is being
/// typed and keeps the focus where it is). The wheel over it still scrolls
/// the grid unless the element takes it. What the element draws past its
/// box, such as handles on its corners, shows as far as the item's part of
/// the grid; such handles should block the mouse
/// ([`InteractiveElement::block_mouse_except_scroll`]) so that the grid does
/// not take a press on them too. Only an item with some of its box in view
/// is drawn, and `draw` is asked again on every frame it is: draw from what
/// the app keeps, as [`GridDelegate::cell`] answers. When what one shows
/// changes but not where it is, have the grid draw again
/// ([`DataGrid::refresh`], or the items given again).
///
/// A screen reader meets the element as the app makes it (give it a role
/// and a name), among the grid's children, in the order the items were
/// given.
#[derive(Clone)]
pub struct GridFloat {
    id: ElementId,
    anchor: GridAnchor,
    reach: Reach,
    draw: Draw,
}

impl GridFloat {
    /// An item `size` large (logical pixels at 100%, so the zoom scales it)
    /// with its top left at `anchor`: it moves with the rows and columns
    /// before it and keeps its size, as Excel's one-cell anchor (move but
    /// don't size with cells). `id` names it among the grid's items, which
    /// each need their own, and is its element's id.
    pub fn new(
        id: impl Into<ElementId>,
        anchor: GridAnchor,
        size: Size<Pixels>,
        draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            anchor,
            reach: Reach::Size(size),
            draw: Rc::new(draw),
        }
    }

    /// An item from `anchor` to `corner`, its bottom right: it stretches
    /// and shrinks with the rows and columns between, hidden ones taking no
    /// room, as Excel's two-cell anchor (move and size with cells).
    pub fn spanning(
        id: impl Into<ElementId>,
        anchor: GridAnchor,
        corner: GridAnchor,
        draw: impl Fn(&mut Window, &mut App) -> AnyElement + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            anchor,
            reach: Reach::Corner(corner),
            draw: Rc::new(draw),
        }
    }

    pub fn id(&self) -> &ElementId {
        &self.id
    }

    /// Where its top left is pinned.
    pub fn anchor(&self) -> GridAnchor {
        self.anchor
    }

    /// How large it is, for one made with [`GridFloat::new`].
    pub fn size(&self) -> Option<Size<Pixels>> {
        match self.reach {
            Reach::Size(size) => Some(size),
            Reach::Corner(_) => None,
        }
    }

    /// Where its bottom right is pinned, for one made with
    /// [`GridFloat::spanning`].
    pub fn corner(&self) -> Option<GridAnchor> {
        match self.reach {
            Reach::Size(_) => None,
            Reach::Corner(corner) => Some(corner),
        }
    }
}

impl fmt::Debug for GridFloat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GridFloat")
            .field("id", &self.id)
            .field("anchor", &self.anchor)
            .field("reach", &self.reach)
            .finish_non_exhaustive()
    }
}

/// An item placed for a frame: what draws it, its box and the part of the
/// grid it is drawn in, in the window.
pub(crate) struct Placed {
    pub(crate) id: ElementId,
    pub(crate) draw: Draw,
    pub(crate) bounds: Bounds<Pixels>,
    pub(crate) clip: Bounds<Pixels>,
}

/// Where an item was last drawn: its box and the part of it that shows.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Drawn {
    pub(crate) id: ElementId,
    pub(crate) bounds: Bounds<Pixels>,
    pub(crate) shown: Bounds<Pixels>,
}

/// An item's element, laid out and ready to paint inside `clip`.
pub(crate) struct Built {
    element: AnyElement,
    clip: Bounds<Pixels>,
}

/// How far past the part it is drawn in an item's edges are kept, on
/// screen: one longer than that is cut there, as a sheet's far edges are.
const FAR: f64 = 100_000.;

impl<D: GridDelegate> DataGrid<D> {
    /// The app's own items over the cells, in the order they are drawn (a
    /// later one over an earlier): see [`GridFloat`]. They replace the ones
    /// given before.
    pub fn set_floats(
        &mut self,
        floats: impl IntoIterator<Item = GridFloat>,
        cx: &mut Context<Self>,
    ) {
        self.floats = floats.into_iter().collect();
        // An item no longer given is no longer anywhere.
        let floats = &self.floats;
        self.drawn
            .retain(|drawn| floats.iter().any(|float| float.id == drawn.id));
        cx.notify();
    }

    pub fn floats(&self) -> &[GridFloat] {
        &self.floats
    }

    /// Where the item `id` was last drawn, its whole box in the window
    /// (some of it may be cut off under the headers or the frozen panes);
    /// `None` when none of it was in view.
    pub fn float_bounds(&self, id: &ElementId) -> Option<Bounds<Pixels>> {
        self.drawn
            .iter()
            .find(|drawn| drawn.id == *id)
            .map(|drawn| drawn.bounds)
    }

    /// The item drawn at the window point `at`, as last drawn: the top one
    /// where they overlap; `None` where the cells (or the headers, or a
    /// part an item is cut off in) show. [`DataGrid::hit_test`] says what
    /// of the grid is there, under it or not.
    pub fn float_at(&self, at: Point<Pixels>) -> Option<&ElementId> {
        self.drawn
            .iter()
            .rev()
            .find(|drawn| drawn.shown.contains(&at))
            .map(|drawn| &drawn.id)
    }

    /// The anchor of the window point `at`, as the grid was last drawn: the
    /// cell there, in the pane it is over, and how far into it (logical
    /// pixels at 100%), so that a drag of an item can pin it again where it
    /// is let go of. A point past the cells is taken as if the sheet went
    /// on under the headers and past the grid's edges (columns scrolled off
    /// to the left are under the row headers), and is kept on the sheet,
    /// before its first line and after its last: so is the offset, inside
    /// its cell. Hidden lines are never the answer. `None` before the grid
    /// is laid out, or for a sheet with no rows or columns.
    pub fn anchor_at(&self, at: Point<Pixels>) -> Option<GridAnchor> {
        let geometry = &self.geometry;
        let laid_out = geometry.bounds.size.width > px(0.) && geometry.bounds.size.height > px(0.);
        if !laid_out || self.rows.count() == 0 || self.cols.count() == 0 {
            return None;
        }
        let z = f64::from(geometry.zoom.max(0.01));
        let local = at - geometry.bounds.origin;
        let free = geometry.free_origin();
        let (header_x, header_y) = (
            f64::from(geometry.header.width),
            f64::from(geometry.header.height),
        );
        // In a frozen pane a line is where it is on the sheet; in the part
        // that scrolls, moved by the scroll.
        let x = (f64::from(local.x) - header_x) / z
            + if self.frozen.1 > 0 && local.x < free.x {
                0.
            } else {
                geometry.scroll_x
            };
        let y = (f64::from(local.y) - header_y) / z
            + if self.frozen.0 > 0 && local.y < free.y {
                0.
            } else {
                geometry.scroll_y
            };
        let (x, y) = (x.max(0.), y.max(0.));
        let col = self.cols.index_at(x);
        let row = self.rows.index_at(y);
        let into =
            |at: f64, start: f64, size: f32| px((at - start).clamp(0., f64::from(size)) as f32);
        Some(GridAnchor::new(
            GridCell::new(row, col),
            point(
                into(x, self.cols.start(col), self.cols.size(col)),
                into(y, self.rows.start(row), self.rows.size(row)),
            ),
        ))
    }

    /// Where `anchor` is in the window, as the grid was last drawn and as
    /// the pane of its cell puts it, in view or not: the point
    /// [`DataGrid::anchor_at`] gives `anchor` back for, where it is in view
    /// and its offset inside its cell. `None` before the grid is laid out.
    pub fn anchor_position(&self, anchor: GridAnchor) -> Option<Point<Pixels>> {
        let geometry = &self.geometry;
        let laid_out = geometry.bounds.size.width > px(0.) && geometry.bounds.size.height > px(0.);
        laid_out.then(|| {
            let z = f64::from(geometry.zoom.max(0.01));
            let left =
                geometry.col_left(&self.cols, anchor.cell.col) + f64::from(anchor.offset.x) * z;
            let top =
                geometry.row_top(&self.rows, anchor.cell.row) + f64::from(anchor.offset.y) * z;
            geometry.bounds.origin + point(px(left as f32), px(top as f32))
        })
    }

    /// Where each item goes in `geometry`, those with some of their box in
    /// view; kept as what was drawn, for [`DataGrid::float_bounds`] and
    /// [`DataGrid::float_at`].
    pub(crate) fn place_floats(&mut self, geometry: &Geometry) -> Vec<Placed> {
        let origin = geometry.bounds.origin;
        let cells = geometry.cells_area();
        let free = origin + geometry.free_origin();
        let z = f64::from(geometry.zoom.max(0.01));
        let mut placed = Vec::new();
        for float in &self.floats {
            let anchor = float.anchor;
            // An item moves as its anchor's pane does, and is cut off where
            // it would pass under what stays put.
            let down = anchor.cell.row >= self.frozen.0;
            let across = anchor.cell.col >= self.frozen.1;
            let x_of = |at: GridAnchor| {
                geometry.col_left_in(&self.cols, at.cell.col, across) + f64::from(at.offset.x) * z
            };
            let y_of = |at: GridAnchor| {
                geometry.row_top_in(&self.rows, at.cell.row, down) + f64::from(at.offset.y) * z
            };
            let (left, top) = (x_of(anchor), y_of(anchor));
            let (right, bottom) = match float.reach {
                Reach::Size(size) => (
                    left + f64::from(size.width.max(px(0.))) * z,
                    top + f64::from(size.height.max(px(0.))) * z,
                ),
                Reach::Corner(corner) => (x_of(corner), y_of(corner)),
            };
            let clip = Bounds::from_corners(
                point(
                    if across { free.x } else { cells.left() },
                    if down { free.y } else { cells.top() },
                ),
                cells.bottom_right(),
            );
            // Far edges are brought in, so that those near the view stay
            // exact.
            let (low_x, high_x) = (
                f64::from(clip.left() - origin.x) - FAR,
                f64::from(clip.right() - origin.x) + FAR,
            );
            let (low_y, high_y) = (
                f64::from(clip.top() - origin.y) - FAR,
                f64::from(clip.bottom() - origin.y) + FAR,
            );
            let keep = |at: f64, low: f64, high: f64| px(at.clamp(low, high) as f32);
            let bounds = Bounds::from_corners(
                origin
                    + point(
                        keep(left.min(right), low_x, high_x),
                        keep(top.min(bottom), low_y, high_y),
                    ),
                origin
                    + point(
                        keep(left.max(right), low_x, high_x),
                        keep(top.max(bottom), low_y, high_y),
                    ),
            );
            let shown = bounds.intersect(&clip);
            if shown.size.width <= px(0.) || shown.size.height <= px(0.) {
                continue;
            }
            placed.push(Placed {
                id: float.id.clone(),
                draw: float.draw.clone(),
                bounds,
                clip,
            });
        }
        self.drawn = placed
            .iter()
            .map(|placed| Drawn {
                id: placed.id.clone(),
                bounds: placed.bounds,
                shown: placed.bounds.intersect(&placed.clip),
            })
            .collect();
        placed
    }
}

/// Makes the items' elements and lays them out where they go, each taking
/// the pointer over its box (the wheel goes on to the grid), inside the
/// part of the grid it is drawn in.
pub(crate) fn build(placed: Vec<Placed>, window: &mut Window, cx: &mut App) -> Vec<Built> {
    placed
        .into_iter()
        .map(|placed| {
            let size = placed.bounds.size;
            let mut element = div()
                .id(placed.id)
                .w(size.width)
                .h(size.height)
                .block_mouse_except_scroll()
                .child((placed.draw)(window, cx))
                .into_any_element();
            let clip = placed.clip;
            window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
                element.layout_as_root(size.map(AvailableSpace::Definite), window, cx);
                element.prepaint_at(placed.bounds.origin, window, cx);
            });
            Built { element, clip }
        })
        .collect()
}

/// Paints the items laid out by [`build`].
pub(crate) fn paint(built: &mut [Built], window: &mut Window, cx: &mut App) {
    for built in built {
        let clip = built.clip;
        window.with_content_mask(Some(ContentMask { bounds: clip }), |window| {
            built.element.paint(window, cx);
        });
    }
}
