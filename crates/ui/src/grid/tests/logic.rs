// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The grid's parts that need no window: merges, the selection, the keys,
//! where things are and how text sits.

use std::collections::BTreeSet;

use gpui_kit::{Bounds, Modifiers, point, px, size};

use super::super::hit::{Divider, Geometry};
use super::super::keys::{Command, Nav, apply, command};
use super::super::merges::MergeIndex;
use super::super::text::{self, Across, Fit};
use super::super::{
    AxisSizes, CellAlign, CellKind, Direction, GridCell, GridHit, GridRange, GridSelection,
    a1_cell, a1_column, a1_range,
};

fn cell(row: u32, col: u32) -> GridCell {
    GridCell::new(row, col)
}

fn range(a: (u32, u32), b: (u32, u32)) -> GridRange {
    GridRange::new(cell(a.0, a.1), cell(b.0, b.1))
}

/// A sheet for the keys: its lines, merges and where data is (by cell).
struct Sheet {
    rows: AxisSizes,
    cols: AxisSizes,
    merges: MergeIndex,
    frozen: (u32, u32),
    filled: BTreeSet<GridCell>,
    used: Option<GridRange>,
}

impl Sheet {
    fn new(rows: u32, cols: u32) -> Self {
        Self {
            rows: AxisSizes::uniform(rows, 20.),
            cols: AxisSizes::uniform(cols, 64.),
            merges: MergeIndex::default(),
            frozen: (0, 0),
            filled: BTreeSet::new(),
            used: None,
        }
    }

    /// Excel's Ctrl+arrow over `filled`, looked up in its index rather than
    /// walked cell by cell: what a sparse sheet's delegate does.
    fn edge(&self, from: GridCell, dir: Direction) -> GridCell {
        let filled = |at: GridCell| self.filled.contains(&at);
        let along = |at: GridCell| if dir.is_vertical() { at.row } else { at.col };
        let make = |ix: u32| {
            if dir.is_vertical() {
                cell(ix, from.col)
            } else {
                cell(from.row, ix)
            }
        };
        let step = |ix: u32| {
            if dir.is_forward() {
                ix.checked_add(1)
            } else {
                ix.checked_sub(1)
            }
        };
        let Some(next) = step(along(from)) else {
            return from;
        };
        if filled(from) && filled(make(next)) {
            let mut last = next;
            while let Some(further) = step(last).filter(|ix| filled(make(*ix))) {
                last = further;
            }
            return make(last);
        }
        // The next filled cell in this line, from the index.
        let in_line = self.filled.iter().copied().filter(|at| {
            if dir.is_vertical() {
                at.col == from.col
            } else {
                at.row == from.row
            }
        });
        let found = if dir.is_forward() {
            in_line
                .filter(|at| along(*at) >= next)
                .min_by_key(|at| along(*at))
        } else {
            in_line
                .filter(|at| along(*at) <= next)
                .max_by_key(|at| along(*at))
        };
        found.unwrap_or(make(if dir.is_forward() { u32::MAX } else { 0 }))
    }

    fn run(&self, selection: &GridSelection, keys: &str) -> GridSelection {
        let mut tab_from = None;
        self.run_with(selection, keys, &mut tab_from)
    }

    fn run_with(
        &self,
        selection: &GridSelection,
        keys: &str,
        tab_from: &mut Option<u32>,
    ) -> GridSelection {
        let edge = |from: GridCell, dir: Direction| self.edge(from, dir);
        let nav = Nav {
            rows: &self.rows,
            cols: &self.cols,
            merges: &self.merges,
            frozen: self.frozen,
            page: (10, 5),
            used: self.used,
            edge: &edge,
        };
        let mut selection = selection.clone();
        for key in keys.split_whitespace() {
            let (modifiers, key) = parse(key);
            let secondary = modifiers.control;
            let command = command(key, modifiers, secondary)
                .unwrap_or_else(|| panic!("{key} is a key of the grid"));
            if let Some(next) = apply(&selection, command, &nav, tab_from) {
                selection = next;
            }
        }
        selection
    }
}

/// "ctrl-shift-down" as modifiers and a key.
fn parse(key: &str) -> (Modifiers, &str) {
    let mut modifiers = Modifiers::default();
    let mut rest = key;
    loop {
        if let Some(after) = rest.strip_prefix("ctrl-") {
            modifiers.control = true;
            rest = after;
        } else if let Some(after) = rest.strip_prefix("shift-") {
            modifiers.shift = true;
            rest = after;
        } else if let Some(after) = rest.strip_prefix("alt-") {
            modifiers.alt = true;
            rest = after;
        } else {
            return (modifiers, rest);
        }
    }
}

fn at(selection: &GridSelection) -> (u32, u32) {
    let active = selection.active();
    (active.row, active.col)
}

#[test]
fn a1_names() {
    assert_eq!(a1_column(0), "A");
    assert_eq!(a1_column(25), "Z");
    assert_eq!(a1_column(26), "AA");
    assert_eq!(a1_column(701), "ZZ");
    assert_eq!(a1_column(702), "AAA");
    assert_eq!(a1_column(16_383), "XFD");
    assert_eq!(a1_cell(cell(2, 1)), "B3");
    assert_eq!(a1_range(range((1, 1), (4, 3))), "B2:D5");
    assert_eq!(a1_range(range((4, 3), (1, 1))), "B2:D5", "normalised");
}

#[test]
fn ranges_normalise_and_combine() {
    let a = range((5, 5), (1, 2));
    assert_eq!(a.start, cell(1, 2));
    assert_eq!(a.end, cell(5, 5));
    assert!(a.contains(cell(3, 3)));
    assert!(!a.contains(cell(0, 3)));
    assert!(a.intersects(&range((5, 5), (9, 9))));
    assert!(!a.intersects(&range((6, 0), (9, 9))));
    assert_eq!(a.union(&range((0, 0), (0, 0))), range((0, 0), (5, 5)));
}

#[test]
fn merges_are_found_by_row_and_grow_ranges_over_them() {
    let merges = MergeIndex::new([
        range((0, 0), (2, 1)),
        range((10, 4), (10, 6)),
        range((1, 3), (40, 3)),
        // Overlaps the first: left out.
        range((2, 1), (3, 2)),
        // One cell is no merge.
        range((7, 7), (7, 7)),
    ]);
    assert_eq!(merges.ranges().len(), 3);
    assert_eq!(merges.at(cell(1, 1)), Some(range((0, 0), (2, 1))));
    assert_eq!(merges.at(cell(30, 3)), Some(range((1, 3), (40, 3))));
    assert_eq!(merges.at(cell(30, 4)), None);
    assert!(merges.covers(cell(2, 0)));
    assert!(!merges.covers(cell(0, 0)), "the top left shows");
    // A range that cuts a merge takes all of it, and what that touches.
    assert_eq!(merges.expand(range((2, 1), (2, 2))), range((0, 0), (2, 2)));
    assert_eq!(
        merges.expand(range((9, 2), (10, 3))),
        range((1, 2), (40, 3)),
        "the whole tall merge"
    );
    assert_eq!(
        merges.expand(range((10, 3), (10, 4))),
        range((1, 3), (40, 6)),
        "both merges it touches"
    );
    assert_eq!(merges.in_rows(20..21).count(), 1);
    assert_eq!(merges.in_rows(0..1).count(), 1);
    assert_eq!(merges.in_rows(41..1000).count(), 0);
}

#[test]
fn arrows_move_skip_hidden_lines_and_stop_at_the_edges() {
    let mut sheet = Sheet::new(100, 30);
    sheet.rows.set(3, 0.);
    sheet.cols.set(2, 0.);
    sheet.cols.set(3, 0.);
    let a1 = GridSelection::cell(cell(0, 0));
    assert_eq!(
        at(&sheet.run(&a1, "down down down")),
        (4, 0),
        "over row 4's hidden neighbour"
    );
    assert_eq!(at(&sheet.run(&a1, "right right")), (0, 4));
    assert_eq!(at(&sheet.run(&a1, "up left")), (0, 0));
    let last = GridSelection::cell(cell(99, 29));
    assert_eq!(at(&sheet.run(&last, "down right")), (99, 29));
    // Shift extends from the anchor; the active cell stays.
    let grown = sheet.run(&a1, "shift-down shift-down shift-right");
    assert_eq!(grown.ranges(), &[range((0, 0), (2, 1))]);
    assert_eq!(at(&grown), (0, 0));
    let shrunk = sheet.run(&grown, "shift-up");
    assert_eq!(shrunk.ranges(), &[range((0, 0), (1, 1))]);
    // A plain arrow leaves the selection for one cell.
    assert_eq!(sheet.run(&grown, "down").ranges(), &[range((1, 0), (1, 0))]);
}

#[test]
fn arrows_leave_a_merge_in_one_step_and_extending_swallows_merges() {
    let mut sheet = Sheet::new(100, 30);
    sheet.merges = MergeIndex::new([range((1, 1), (3, 3)), range((0, 5), (0, 6))]);
    let into = sheet.run(&GridSelection::cell(cell(0, 2)), "down");
    assert_eq!(
        into.ranges(),
        &[range((1, 1), (3, 3))],
        "the merge is selected"
    );
    assert_eq!(at(&into), (1, 1), "active at its top left");
    assert_eq!(
        at(&sheet.run(&into, "down")),
        (4, 1),
        "out below in one step"
    );
    assert_eq!(at(&sheet.run(&into, "right")), (1, 4), "out to the right");
    assert_eq!(at(&sheet.run(&into, "left")), (1, 0));
    assert_eq!(at(&sheet.run(&into, "up")), (0, 1));
    // Shift across a merge takes it whole, and keeps going past it.
    let from = GridSelection::cell(cell(2, 0));
    let grown = sheet.run(&from, "shift-right");
    assert_eq!(grown.ranges(), &[range((1, 0), (3, 3))]);
    let further = sheet.run(&grown, "shift-right");
    assert_eq!(
        further.ranges(),
        &[range((1, 0), (3, 4))],
        "the next Shift+Right goes on past the merge, not into it again"
    );
    let back = sheet.run(&further, "shift-left");
    assert_eq!(back.ranges(), &[range((1, 0), (3, 3))]);
    let narrowest = sheet.run(&back, "shift-left");
    assert_eq!(
        narrowest.ranges(),
        &[range((2, 0), (2, 0))],
        "shrinking out of the merge in one step"
    );
    // Tab over a merge on a row.
    let tabbed = sheet.run(&GridSelection::cell(cell(0, 4)), "tab");
    assert_eq!(tabbed.ranges(), &[range((0, 5), (0, 6))]);
    assert_eq!(at(&sheet.run(&tabbed, "tab")), (0, 7));
}

#[test]
fn ctrl_arrows_go_to_the_edges_of_the_data_on_a_sparse_sheet() {
    let mut sheet = Sheet::new(1_048_576, 16_384);
    for row in [0, 1, 2, 3, 500_000, 1_000_000] {
        sheet.filled.insert(cell(row, 0));
    }
    sheet.filled.insert(cell(0, 9000));
    sheet.used = Some(range((0, 0), (1_000_000, 9000)));
    let a1 = GridSelection::cell(cell(0, 0));
    let down = |from: &GridSelection| sheet.run(from, "ctrl-down");
    let one = down(&a1);
    assert_eq!(at(&one), (3, 0), "to the end of the run");
    let two = down(&one);
    assert_eq!(at(&two), (500_000, 0), "over the empty rows");
    let three = down(&two);
    assert_eq!(at(&three), (1_000_000, 0));
    let four = down(&three);
    assert_eq!(at(&four), (1_048_575, 0), "the sheet's last row");
    assert_eq!(at(&sheet.run(&four, "ctrl-up")), (1_000_000, 0));
    assert_eq!(at(&sheet.run(&a1, "ctrl-right")), (0, 9000));
    assert_eq!(at(&sheet.run(&a1, "ctrl-right ctrl-right")), (0, 16_383));
    // With Shift the range runs from the anchor to the edge.
    let grown = sheet.run(&a1, "ctrl-shift-down ctrl-shift-down");
    assert_eq!(grown.ranges(), &[range((0, 0), (500_000, 0))]);
    assert_eq!(at(&grown), (0, 0));
    // A hidden last row: the edge is the last shown one.
    sheet.rows.set(1_048_575, 0.);
    assert_eq!(at(&sheet.run(&four, "up ctrl-down")), (1_048_574, 0));
}

#[test]
fn tab_and_enter_go_round_a_selection_and_enter_returns_to_where_tabs_began() {
    let mut sheet = Sheet::new(100, 30);
    let block = GridSelection::range(cell(1, 1), cell(2, 3));
    let tabbed = sheet.run(&block, "tab tab");
    assert_eq!(at(&tabbed), (1, 3));
    assert_eq!(tabbed.ranges(), block.ranges(), "the selection stays");
    assert_eq!(at(&sheet.run(&tabbed, "tab")), (2, 1), "on to the next row");
    assert_eq!(
        at(&sheet.run(&tabbed, "tab tab tab tab")),
        (1, 1),
        "and round"
    );
    assert_eq!(
        at(&sheet.run(&block, "shift-tab")),
        (2, 3),
        "back to the end"
    );
    assert_eq!(at(&sheet.run(&block, "enter")), (2, 1), "down a column");
    assert_eq!(
        at(&sheet.run(&block, "enter enter")),
        (1, 2),
        "then the next column"
    );
    assert_eq!(at(&sheet.run(&block, "shift-enter")), (2, 3));
    // Two ranges: Tab goes on from the end of one to the other.
    let two = GridSelection::cell(cell(5, 5)).with_earlier([range((0, 0), (0, 1))]);
    assert_eq!(at(&sheet.run(&two, "tab")), (0, 0));
    // Hidden lines inside are passed over.
    sheet.cols.set(2, 0.);
    assert_eq!(at(&sheet.run(&block, "tab")), (1, 3));
    sheet.cols.set(2, 64.);
    // One cell: a run of Tabs, then Enter, goes to the row below where the
    // run started.
    let mut tab_from = None;
    let one = sheet.run_with(
        &GridSelection::cell(cell(4, 2)),
        "tab tab tab",
        &mut tab_from,
    );
    assert_eq!(at(&one), (4, 5));
    let back = sheet.run_with(&one, "enter", &mut tab_from);
    assert_eq!(at(&back), (5, 2));
    let plain = sheet.run_with(&back, "enter", &mut tab_from);
    assert_eq!(at(&plain), (6, 2), "then plain Enter");
    let moved = sheet.run_with(
        &GridSelection::cell(cell(4, 2)),
        "tab right enter",
        &mut tab_from,
    );
    assert_eq!(at(&moved), (5, 4), "an arrow ends the run");
}

#[test]
fn home_ctrl_home_and_ctrl_end_mind_the_frozen_panes_and_the_used_range() {
    let mut sheet = Sheet::new(1000, 100);
    sheet.used = Some(range((0, 0), (40, 12)));
    let middle = GridSelection::cell(cell(20, 7));
    assert_eq!(at(&sheet.run(&middle, "home")), (20, 0));
    assert_eq!(at(&sheet.run(&middle, "ctrl-home")), (0, 0));
    assert_eq!(at(&sheet.run(&middle, "ctrl-end")), (40, 12));
    let grown = sheet.run(&middle, "ctrl-shift-end");
    assert_eq!(grown.ranges(), &[range((20, 7), (40, 12))]);
    assert_eq!(
        sheet.run(&middle, "shift-home").ranges(),
        &[range((20, 0), (20, 7))]
    );
    sheet.frozen = (2, 1);
    assert_eq!(
        at(&sheet.run(&middle, "ctrl-home")),
        (2, 1),
        "the top left past the freeze"
    );
    assert_eq!(at(&sheet.run(&middle, "home")), (20, 1));
    sheet.rows.set(2, 0.);
    assert_eq!(
        at(&sheet.run(&middle, "ctrl-home")),
        (3, 1),
        "and past hidden rows"
    );
    sheet.used = None;
    assert_eq!(at(&sheet.run(&middle, "ctrl-end")), (0, 0), "nothing used");
}

#[test]
fn pages_whole_lines_and_all() {
    let sheet = Sheet::new(1000, 100);
    let from = GridSelection::cell(cell(20, 7));
    assert_eq!(at(&sheet.run(&from, "pagedown")), (30, 7));
    assert_eq!(at(&sheet.run(&from, "pageup pageup pageup")), (0, 7));
    assert_eq!(at(&sheet.run(&from, "alt-pagedown")), (20, 12));
    assert_eq!(at(&sheet.run(&from, "alt-pageup alt-pageup")), (20, 0));
    assert_eq!(
        sheet.run(&from, "shift-pagedown").ranges(),
        &[range((20, 7), (30, 7))]
    );
    let block = GridSelection::range(cell(3, 2), cell(5, 4));
    let columns = sheet.run(&block, "ctrl-space");
    assert_eq!(columns.ranges(), &[range((0, 2), (999, 4))]);
    assert_eq!(at(&columns), (3, 2), "the active cell stays");
    assert_eq!(
        sheet.run(&columns, "shift-right").ranges(),
        &[range((0, 2), (999, 5))],
        "whole columns extend as whole columns"
    );
    let rows = sheet.run(&block, "shift-space");
    assert_eq!(rows.ranges(), &[range((3, 0), (5, 99))]);
    let all = sheet.run(&block, "ctrl-a");
    assert_eq!(all.ranges(), &[range((0, 0), (999, 99))]);
    assert_eq!(at(&all), (3, 2));
    assert_eq!(sheet.run(&block, "ctrl-shift-space").ranges(), all.ranges());
}

#[test]
fn which_keys_are_the_grids() {
    let none = Modifiers::default();
    let ctrl = Modifiers {
        control: true,
        ..Modifiers::default()
    };
    let shift = Modifiers {
        shift: true,
        ..Modifiers::default()
    };
    assert_eq!(
        command("down", none, false),
        Some(Command::Move(Direction::Down))
    );
    assert_eq!(command("f10", shift, false), Some(Command::Menu));
    assert_eq!(command("menu", none, false), Some(Command::Menu));
    assert_eq!(command("delete", none, false), Some(Command::Clear));
    // Ctrl+Page Up and Down change sheets, Ctrl+Z and Y undo: the owner's.
    assert_eq!(command("pagedown", ctrl, true), None);
    assert_eq!(command("z", ctrl, true), None);
    assert_eq!(command("y", ctrl, true), None);
    // Ctrl on a Mac, where Cmd is the secondary key: not ours.
    assert_eq!(command("down", ctrl, false), None);
    let cmd = Modifiers {
        platform: true,
        ..Modifiers::default()
    };
    assert_eq!(
        command("down", cmd, true),
        Some(Command::Jump(Direction::Down))
    );
}

/// A grid 1100 × 700 at `zoom`, frozen at (2, 1), with headers 40 × 20,
/// scrolled down to row 1,000,000.
fn far_down(zoom: f32) -> (Geometry, AxisSizes, AxisSizes) {
    let rows = AxisSizes::uniform(1_048_576, 20.).with([(5, 40.)]);
    let cols = AxisSizes::uniform(16_384, 64.).with([(0, 100.)]);
    let frozen_height = rows.start(2);
    let geometry = Geometry {
        bounds: Bounds::new(point(px(10.), px(30.)), size(px(1100.), px(700.))),
        zoom,
        header: size(px(40.), px(20.)),
        frozen: (2, 1),
        frozen_height,
        frozen_width: cols.start(1),
        // Row 1,000,000 at the top of the unfrozen part.
        scroll_y: rows.start(1_000_000) - frozen_height,
        scroll_x: 0.,
    };
    (geometry, rows, cols)
}

#[test]
fn hit_testing_a_million_rows_down_with_frozen_panes_and_zoom() {
    for zoom in [1., 0.25, 1.5] {
        let (geometry, rows, cols) = far_down(zoom);
        let origin = geometry.bounds.origin;
        let z = zoom;
        let free = geometry.free_origin();
        // Just inside the first unfrozen row and column.
        let inside = origin + free + point(px(1.), px(1.));
        assert_eq!(
            geometry.hit(&rows, &cols, inside),
            Some(GridHit::Cell(cell(1_000_000, 1))),
            "zoom {zoom}"
        );
        // A row lower and a column on, to the pixel.
        let below = inside + point(px(64. * z), px(20. * z));
        assert_eq!(
            geometry.hit(&rows, &cols, below),
            Some(GridHit::Cell(cell(1_000_001, 2)))
        );
        let edge = origin + free + point(px(64. * z - 0.5), px(20. * z - 0.5));
        assert_eq!(
            geometry.hit(&rows, &cols, edge),
            Some(GridHit::Cell(cell(1_000_000, 1))),
            "the last pixel of the cell is the cell's"
        );
        // The frozen rows and column stay at the top and the left.
        let frozen = origin + point(px(40.) + px(1.), px(20.) + px(1.));
        assert_eq!(
            geometry.hit(&rows, &cols, frozen),
            Some(GridHit::Cell(cell(0, 0)))
        );
        let frozen_row = origin + point(free.x + px(1.), px(20.) + px(1.));
        assert_eq!(
            geometry.hit(&rows, &cols, frozen_row),
            Some(GridHit::Cell(cell(0, 1)))
        );
        let frozen_col = origin + point(px(41.), free.y + px(1.));
        assert_eq!(
            geometry.hit(&rows, &cols, frozen_col),
            Some(GridHit::Cell(cell(1_000_000, 0)))
        );
        // The headers and the corner.
        assert_eq!(
            geometry.hit(&rows, &cols, origin + point(px(5.), free.y + px(1.))),
            Some(GridHit::RowHeader(1_000_000))
        );
        assert_eq!(
            geometry.hit(&rows, &cols, origin + point(free.x + px(1.), px(5.))),
            Some(GridHit::ColumnHeader(1))
        );
        assert_eq!(
            geometry.hit(&rows, &cols, origin + point(px(5.), px(5.))),
            Some(GridHit::Corner)
        );
        assert_eq!(
            geometry.hit(&rows, &cols, point(px(0.), px(0.))),
            None,
            "outside"
        );
        // Cell boxes round-trip at the far rows.
        let bounds = geometry.range_bounds(&rows, &cols, GridRange::cell(cell(1_000_003, 3)));
        assert_eq!(bounds.size.height, px(20. * z));
        assert_eq!(
            geometry.hit(&rows, &cols, bounds.center()),
            Some(GridHit::Cell(cell(1_000_003, 3)))
        );
        assert_eq!(bounds.top(), origin.y + free.y + px(60. * z));
        // The panes show the frozen lines and the right rows.
        let panes = geometry.panes(&rows, &cols);
        assert_eq!(panes.len(), 4);
        assert_eq!(panes[0].rows, 0..2);
        assert_eq!(panes[0].cols, 0..1);
        assert_eq!(panes[3].rows.start, 1_000_000);
        assert_eq!(panes[3].cols.start, 1);
    }
}

#[test]
fn header_edges_are_grabbed_on_either_side() {
    let (geometry, rows, cols) = far_down(1.);
    let origin = geometry.bounds.origin;
    let free = geometry.free_origin();
    // Column B's right edge, in the header.
    let edge = origin + point(free.x + px(64.), px(10.));
    assert_eq!(
        geometry.divider(&rows, &cols, edge),
        Some(Divider::Column(1))
    );
    assert_eq!(
        geometry.divider(&rows, &cols, edge + point(px(3.), px(0.))),
        Some(Divider::Column(1)),
        "a little past it"
    );
    assert_eq!(
        geometry.divider(&rows, &cols, edge - point(px(30.), px(0.))),
        None
    );
    // Row 1,000,000's bottom edge, in its header.
    let bottom = origin + point(px(10.), free.y + px(20.));
    assert_eq!(
        geometry.divider(&rows, &cols, bottom),
        Some(Divider::Row(1_000_000))
    );
    // Over the cells: no edge.
    assert_eq!(
        geometry.divider(&rows, &cols, origin + free + point(px(64.), px(20.))),
        None
    );
}

#[test]
fn a_page_is_the_rows_and_columns_wholly_in_view() {
    let (geometry, rows, cols) = far_down(1.);
    let (page_rows, page_cols) = geometry.page(&rows, &cols);
    // 700 - 20 header - 40 frozen = 640 px: 32 rows; 1100 - 40 - 100 = 960:
    // 15 columns.
    assert_eq!(page_rows, 32);
    assert_eq!(page_cols, 15);
}

#[test]
fn text_lines_up_by_kind_runs_on_and_shows_hashes() {
    use CellAlign::*;
    use CellKind::*;
    assert_eq!(text::across(Text, General), Across::Left);
    assert_eq!(text::across(Number, General), Across::Right);
    assert_eq!(text::across(Logical, General), Across::Center);
    assert_eq!(text::across(Error, General), Across::Center);
    assert_eq!(text::across(Number, Left), Across::Left);
    // Text too wide runs on; a number too wide is #s; neither wrapped nor
    // merged runs on.
    assert_eq!(
        text::fit(Text, General, false, false, 100., 60.),
        Fit::Line {
            across: Across::Left,
            spill: true
        }
    );
    assert_eq!(
        text::fit(Text, General, false, false, 40., 60.),
        Fit::Line {
            across: Across::Left,
            spill: false
        }
    );
    assert_eq!(
        text::fit(Number, General, false, false, 100., 60.),
        Fit::Hashes {
            across: Across::Right
        }
    );
    assert_eq!(
        text::fit(Number, General, true, false, 100., 60.),
        Fit::Hashes {
            across: Across::Right
        },
        "a number never wraps"
    );
    assert_eq!(
        text::fit(Text, General, true, false, 100., 60.),
        Fit::Wrap {
            across: Across::Left
        }
    );
    assert_eq!(
        text::fit(Text, General, false, true, 100., 60.),
        Fit::Line {
            across: Across::Left,
            spill: false
        },
        "a merge keeps its text in"
    );
    assert_eq!(
        text::fit(Logical, General, false, false, 100., 60.),
        Fit::Line {
            across: Across::Center,
            spill: false
        }
    );
    assert_eq!(text::fit(Text, Fill, false, false, 10., 60.), Fit::Repeat);
    assert_eq!(
        text::fit(Text, CenterAcross, false, false, 10., 60.),
        Fit::CenterAcross
    );
    assert_eq!(text::hashes(60., 7.), 8);
    assert_eq!(text::hashes(5., 7.), 0);
    assert_eq!(text::repeats(60., 7.), 8);
    assert_eq!(text::start_x(Across::Right, 0., 64., 2., 20.), 42.);
    assert_eq!(text::start_x(Across::Center, 0., 64., 2., 20.), 22.);
}
