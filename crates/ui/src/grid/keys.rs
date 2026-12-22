// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Where the keys move the selection, as Excel moves it: arrows over hidden
//! lines and out of merges in one step, Ctrl+arrows to the edge of the data,
//! Tab and Enter round a selection of several cells, Home, Ctrl+Home past
//! frozen panes, Ctrl+End, a screen at a time, whole rows and columns.

use gpui_kit::Modifiers;

use super::axis::AxisSizes;
use super::merges::MergeIndex;
use super::selection::GridSelection;
use super::types::{Direction, GridCell, GridRange};

/// What a key asks of the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Command {
    /// An arrow: one cell, out of a merge in one step.
    Move(Direction),
    /// Shift+arrow: the selection a cell further.
    Extend(Direction),
    /// Ctrl+arrow: to the edge of the data.
    Jump(Direction),
    /// Ctrl+Shift+arrow.
    ExtendJump(Direction),
    /// Tab, or Shift+Tab.
    Tab { back: bool },
    /// Enter, or Shift+Enter.
    Enter { back: bool },
    /// Home: the start of the row.
    Home { extend: bool },
    /// Ctrl+Home: the top left, past frozen panes.
    Start { extend: bool },
    /// Ctrl+End: the last used cell.
    End { extend: bool },
    /// Page Up and Page Down; with Alt, a screen left or right.
    Page { dir: Direction, extend: bool },
    /// Ctrl+Space: whole columns.
    Columns,
    /// Shift+Space: whole rows.
    Rows,
    /// Ctrl+A, Ctrl+Shift+Space: everything.
    All,
    /// Shift+F10 or the Menu key.
    Menu,
    /// Delete.
    Clear,
    /// Escape.
    Escape,
    /// F2: edit the active cell, the caret at the end of its text.
    Edit,
    /// Backspace: edit the active cell from nothing.
    ClearEdit,
    /// Alt+Down: open the active cell's button, if it has one.
    Dropdown,
}

/// The command `key` with `modifiers` gives, if it is one the grid takes;
/// `secondary` is the platform's Ctrl (Cmd on macOS).
pub(crate) fn command(key: &str, modifiers: Modifiers, secondary: bool) -> Option<Command> {
    let Modifiers { shift, alt, .. } = modifiers;
    // The other of Ctrl and Cmd than the platform's own is no key of ours.
    let other = if modifiers.platform && modifiers.control {
        true
    } else {
        (modifiers.platform || modifiers.control) && !secondary
    };
    if other {
        return None;
    }
    let arrow = match key {
        "up" => Some(Direction::Up),
        "down" => Some(Direction::Down),
        "left" => Some(Direction::Left),
        "right" => Some(Direction::Right),
        _ => None,
    };
    if let Some(dir) = arrow {
        return match (secondary, shift, alt) {
            (false, false, true) if dir == Direction::Down => Some(Command::Dropdown),
            (_, _, true) => None,
            (true, true, false) => Some(Command::ExtendJump(dir)),
            (true, false, false) => Some(Command::Jump(dir)),
            (false, true, false) => Some(Command::Extend(dir)),
            (false, false, false) => Some(Command::Move(dir)),
        };
    }
    let plain = !secondary && !alt;
    Some(match key {
        "tab" if plain => Command::Tab { back: shift },
        "enter" if plain => Command::Enter { back: shift },
        "home" if !alt => {
            if secondary {
                Command::Start { extend: shift }
            } else {
                Command::Home { extend: shift }
            }
        }
        "end" if secondary && !alt => Command::End { extend: shift },
        // Ctrl+Page Up and Down change sheets: the owner's, not ours.
        "pageup" | "pagedown" if !secondary => {
            let dir = match (key, alt) {
                ("pageup", false) => Direction::Up,
                ("pagedown", false) => Direction::Down,
                ("pageup", true) => Direction::Left,
                _ => Direction::Right,
            };
            Command::Page { dir, extend: shift }
        }
        "space" if !alt && secondary && shift => Command::All,
        "space" if !alt && secondary => Command::Columns,
        "space" if !alt && shift => Command::Rows,
        "a" if secondary && !shift && !alt => Command::All,
        "f10" if shift && plain => Command::Menu,
        "menu" if plain && !shift => Command::Menu,
        "delete" if plain && !shift => Command::Clear,
        "escape" if plain && !shift => Command::Escape,
        "f2" if plain && !shift => Command::Edit,
        "backspace" if plain && !shift => Command::ClearEdit,
        _ => return None,
    })
}

/// What the keys need to know of the grid.
pub(crate) struct Nav<'a> {
    pub(crate) rows: &'a AxisSizes,
    pub(crate) cols: &'a AxisSizes,
    pub(crate) merges: &'a MergeIndex,
    /// Frozen rows and columns.
    pub(crate) frozen: (u32, u32),
    /// How many rows and columns a screen of the scrolled pane shows.
    pub(crate) page: (u32, u32),
    pub(crate) used: Option<GridRange>,
    /// The delegate's `data_edge`.
    pub(crate) edge: &'a dyn Fn(GridCell, Direction) -> GridCell,
}

impl Nav<'_> {
    fn axis(&self, vertical: bool) -> &AxisSizes {
        if vertical { self.rows } else { self.cols }
    }

    /// `at` kept on the sheet and on shown lines, looking back `towards` a
    /// direction first when its own line is hidden.
    pub(crate) fn clamp(&self, at: GridCell, towards_forward: (bool, bool)) -> GridCell {
        let line = |axis: &AxisSizes, ix: u32, forward: bool| {
            let ix = ix.min(axis.count().saturating_sub(1));
            axis.shown_from(ix, forward)
                .or_else(|| axis.shown_from(ix, !forward))
                .unwrap_or(ix)
        };
        GridCell::new(
            line(self.rows, at.row, towards_forward.0),
            line(self.cols, at.col, towards_forward.1),
        )
    }

    /// One shown line on from `at` that way, or `at` at the edge.
    fn step(&self, at: GridCell, dir: Direction) -> GridCell {
        let axis = self.axis(dir.is_vertical());
        let along = if dir.is_vertical() { at.row } else { at.col };
        let next = axis.next_shown(along, dir.is_forward()).unwrap_or(along);
        if dir.is_vertical() {
            GridCell::new(next, at.col)
        } else {
            GridCell::new(at.row, next)
        }
    }

    /// The selection of the cell `at`, or of the merge it is in, active at
    /// the merge's top left.
    pub(crate) fn select(&self, at: GridCell) -> GridSelection {
        match self.merges.at(at) {
            Some(merge) => GridSelection::whole(merge),
            None => GridSelection::cell(at),
        }
    }

    fn last_cell(&self) -> GridCell {
        GridCell::new(
            self.rows.count().saturating_sub(1),
            self.cols.count().saturating_sub(1),
        )
    }

    /// The first shown line at or past the frozen ones.
    fn first_free(&self, vertical: bool) -> u32 {
        let axis = self.axis(vertical);
        let frozen = if vertical {
            self.frozen.0
        } else {
            self.frozen.1
        };
        axis.shown_from(frozen, true)
            .or_else(|| axis.first_shown())
            .unwrap_or(0)
    }

    /// Where Ctrl+arrow lands from `from`: the delegate's edge, kept on the
    /// sheet and off hidden lines.
    fn jump(&self, from: GridCell, dir: Direction) -> GridCell {
        let to = (self.edge)(from, dir);
        let to = if dir.is_vertical() {
            GridCell::new(to.row, from.col)
        } else {
            GridCell::new(from.row, to.col)
        };
        let back = !dir.is_forward();
        self.clamp(to, (back, back))
    }
}

/// The selection after `command`, or `None` if it does not move it.
/// `tab_from` keeps the column a run of Tabs started in, which Enter goes
/// back to.
pub(crate) fn apply(
    selection: &GridSelection,
    command: Command,
    nav: &Nav,
    tab_from: &mut Option<u32>,
) -> Option<GridSelection> {
    if !matches!(command, Command::Tab { .. } | Command::Enter { .. }) {
        *tab_from = None;
    }
    let active = selection.active();
    let lead = selection.lead();
    let merges = nav.merges;
    Some(match command {
        Command::Move(dir) => moved(active, dir, nav),
        Command::Extend(dir) => extended_by_step(selection, dir, nav),
        Command::Jump(dir) => nav.select(nav.jump(active, dir)),
        Command::ExtendJump(dir) => selection.extended(nav.jump(lead, dir), merges),
        Command::Tab { back } => {
            if selection.is_single(merges) {
                if tab_from.is_none() {
                    *tab_from = Some(active.col);
                }
                moved(
                    active,
                    if back {
                        Direction::Left
                    } else {
                        Direction::Right
                    },
                    nav,
                )
            } else {
                cycled(selection, true, !back, nav)
            }
        }
        Command::Enter { back } => {
            if selection.is_single(merges) {
                match tab_from.take() {
                    Some(col) if !back => {
                        let merge = merges.at(active).unwrap_or(GridRange::cell(active));
                        let below = nav.step(GridCell::new(merge.end.row, col), Direction::Down);
                        let below = nav.clamp(below, (false, false));
                        if below.row == merge.end.row {
                            nav.select(active)
                        } else {
                            nav.select(below)
                        }
                    }
                    _ => moved(
                        active,
                        if back { Direction::Up } else { Direction::Down },
                        nav,
                    ),
                }
            } else {
                cycled(selection, false, !back, nav)
            }
        }
        Command::Home { extend } => {
            let col = nav.first_free(false);
            if extend {
                selection.extended(GridCell::new(lead.row, col), merges)
            } else {
                nav.select(GridCell::new(active.row, col))
            }
        }
        Command::Start { extend } => {
            let to = GridCell::new(nav.first_free(true), nav.first_free(false));
            if extend {
                selection.extended(to, merges)
            } else {
                nav.select(to)
            }
        }
        Command::End { extend } => {
            let to = nav.used.map_or(GridCell::default(), |used| used.end);
            let to = nav.clamp(to, (false, false));
            if extend {
                selection.extended(to, merges)
            } else {
                nav.select(to)
            }
        }
        Command::Page { dir, extend } => {
            let from = if extend { lead } else { active };
            let vertical = dir.is_vertical();
            let lines = if vertical { nav.page.0 } else { nav.page.1 }.max(1);
            let axis = nav.axis(vertical);
            let along = if vertical { from.row } else { from.col };
            let to = axis.step_shown(along, lines, dir.is_forward());
            let to = if vertical {
                GridCell::new(to, from.col)
            } else {
                GridCell::new(from.row, to)
            };
            if extend {
                selection.extended(to, merges)
            } else {
                nav.select(to)
            }
        }
        Command::Columns => whole_lines(selection, false, nav),
        Command::Rows => whole_lines(selection, true, nav),
        Command::All => {
            let all = GridRange::new(GridCell::default(), nav.last_cell());
            GridSelection::range(all.start, all.end).with_active(active)
        }
        Command::Menu
        | Command::Clear
        | Command::Escape
        | Command::Edit
        | Command::ClearEdit
        | Command::Dropdown => {
            return None;
        }
    })
}

/// An arrow from the active cell `at`: out of its merge in one step, onto
/// the next shown line, selecting the merge it lands in.
fn moved(at: GridCell, dir: Direction, nav: &Nav) -> GridSelection {
    let merge = nav.merges.at(at).unwrap_or(GridRange::cell(at));
    let from = match dir {
        Direction::Right => GridCell::new(at.row, merge.end.col),
        Direction::Left => GridCell::new(at.row, merge.start.col),
        Direction::Down => GridCell::new(merge.end.row, at.col),
        Direction::Up => GridCell::new(merge.start.row, at.col),
    };
    let to = nav.step(from, dir);
    if to == from {
        nav.select(at)
    } else {
        nav.select(to)
    }
}

/// Shift+arrow: the lead a step on, and more steps while the merges the
/// range swallows leave it as it was.
fn extended_by_step(selection: &GridSelection, dir: Direction, nav: &Nav) -> GridSelection {
    let before = selection.last();
    let mut lead = selection.lead();
    let limit = nav.rows.count().max(nav.cols.count());
    for _ in 0..limit {
        let next = nav.step(lead, dir);
        if next == lead {
            break;
        }
        lead = next;
        let grown = selection.extended(lead, nav.merges);
        if grown.last() != before {
            return grown;
        }
    }
    selection.extended(lead, nav.merges)
}

/// Ctrl+Space (`rows` false) or Shift+Space: each range made whole columns
/// or rows; the active cell stays.
fn whole_lines(selection: &GridSelection, rows: bool, nav: &Nav) -> GridSelection {
    let last = nav.last_cell();
    let whole = |range: GridRange| {
        if rows {
            GridRange::new(
                GridCell::new(range.start.row, 0),
                GridCell::new(range.end.row, last.col),
            )
        } else {
            GridRange::new(
                GridCell::new(0, range.start.col),
                GridCell::new(last.row, range.end.col),
            )
        }
    };
    let (anchor, lead) = (selection.anchor(), selection.lead());
    let (anchor, lead) = if rows {
        let (from, to) = if lead.col < anchor.col {
            (last.col, 0)
        } else {
            (0, last.col)
        };
        (GridCell::new(anchor.row, from), GridCell::new(lead.row, to))
    } else {
        let (from, to) = if lead.row < anchor.row {
            (last.row, 0)
        } else {
            (0, last.row)
        };
        (GridCell::new(from, anchor.col), GridCell::new(to, lead.col))
    };
    let earlier: Vec<GridRange> = selection.ranges()[..selection.ranges().len().saturating_sub(1)]
        .iter()
        .map(|range| whole(*range))
        .collect();
    GridSelection::range(anchor, lead)
        .with_earlier(earlier)
        .with_active(selection.active())
}

/// Tab or Enter in a selection of several cells: the active cell on to the
/// next selected one, along rows (`row_major`) or down columns, from range
/// to range and round again, over hidden lines and the cells merges hide.
fn cycled(selection: &GridSelection, row_major: bool, forward: bool, nav: &Nav) -> GridSelection {
    let ranges = selection.ranges();
    let active = selection.active();
    let Some(mut ix) = ranges.iter().rposition(|range| range.contains(active)) else {
        return selection.clone();
    };
    let mut at = Some(active);
    // Each turn is a cell or a jump to the next range; enough to go round.
    for _ in 0..(1 << 20) {
        let next = at.and_then(|at| next_in(ranges[ix], at, row_major, forward, nav));
        let next = match next {
            Some(next) => next,
            None => {
                ix = if forward {
                    (ix + 1) % ranges.len()
                } else {
                    (ix + ranges.len() - 1) % ranges.len()
                };
                match first_in(ranges[ix], row_major, forward, nav) {
                    Some(first) => first,
                    None => {
                        at = None;
                        continue;
                    }
                }
            }
        };
        at = Some(next);
        if !nav.merges.covers(next) {
            return selection.moved_active(next);
        }
    }
    selection.clone()
}

/// The first shown cell of `range` that way: its top left going forward,
/// its bottom right going back.
fn first_in(range: GridRange, row_major: bool, forward: bool, nav: &Nav) -> Option<GridCell> {
    let _ = row_major;
    let line = |axis: &AxisSizes, from: u32, to: u32| {
        if forward {
            axis.shown_from(from, true).filter(|ix| *ix <= to)
        } else {
            axis.shown_from(to, false).filter(|ix| *ix >= from)
        }
    };
    Some(GridCell::new(
        line(nav.rows, range.start.row, range.end.row)?,
        line(nav.cols, range.start.col, range.end.col)?,
    ))
}

/// The shown cell after `at` in `range`, or `None` past its end.
fn next_in(
    range: GridRange,
    at: GridCell,
    row_major: bool,
    forward: bool,
    nav: &Nav,
) -> Option<GridCell> {
    let (inner, outer) = if row_major {
        (nav.cols, nav.rows)
    } else {
        (nav.rows, nav.cols)
    };
    let (inner_span, outer_span) = if row_major {
        (range.cols(), range.rows())
    } else {
        (range.rows(), range.cols())
    };
    let (inner_at, outer_at) = if row_major {
        (at.col, at.row)
    } else {
        (at.row, at.col)
    };
    let within = |ix: &u32, span: &std::ops::RangeInclusive<u32>| span.contains(ix);
    let make = |inner: u32, outer: u32| {
        if row_major {
            GridCell::new(outer, inner)
        } else {
            GridCell::new(inner, outer)
        }
    };
    if let Some(next) = inner
        .next_shown(inner_at, forward)
        .filter(|ix| within(ix, &inner_span))
    {
        return Some(make(next, outer_at));
    }
    let outer_next = outer
        .next_shown(outer_at, forward)
        .filter(|ix| within(ix, &outer_span))?;
    let restart = if forward {
        inner.shown_from(*inner_span.start(), true)
    } else {
        inner.shown_from(*inner_span.end(), false)
    }
    .filter(|ix| within(ix, &inner_span))?;
    Some(make(restart, outer_next))
}
