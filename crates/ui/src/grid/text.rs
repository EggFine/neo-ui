// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! How a cell's text sits in it, by Excel's rules (as Kernova's PDF of a
//! sheet draws it): text to the left, numbers to the right, logical values
//! and errors in the middle unless the look says otherwise; text that does
//! not wrap runs on over empty neighbours; a number too wide for its column
//! shows as `#`s; wrapped text wraps; nothing is drawn under 3 px.

use super::types::{CellAlign, CellKind};

/// The least text size drawn, in screen pixels.
pub(crate) const LEAST_TEXT: f32 = 3.;
/// How far text that does not wrap is followed into its neighbours: at most
/// this many columns either way…
pub(crate) const SPILL_COLUMNS: u32 = 256;
/// …and no further than this, logical pixels, when it comes from out of
/// view.
pub(crate) const SPILL_REACH: f64 = 2048.;

/// Where a line of text sits across its cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Across {
    Left,
    Center,
    Right,
}

/// How a cell's text is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fit {
    /// One line, which may run on over empty neighbours when `spill`.
    Line { across: Across, spill: bool },
    /// A number too wide: `#`s across the cell.
    Hashes { across: Across },
    /// Wrapped to the cell's width.
    Wrap { across: Across },
    /// The text repeated to fill the cell.
    Repeat,
    /// In the middle of the cell and its empty neighbours to the right that
    /// also say so.
    CenterAcross,
}

/// Where text of `kind` lines up when its look says `align`.
pub(crate) fn across(kind: CellKind, align: CellAlign) -> Across {
    match align {
        CellAlign::Left | CellAlign::Fill | CellAlign::Justify => Across::Left,
        CellAlign::Center | CellAlign::CenterAcross => Across::Center,
        CellAlign::Right => Across::Right,
        CellAlign::General => match kind {
            CellKind::Text => Across::Left,
            CellKind::Number => Across::Right,
            CellKind::Logical | CellKind::Error => Across::Center,
        },
    }
}

/// How text `width` wide sits in a cell whose room inside its padding is
/// `room`; `merged` when the cell is a merge's, which never runs on.
pub(crate) fn fit(
    kind: CellKind,
    align: CellAlign,
    wrap: bool,
    merged: bool,
    width: f32,
    room: f32,
) -> Fit {
    let across = across(kind, align);
    let wider = width > room + 0.5;
    if kind == CellKind::Number {
        return if wider {
            Fit::Hashes { across }
        } else {
            Fit::Line {
                across,
                spill: false,
            }
        };
    }
    match align {
        CellAlign::Fill => return Fit::Repeat,
        CellAlign::Justify => return Fit::Wrap { across },
        CellAlign::CenterAcross if !merged && !wrap => return Fit::CenterAcross,
        _ => {}
    }
    if wrap {
        return Fit::Wrap { across };
    }
    Fit::Line {
        across,
        spill: wider && !merged && kind == CellKind::Text,
    }
}

/// How many `#`s `hash` wide fill `room`.
pub(crate) fn hashes(room: f32, hash: f32) -> usize {
    if hash <= 0. || room <= 0. {
        return 0;
    }
    (room / hash).floor() as usize
}

/// How many times text `width` wide repeats in `room`, at least once.
pub(crate) fn repeats(room: f32, width: f32) -> usize {
    if width <= 0. {
        return 1;
    }
    ((room / width).floor() as usize).clamp(1, 1024)
}

/// Where text `width` wide starts in a span from `left` to `right` with
/// `pad` inside each side.
pub(crate) fn start_x(across: Across, left: f32, right: f32, pad: f32, width: f32) -> f32 {
    match across {
        Across::Left => left + pad,
        Across::Right => right - pad - width,
        Across::Center => (left + right - width) / 2.,
    }
}
