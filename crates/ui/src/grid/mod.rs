// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A spreadsheet's grid of cells, as Excel draws one: its parts that need no
//! window, on which the grid itself stands.

mod axis;
mod hit;
mod keys;
mod merges;
mod selection;
mod text;
mod types;

#[cfg(test)]
mod tests;

pub use axis::AxisSizes;
pub use selection::GridSelection;
pub use types::{
    BorderStroke, BorderStyle, CellAlign, CellBorders, CellCommit, CellKind, CellLook, CellVAlign,
    CellView, CommitMove, Direction, FormulaReference, GridCell, GridHit, GridPaper, GridRange,
    a1_cell, a1_column, a1_range,
};
