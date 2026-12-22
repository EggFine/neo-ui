// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The buttons cells carry ([`CellDecoration`]), as Excel's AutoFilter
//! draws them on a header row: a small square at the cell's right edge, its
//! bottom on the cell's, with a down arrow, and a funnel beside it once the
//! column's filter is on. Each pane draws the button of a cell (or a merge)
//! it shows, where it puts that cell; a press on it, or Alt+Down on the
//! active cell, asks the owner to open what it is for.

use gpui_kit::{
    App, Bounds, Context, Hsla, PathBuilder, Pixels, Point, SharedString, Window, fill, point, px,
    size,
};

use super::delegate::GridDelegate;
use super::frame::Inks;
use super::types::{CellDecoration, CellView, GridCell, GridRange};
use super::{DataGrid, GridEvent};
use crate::ui_text;

/// A cell's button, ready to paint: the cell (a merge's top left) it is
/// on, where it is, the part of it its pane shows, and whether the filter
/// it stands for is on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct CellButton {
    pub(crate) cell: GridCell,
    pub(crate) bounds: Bounds<Pixels>,
    pub(crate) clip: Bounds<Pixels>,
    pub(crate) filtered: bool,
}

/// The button of the cell drawn at `cell`, `side` on screen at most: at its
/// right edge, its bottom on the cell's, inside the gridlines at the right
/// and the bottom, and no larger than the cell.
pub(crate) fn button_box(cell: Bounds<Pixels>, side: Pixels) -> Bounds<Pixels> {
    let room = (cell.size.width - px(1.))
        .min(cell.size.height - px(1.))
        .max(px(0.));
    let side = side.min(room).floor();
    let corner = cell.bottom_right() - point(px(1.), px(1.));
    Bounds::new(corner - point(side, side), size(side, side))
}

/// The button `view` carries on the cell drawn at `cell`, as `clip` shows
/// it, if it has one there.
pub(crate) fn button_of(
    at: GridCell,
    view: &CellView,
    cell: Bounds<Pixels>,
    side: Pixels,
    clip: Bounds<Pixels>,
) -> Option<CellButton> {
    let filtered = match view.decoration? {
        CellDecoration::Filter => false,
        CellDecoration::Filtered => true,
    };
    let bounds = button_box(cell, side);
    let shown = bounds.intersect(&clip).intersect(&cell);
    (shown.size.width > px(0.) && shown.size.height > px(0.)).then_some(CellButton {
        cell: at,
        bounds,
        clip: shown,
        filtered,
    })
}

/// Paints `button`, inside the mask already set for its pane.
pub(crate) fn paint_button(button: &CellButton, inks: &Inks, window: &mut Window) {
    let bounds = button.bounds;
    let side = bounds.size.width;
    if side < px(4.) {
        return;
    }
    // The edge, then the face inside it.
    window.paint_quad(fill(bounds, inks.button_edge));
    let face = Bounds::from_corners(
        bounds.origin + point(px(1.), px(1.)),
        bounds.bottom_right() - point(px(1.), px(1.)),
    );
    window.paint_quad(fill(face, inks.button_face));
    // The glyphs, on a square of `side` from its top left.
    let at = |x: f32, y: f32| bounds.origin + point(side * x, side * y);
    let glyph = |points: &[Point<Pixels>], window: &mut Window, colour: Hsla| {
        let mut path = PathBuilder::fill();
        path.add_polygon(points, true);
        if let Ok(path) = path.build() {
            window.paint_path(path, colour);
        }
    };
    if button.filtered {
        // A funnel, and a small arrow at its foot to the right.
        glyph(
            &[
                at(0.16, 0.24),
                at(0.62, 0.24),
                at(0.44, 0.48),
                at(0.44, 0.76),
                at(0.34, 0.68),
                at(0.34, 0.48),
            ],
            window,
            inks.button_glyph,
        );
        glyph(
            &[at(0.58, 0.56), at(0.88, 0.56), at(0.73, 0.74)],
            window,
            inks.button_glyph,
        );
    } else {
        glyph(
            &[at(0.28, 0.4), at(0.72, 0.4), at(0.5, 0.64)],
            window,
            inks.button_glyph,
        );
    }
}

impl<D: GridDelegate> DataGrid<D> {
    /// The cell whose button the window point `at` is over, as last drawn;
    /// the fill handle is over a button.
    pub(crate) fn button_at(&self, at: Point<Pixels>) -> Option<GridCell> {
        if self.fill_grab.is_some_and(|grab| grab.contains(&at)) {
            return None;
        }
        self.buttons
            .iter()
            .rev()
            .find(|button| button.clip.contains(&at))
            .map(|button| button.cell)
    }

    /// What a screen reader hears of the button of `cell` (a merge's top
    /// left), as last drawn: the cells in view are those it hears.
    pub(crate) fn drawn_button(&self, cell: GridCell) -> Option<SharedString> {
        let button = self.buttons.iter().find(|button| button.cell == cell)?;
        Some(if button.filtered {
            ui_text!("grid.filtered_button")
        } else {
            ui_text!("grid.filter_button")
        })
    }

    /// The active cell's button, and where it is: as last drawn, or where
    /// the cell is when it was not drawn.
    pub(crate) fn active_button(
        &self,
        window: &Window,
        cx: &App,
    ) -> Option<(GridCell, Bounds<Pixels>)> {
        let active = self.selection.active();
        let range = self.merges.at(active).unwrap_or(GridRange::cell(active));
        self.delegate.cell(range.start, cx)?.decoration?;
        let bounds = self.cell_button_bounds(range.start).unwrap_or_else(|| {
            let cell = self.geometry.range_bounds(&self.rows, &self.cols, range);
            button_box(cell, self.button_side(window))
        });
        Some((range.start, bounds))
    }

    /// How large a cell's button is drawn, at the grid's zoom.
    pub(crate) fn button_side(&self, window: &Window) -> Pixels {
        neo_look::GRID_BUTTON.to_pixels(window.rem_size()) * self.zoom
    }

    /// The button of `cell` was pressed: the owner opens what it is for.
    pub(crate) fn press_button(
        &mut self,
        cell: GridCell,
        bounds: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) {
        cx.emit(GridEvent::CellButtonPressed { cell, bounds });
    }
}
