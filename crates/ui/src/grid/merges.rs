// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The grid's merged ranges, found by row.

use std::ops::Range;

use super::types::{GridCell, GridRange};

/// Merged ranges that do not overlap, sorted by their top row, with the
/// lowest bottom row reached so far beside each, so that the merges over a
/// row are found without looking at those that end above it.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct MergeIndex {
    merges: Vec<GridRange>,
    /// `reach[k]`: the largest bottom row among `merges[..=k]`.
    reach: Vec<u32>,
}

impl MergeIndex {
    /// The index of `merges`; one cell alone is no merge, and a merge that
    /// overlaps one before it is left out.
    pub(crate) fn new(merges: impl IntoIterator<Item = GridRange>) -> Self {
        let mut all: Vec<GridRange> = merges
            .into_iter()
            .map(|range| GridRange::new(range.start, range.end))
            .filter(|range| !range.is_cell())
            .collect();
        all.sort_by_key(|range| (range.start.row, range.start.col));
        let mut index = Self::default();
        for range in all {
            if index.overlapping(range).next().is_none() {
                index.push(range);
            }
        }
        index
    }

    fn push(&mut self, range: GridRange) {
        // Sorted input: each one starts at or below the last.
        let reach = self.reach.last().copied().unwrap_or(0).max(range.end.row);
        self.merges.push(range);
        self.reach.push(reach);
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.merges.is_empty()
    }

    pub(crate) fn ranges(&self) -> &[GridRange] {
        &self.merges
    }

    /// The merges that share a cell with `range`.
    pub(crate) fn overlapping(&self, range: GridRange) -> impl Iterator<Item = GridRange> + '_ {
        self.in_rows(range.start.row..range.end.row.saturating_add(1))
            .filter(move |merge| merge.intersects(&range))
    }

    /// The merges that reach into the rows `rows`.
    pub(crate) fn in_rows(&self, rows: Range<u32>) -> impl Iterator<Item = GridRange> + '_ {
        // Only those that start above the end can reach in, and of those,
        // the walk back stops where none reaches down to the start.
        let upto = self
            .merges
            .partition_point(|merge| merge.start.row < rows.end);
        let first = self.reach[..upto].partition_point(|reach| *reach < rows.start);
        self.merges[first..upto]
            .iter()
            .copied()
            .filter(move |merge| merge.end.row >= rows.start)
    }

    /// The merge that holds `at`, if one does.
    pub(crate) fn at(&self, at: GridCell) -> Option<GridRange> {
        self.in_rows(at.row..at.row.saturating_add(1))
            .find(|merge| merge.contains(at))
    }

    /// Whether `at` is hidden under a merge: in one, but not its top left.
    pub(crate) fn covers(&self, at: GridCell) -> bool {
        self.at(at).is_some_and(|merge| merge.start != at)
    }

    /// `range` grown until it cuts no merge in two: every merge it touches
    /// is wholly in it.
    pub(crate) fn expand(&self, range: GridRange) -> GridRange {
        if self.is_empty() {
            return range;
        }
        let mut grown = range;
        loop {
            let next = self
                .overlapping(grown)
                .fold(grown, |grown, merge| grown.union(&merge));
            if next == grown {
                return grown;
            }
            grown = next;
        }
    }
}
