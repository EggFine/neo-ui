// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The parts of the grid that stand between its logic and its window: the
//! delegate's default Ctrl+arrow walk, the eased wheel, and the scroll bars'
//! view of an `f64` scroll.

use std::collections::BTreeSet;

use gpui_kit::{Bounds, point, px, size};

use super::super::{Direction, GridCell, GridRange};

fn cell(row: u32, col: u32) -> GridCell {
    GridCell::new(row, col)
}

fn range(a: (u32, u32), b: (u32, u32)) -> GridRange {
    GridRange::new(cell(a.0, a.1), cell(b.0, b.1))
}

/// A sheet that leaves Ctrl+arrow to the default walk.
struct Walked {
    filled: BTreeSet<GridCell>,
    used: Option<GridRange>,
}

impl super::super::GridDelegate for Walked {
    fn cell(&self, at: GridCell, _: &gpui_kit::App) -> Option<super::super::CellView> {
        self.filled
            .contains(&at)
            .then(|| super::super::CellView::text("x"))
    }

    fn used_range(&self, _: &gpui_kit::App) -> Option<GridRange> {
        self.used
    }
}

#[gpui_kit::test]
fn the_default_data_edge_walks_the_cells_and_skips_what_is_unused(
    cx: &mut gpui_kit::TestAppContext,
) {
    use super::super::walk_data_edge;
    let filled: BTreeSet<GridCell> = [cell(0, 0), cell(1, 0), cell(2, 0), cell(10, 0), cell(10, 3)]
        .into_iter()
        .collect();
    let sheet = Walked {
        filled,
        used: Some(range((0, 0), (10, 3))),
    };
    cx.update(|cx| {
        let edge = |from: GridCell, dir| walk_data_edge(&sheet, from, dir, cx);
        assert_eq!(
            edge(cell(0, 0), Direction::Down),
            cell(2, 0),
            "the end of the run"
        );
        assert_eq!(
            edge(cell(2, 0), Direction::Down),
            cell(10, 0),
            "the next filled"
        );
        assert_eq!(
            edge(cell(10, 0), Direction::Down),
            cell(u32::MAX, 0),
            "past the used range"
        );
        assert_eq!(edge(cell(10, 0), Direction::Right), cell(10, 3));
        assert_eq!(edge(cell(10, 3), Direction::Left), cell(10, 0));
        assert_eq!(
            edge(cell(5, 2), Direction::Up),
            cell(0, 2),
            "an empty column: its top"
        );
        assert_eq!(
            edge(cell(0, 0), Direction::Up),
            cell(0, 0),
            "at the top already"
        );
        assert_eq!(
            edge(cell(500, 0), Direction::Up),
            cell(10, 0),
            "into the used range"
        );
        assert_eq!(
            edge(cell(4, 20), Direction::Down),
            cell(u32::MAX, 20),
            "a column with nothing"
        );
    });
    // With no used range, the walk stops after its limit.
    let sparse = Walked {
        filled: [cell(9000, 0)].into_iter().collect(),
        used: None,
    };
    cx.update(|cx| {
        let to = walk_data_edge(&sparse, cell(0, 0), Direction::Down, cx);
        assert_eq!(
            to,
            cell(super::super::DATA_EDGE_WALK, 0),
            "a walk of bounded length"
        );
    });
}

#[test]
fn the_wheel_eases_to_where_it_is_going_and_the_reach_grows_past_the_data() {
    use super::super::scroll::{ScrollState, reach};
    use std::time::{Duration, Instant};
    let mut state = ScrollState::default();
    state.max_x = 10_000.;
    state.max_y = 20_000_000.;
    assert!(state.wheel(0., 60., true));
    assert_eq!(state.y, 0., "eased: not there at once");
    let start = Instant::now();
    assert!(state.tick(start));
    let first = state.y;
    assert!(first > 0. && first < 60., "{first}");
    let mut now = start;
    for _ in 0..30 {
        now += Duration::from_millis(16);
        state.tick(now);
    }
    assert_eq!(state.y, 60., "settled exactly");
    assert!(!state.easing);
    // Off: at once; never past the ends.
    assert!(state.wheel(0., -1000., false));
    assert_eq!(state.y, 0.);
    state.jump(0., 30_000_000.);
    assert_eq!(state.y, 20_000_000.);
    // A screen past the data, or past where the view is.
    assert_eq!(reach(20_000_000., 400., 0., 600.), 1200.);
    assert_eq!(reach(20_000_000., 5000., 0., 600.), 5600.);
    assert_eq!(
        reach(20_000_000., 400., 3000., 600.),
        4200.,
        "scrolled on: it grows"
    );
    assert_eq!(
        reach(1000., 400., 0., 600.),
        1000.,
        "no further than the sheet"
    );
}

#[test]
fn the_scroll_bars_see_the_scroll_in_pixels_and_drive_it_back() {
    use super::super::scroll::{GridScrollbar, ScrollState};
    use gpui_kit::base::ScrollbarHandle as _;
    use std::cell::RefCell;
    use std::rc::Rc;
    let mut state = ScrollState::default();
    state.max_x = 1_000_000.;
    state.max_y = 20_970_000.;
    state.reach_x = 1_000_600.;
    state.reach_y = 20_970_600.;
    state.zoom = 0.5;
    state.viewport = Bounds::new(point(px(50.), px(40.)), size(px(600.), px(300.)));
    state.jump(640., 20_000_000.);
    let shared = Rc::new(RefCell::new(state));
    let bars = GridScrollbar(shared.clone());
    assert_eq!(bars.viewport_bounds().size, size(px(600.), px(300.)));
    assert_eq!(
        bars.offset(),
        point(px(-320.), px(-10_000_000.)),
        "zoomed pixels"
    );
    assert_eq!(
        bars.content_size(),
        size(px(500_300.), px(10_485_300.)),
        "how far the bars reach, zoomed"
    );
    // A thumb dragged down: the other way stays exactly where it was.
    bars.start_drag();
    bars.set_offset(point(px(-320.), px(-10_000_500.)));
    let after = shared.borrow().clone();
    assert_eq!(after.x, 640.);
    assert_eq!(after.y, 20_001_000.);
    assert!(after.dragging);
    bars.end_drag();
    assert!(!shared.borrow().dragging);
    // Never past what the bars reach, nor above the top.
    bars.set_offset(point(px(-320.), px(-99_000_000.)));
    assert_eq!(shared.borrow().y, 20_970_000.);
    bars.set_offset(point(px(-320.), px(50.)));
    assert_eq!(shared.borrow().y, 0.);
}
