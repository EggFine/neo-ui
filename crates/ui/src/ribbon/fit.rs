// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Which groups a ribbon folds into a button, for the room it has.
//!
//! Each group is measured as it is drawn: open, when it shows its commands,
//! and folded, when it shows one button for them. A group not yet seen open
//! has no open width, and the ribbon folds nothing until every group has
//! one, so that each is measured before it is judged.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::{Pixels, SharedString, px};

/// What a ribbon remembers between frames to lay its groups out.
#[derive(Default)]
pub(super) struct Fit {
    /// The room the groups had on the last frame, and the window's width then.
    pub room: Pixels,
    pub viewport: Pixels,
    /// Each group's width, open and folded, by tab and group.
    pub open: HashMap<(SharedString, SharedString), Pixels>,
    pub folded: HashMap<(SharedString, SharedString), Pixels>,
}

pub(super) type SharedFit = Rc<RefCell<Fit>>;

/// A group's measured widths, as [`fold`] weighs them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Widths {
    pub open: Option<Pixels>,
    pub folded: Pixels,
}

/// For each group, whether it folds, so that the groups fit in `room`.
///
/// Groups fold in `order` (indices into `groups`) until the rest fit, and
/// stay open while any group has never been measured open. Folding every
/// group may still not fit; then they all fold, and the panel scrolls.
pub(super) fn fold(room: Pixels, groups: &[Widths], order: &[usize]) -> Vec<bool> {
    let mut folded = vec![false; groups.len()];
    if room <= px(0.) {
        return folded;
    }
    let Some(mut total) = groups
        .iter()
        .try_fold(px(0.), |sum, group| group.open.map(|open| sum + open))
    else {
        return folded;
    };
    for &ix in order {
        if total <= room {
            break;
        }
        let Some(group) = groups.get(ix) else {
            continue;
        };
        let open = group.open.unwrap_or(group.folded);
        total = total - open + group.folded;
        folded[ix] = true;
    }
    folded
}

/// The order groups fold in: those given an order first, lowest first, then
/// the rest from the last to the first.
pub(super) fn fold_order(orders: &[Option<usize>]) -> Vec<usize> {
    let mut given: Vec<(usize, usize)> = orders
        .iter()
        .enumerate()
        .filter_map(|(ix, order)| order.map(|order| (order, ix)))
        .collect();
    given.sort();
    let mut all: Vec<usize> = given.into_iter().map(|(_, ix)| ix).collect();
    all.extend((0..orders.len()).rev().filter(|ix| orders[*ix].is_none()));
    all
}

/// The room the groups have this frame: last frame's, grown or shrunk by as
/// much as the window was since, so that a resize lays out right at once.
pub(super) fn room_now(fit: &Fit, viewport: Pixels) -> Pixels {
    if fit.room <= px(0.) || fit.viewport <= px(0.) {
        return fit.room;
    }
    (fit.room + (viewport - fit.viewport)).max(px(0.))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn widths(open: f32, folded: f32) -> Widths {
        Widths {
            open: Some(px(open)),
            folded: px(folded),
        }
    }

    #[::core::prelude::v1::test]
    fn nothing_folds_while_everything_fits_or_is_unmeasured() {
        let groups = [widths(100., 40.), widths(200., 40.)];
        assert_eq!(fold(px(300.), &groups, &[1, 0]), [false, false]);
        // Not yet measured: the room is unknown.
        assert_eq!(fold(px(0.), &groups, &[1, 0]), [false, false]);
        // A group never seen open is drawn open first, to be measured.
        let unseen = [
            widths(100., 40.),
            Widths {
                open: None,
                folded: px(40.),
            },
        ];
        assert_eq!(fold(px(50.), &unseen, &[1, 0]), [false, false]);
    }

    #[::core::prelude::v1::test]
    fn groups_fold_in_order_until_the_rest_fit() {
        let groups = [widths(100., 40.), widths(200., 40.), widths(150., 40.)];
        // 450 wide; folding the last (150 → 40) leaves 340.
        assert_eq!(fold(px(340.), &groups, &[2, 1, 0]), [false, false, true]);
        // Then the middle one (200 → 40) leaves 180.
        assert_eq!(fold(px(339.), &groups, &[2, 1, 0]), [false, true, true]);
        // Too narrow for even all of them folded: all fold.
        assert_eq!(fold(px(10.), &groups, &[2, 1, 0]), [true, true, true]);
    }

    #[::core::prelude::v1::test]
    fn the_given_order_comes_first_then_right_to_left() {
        assert_eq!(fold_order(&[None, None, None]), [2, 1, 0]);
        assert_eq!(fold_order(&[Some(1), None, Some(0), None]), [2, 0, 3, 1]);
    }

    #[::core::prelude::v1::test]
    fn the_room_follows_the_window() {
        let fit = Fit {
            room: px(800.),
            viewport: px(1000.),
            ..Fit::default()
        };
        assert_eq!(room_now(&fit, px(700.)), px(500.));
        assert_eq!(room_now(&fit, px(1100.)), px(900.));
        assert_eq!(room_now(&Fit::default(), px(700.)), px(0.));
    }
}
