// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::grid::{AxisSizes, CellView, DataGrid, GridCell, GridDelegate, GridPaper};
use neo_ui::prelude::*;

// The app's text macro, from the i18n guide.
use crate::app_text;

/// One row of the table.
pub struct Expense {
    pub date: SharedString,
    pub item: SharedString,
    pub amount: f64,
}

/// What the grid asks the app for. Only `cell` has to be written; the rest
/// (`column_label`, `commit`, `copy`, `paste`…) have defaults.
pub struct Expenses {
    pub rows: Vec<Expense>,
}

impl GridDelegate for Expenses {
    fn cell(&self, at: GridCell, _: &App) -> Option<CellView> {
        let row = self.rows.get(at.row as usize)?;
        Some(match at.col {
            0 => CellView::text(row.date.clone()),
            1 => CellView::text(row.item.clone()),
            // A number is drawn on the right, as Excel draws one.
            2 => CellView::number(format!("{:.2}", row.amount)),
            _ => return None,
        })
    }

    // The headers' words; the default is Excel's A, B, C.
    fn column_label(&self, col: u32, _: &App) -> SharedString {
        match col {
            0 => app_text!("expenses.date"),
            1 => app_text!("expenses.item"),
            _ => app_text!("expenses.amount"),
        }
    }
}

/// A view holding the grid, which is an entity of its own.
pub struct Ledger {
    pub grid: Entity<DataGrid<Expenses>>,
}

impl Ledger {
    pub fn new(rows: Vec<Expense>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let count = rows.len() as u32;
        let grid = cx.new(|cx| {
            let mut grid = DataGrid::new(Expenses { rows }, window, cx)
                .accessibility_label(app_text!("expenses.title"));
            // A new grid is as big as Excel's sheet: give it the rows and
            // columns there are (and their sizes, in pixels).
            grid.set_rows(AxisSizes::uniform(count, 24.), cx);
            grid.set_columns(AxisSizes::uniform(3, 120.).with([(1, 220.)]), cx);
            // Only read: no cell is edited, no header resized.
            grid.set_read_only(true, cx);
            // The theme's colours, so that a dark look reaches the grid too;
            // the default is a workbook's white paper in either mode.
            grid.set_paper(GridPaper::Theme, cx);
            grid
        });
        Self { grid }
    }

    pub fn add_row(&mut self, expense: Expense, cx: &mut Context<Self>) {
        self.grid.update(cx, |grid, cx| {
            grid.delegate_mut().rows.push(expense);
            let count = grid.delegate().rows.len() as u32;
            // Every `set_` draws the grid again. After a change to what the
            // cells show alone, call `grid.refresh(cx)`.
            grid.set_rows(AxisSizes::uniform(count, 24.), cx);
        });
    }
}

impl Render for Ledger {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .size_full()
            .gap_2()
            .child(
                Button::new("add-row")
                    .label(app_text!("expenses.add_row"))
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        let expense = Expense {
                            date: "2026-12-22".into(),
                            item: app_text!("expenses.new_item"),
                            amount: 0.,
                        };
                        this.add_row(expense, cx);
                    })),
            )
            // The grid fills what its parent gives it: give it a size.
            .child(div().w_full().flex_1().child(self.grid.clone()))
    }
}
