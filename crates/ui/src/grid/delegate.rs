// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What a grid asks of its owner: what each cell shows, where data ends, and
//! what to do with what the user asks for.

use gpui_kit::{App, Context, Pixels, SharedString, Window};

use super::DataGrid;
use super::selection::GridSelection;
use super::types::{
    CellCommit, CellView, Direction, FormulaReference, GridCell, GridRange, a1_cell, a1_column,
    a1_range,
};
use crate::ui_text;

/// How far the default [`GridDelegate::data_edge`] walks before it stops.
pub const DATA_EDGE_WALK: u32 = 4096;

/// What a [`DataGrid`] asks of its owner. The sheet's shape (rows, columns,
/// their sizes, merges, frozen panes) is pushed to the grid with its
/// setters; the delegate answers for the cells.
pub trait GridDelegate: Sized + 'static {
    /// What the cell at `at` shows; `None` for an empty one. Asked for each
    /// cell in view on every frame, and for a few beyond them whose text may
    /// run on into view: it should take no more than O(log n) and allocate
    /// nothing beyond cloning a `SharedString` and an `Arc`.
    fn cell(&self, at: GridCell, cx: &App) -> Option<CellView>;

    /// What editing the cell starts from: a formula with its `=`, or the
    /// value as it was typed.
    fn edit_text(&self, at: GridCell, cx: &App) -> SharedString {
        self.cell(at, cx).map(|cell| cell.text).unwrap_or_default()
    }

    /// Keeps what the user typed into `commit.cell`, or, with
    /// `to_selection` (Ctrl+Enter), into every cell of `commit.ranges`. An
    /// `Err` keeps the field open, showing the message, and the active
    /// cell where it is. A grid that is only read never asks. The default
    /// refuses: a delegate that edits nothing need not answer.
    fn commit(
        &mut self,
        commit: CellCommit,
        window: &mut Window,
        cx: &mut Context<DataGrid<Self>>,
    ) -> Result<(), SharedString> {
        let _ = (commit, window, cx);
        Err(ui_text!("grid.read_only"))
    }

    /// The cells that hold anything, for Ctrl+End, how far the scroll bars
    /// reach and how far text is looked for that may run on into view.
    fn used_range(&self, cx: &App) -> Option<GridRange> {
        let _ = cx;
        None
    }

    /// Where Ctrl+arrow goes from `from` (Excel's rule): from a filled cell
    /// beside another filled one, to the last filled cell before an empty
    /// one; otherwise to the next filled cell, or the edge of the sheet,
    /// which may be given as `u32::MAX` (the grid keeps it inside). The
    /// default asks [`GridDelegate::cell`] cell by cell, at most
    /// [`DATA_EDGE_WALK`] of them; a sheet of a million rows should answer
    /// from its own index.
    fn data_edge(&self, from: GridCell, dir: Direction, cx: &App) -> GridCell {
        walk_data_edge(self, from, dir, cx)
    }

    /// A column's heading: A, B, C…
    fn column_label(&self, col: u32, cx: &App) -> SharedString {
        let _ = cx;
        a1_column(col)
    }

    /// A row's heading: 1, 2, 3…
    fn row_label(&self, row: u32, cx: &App) -> SharedString {
        let _ = cx;
        (u64::from(row) + 1).to_string().into()
    }

    /// What a screen reader says for a cell: "B3, 42".
    fn cell_label(&self, at: GridCell, cx: &App) -> SharedString {
        match self.cell(at, cx) {
            Some(cell) if !cell.is_blank() => format!("{}, {}", a1_cell(at), cell.text).into(),
            _ => a1_cell(at),
        }
    }

    /// Whether the cell may be edited, as a locked cell of a protected sheet
    /// may not.
    fn is_editable(&self, at: GridCell, cx: &App) -> bool {
        let _ = (at, cx);
        true
    }

    /// Copies the selection, or cuts it (Ctrl+C, Ctrl+X): put it on the
    /// clipboard, as [`tsv::encode`](super::tsv::encode) writes it, with
    /// `cx.write_to_clipboard(ClipboardItem::new_string(text))`; the grid
    /// outlines it. A cut is emptied once it is pasted, by the delegate's
    /// own `paste`. See [`tsv`](super::tsv) for an example.
    fn copy(
        &mut self,
        selection: &GridSelection,
        cut: bool,
        window: &mut Window,
        cx: &mut Context<DataGrid<Self>>,
    ) {
        let _ = (selection, cut, window, cx);
    }

    /// Pastes into the selection (Ctrl+V): read
    /// `cx.read_from_clipboard()`'s text with
    /// [`tsv::decode`](super::tsv::decode) and keep it from the top left
    /// of `selection.last()`, then [`refresh`](DataGrid::refresh) the grid
    /// if what changed is not pushed to it otherwise. Not asked while only
    /// read.
    fn paste(
        &mut self,
        selection: &GridSelection,
        window: &mut Window,
        cx: &mut Context<DataGrid<Self>>,
    ) {
        let _ = (selection, window, cx);
    }

    /// Clears the contents of the selection: Delete.
    fn clear(
        &mut self,
        selection: &GridSelection,
        window: &mut Window,
        cx: &mut Context<DataGrid<Self>>,
    ) {
        let _ = (selection, window, cx);
    }

    /// How wide column `col` should be to fit what it holds, for a double
    /// click on its edge; logical pixels at 100%.
    fn fit_column(
        &mut self,
        col: u32,
        window: &mut Window,
        cx: &mut Context<DataGrid<Self>>,
    ) -> Option<Pixels> {
        let _ = (col, window, cx);
        None
    }

    /// How tall row `row` should be to fit what it holds.
    fn fit_row(
        &mut self,
        row: u32,
        window: &mut Window,
        cx: &mut Context<DataGrid<Self>>,
    ) -> Option<Pixels> {
        let _ = (row, window, cx);
        None
    }

    /// The references in a formula being typed, for colouring them.
    fn formula_references(&self, text: &str, cx: &App) -> Vec<FormulaReference> {
        let _ = (text, cx);
        Vec::new()
    }

    /// How a range is written into a formula when it is pointed at: "B2:D5".
    fn reference_text(&self, range: GridRange, cx: &App) -> SharedString {
        let _ = cx;
        a1_range(range)
    }

    /// The names of the functions a formula may call, for completing them.
    fn function_names(&self) -> &[SharedString] {
        &[]
    }
}

/// The default [`GridDelegate::data_edge`]: Excel's rule, walking
/// [`GridDelegate::cell`] at most [`DATA_EDGE_WALK`] cells, and skipping
/// straight over what lies outside [`GridDelegate::used_range`].
pub fn walk_data_edge<D: GridDelegate>(
    delegate: &D,
    from: GridCell,
    dir: Direction,
    cx: &App,
) -> GridCell {
    let used = delegate.used_range(cx);
    let filled = |at: GridCell| is_filled(delegate, used, at, cx);
    // Along the line that is walked: the position, and how far the data
    // reaches either way.
    let (along, (low, high)) = match dir {
        Direction::Up | Direction::Down => (
            from.row,
            used.map_or((0, u32::MAX), |used| (used.start.row, used.end.row)),
        ),
        Direction::Left | Direction::Right => (
            from.col,
            used.map_or((0, u32::MAX), |used| (used.start.col, used.end.col)),
        ),
    };
    let at = |along: u32| match dir {
        Direction::Up | Direction::Down => GridCell::new(along, from.col),
        Direction::Left | Direction::Right => GridCell::new(from.row, along),
    };
    let forward = dir.is_forward();
    let step = |along: u32| {
        if forward {
            along.checked_add(1)
        } else {
            along.checked_sub(1)
        }
    };
    let edge = if forward { u32::MAX } else { 0 };
    let outside_line = match dir {
        Direction::Up | Direction::Down => {
            used.is_some_and(|used| !used.cols().contains(&from.col))
        }
        Direction::Left | Direction::Right => {
            used.is_some_and(|used| !used.rows().contains(&from.row))
        }
    };
    let Some(next) = step(along) else {
        return from;
    };
    if outside_line || (forward && next > high) || (!forward && next < low) {
        return at(edge);
    }
    if filled(at(along)) && filled(at(next)) {
        // To the end of the run.
        let mut last = next;
        for _ in 0..DATA_EDGE_WALK {
            match step(last) {
                Some(further) if filled(at(further)) => last = further,
                _ => return at(last),
            }
        }
        return at(last);
    }
    // To the next filled cell, over the empty ones; the empty stretch before
    // the data starts holds nothing to look at.
    let mut look = next;
    if forward && look < low {
        look = low;
    } else if !forward && look > high {
        look = high;
    }
    for walked in 1..=DATA_EDGE_WALK {
        if filled(at(look)) {
            return at(look);
        }
        if walked == DATA_EDGE_WALK {
            break;
        }
        match step(look) {
            Some(further) if (forward && further <= high) || (!forward && further >= low) => {
                look = further
            }
            _ => return at(edge),
        }
    }
    // As far as the walk went.
    at(look)
}

/// Whether the cell `at` holds anything, as Ctrl+arrows and a double click
/// on the fill handle see it: inside `used` (the delegate's
/// [`GridDelegate::used_range`]) and not blank.
pub(crate) fn is_filled<D: GridDelegate>(
    delegate: &D,
    used: Option<GridRange>,
    at: GridCell,
    cx: &App,
) -> bool {
    used.is_none_or(|used| used.contains(at))
        && delegate.cell(at, cx).is_some_and(|cell| !cell.is_blank())
}
