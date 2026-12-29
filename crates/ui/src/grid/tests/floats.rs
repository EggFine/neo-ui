// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The app's own items over a grid's cells, as a chart or a picture sits
//! over a sheet: where they are drawn, what they are cut off by, who hears
//! the pointer over them, and turning a point into an anchor and back.

use std::cell::RefCell;
use std::rc::Rc;

use gpui_kit::base::{ScrollbarMode, ScrollbarTheme, TestSupportExt as _, Theme};
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, Bounds, ElementId, Entity, InputEvent as _, InteractiveElement, IntoElement,
    Modifiers, MouseButton, MouseMoveEvent, Pixels, Point, Role, ScrollDelta, SharedString, Size,
    StatefulInteractiveElement, Styled, TestAppContext, VisualTestContext, div, point, px, size,
};

use super::super::{AxisSizes, GridAnchor, GridEvent, GridFloat, GridHit, GridSelection};
use super::window::{
    Harness, active, cell, centre, click, click_at, focus, heard, open, read, scroll, selection,
    settle, update, wheel, with_window,
};

/// What a test item heard, and how often it was drawn.
#[derive(Debug, Default)]
struct Heard {
    left: usize,
    right: usize,
    hovered: bool,
    built: usize,
}

type Ears = Rc<RefCell<Heard>>;

/// An item `size` large at `anchor`, a box that tells `ears` what it heard;
/// its element is `<id>-body`, an image to a screen reader.
fn item(id: &'static str, anchor: GridAnchor, size: Size<Pixels>, ears: &Ears) -> GridFloat {
    let ears = ears.clone();
    GridFloat::new(id, anchor, size, move |_, _| body(id, &ears))
}

fn body(id: &'static str, ears: &Ears) -> gpui_kit::AnyElement {
    ears.borrow_mut().built += 1;
    let (left, right, hover) = (ears.clone(), ears.clone(), ears.clone());
    div()
        .id(SharedString::from(format!("{id}-body")))
        .test_support()
        .role(Role::Image)
        .aria_label(format!("图表 {id}"))
        .size_full()
        .bg(gpui_kit::red())
        .on_mouse_down(MouseButton::Left, move |_, _, _| {
            left.borrow_mut().left += 1;
        })
        .on_mouse_down(MouseButton::Right, move |_, _, _| {
            right.borrow_mut().right += 1;
        })
        .on_hover(move |hovered, _, _| hover.borrow_mut().hovered = *hovered)
        .into_any_element()
}

fn ears() -> Ears {
    Rc::new(RefCell::new(Heard::default()))
}

fn set(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    floats: Vec<GridFloat>,
) {
    update(harness, window, cx, |grid, cx| grid.set_floats(floats, cx));
}

fn drawn(harness: &Entity<Harness>, cx: &mut TestAppContext, id: &str) -> Option<Bounds<Pixels>> {
    let id = ElementId::from(SharedString::from(id.to_owned()));
    read(harness, cx, |grid| grid.float_bounds(&id))
}

fn float_at(
    harness: &Entity<Harness>,
    cx: &mut TestAppContext,
    at: Point<Pixels>,
) -> Option<String> {
    read(harness, cx, |grid| {
        grid.float_at(at).map(|id| id.to_string())
    })
}

fn top_left(
    harness: &Entity<Harness>,
    cx: &mut TestAppContext,
    row: u32,
    col: u32,
) -> Point<Pixels> {
    read(harness, cx, |grid| grid.cell_bounds(cell(row, col)))
        .unwrap_or_else(|| panic!("({row}, {col}) is in view"))
        .origin
}

fn near(a: Point<Pixels>, b: Point<Pixels>) -> bool {
    (a.x - b.x).abs() < px(0.01) && (a.y - b.y).abs() < px(0.01)
}

fn down_a_notch(window: AnyWindowHandle, cx: &mut TestAppContext, at: Point<Pixels>) {
    wheel(
        window,
        cx,
        at,
        ScrollDelta::Lines(point(0., -1.)),
        Modifiers::default(),
    );
}

fn shift() -> Modifiers {
    Modifiers {
        shift: true,
        ..Default::default()
    }
}

/// The cells' part of the grid, under the headers, in the window.
fn cells_area(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Bounds<Pixels> {
    read(harness, cx, |grid| grid.geometry.cells_area())
}

#[gpui_kit::test]
async fn an_item_sits_at_its_cell_plus_its_offset_and_follows_widths_hidden_rows_zoom_and_scroll(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    let ears = ears();
    let anchor = GridAnchor::new(cell(2, 1), point(px(5.), px(4.)));
    set(
        &harness,
        window,
        cx,
        vec![item("chart", anchor, size(px(120.), px(60.)), &ears)],
    );
    let b3 = top_left(&harness, cx, 2, 1);
    let bounds = drawn(&harness, cx, "chart").expect("the chart is in view");
    assert!(
        near(bounds.origin, b3 + point(px(5.), px(4.))),
        "{bounds:?}"
    );
    assert_eq!(bounds.size, size(px(120.), px(60.)));
    // The element itself was laid out in that box.
    let painted = with_window(window, cx, |window, _| window.find("chart-body").bounds());
    assert_eq!(painted, bounds);

    // A wider column A moves it right; it keeps its size.
    update(&harness, window, cx, |grid, cx| {
        grid.set_columns(AxisSizes::uniform(1 << 14, 64.).with([(0, 100.)]), cx)
    });
    let moved = drawn(&harness, cx, "chart").expect("in view");
    assert_eq!(moved.left() - bounds.left(), px(36.));
    assert_eq!(moved.top(), bounds.top());
    assert_eq!(moved.size, bounds.size);
    // A hidden row above it moves it up a row.
    update(&harness, window, cx, |grid, cx| {
        grid.set_rows(AxisSizes::uniform(1 << 20, 20.).with([(1, 0.)]), cx)
    });
    let up = drawn(&harness, cx, "chart").expect("in view");
    assert_eq!(bounds.top() - up.top(), px(20.));
    let b3 = top_left(&harness, cx, 2, 1);
    assert!(near(up.origin, b3 + point(px(5.), px(4.))), "{up:?}");
    // At 150% it is half as large again, its offset too.
    update(&harness, window, cx, |grid, cx| grid.set_zoom(1.5, cx));
    let zoomed = drawn(&harness, cx, "chart").expect("in view");
    let b3 = top_left(&harness, cx, 2, 1);
    assert!(
        near(zoomed.origin, b3 + point(px(7.5), px(6.))),
        "{zoomed:?}"
    );
    assert_eq!(zoomed.size, size(px(180.), px(90.)));
    update(&harness, window, cx, |grid, cx| grid.set_zoom(1., cx));
    // The wheel scrolls it with the cells: three rows up a notch.
    let before = drawn(&harness, cx, "chart").expect("in view");
    let d20 = centre(&harness, cx, cell(19, 3));
    down_a_notch(window, cx, d20);
    assert_eq!(scroll(&harness, cx), (0., 60.));
    let after = drawn(&harness, cx, "chart").expect("still partly in view");
    assert_eq!(before.top() - after.top(), px(60.));
    assert_eq!(after.left(), before.left());
    let position = read(&harness, cx, |grid| grid.anchor_position(anchor)).expect("laid out");
    assert!(near(position, after.origin), "{position:?} {after:?}");
}

#[gpui_kit::test]
async fn an_item_from_cell_to_cell_stretches_with_the_lines_between(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let ears = ears();
    let from = GridAnchor::new(cell(1, 1), point(px(10.), px(5.)));
    let to = GridAnchor::new(cell(4, 3), point(px(20.), px(10.)));
    let ears_in = ears.clone();
    set(
        &harness,
        window,
        cx,
        vec![GridFloat::spanning("picture", from, to, move |_, _| {
            body("picture", &ears_in)
        })],
    );
    let bounds = drawn(&harness, cx, "picture").expect("in view");
    let b2 = top_left(&harness, cx, 1, 1);
    let d5 = top_left(&harness, cx, 4, 3);
    assert!(near(bounds.origin, b2 + point(px(10.), px(5.))));
    assert!(near(bounds.bottom_right(), d5 + point(px(20.), px(10.))));
    assert_eq!(bounds.size, size(px(64. * 2. + 10.), px(20. * 3. + 5.)));
    // Column C twice as wide, row 3 hidden: wider by 64, shorter by 20.
    update(&harness, window, cx, |grid, cx| {
        grid.set_columns(AxisSizes::uniform(1 << 14, 64.).with([(2, 128.)]), cx);
        grid.set_rows(AxisSizes::uniform(1 << 20, 20.).with([(2, 0.)]), cx);
    });
    let stretched = drawn(&harness, cx, "picture").expect("in view");
    assert_eq!(stretched.origin, bounds.origin);
    assert_eq!(
        stretched.size,
        size(bounds.size.width + px(64.), bounds.size.height - px(20.))
    );
}

#[gpui_kit::test]
async fn only_items_with_some_of_them_in_view_are_drawn(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let (near_ears, far_ears) = (ears(), ears());
    set(
        &harness,
        window,
        cx,
        vec![
            item(
                "near",
                GridAnchor::at(cell(3, 2)),
                size(px(80.), px(40.)),
                &near_ears,
            ),
            item(
                "far",
                GridAnchor::at(cell(5_000, 2)),
                size(px(80.), px(40.)),
                &far_ears,
            ),
        ],
    );
    assert!(near_ears.borrow().built > 0);
    assert_eq!(far_ears.borrow().built, 0, "row 5,001 is far out of view");
    assert!(drawn(&harness, cx, "far").is_none());
    update(&harness, window, cx, |grid, cx| {
        grid.scroll_to(cell(5_010, 2), cx)
    });
    assert!(far_ears.borrow().built > 0, "scrolled to, it is drawn");
    let far = drawn(&harness, cx, "far").expect("drawn");
    assert!(drawn(&harness, cx, "near").is_none());
    // Taken away, it is nowhere, at once.
    let grid = cx.update(|cx| harness.read(cx).grid.clone());
    cx.update(|cx| grid.update(cx, |grid, cx| grid.set_floats([], cx)));
    assert!(drawn(&harness, cx, "far").is_none());
    assert_eq!(float_at(&harness, cx, far.center()), None);
}

#[gpui_kit::test]
async fn with_frozen_panes_an_item_in_the_part_that_scrolls_is_cut_off_at_the_freeze_line(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    update(&harness, window, cx, |grid, cx| grid.set_frozen(2, 1, cx));
    let (free_ears, frozen_ears) = (ears(), ears());
    set(
        &harness,
        window,
        cx,
        vec![
            item(
                "free",
                GridAnchor::at(cell(3, 2)),
                size(px(100.), px(80.)),
                &free_ears,
            ),
            // In the frozen corner, reaching down past the freeze line.
            item(
                "frozen",
                GridAnchor::new(cell(0, 0), point(px(4.), px(4.))),
                size(px(50.), px(60.)),
                &frozen_ears,
            ),
        ],
    );
    let free = drawn(&harness, cx, "free").expect("in view");
    let frozen = drawn(&harness, cx, "frozen").expect("in view");
    let freeze = top_left(&harness, cx, 2, 1);
    let (freeze_x, freeze_y) = (freeze.x, freeze.y);
    assert!(
        frozen.bottom() > freeze_y,
        "it reaches past the freeze line"
    );
    let below_freeze = point(frozen.left() + px(10.), freeze_y + px(10.));
    assert_eq!(
        float_at(&harness, cx, below_freeze).as_deref(),
        Some("frozen"),
        "drawn whole, over the cells that scroll"
    );
    // Three rows down: the frozen one stays put, the other goes up under
    // the frozen rows.
    let d20 = centre(&harness, cx, cell(19, 3));
    down_a_notch(window, cx, d20);
    assert_eq!(scroll(&harness, cx), (0., 60.));
    assert_eq!(drawn(&harness, cx, "frozen"), Some(frozen));
    let scrolled = drawn(&harness, cx, "free").expect("partly in view");
    assert_eq!(free.top() - scrolled.top(), px(60.));
    assert!(scrolled.top() < freeze_y && scrolled.bottom() > freeze_y);
    let over_frozen_rows = point(scrolled.left() + px(10.), freeze_y - px(5.));
    let under_freeze = point(scrolled.left() + px(10.), freeze_y + px(5.));
    assert_eq!(float_at(&harness, cx, over_frozen_rows), None, "cut off");
    assert_eq!(
        float_at(&harness, cx, under_freeze).as_deref(),
        Some("free")
    );
    // A click on its box above the freeze line is the frozen cell's.
    focus(&harness, window, cx);
    click(window, cx, over_frozen_rows, Modifiers::default());
    assert_eq!(active(&harness, cx), (1, 2), "C2, frozen");
    assert_eq!(free_ears.borrow().left, 0);
    click(window, cx, under_freeze, Modifiers::default());
    assert_eq!(free_ears.borrow().left, 1);
    assert_eq!(active(&harness, cx), (1, 2), "the item's press is its own");
    // Sideways, it goes under the frozen column too.
    wheel(window, cx, d20, ScrollDelta::Lines(point(0., -2.)), shift());
    assert_eq!(scroll(&harness, cx), (128., 60.));
    let across = drawn(&harness, cx, "free").expect("partly in view");
    assert!(across.left() < freeze_x && across.right() > freeze_x);
    let over_frozen_col = point(freeze_x - px(5.), freeze_y + px(5.));
    assert_eq!(float_at(&harness, cx, over_frozen_col), None);
    assert_eq!(drawn(&harness, cx, "frozen"), Some(frozen));
}

#[gpui_kit::test]
async fn an_item_is_under_the_headers_and_the_scroll_bars(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    cx.update(|cx| {
        Theme::global_mut(cx).scrollbar = ScrollbarTheme::new().with_mode(ScrollbarMode::Always);
    });
    let ears = ears();
    set(
        &harness,
        window,
        cx,
        vec![
            item(
                "chart",
                GridAnchor::at(cell(2, 1)),
                size(px(200.), px(100.)),
                &ears,
            ),
            // Out to the grid's right and bottom edges, under both bars.
            item(
                "wide",
                GridAnchor::at(cell(12, 7)),
                size(px(2_000.), px(2_000.)),
                &ears,
            ),
        ],
    );
    focus(&harness, window, cx);
    let cells = cells_area(&harness, cx);
    // Three rows down, its top 20 px goes under the column headers.
    let d20 = centre(&harness, cx, cell(19, 3));
    down_a_notch(window, cx, d20);
    let chart = drawn(&harness, cx, "chart").expect("partly in view");
    assert!(chart.top() < cells.top(), "{chart:?} {cells:?}");
    let on_header = point(chart.left() + px(20.), cells.top() - px(4.));
    assert_eq!(float_at(&harness, cx, on_header), None);
    assert_eq!(
        read(&harness, cx, |grid| grid.hit_test(on_header)),
        Some(GridHit::ColumnHeader(1))
    );
    click(window, cx, on_header, Modifiers::default());
    assert_eq!(ears.borrow().left, 0, "the header takes the press");
    assert_eq!(selection(&harness, cx).last().start, cell(0, 1));
    assert_eq!(selection(&harness, cx).last().end.col, 1, "column B");
    // Two columns across, its left goes under the row headers.
    wheel(window, cx, d20, ScrollDelta::Lines(point(0., -2.)), shift());
    let chart = drawn(&harness, cx, "chart").expect("partly in view");
    assert!(chart.left() < cells.left());
    let on_rows = point(cells.left() - px(4.), chart.top() + px(50.));
    assert!(chart.contains(&on_rows));
    assert_eq!(float_at(&harness, cx, on_rows), None);
    assert!(matches!(
        read(&harness, cx, |grid| grid.hit_test(on_rows)),
        Some(GridHit::RowHeader(_))
    ));
    // The scroll bars, over the item that reaches the edges, take the
    // press.
    let wide = drawn(&harness, cx, "wide").expect("in view");
    let grid_bounds = read(&harness, cx, |grid| grid.geometry.bounds);
    let on_bar = point(grid_bounds.right() - px(3.), wide.top() + px(40.));
    assert!(wide.contains(&on_bar));
    assert_eq!(
        float_at(&harness, cx, on_bar).as_deref(),
        Some("wide"),
        "drawn there, under the bar"
    );
    let before = scroll(&harness, cx);
    click(window, cx, on_bar, Modifiers::default());
    assert_eq!(ears.borrow().left, 0, "the bar takes the press");
    assert_ne!(scroll(&harness, cx), before, "a press on the track scrolls");
}

#[gpui_kit::test]
async fn the_pointer_over_an_item_is_the_items_and_elsewhere_the_grids(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let ears = ears();
    set(
        &harness,
        window,
        cx,
        vec![item(
            "chart",
            GridAnchor::new(cell(2, 2), point(px(10.), px(5.))),
            size(px(150.), px(80.)),
            &ears,
        )],
    );
    focus(&harness, window, cx);
    let chart = drawn(&harness, cx, "chart").expect("in view");
    let inside = chart.center();
    // Over a cell, but the press is the item's: the selection and the focus
    // stay as they were, and nothing is asked.
    click(window, cx, inside, Modifiers::default());
    assert_eq!(ears.borrow().left, 1);
    assert_eq!(selection(&harness, cx), GridSelection::default());
    assert!(heard(&harness, cx).is_empty());
    let grid = cx.update(|cx| harness.read(cx).grid.clone());
    let focused = with_window(window, cx, |window, cx| {
        grid.read(cx).focus.is_focused(window)
    });
    assert!(focused, "the grid keeps the focus");
    // The right button too: no menu from the grid.
    click_at(
        window,
        cx,
        inside,
        Modifiers::default(),
        MouseButton::Right,
        1,
    );
    assert_eq!(ears.borrow().right, 1);
    assert!(heard(&harness, cx).is_empty(), "no menu asked for");
    // Hovering.
    with_window(window, cx, |window, cx| {
        window.dispatch_event(
            MouseMoveEvent {
                position: inside + point(px(3.), px(3.)),
                pressed_button: None,
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
            cx,
        );
    });
    settle(window, cx);
    assert!(ears.borrow().hovered);
    // Just past its right edge the cell under the pointer is selected.
    let beside = point(chart.right() + px(3.), chart.center().y);
    let under = read(&harness, cx, |grid| grid.hit_test(beside));
    let Some(GridHit::Cell(under)) = under else {
        panic!("a cell is beside the chart: {under:?}");
    };
    click(window, cx, beside, Modifiers::default());
    assert_eq!(active(&harness, cx), (under.row, under.col));
    assert_eq!(ears.borrow().left, 1);
    assert!(!ears.borrow().hovered, "the pointer left it");
    // The wheel over it scrolls the grid.
    down_a_notch(window, cx, inside);
    assert_eq!(scroll(&harness, cx), (0., 60.));
    let asked: Vec<GridEvent> = heard(&harness, cx);
    assert!(asked.is_empty(), "{asked:?}");
}

#[gpui_kit::test]
async fn a_point_turns_into_an_anchor_and_back(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    update(&harness, window, cx, |grid, cx| {
        grid.set_columns(
            AxisSizes::uniform(1 << 14, 64.).with([(1, 90.), (3, 0.)]),
            cx,
        );
        grid.set_frozen(2, 1, cx);
        grid.set_zoom(1.5, cx);
    });
    let d20 = centre(&harness, cx, cell(10, 4));
    down_a_notch(window, cx, d20);
    wheel(window, cx, d20, ScrollDelta::Lines(point(0., -1.)), shift());
    assert_eq!(scroll(&harness, cx), (64., 60.));
    let cells = cells_area(&harness, cx);
    // Points in each of the four panes, and on the edges between cells.
    let mut points = Vec::new();
    for dx in [3., 40., 96., 135., 200., 333., 500.] {
        for dy in [2., 15., 29.5, 30., 45., 61., 140., 300.] {
            points.push(cells.origin + point(px(dx), px(dy)));
        }
    }
    for at in points {
        let anchor = read(&harness, cx, |grid| grid.anchor_at(at)).expect("laid out");
        let size = read(&harness, cx, |grid| {
            (
                grid.columns().size(anchor.cell.col),
                grid.rows().size(anchor.cell.row),
            )
        });
        assert!(size.0 > 0. && size.1 > 0., "a hidden line: {anchor:?}");
        assert!(anchor.offset.x >= px(0.) && anchor.offset.x <= px(size.0));
        assert!(anchor.offset.y >= px(0.) && anchor.offset.y <= px(size.1));
        let back = read(&harness, cx, |grid| grid.anchor_position(anchor)).expect("laid out");
        assert!(near(back, at), "{at:?} -> {anchor:?} -> {back:?}");
        // The cell is the one the grid says the point is over.
        let hit = read(&harness, cx, |grid| grid.hit_test(at));
        assert_eq!(hit, Some(GridHit::Cell(anchor.cell)), "{at:?}");
    }
    // And an anchor in view, its offset in its cell, comes back.
    for anchor in [
        GridAnchor::new(cell(0, 0), point(px(10.), px(7.))),
        GridAnchor::new(cell(1, 4), point(px(63.), px(0.))),
        GridAnchor::new(cell(7, 2), point(px(0.5), px(19.5))),
        GridAnchor::new(cell(9, 0), point(px(20.), px(3.))),
    ] {
        let at = read(&harness, cx, |grid| grid.anchor_position(anchor)).expect("laid out");
        let back = read(&harness, cx, |grid| grid.anchor_at(at)).expect("laid out");
        assert_eq!(back.cell, anchor.cell, "{anchor:?} at {at:?}");
        assert!(near(back.offset, anchor.offset), "{anchor:?} -> {back:?}");
    }
    // Past the cells: over the column headers is above the first row; to
    // the left of the frozen column, the first column.
    let above = read(&harness, cx, |grid| {
        grid.anchor_at(cells.origin + point(px(200.), px(-10.)))
    })
    .expect("laid out");
    assert_eq!(above.cell.row, 0);
    assert_eq!(above.offset.y, px(0.));
    let left = read(&harness, cx, |grid| {
        grid.anchor_at(cells.origin + point(px(-10.), px(200.)))
    })
    .expect("laid out");
    assert_eq!((left.cell.col, left.offset.x), (0, px(0.)));
}

#[gpui_kit::test]
async fn without_frozen_columns_a_point_over_the_row_headers_is_a_column_scrolled_off(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    let d20 = centre(&harness, cx, cell(19, 4));
    wheel(window, cx, d20, ScrollDelta::Lines(point(0., -3.)), shift());
    assert_eq!(scroll(&harness, cx).0, 192.);
    let cells = cells_area(&harness, cx);
    let anchor = read(&harness, cx, |grid| {
        grid.anchor_at(cells.origin + point(px(-10.), px(5.)))
    })
    .expect("laid out");
    assert_eq!(
        anchor.cell,
        cell(0, 2),
        "C, just left of D, the first in view"
    );
    assert!(near(anchor.offset, point(px(54.), px(5.))), "{anchor:?}");
}

#[gpui_kit::test]
async fn a_screen_reader_meets_the_items_among_the_grids_children(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx).await;
    let ears = ears();
    set(
        &harness,
        window,
        cx,
        vec![item(
            "chart",
            GridAnchor::at(cell(2, 2)),
            size(px(150.), px(80.)),
            &ears,
        )],
    );
    let mut visual = VisualTestContext::from_window(window, cx);
    visual.simulate_accessibility_activation();
    for _ in 0..3 {
        visual.update(|window, cx| window.draw(cx).clear(cx));
        visual.run_until_parked();
    }
    with_window(window, cx, |window, _| {
        let chart = window.find("chart-body");
        assert_eq!(chart.role(), Some(Role::Image));
        assert_eq!(chart.label(), Some("图表 chart"));
        let grid = window.find("data-grid");
        assert_eq!(grid.role(), Some(Role::Grid));
        assert_eq!(window.find("grid-active-cell").label(), Some("A1, 名称"));
    });
    let tree = visual
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility tree");
    assert!(tree.contains("图表 chart"), "{tree}");
    let cells = tree.matches("\"role\": \"GridCell\"").count();
    assert!(cells > 100, "the cells in view are still said: {cells}");
}

#[gpui_kit::test]
async fn the_field_a_cell_is_edited_in_is_over_an_item(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let ears = ears();
    set(
        &harness,
        window,
        cx,
        vec![item(
            "chart",
            GridAnchor::at(cell(2, 2)),
            size(px(200.), px(60.)),
            &ears,
        )],
    );
    update(&harness, window, cx, |grid, cx| {
        grid.set_selection(GridSelection::cell(cell(2, 2)), cx)
    });
    let grid = cx.update(|cx| harness.read(cx).grid.clone());
    let started = with_window(window, cx, |window, cx| {
        grid.update(cx, |grid, cx| {
            grid.begin_edit(Some("12".into()), window, cx)
        })
    });
    assert!(started);
    settle(window, cx);
    let field = with_window(window, cx, |window, _| window.find("grid-editor").bounds());
    let chart = drawn(&harness, cx, "chart").expect("in view");
    assert!(chart.contains(&field.center()), "{field:?} {chart:?}");
    click(window, cx, field.center(), Modifiers::default());
    assert_eq!(ears.borrow().left, 0, "the field takes the press");
    let editing = cx.update(|cx| grid.read(cx).edit().read(cx).is_editing());
    assert!(editing);
}
