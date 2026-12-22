// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What a [`DataGrid`](super::DataGrid) and its owner say to each other: where
//! a cell is, what it shows and how it looks.

use std::ops::{Range, RangeInclusive};
use std::sync::Arc;

use gpui_kit::{Hsla, Pixels, SharedString};

/// A cell: its row and its column, both counted from 0 (A1 is row 0,
/// column 0).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GridCell {
    pub row: u32,
    pub col: u32,
}

impl GridCell {
    pub const fn new(row: u32, col: u32) -> Self {
        Self { row, col }
    }
}

/// The cells from `start` to `end`, both included: `start` is the top left
/// and `end` the bottom right, as [`GridRange::new`] puts them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct GridRange {
    pub start: GridCell,
    pub end: GridCell,
}

impl GridRange {
    /// The range with `a` and `b` at two of its corners, whichever they are.
    pub fn new(a: GridCell, b: GridCell) -> Self {
        Self {
            start: GridCell::new(a.row.min(b.row), a.col.min(b.col)),
            end: GridCell::new(a.row.max(b.row), a.col.max(b.col)),
        }
    }

    /// The range of the one cell `at`.
    pub fn cell(at: GridCell) -> Self {
        Self { start: at, end: at }
    }

    pub fn contains(&self, at: GridCell) -> bool {
        self.rows().contains(&at.row) && self.cols().contains(&at.col)
    }

    /// Whether the two share a cell.
    pub fn intersects(&self, other: &GridRange) -> bool {
        self.start.row <= other.end.row
            && other.start.row <= self.end.row
            && self.start.col <= other.end.col
            && other.start.col <= self.end.col
    }

    /// Whether every cell of `other` is in this range.
    pub fn covers(&self, other: &GridRange) -> bool {
        self.contains(other.start) && self.contains(other.end)
    }

    /// The smallest range holding both.
    pub fn union(&self, other: &GridRange) -> Self {
        Self {
            start: GridCell::new(
                self.start.row.min(other.start.row),
                self.start.col.min(other.start.col),
            ),
            end: GridCell::new(
                self.end.row.max(other.end.row),
                self.end.col.max(other.end.col),
            ),
        }
    }

    pub fn rows(&self) -> RangeInclusive<u32> {
        self.start.row..=self.end.row
    }

    pub fn cols(&self) -> RangeInclusive<u32> {
        self.start.col..=self.end.col
    }

    /// Whether the range is one cell.
    pub fn is_cell(&self) -> bool {
        self.start == self.end
    }
}

/// Which way a key moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    /// Whether it moves along a column (up or down).
    pub fn is_vertical(self) -> bool {
        matches!(self, Direction::Up | Direction::Down)
    }

    /// Whether it moves towards higher rows or columns.
    pub fn is_forward(self) -> bool {
        matches!(self, Direction::Down | Direction::Right)
    }
}

/// What a cell shows: its text as displayed (the value in its number
/// format), what kind of value it is, how it looks, and a button drawn on
/// it, if any.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CellView {
    pub text: SharedString,
    pub kind: CellKind,
    pub look: Option<Arc<CellLook>>,
    pub decoration: Option<CellDecoration>,
}

impl CellView {
    /// A cell of text.
    pub fn text(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            kind: CellKind::Text,
            look: None,
            decoration: None,
        }
    }

    /// A cell holding a number, shown as `text`.
    pub fn number(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            kind: CellKind::Number,
            look: None,
            decoration: None,
        }
    }

    pub fn kind(mut self, kind: CellKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn look(mut self, look: Arc<CellLook>) -> Self {
        self.look = Some(look);
        self
    }

    /// A button drawn at the cell's right edge, over its text: Excel's
    /// filter button on a header cell.
    pub fn decoration(mut self, decoration: CellDecoration) -> Self {
        self.decoration = Some(decoration);
        self
    }

    /// Whether there is nothing to show: text that runs on from a cell to
    /// the left or the right may then show over it.
    pub fn is_blank(&self) -> bool {
        self.text.is_empty()
    }
}

/// A button a cell carries, drawn at its right edge, its bottom on the
/// cell's: a small square, as large as the zoom makes it and no larger than
/// the cell. A click on it, or Alt+Down on the active cell, does not select
/// or edit the cell but sends [`GridEvent::CellButtonPressed`] with where
/// the button is, for the owner to open what it is for under it; a screen
/// reader hears that the cell has one, and the key.
///
/// [`GridEvent::CellButtonPressed`]: super::GridEvent::CellButtonPressed
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CellDecoration {
    /// Excel's AutoFilter button on the cells of a filtered range's header
    /// row: a square with a down arrow, which opens that column's filter.
    Filter,
    /// The same button once that column's filter is on: a funnel beside
    /// the arrow.
    Filtered,
}

/// What kind of value a cell holds, which sets how it lines up when its look
/// says [`CellAlign::General`]: text to the left, numbers to the right,
/// logical values and errors in the middle. Text that does not wrap runs on
/// over empty neighbours; a number too wide for its column shows as `#`s.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellKind {
    #[default]
    Text,
    Number,
    Logical,
    Error,
}

/// How a cell looks. Sizes are logical pixels at 100% zoom; `None` takes the
/// grid's default font, size and the paper's ink.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CellLook {
    pub font: Option<SharedString>,
    pub size: Option<Pixels>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub color: Option<Hsla>,
    pub fill: Option<Hsla>,
    pub align: CellAlign,
    pub v_align: CellVAlign,
    pub wrap: bool,
    pub borders: CellBorders,
}

/// How a cell's text lines up across it, as Excel's horizontal alignments.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellAlign {
    /// By the kind of value: see [`CellKind`].
    #[default]
    General,
    Left,
    Center,
    Right,
    /// The text repeated to fill the cell.
    Fill,
    /// Wrapped, each line filling the width but the last.
    Justify,
    /// In the middle of the cell and the empty cells to its right that say
    /// the same.
    CenterAcross,
}

/// How a cell's text lines up down it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CellVAlign {
    Top,
    Center,
    #[default]
    Bottom,
}

/// The lines along a cell's four sides. Where two cells share a side, the
/// thicker line is drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CellBorders {
    pub left: Option<BorderStroke>,
    pub right: Option<BorderStroke>,
    pub top: Option<BorderStroke>,
    pub bottom: Option<BorderStroke>,
}

impl CellBorders {
    pub fn is_empty(&self) -> bool {
        self.left.is_none() && self.right.is_none() && self.top.is_none() && self.bottom.is_none()
    }
}

/// One side's line: its style and colour, `None` for the paper's ink.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BorderStroke {
    pub style: BorderStyle,
    pub color: Option<Hsla>,
}

impl BorderStroke {
    pub fn new(style: BorderStyle) -> Self {
        Self { style, color: None }
    }
}

/// Excel's line styles, from thin to double.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum BorderStyle {
    #[default]
    Thin,
    Medium,
    Thick,
    Dashed,
    Dotted,
    Double,
}

impl BorderStyle {
    /// How wide the line is drawn, in device-independent pixels: the
    /// thicker of two lines on a shared side wins.
    pub fn weight(self) -> f32 {
        match self {
            BorderStyle::Thin | BorderStyle::Dashed | BorderStyle::Dotted => 1.,
            BorderStyle::Medium => 2.,
            BorderStyle::Thick | BorderStyle::Double => 3.,
        }
    }
}

/// What the cells are drawn on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GridPaper {
    /// White paper and black ink in a dark theme too, as Excel draws a
    /// workbook: the colours in it are the document's.
    #[default]
    Document,
    /// The theme's background and text colours.
    Theme,
}

/// A reference in a formula being typed, for colouring it and the range it
/// points at: its bytes in the text, the range, and whether it is on this
/// sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FormulaReference {
    pub span: Range<usize>,
    pub range: GridRange,
    pub this_sheet: bool,
}

/// What the user typed into a cell, to keep.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellCommit {
    pub cell: GridCell,
    pub text: String,
    /// Ctrl+Enter: into every selected cell.
    pub to_selection: bool,
    /// With `to_selection`, the ranges selected: each of their cells takes
    /// the text (a merge as one cell). Empty otherwise.
    pub ranges: Vec<GridRange>,
    /// Where the active cell goes once it is kept.
    pub then: CommitMove,
}

/// Where the active cell goes after a commit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum CommitMove {
    #[default]
    Down,
    Up,
    Right,
    Left,
    Stay,
}

/// What a point of the grid is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GridHit {
    Cell(GridCell),
    /// The button of the cell's [`CellDecoration`], on the cell (or the
    /// merge) at the top left given.
    CellButton(GridCell),
    ColumnHeader(u32),
    RowHeader(u32),
    /// The corner above the row headers, which selects all.
    Corner,
}

/// The letters of column `col`, counted from 0: A, B … Z, AA … XFD.
pub fn a1_column(col: u32) -> SharedString {
    let mut letters = Vec::new();
    let mut n = u64::from(col) + 1;
    while n > 0 {
        let rest = (n - 1) % 26;
        letters.push(b'A' + rest as u8);
        n = (n - 1) / 26;
    }
    letters.reverse();
    String::from_utf8(letters).unwrap_or_default().into()
}

/// A cell's A1 name: "B3".
pub fn a1_cell(at: GridCell) -> SharedString {
    format!("{}{}", a1_column(at.col), u64::from(at.row) + 1).into()
}

/// A range's A1 name: "B2:D5", or the one cell's.
pub fn a1_range(range: GridRange) -> SharedString {
    if range.is_cell() {
        a1_cell(range.start)
    } else {
        format!("{}:{}", a1_cell(range.start), a1_cell(range.end)).into()
    }
}
