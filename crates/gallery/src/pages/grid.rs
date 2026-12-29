// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A spreadsheet's grid: a sheet of Excel's size, 1,048,576 rows by 16,384
//! columns, of which a budget at the top and a few cells far down hold
//! anything; with styles, merges and frozen panes, cells that can be
//! edited in place or in the formula bar over them, and the clipboard.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::Arc;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use neo_ui::grid::{
    AxisSizes, BorderStroke, BorderStyle, CellAlign, CellBorders, CellCommit, CellDecoration,
    CellKind, CellLook, CellVAlign, CellView, DataGrid, Direction, EditMode, FormulaReference,
    GridCell, GridDelegate, GridEvent, GridHit, GridRange, GridSelection, a1_cell, a1_column,
    a1_range, tsv,
};

use super::grid_board::Board;
use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::sample_text::text;
use crate::say;
use crate::ui_text;

/// A sparse sheet as a workbook keeps one: its cells by place, and indexes
/// by column and row, so that Ctrl+arrows find the data's edges at once.
pub(crate) struct Ledger {
    cells: HashMap<GridCell, CellView>,
    by_col: BTreeMap<u32, BTreeSet<u32>>,
    by_row: BTreeMap<u32, BTreeSet<u32>>,
    /// What was typed into cells, as it was typed.
    typed: HashMap<GridCell, String>,
    /// What was last cut, to empty once it is pasted.
    cut_from: Option<GridRange>,
    functions: Vec<SharedString>,
    /// The last menu or fill the grid asked for, for the status bar; nothing
    /// until it asks.
    pub(crate) said: SharedString,
}

/// The most cells one edit, copy or paste touches here: a whole column
/// selected is a million.
const MOST_CELLS: u64 = 10_000;

/// The functions a formula here may name, offered as one is typed.
const FUNCTIONS: [&str; 8] = [
    "AVERAGE", "COUNT", "IF", "MAX", "MIN", "ROUND", "SUM", "SUMIF",
];

/// The months of the budget, and what each item costs in them, by the keys
/// of their names.
const MONTHS: [&str; 3] = [
    "sample_text.grid_sheet.january",
    "sample_text.grid_sheet.february",
    "sample_text.grid_sheet.march",
];
const ITEMS: [&str; 12] = [
    "sample_text.grid_sheet.rent",
    "sample_text.grid_sheet.utilities",
    "sample_text.grid_sheet.internet",
    "sample_text.grid_sheet.salaries",
    "sample_text.grid_sheet.insurance",
    "sample_text.grid_sheet.travel",
    "sample_text.grid_sheet.supplies",
    "sample_text.grid_sheet.equipment",
    "sample_text.grid_sheet.training",
    "sample_text.grid_sheet.marketing",
    "sample_text.grid_sheet.legal",
    "sample_text.grid_sheet.other",
];

impl Ledger {
    pub(crate) fn new() -> Self {
        let mut ledger = Self {
            cells: HashMap::new(),
            by_col: BTreeMap::new(),
            by_row: BTreeMap::new(),
            typed: HashMap::new(),
            cut_from: None,
            functions: FUNCTIONS.into_iter().map(SharedString::from).collect(),
            said: SharedString::default(),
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

        ledger.put(
            0,
            0,
            CellView::text(say!("sample_text.grid_sheet.title")).look(title),
        );
        // The header row carries Excel's filter buttons, the filter of the
        // column of what goes over on.
        let filter = CellDecoration::Filter;
        ledger.put(
            1,
            0,
            CellView::text(say!("sample_text.grid_sheet.item"))
                .look(heading.clone())
                .decoration(filter),
        );
        for (ix, month) in MONTHS.iter().enumerate() {
            ledger.put(
                1,
                ix as u32 + 1,
                CellView::text(text(month))
                    .look(heading.clone())
                    .decoration(filter),
            );
        }
        ledger.put(
            1,
            4,
            CellView::text(say!("sample_text.grid_sheet.total"))
                .look(heading.clone())
                .decoration(filter),
        );
        ledger.put(
            1,
            5,
            CellView::text(say!("sample_text.grid_sheet.over"))
                .look(heading)
                .decoration(CellDecoration::Filtered),
        );
        let mut sums = [0u64; 3];
        for (row, item) in ITEMS.iter().enumerate() {
            let row = row as u32 + 2;
            ledger.put(row, 0, CellView::text(text(item)));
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
        ledger.put(
            last,
            0,
            CellView::text(say!("sample_text.grid_sheet.total")).look(total.clone()),
        );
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
            CellView::text(say!("sample_text.grid_sheet.note")).look(note),
        );
        ledger.put(
            last + 4,
            1,
            CellView::text(say!("sample_text.grid_sheet.wrapped")).look(wrapped),
        );
        // A narrow column for a wide number: it shows #s.
        ledger.put(last + 4, 6, CellView::number("1234567890"));
        // Far down and far across, so the sheet is used to its corner.
        ledger.put(
            500_000,
            2,
            CellView::text(say!("sample_text.grid_sheet.far_row")),
        );
        ledger.put(
            1_048_575,
            0,
            CellView::text(say!("sample_text.grid_sheet.last_row")),
        );
        ledger.put(
            1_048_575,
            16_383,
            CellView::text(say!("sample_text.grid_sheet.last_cell")),
        );
        ledger
    }

    fn put(&mut self, row: u32, col: u32, view: CellView) {
        let at = GridCell::new(row, col);
        self.cells.insert(at, view);
        self.by_col.entry(col).or_default().insert(row);
        self.by_row.entry(row).or_default().insert(col);
    }

    /// Keeps `text` as typed into `at`, in the look the cell had: a number
    /// when it reads as one, nothing when it is empty.
    fn keep(&mut self, at: GridCell, text: &str) {
        let (look, decoration) = self
            .cells
            .get(&at)
            .map_or((None, None), |view| (view.look.clone(), view.decoration));
        if text.is_empty() && look.is_none() && decoration.is_none() {
            self.cells.remove(&at);
            self.typed.remove(&at);
            if let Some(rows) = self.by_col.get_mut(&at.col) {
                rows.remove(&at.row);
            }
            if let Some(cols) = self.by_row.get_mut(&at.row) {
                cols.remove(&at.col);
            }
            return;
        }
        let mut view = if text.trim().parse::<f64>().is_ok() {
            CellView::number(text.to_owned())
        } else {
            CellView::text(text.to_owned())
        };
        view.look = look;
        view.decoration = decoration;
        self.typed.insert(at, text.to_owned());
        self.put(at.row, at.col, view);
    }

    /// The cells of `ranges`, at most [`MOST_CELLS`] of them.
    fn cells_of(ranges: &[GridRange]) -> impl Iterator<Item = GridCell> + '_ {
        ranges
            .iter()
            .flat_map(|range| {
                range
                    .rows()
                    .flat_map(move |row| range.cols().map(move |col| GridCell::new(row, col)))
            })
            .take(MOST_CELLS as usize)
    }

    /// The fill handle: the cells of `to` outside `from` repeat what `from`
    /// holds, and dragged back inside, the cells of `from` outside `to`
    /// are cleared. Only copies: an app has its own rules for series.
    fn fill(&mut self, from: GridRange, to: GridRange) {
        let (height, width) = (
            i64::from(from.end.row - from.start.row) + 1,
            i64::from(from.end.col - from.start.col) + 1,
        );
        let source = |at: GridCell| {
            let row = (i64::from(at.row) - i64::from(from.start.row)).rem_euclid(height);
            let col = (i64::from(at.col) - i64::from(from.start.col)).rem_euclid(width);
            GridCell::new(from.start.row + row as u32, from.start.col + col as u32)
        };
        let (outside, filled) = if from.covers(&to) {
            (from, to)
        } else {
            (to, from)
        };
        let changed: Vec<(GridCell, String)> = Self::cells_of(&[outside])
            .filter(|at| !filled.contains(*at))
            .map(|at| {
                let text = if outside == to {
                    self.typed_text(source(at)).to_string()
                } else {
                    String::new()
                };
                (at, text)
            })
            .collect();
        for (at, text) in changed {
            self.keep(at, &text);
        }
    }

    /// What the header row calls the column of `at`, for a filter's menu.
    pub(crate) fn column_name(&self, at: GridCell) -> SharedString {
        self.cells
            .get(&GridCell::new(1, at.col))
            .map(|view| view.text.clone())
            .unwrap_or_else(|| a1_column(at.col))
    }

    /// What `at` holds as it would be typed.
    fn typed_text(&self, at: GridCell) -> SharedString {
        if let Some(typed) = self.typed.get(&at) {
            return typed.clone().into();
        }
        match self.cells.get(&at) {
            // A number is edited without its commas.
            Some(view) if view.kind == CellKind::Number => view.text.replace(',', "").into(),
            Some(view) => view.text.clone(),
            None => SharedString::default(),
        }
    }

    /// Whether `at` holds one of the budget's amounts, which must be
    /// numbers.
    fn is_amount(at: GridCell) -> bool {
        (1..=3).contains(&at.col) && (2..ITEMS.len() as u32 + 2).contains(&at.row)
    }

    /// The defined names the name box offers.
    pub(crate) fn names() -> Rc<[SharedString]> {
        Rc::from(vec![
            SharedString::from(say!("sample_text.grid_sheet.budget_name")),
            say!("sample_text.grid_sheet.total_name").into(),
        ])
    }

    /// What the name box goes to: a defined name, a cell ("B3") or a range
    /// ("B3:D7").
    pub(crate) fn go_to(
        grid: &mut DataGrid<Self>,
        name: &str,
        cx: &mut Context<DataGrid<Self>>,
    ) -> Result<(), SharedString> {
        let last = ITEMS.len() as u32 + 2;
        // A defined name is found whatever its case, as in Excel.
        let named = |name: &str, key: &str| name.to_lowercase() == text(key).to_lowercase();
        let range = match name.trim() {
            name if named(name, "sample_text.grid_sheet.budget_name") => {
                GridRange::new(GridCell::new(1, 0), GridCell::new(last, 5))
            }
            name if named(name, "sample_text.grid_sheet.total_name") => {
                GridRange::new(GridCell::new(last, 1), GridCell::new(last, 4))
            }
            name => {
                let mut ends = name.split(':').map(parse_a1);
                match (ends.next().flatten(), ends.next(), ends.next()) {
                    (Some(start), None, None) => GridRange::cell(start),
                    (Some(start), Some(Some(end)), None) => GridRange::new(start, end),
                    _ => {
                        return Err(ui_text!(
                            "sample.grid_sheet.no_name",
                            name = name.to_owned()
                        ));
                    }
                }
            }
        };
        grid.set_selection(GridSelection::range(range.start, range.end), cx);
        Ok(())
    }

    /// The sizes, merges, frozen panes and filtered rows the sheet is shown
    /// with: column H is hidden, as 0 wide.
    pub(crate) fn shape(grid: &mut DataGrid<Self>, cx: &mut Context<DataGrid<Self>>) {
        grid.set_rows(AxisSizes::uniform(1 << 20, 20.).with([(0, 36.)]), cx);
        grid.set_columns(
            AxisSizes::uniform(1 << 14, 72.).with([(0, 110.), (6, 40.), (7, 0.)]),
            cx,
        );
        grid.set_frozen(2, 1, cx);
        let last = ITEMS.len() as u32 + 2;
        // The filter of the column of what goes over is on: the items under
        // the header row are its, and their numbers show in the accent.
        grid.set_filtered_rows(Some(2..last), cx);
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
                grid.delegate_mut().said =
                    say!("sample_text.grid_sheet.menu", what = hit_name(hit)).into();
                cx.notify();
            }
            GridEvent::CellButtonPressed { cell, .. } => {
                grid.delegate_mut().said = say!(
                    "sample_text.grid_sheet.filter_pressed",
                    cell = a1_cell(*cell)
                )
                .into();
                cx.notify();
            }
            GridEvent::FillRequested { from, to } => {
                let ledger = grid.delegate_mut();
                ledger.fill(*from, *to);
                ledger.said = say!(
                    "sample_text.grid_sheet.filled",
                    from = a1_range(*from),
                    to = a1_range(*to)
                )
                .into();
                grid.refresh(cx);
            }
            _ => {}
        }
    }
}

/// What a menu was asked for over, as the status bar says it.
fn hit_name(hit: &GridHit) -> String {
    match hit {
        GridHit::Cell(cell) => a1_cell(*cell).to_string(),
        GridHit::ColumnHeader(col) => {
            say!("sample_text.grid_sheet.column", column = a1_column(*col))
        }
        GridHit::RowHeader(row) => say!("sample_text.grid_sheet.row", row = row + 1),
        GridHit::Corner => say!("sample_text.grid_sheet.all").to_string(),
        GridHit::CellButton(cell) => {
            say!(
                "sample_text.grid_sheet.filter_button",
                cell = a1_cell(*cell)
            )
        }
        _ => say!("sample_text.grid_sheet.sheet").to_string(),
    }
}

/// A cell named as A1 names it, "XFD1048576" at most.
fn parse_a1(name: &str) -> Option<GridCell> {
    let name = name.trim().to_ascii_uppercase();
    let digits = name.find(|ch: char| ch.is_ascii_digit())?;
    let (letters, number) = name.split_at(digits);
    if letters.is_empty() || letters.len() > 3 || !letters.chars().all(|ch| ch.is_ascii_uppercase())
    {
        return None;
    }
    let col = letters
        .bytes()
        .fold(0u32, |col, letter| col * 26 + u32::from(letter - b'A') + 1)
        - 1;
    let row = number.parse::<u32>().ok()?.checked_sub(1)?;
    (col < 1 << 14 && row < 1 << 20).then_some(GridCell::new(row, col))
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

    fn edit_text(&self, at: GridCell, _: &App) -> SharedString {
        self.typed_text(at)
    }

    fn commit(
        &mut self,
        commit: CellCommit,
        _: &mut Window,
        _: &mut Context<DataGrid<Self>>,
    ) -> Result<(), SharedString> {
        let cells: Vec<GridCell> = if commit.to_selection {
            Self::cells_of(&commit.ranges).collect()
        } else {
            vec![commit.cell]
        };
        let number = commit.text.trim().is_empty() || commit.text.trim().parse::<f64>().is_ok();
        if !number && cells.iter().any(|at| Self::is_amount(*at)) {
            return Err(ui_text!("sample.grid_sheet.amount_only"));
        }
        for at in cells {
            self.keep(at, &commit.text);
        }
        Ok(())
    }

    fn copy(
        &mut self,
        selection: &GridSelection,
        cut: bool,
        _: &mut Window,
        cx: &mut Context<DataGrid<Self>>,
    ) {
        let range = selection.last();
        if u64::from(range.end.row - range.start.row + 1)
            * u64::from(range.end.col - range.start.col + 1)
            > MOST_CELLS
        {
            return;
        }
        let rows: Vec<Vec<String>> = range
            .rows()
            .map(|row| {
                range
                    .cols()
                    .map(|col| self.edit_text(GridCell::new(row, col), cx).to_string())
                    .collect()
            })
            .collect();
        cx.write_to_clipboard(ClipboardItem::new_string(tsv::encode(&rows)));
        self.cut_from = cut.then_some(range);
    }

    fn paste(
        &mut self,
        selection: &GridSelection,
        _: &mut Window,
        cx: &mut Context<DataGrid<Self>>,
    ) {
        let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
            return;
        };
        if let Some(cut) = self.cut_from.take() {
            for at in Self::cells_of(&[cut]) {
                self.keep(at, "");
            }
        }
        let start = selection.last().start;
        for (r, row) in tsv::decode(&text).into_iter().enumerate() {
            for (c, value) in row.into_iter().enumerate() {
                let at = GridCell::new(start.row + r as u32, start.col + c as u32);
                self.keep(at, &value);
            }
        }
    }

    fn function_names(&self) -> &[SharedString] {
        &self.functions
    }

    /// Each "B3" or "B3:D7" in the formula, as a rough scanner finds them.
    fn formula_references(&self, text: &str, _: &App) -> Vec<FormulaReference> {
        let mut found = Vec::new();
        let bytes = text.as_bytes();
        let mut at = 0;
        while at < bytes.len() {
            let starts = bytes[at].is_ascii_alphabetic()
                && (at == 0 || !bytes[at - 1].is_ascii_alphanumeric());
            if !starts {
                at += 1;
                continue;
            }
            let end = (at..bytes.len())
                .find(|ix| !(bytes[*ix].is_ascii_alphanumeric() || bytes[*ix] == b':'))
                .unwrap_or(bytes.len());
            let token = &text[at..end];
            let mut ends = token.split(':').map(parse_a1);
            let range = match (ends.next().flatten(), ends.next(), ends.next()) {
                (Some(start), None, None) => Some(GridRange::cell(start)),
                (Some(start), Some(Some(last)), None) => Some(GridRange::new(start, last)),
                _ => None,
            };
            // A name followed by "(" is a function's, not a cell's.
            if let Some(range) = range.filter(|_| bytes.get(end) != Some(&b'(')) {
                found.push(FormulaReference {
                    span: at..end,
                    range,
                    this_sheet: true,
                });
            }
            at = end;
        }
        found
    }

    fn clear(
        &mut self,
        selection: &GridSelection,
        _: &mut Window,
        _: &mut Context<DataGrid<Self>>,
    ) {
        let cells: Vec<GridCell> = Self::cells_of(selection.ranges()).collect();
        for at in cells {
            self.keep(at, "");
        }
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
            Some(view) => say!(
                "sample_text.grid_sheet.cell_label",
                cell = a1_cell(at),
                text = view.text
            )
            .into(),
            None => say!("sample_text.grid_sheet.cell_blank", cell = a1_cell(at)).into(),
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

/// What a status bar says of the editing: Ready, Enter, Edit or Point.
fn edit_mode(mode: Option<EditMode>) -> SharedString {
    match mode {
        None => ui_text!("sample.grid_sheet.ready"),
        Some(EditMode::Enter) => ui_text!("sample.grid_sheet.enter"),
        Some(EditMode::Edit) => ui_text!("sample.grid_sheet.edit"),
        Some(_) => ui_text!("sample.grid_sheet.point"),
    }
}

impl Gallery {
    pub(super) fn grid_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "grid_sheet",
                include_str!("samples/grid_sheet.rs"),
                include!("samples/grid_sheet.rs"),
            ),
            Sample::new(
                "grid_floats",
                include_str!("samples/grid_floats.rs"),
                include!("samples/grid_floats.rs"),
            ),
        ]
    }
}
