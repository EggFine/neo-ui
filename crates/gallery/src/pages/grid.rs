// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A spreadsheet's grid: a sheet of Excel's size, 1,048,576 rows by 16,384
//! columns, of which a budget at the top and a few cells far down hold
//! anything; with styles, merges and frozen panes.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use neo_ui::grid::{
    AxisSizes, BorderStroke, BorderStyle, CellAlign, CellBorders, CellKind, CellLook, CellVAlign,
    CellView, DataGrid, Direction, GridCell, GridDelegate, GridEvent, GridRange, a1_cell,
};

use crate::gallery::Gallery;
use crate::sample::Sample;

/// A sparse sheet as a workbook keeps one: its cells by place, and indexes
/// by column and row, so that Ctrl+arrows find the data's edges at once.
pub(crate) struct Ledger {
    cells: HashMap<GridCell, CellView>,
    by_col: BTreeMap<u32, BTreeSet<u32>>,
    by_row: BTreeMap<u32, BTreeSet<u32>>,
    pub(crate) said: SharedString,
}

/// The months of the budget, and what each item costs in them.
const MONTHS: [&str; 3] = ["一月", "二月", "三月"];
const ITEMS: [&str; 12] = [
    "房租",
    "水电",
    "网络",
    "工资",
    "社保",
    "差旅",
    "办公用品",
    "设备",
    "培训",
    "市场推广",
    "法务",
    "杂项",
];

impl Ledger {
    pub(crate) fn new() -> Self {
        let mut ledger = Self {
            cells: HashMap::new(),
            by_col: BTreeMap::new(),
            by_row: BTreeMap::new(),
            said: "—".into(),
        };
        let title = Arc::new(CellLook {
            size: Some(px(20.)),
            bold: true,
            align: CellAlign::Center,
            v_align: CellVAlign::Center,
            fill: Some(rgb(0xddebf7).into()),
            ..CellLook::default()
        });
        let heading = Arc::new(CellLook {
            bold: true,
            fill: Some(rgb(0xf2f2f2).into()),
            align: CellAlign::Center,
            borders: CellBorders {
                bottom: Some(BorderStroke::new(BorderStyle::Medium)),
                ..CellBorders::default()
            },
            ..CellLook::default()
        });
        let total = Arc::new(CellLook {
            bold: true,
            borders: CellBorders {
                top: Some(BorderStroke::new(BorderStyle::Thin)),
                bottom: Some(BorderStroke::new(BorderStyle::Double)),
                ..CellBorders::default()
            },
            ..CellLook::default()
        });
        let over = Arc::new(CellLook {
            color: Some(rgb(0xc00000).into()),
            fill: Some(rgb(0xffc7ce).into()),
            ..CellLook::default()
        });
        let note = Arc::new(CellLook {
            italic: true,
            color: Some(rgb(0x7f7f7f).into()),
            ..CellLook::default()
        });
        let wrapped = Arc::new(CellLook {
            wrap: true,
            v_align: CellVAlign::Top,
            borders: CellBorders {
                left: Some(BorderStroke::new(BorderStyle::Dashed)),
                right: Some(BorderStroke::new(BorderStyle::Dashed)),
                top: Some(BorderStroke::new(BorderStyle::Dashed)),
                bottom: Some(BorderStroke::new(BorderStyle::Dashed)),
            },
            ..CellLook::default()
        });

        ledger.put(0, 0, CellView::text("2027 年第一季度预算").look(title));
        ledger.put(1, 0, CellView::text("项目").look(heading.clone()));
        for (ix, month) in MONTHS.iter().enumerate() {
            ledger.put(
                1,
                ix as u32 + 1,
                CellView::text(*month).look(heading.clone()),
            );
        }
        ledger.put(1, 4, CellView::text("合计").look(heading.clone()));
        ledger.put(1, 5, CellView::text("超支").look(heading));
        let mut sums = [0u64; 3];
        for (row, item) in ITEMS.iter().enumerate() {
            let row = row as u32 + 2;
            ledger.put(row, 0, CellView::text(*item));
            let mut line = 0;
            for month in 0..3u32 {
                let amount = 800 + u64::from(row * 37 + month * 211) % 900 * 10;
                sums[month as usize] += amount;
                line += amount;
                ledger.put(row, month + 1, CellView::number(thousands(amount)));
            }
            let spent = line > 15_000;
            ledger.put(row, 4, CellView::number(thousands(line)));
            let flag = CellView::text(if spent { "TRUE" } else { "FALSE" }).kind(CellKind::Logical);
            ledger.put(row, 5, if spent { flag.look(over.clone()) } else { flag });
        }
        let last = ITEMS.len() as u32 + 2;
        ledger.put(last, 0, CellView::text("合计").look(total.clone()));
        for (month, sum) in sums.iter().enumerate() {
            ledger.put(
                last,
                month as u32 + 1,
                CellView::number(thousands(*sum)).look(total.clone()),
            );
        }
        ledger.put(
            last,
            4,
            CellView::number(thousands(sums.iter().sum())).look(total),
        );
        ledger.put(last, 5, CellView::text("#DIV/0!").kind(CellKind::Error));
        ledger.put(
            last + 2,
            0,
            CellView::text("说明：金额以元计，超支指一个季度超过一万五千元；这一行文字很长，会跑到右边空着的格子上。")
                .look(note),
        );
        ledger.put(
            last + 4,
            1,
            CellView::text("这一格自动换行，文字太长就折到下一行。").look(wrapped),
        );
        // A narrow column for a wide number: it shows #s.
        ledger.put(last + 4, 6, CellView::number("1234567890"));
        // Far down and far across, so the sheet is used to its corner.
        ledger.put(500_000, 2, CellView::text("第 500,001 行"));
        ledger.put(1_048_575, 0, CellView::text("最后一行"));
        ledger.put(1_048_575, 16_383, CellView::text("XFD1048576：最后一格"));
        ledger
    }

    fn put(&mut self, row: u32, col: u32, view: CellView) {
        let at = GridCell::new(row, col);
        self.cells.insert(at, view);
        self.by_col.entry(col).or_default().insert(row);
        self.by_row.entry(row).or_default().insert(col);
    }

    /// The sizes, merges and frozen panes the sheet is shown with.
    pub(crate) fn shape(grid: &mut DataGrid<Self>, cx: &mut Context<DataGrid<Self>>) {
        grid.set_rows(AxisSizes::uniform(1 << 20, 20.).with([(0, 36.)]), cx);
        grid.set_columns(
            AxisSizes::uniform(1 << 14, 72.).with([(0, 110.), (6, 40.)]),
            cx,
        );
        grid.set_frozen(2, 1, cx);
        let last = ITEMS.len() as u32 + 2;
        grid.set_merges(
            vec![
                GridRange::new(GridCell::new(0, 0), GridCell::new(0, 5)),
                GridRange::new(GridCell::new(last + 4, 1), GridCell::new(last + 6, 3)),
            ],
            cx,
        );
    }

    /// Does what the grid asks: keeps a new size, zooms, says what the
    /// menu was asked for.
    pub(crate) fn heard(
        grid: &mut DataGrid<Self>,
        event: &GridEvent,
        cx: &mut Context<DataGrid<Self>>,
    ) {
        match event {
            GridEvent::ColumnsResized { cols, size } => {
                let sizes = grid
                    .columns()
                    .clone()
                    .with(cols.iter().map(|col| (*col, f32::from(*size))));
                grid.set_columns(sizes, cx);
            }
            GridEvent::RowsResized { rows, size } => {
                let sizes = grid
                    .rows()
                    .clone()
                    .with(rows.iter().map(|row| (*row, f32::from(*size))));
                grid.set_rows(sizes, cx);
            }
            GridEvent::ZoomBy(notches) => {
                let zoom = (grid.zoom() + notches * 0.1).clamp(0.1, 4.);
                grid.set_zoom((zoom * 10.).round() / 10., cx);
            }
            GridEvent::ContextMenu { hit, .. } => {
                grid.delegate_mut().said = format!("菜单：{hit:?}").into();
                cx.notify();
            }
            _ => {}
        }
    }
}

/// `n` with a comma every three digits: "12,345".
fn thousands(n: u64) -> String {
    let digits = n.to_string();
    let mut out = String::new();
    for (ix, ch) in digits.chars().enumerate() {
        if ix > 0 && (digits.len() - ix).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

impl GridDelegate for Ledger {
    fn cell(&self, at: GridCell, _: &App) -> Option<CellView> {
        self.cells.get(&at).cloned()
    }

    fn used_range(&self, _: &App) -> Option<GridRange> {
        Some(GridRange::new(
            GridCell::new(0, 0),
            GridCell::new(1_048_575, 16_383),
        ))
    }

    fn data_edge(&self, from: GridCell, dir: Direction, _: &App) -> GridCell {
        let (line, along) = if dir.is_vertical() {
            (self.by_col.get(&from.col), from.row)
        } else {
            (self.by_row.get(&from.row), from.col)
        };
        let filled = |ix: u32| line.is_some_and(|line| line.contains(&ix));
        let at = |ix: u32| {
            if dir.is_vertical() {
                GridCell::new(ix, from.col)
            } else {
                GridCell::new(from.row, ix)
            }
        };
        let forward = dir.is_forward();
        let step = |ix: u32| {
            if forward {
                ix.checked_add(1)
            } else {
                ix.checked_sub(1)
            }
        };
        let Some(next) = step(along) else {
            return from;
        };
        if filled(along) && filled(next) {
            let mut last = next;
            while let Some(further) = step(last).filter(|ix| filled(*ix)) {
                last = further;
            }
            return at(last);
        }
        let found = line.and_then(|line| {
            if forward {
                line.range(next..).next().copied()
            } else {
                line.range(..=next).next_back().copied()
            }
        });
        at(found.unwrap_or(if forward { u32::MAX } else { 0 }))
    }

    fn cell_label(&self, at: GridCell, _: &App) -> SharedString {
        match self.cells.get(&at) {
            Some(view) => format!("{}，{}", a1_cell(at), view.text).into(),
            None => format!("{}，空白", a1_cell(at)).into(),
        }
    }

    fn fit_column(
        &mut self,
        col: u32,
        _: &mut Window,
        _: &mut Context<DataGrid<Self>>,
    ) -> Option<Pixels> {
        // A rough fit, by the longest text in the column: a real sheet
        // measures it.
        let rows = self.by_col.get(&col)?;
        let widest = rows
            .iter()
            .filter_map(|row| self.cells.get(&GridCell::new(*row, col)))
            .map(|view| {
                view.text
                    .chars()
                    .map(|ch| if ch.is_ascii() { 8. } else { 15. })
                    .sum::<f32>()
            })
            .fold(0., f32::max);
        Some(px((widest + 12.).clamp(24., 600.)))
    }
}

impl Gallery {
    pub(super) fn grid_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![Sample::new(
            "grid_sheet",
            include_str!("samples/grid_sheet.rs"),
            include!("samples/grid_sheet.rs"),
        )]
    }
}
