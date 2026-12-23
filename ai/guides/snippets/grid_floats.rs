// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::grid::{CellView, DataGrid, GridAnchor, GridCell, GridDelegate, GridFloat};

/// The sheet: what its cells show, and where the app's chart is pinned.
pub struct Sheet {
    /// The chart's top left: a cell, and how far into it (pixels at 100%).
    pub chart_at: GridAnchor,
    /// What a screen reader calls the chart, from the app's dictionary.
    pub chart_name: SharedString,
    /// Where in the chart the pointer took it, while it is dragged.
    grab: Point<Pixels>,
}

impl Sheet {
    pub fn new(chart_name: SharedString) -> Self {
        Self {
            // D2, 6 px in from its top left.
            chart_at: GridAnchor::new(GridCell::new(1, 3), point(px(6.), px(6.))),
            chart_name,
            grab: Point::default(),
        }
    }
}

impl GridDelegate for Sheet {
    fn cell(&self, _: GridCell, _: &App) -> Option<CellView> {
        None
    }
}

/// What a drag of the chart carries.
struct MovingChart;

/// What follows the pointer while the chart is dragged: nothing, as the
/// chart itself moves.
struct NoPreview;

impl Render for NoPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

// snippet-start: place
/// Gives the grid the chart where the sheet pins it: 320 by 200 at 100%, so
/// it moves with the cells and grows with the zoom. Call it again whenever
/// the chart moves.
pub fn place_chart(grid: &mut DataGrid<Sheet>, cx: &mut Context<DataGrid<Sheet>>) {
    let this = cx.entity().downgrade();
    let sheet = grid.delegate();
    let (at, name) = (sheet.chart_at, sheet.chart_name.clone());
    let chart = GridFloat::new("chart", at, size(px(320.), px(200.)), move |_, _| {
        let (grab, moving) = (this.clone(), this.clone());
        div()
            .id("chart-body")
            .role(Role::Image)
            .aria_label(name.clone())
            // It fills its box, which the grid sizes and places.
            .size_full()
            .bg(white())
            .border_1()
            .border_color(rgb(0xbfbfbf))
            // A press or a drag is the chart's: the grid selects nothing
            // under it. The wheel still scrolls the grid.
            .on_mouse_down(MouseButton::Left, move |event, _, cx| {
                let _ = grab.update(cx, |grid, _| {
                    if let Some(bounds) = grid.float_bounds(&"chart".into()) {
                        grid.delegate_mut().grab = event.position - bounds.origin;
                    }
                });
            })
            .on_drag(MovingChart, |_, _, _, cx| cx.new(|_| NoPreview))
            // Its top left follows the pointer, pinned to the cell under it.
            .on_drag_move::<MovingChart>(move |event, _, cx| {
                let at = event.event.position;
                let _ = moving.update(cx, |grid, cx| {
                    if let Some(anchor) = grid.anchor_at(at - grid.delegate().grab) {
                        grid.delegate_mut().chart_at = anchor;
                        place_chart(grid, cx);
                    }
                });
            })
            .into_any_element()
    });
    grid.set_floats([chart], cx);
}
// snippet-end: place

/// A view holding the sheet's grid, with the chart over it.
pub struct Workbook {
    pub grid: Entity<DataGrid<Sheet>>,
}

impl Workbook {
    pub fn new(chart_name: SharedString, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let grid = cx.new(|cx| {
            let mut grid = DataGrid::new(Sheet::new(chart_name), window, cx);
            // The first row frozen: the chart scrolls under it.
            grid.set_frozen(1, 0, cx);
            place_chart(&mut grid, cx);
            grid
        });
        Self { grid }
    }
}

impl Render for Workbook {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.grid.clone())
    }
}
