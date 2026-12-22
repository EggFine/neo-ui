// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What is selected in a grid: one or more ranges and the active cell.

use super::merges::MergeIndex;
use super::types::{GridCell, GridRange};

/// The selected ranges and the active cell, as Excel keeps them.
///
/// The active cell is the one a screen reader reads and editing starts in;
/// it stays where it is while Shift extends the selection, and Tab and
/// Enter move it inside a selection of several cells. Ctrl+click adds a
/// range; Shift extends the last one, from its anchor (where it was
/// started) to its lead (the corner that Shift moves).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct GridSelection {
    ranges: Vec<GridRange>,
    active: GridCell,
    anchor: GridCell,
    lead: GridCell,
}

impl Default for GridSelection {
    fn default() -> Self {
        Self::cell(GridCell::default())
    }
}

impl GridSelection {
    /// The one cell `at`, active.
    pub fn cell(at: GridCell) -> Self {
        Self {
            ranges: vec![GridRange::cell(at)],
            active: at,
            anchor: at,
            lead: at,
        }
    }

    /// The range from `anchor` to `to`, with the active cell at `anchor`, as
    /// a Shift+click on `to` makes it; Shift goes on moving `to`.
    pub fn range(anchor: GridCell, to: GridCell) -> Self {
        Self {
            ranges: vec![GridRange::new(anchor, to)],
            active: anchor,
            anchor,
            lead: to,
        }
    }

    /// `range` selected, with the active cell at its top left: what selecting
    /// a whole row, column or merge does.
    pub fn whole(range: GridRange) -> Self {
        Self::range(range.start, range.end)
    }

    /// The same, with `ranges` added before the last (Ctrl+click's older
    /// ranges); they keep their order.
    pub fn with_earlier(mut self, ranges: impl IntoIterator<Item = GridRange>) -> Self {
        let last = self.ranges.pop();
        self.ranges = ranges.into_iter().collect();
        self.ranges.extend(last);
        self
    }

    /// The same, with `at` as the active cell, if it is selected.
    pub fn with_active(mut self, at: GridCell) -> Self {
        if self.contains(at) {
            self.active = at;
        }
        self
    }

    /// The selected ranges, in the order they were chosen: the last is the
    /// one Shift extends.
    pub fn ranges(&self) -> &[GridRange] {
        &self.ranges
    }

    pub fn active(&self) -> GridCell {
        self.active
    }

    /// Where the last range was started.
    pub fn anchor(&self) -> GridCell {
        self.anchor
    }

    /// The corner of the last range that Shift moves.
    pub fn lead(&self) -> GridCell {
        self.lead
    }

    /// The last range: the one being extended.
    pub fn last(&self) -> GridRange {
        self.ranges
            .last()
            .copied()
            .unwrap_or(GridRange::cell(self.active))
    }

    /// The smallest range holding every selected cell.
    pub fn bounds(&self) -> GridRange {
        self.ranges
            .iter()
            .fold(GridRange::cell(self.active), |all, range| all.union(range))
    }

    pub fn contains(&self, at: GridCell) -> bool {
        self.ranges.iter().any(|range| range.contains(at))
    }

    /// Whether only one cell is selected, or one merge, given the grid's
    /// merges.
    pub(crate) fn is_single(&self, merges: &MergeIndex) -> bool {
        match self.ranges.as_slice() {
            [] => true,
            [only] => only.is_cell() || merges.at(only.start) == Some(*only),
            _ => false,
        }
    }

    /// The last range made again from the anchor to `lead`, grown over the
    /// merges it touches; the active cell stays.
    pub(crate) fn extended(&self, lead: GridCell, merges: &MergeIndex) -> Self {
        let mut next = self.clone();
        next.lead = lead;
        let range = merges.expand(GridRange::new(self.anchor, lead));
        match next.ranges.last_mut() {
            Some(last) => *last = range,
            None => next.ranges.push(range),
        }
        if !next.contains(next.active) {
            next.active = self.anchor;
        }
        next
    }

    /// `range` added as a new last range, active at `active` (Ctrl+click).
    pub(crate) fn adding(&self, range: GridRange, active: GridCell) -> Self {
        let mut next = self.clone();
        next.ranges.push(range);
        next.active = active;
        next.anchor = active;
        next.lead = active;
        next
    }

    /// Every range swapped for `each(range)`; the active cell stays.
    pub(crate) fn mapped(&self, each: impl Fn(GridRange) -> GridRange) -> Self {
        let mut next = self.clone();
        for range in &mut next.ranges {
            *range = each(*range);
        }
        next
    }

    /// The same active cell, moved within the selection.
    pub(crate) fn moved_active(&self, at: GridCell) -> Self {
        let mut next = self.clone();
        next.active = at;
        next
    }

    /// The selection kept inside a grid of `rows` × `cols`.
    pub(crate) fn clamped(&self, rows: u32, cols: u32) -> Self {
        let (last_row, last_col) = (rows.saturating_sub(1), cols.saturating_sub(1));
        let clamp = |at: GridCell| GridCell::new(at.row.min(last_row), at.col.min(last_col));
        let ranges: Vec<GridRange> = self
            .ranges
            .iter()
            .map(|range| GridRange::new(clamp(range.start), clamp(range.end)))
            .collect();
        Self {
            ranges: if ranges.is_empty() {
                vec![GridRange::cell(clamp(self.active))]
            } else {
                ranges
            },
            active: clamp(self.active),
            anchor: clamp(self.anchor),
            lead: clamp(self.lead),
        }
    }
}
