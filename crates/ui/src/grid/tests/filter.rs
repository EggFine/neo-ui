// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A filtered table, as Excel shows one: the filter buttons on its header
//! row, pressed with the pointer or Alt+Down, heard by a screen reader, and
//! drawn where each pane puts its cell; the numbers of the rows a filter
//! keeps in the accent.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Context, Entity, Focusable, InputEvent as _,
    IntoElement, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    ParentElement, Pixels, Point, Render, Styled, Subscription, TestAppContext, VisualTestContext,
    Window, WindowBounds, WindowOptions, div, point, px, size,
};
use neo_look::{Look, Motion};

use super::super::frame::Frame;
use super::super::{
    CellDecoration, CellView, DataGrid, GridCell, GridDelegate, GridEvent, GridHit, GridRange,
    GridSelection,
};

pub(super) fn cell(row: u32, col: u32) -> GridCell {
    GridCell::new(row, col)
}

/// A table with a title over it and a header row of filter buttons, the
/// second column's filter on.
pub(super) struct Table {
    pub(super) cells: HashMap<GridCell, CellView>,
}

impl Table {
    fn new() -> Self {
        let mut cells = HashMap::new();
        cells.insert(cell(0, 0), CellView::text("水果"));
        for (col, name) in ["产品", "数量", "价格", "备注"].into_iter().enumerate() {
            let decoration = if col == 1 {
                CellDecoration::Filtered
            } else {
                CellDecoration::Filter
            };
            cells.insert(
                cell(1, col as u32),
                CellView::text(name).decoration(decoration),
            );
        }
        for row in 2..40 {
            cells.insert(cell(row, 0), CellView::text(format!("苹果 {row}")));
            cells.insert(cell(row, 1), CellView::number(format!("{}", row * 3)));
        }
        Self { cells }
    }
}

impl GridDelegate for Table {
    fn cell(&self, at: GridCell, _: &App) -> Option<CellView> {
        self.cells.get(&at).cloned()
    }

    fn used_range(&self, _: &App) -> Option<GridRange> {
        Some(GridRange::new(cell(0, 0), cell(40, 10)))
    }
}

/// The grid in a pane, and what it told.
pub(super) struct Harness {
    pub(super) grid: Entity<DataGrid<Table>>,
    heard: Vec<GridEvent>,
    _subscription: Subscription,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(800.)).h(px(500.)).child(self.grid.clone())
    }
}

pub(super) async fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let made = Rc::new(RefCell::new(None));
    let keep = made.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(820.), px(520.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |window, cx| {
                    let grid = cx.new(|cx| DataGrid::new(Table::new(), window, cx));
                    let harness = cx.new(|cx| Harness {
                        grid: grid.clone(),
                        heard: Vec::new(),
                        _subscription: cx.subscribe(
                            &grid,
                            |this: &mut Harness, _, event: &GridEvent, cx| {
                                this.heard.push(event.clone());
                                cx.notify();
                            },
                        ),
                    });
                    *keep.borrow_mut() = Some(harness.clone());
                    harness
                },
            )
        })
        .await
        .expect("open test window");
    let harness = made.borrow_mut().take().expect("the harness is made");
    cx.update_window(window, |_, window, _| window.activate_window())
        .expect("window is open");
    settle(window, cx);
    let grid = grid(&harness, cx);
    with_window(window, cx, |window, cx| {
        let focus = grid.read(cx).focus_handle(cx);
        window.focus(&focus, cx);
    });
    settle(window, cx);
    (window, harness)
}

pub(super) fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..3 {
        cx.update_window(window, |_, window, cx| window.render_frame(cx))
            .expect("window is open");
        cx.run_until_parked();
    }
}

pub(super) fn with_window<R>(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut Window, &mut App) -> R,
) -> R {
    cx.update_window(window, |_, window, cx| f(window, cx))
        .expect("window is open")
}

pub(super) fn grid(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Entity<DataGrid<Table>> {
    cx.update(|cx| harness.read(cx).grid.clone())
}

pub(super) fn update(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut DataGrid<Table>, &mut Context<DataGrid<Table>>),
) {
    let grid = grid(harness, cx);
    cx.update(|cx| grid.update(cx, f));
    settle(window, cx);
}

pub(super) fn frame(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> Frame {
    let grid = grid(harness, cx);
    with_window(window, cx, |window, cx| {
        let bounds = grid.read(cx).geometry.bounds;
        grid.update(cx, |grid, cx| grid.prepare(bounds, window, cx))
    })
}

fn heard(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<GridEvent> {
    cx.update(|cx| {
        harness.update(cx, |this, _| {
            std::mem::take(&mut this.heard)
                .into_iter()
                .filter(|event| *event != GridEvent::SelectionChanged)
                .collect()
        })
    })
}

fn press(keys: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    for key in keys.split_whitespace() {
        with_window(window, cx, |window, cx| window.press(key, cx));
        settle(window, cx);
    }
}

fn click(window: AnyWindowHandle, cx: &mut TestAppContext, at: Point<Pixels>) {
    with_window(window, cx, |window, cx| {
        window.dispatch_event(
            MouseMoveEvent {
                position: at,
                pressed_button: None,
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: at,
                modifiers: Modifiers::default(),
                click_count: 1,
            }
            .to_platform_input(),
            cx,
        );
    });
    settle(window, cx);
}

fn active(harness: &Entity<Harness>, cx: &mut TestAppContext) -> GridCell {
    let grid = grid(harness, cx);
    cx.update(|cx| grid.read(cx).selection().active())
}

fn bounds_of(harness: &Entity<Harness>, cx: &mut TestAppContext, at: GridCell) -> Bounds<Pixels> {
    let grid = grid(harness, cx);
    cx.update(|cx| grid.read(cx).cell_bounds(at))
        .unwrap_or_else(|| panic!("{at:?} is in view"))
}

/// How large a cell's button is drawn at `zoom`.
fn side_at(window: AnyWindowHandle, cx: &mut TestAppContext, zoom: f32) -> Pixels {
    let rem = with_window(window, cx, |window, _| window.rem_size());
    (neo_look::GRID_BUTTON.to_pixels(rem) * zoom).floor()
}

fn button_of(
    harness: &Entity<Harness>,
    cx: &mut TestAppContext,
    at: GridCell,
) -> Option<Bounds<Pixels>> {
    let grid = grid(harness, cx);
    cx.update(|cx| grid.read(cx).cell_button_bounds(at))
}

#[gpui_kit::test]
async fn the_header_row_draws_a_filter_button_at_each_cells_right_edge(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let drawn = frame(&harness, window, cx);
    let buttons: Vec<_> = drawn.panes.iter().flat_map(|pane| &pane.buttons).collect();
    let mut cells: Vec<GridCell> = buttons.iter().map(|button| button.cell).collect();
    cells.sort();
    assert_eq!(cells, vec![cell(1, 0), cell(1, 1), cell(1, 2), cell(1, 3)]);
    for button in &buttons {
        let at = bounds_of(&harness, cx, button.cell);
        let side = button.bounds.size.width;
        assert_eq!(side, button.bounds.size.height, "a square");
        assert_eq!(
            side,
            side_at(window, cx, 1.),
            "15 px or so at 100%, as Excel's"
        );
        assert_eq!(
            button.bounds.right(),
            at.right() - px(1.),
            "at the right edge"
        );
        assert_eq!(
            button.bounds.bottom(),
            at.bottom() - px(1.),
            "on the bottom"
        );
        assert_eq!(button.filtered, button.cell.col == 1);
    }
    // It grows with the zoom, never past the cell.
    update(&harness, window, cx, |grid, cx| grid.set_zoom(2., cx));
    let at = bounds_of(&harness, cx, cell(1, 0));
    let button = button_of(&harness, cx, cell(1, 0)).expect("drawn");
    assert_eq!(button.size.width, side_at(window, cx, 2.));
    update(&harness, window, cx, |grid, cx| {
        grid.set_rows(super::super::AxisSizes::uniform(1 << 20, 10.), cx)
    });
    let at_small = bounds_of(&harness, cx, cell(1, 0));
    let small = button_of(&harness, cx, cell(1, 0)).expect("drawn");
    assert!(
        small.size.height < at_small.size.height,
        "{small:?} in {at_small:?}"
    );
    assert!(at.size.height > at_small.size.height);
}

#[gpui_kit::test]
async fn a_press_on_the_button_asks_for_its_menu_and_leaves_the_selection(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let button = button_of(&harness, cx, cell(1, 2)).expect("C2's button");
    let grid = grid(&harness, cx);
    assert_eq!(
        cx.update(|cx| grid.read(cx).hit_test(button.center())),
        Some(GridHit::CellButton(cell(1, 2)))
    );
    let beside = point(button.left() - px(8.), button.center().y);
    assert_eq!(
        cx.update(|cx| grid.read(cx).hit_test(beside)),
        Some(GridHit::Cell(cell(1, 2)))
    );
    click(window, cx, button.center());
    assert_eq!(
        heard(&harness, cx),
        vec![GridEvent::CellButtonPressed {
            cell: cell(1, 2),
            bounds: button,
        }]
    );
    assert_eq!(active(&harness, cx), cell(0, 0), "the selection stays");
    let editing = cx.update(|cx| grid.read(cx).edit().read(cx).is_editing());
    assert!(!editing);
    // Beside the button, a click selects the cell as ever.
    click(window, cx, beside);
    assert_eq!(active(&harness, cx), cell(1, 2));
    assert_eq!(heard(&harness, cx), Vec::new());
    // A grid only read keeps its buttons.
    update(&harness, window, cx, |grid, cx| {
        grid.set_read_only(true, cx)
    });
    click(window, cx, button.center());
    assert_eq!(heard(&harness, cx).len(), 1);
}

#[gpui_kit::test]
async fn alt_down_on_a_cell_with_a_button_presses_it_and_elsewhere_does_nothing_new(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    // A1 has no button: Alt+Down leaves the grid alone.
    press("alt-down", window, cx);
    assert_eq!(heard(&harness, cx), Vec::new());
    assert_eq!(active(&harness, cx), cell(0, 0));
    press("down", window, cx);
    assert_eq!(active(&harness, cx), cell(1, 0));
    press("alt-down", window, cx);
    let button = button_of(&harness, cx, cell(1, 0)).expect("A2's button");
    assert_eq!(
        heard(&harness, cx),
        vec![GridEvent::CellButtonPressed {
            cell: cell(1, 0),
            bounds: button,
        }]
    );
    assert_eq!(active(&harness, cx), cell(1, 0), "the cell stays active");
    // Shift or Ctrl with it is no such key.
    press("alt-shift-down", window, cx);
    assert_eq!(heard(&harness, cx), Vec::new());
}

#[gpui_kit::test]
async fn a_screen_reader_hears_that_a_cell_has_a_filter_and_its_key(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    press("down right", window, cx);
    let mut visual = VisualTestContext::from_window(window, cx);
    visual.simulate_accessibility_activation();
    for _ in 0..3 {
        visual.update(|window, cx| window.draw(cx).clear(cx));
        visual.run_until_parked();
    }
    with_window(window, cx, |window, _| {
        let active = window.find("grid-active-cell");
        assert_eq!(
            active.description(),
            Some("Filtered: Alt+Down opens the filter")
        );
    });
    let tree = visual
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility tree");
    assert!(tree.contains("Has a filter: Alt+Down opens it"), "{tree}");
    let _ = harness;
}

#[gpui_kit::test]
async fn a_merge_across_the_freeze_keeps_its_button_at_its_right_edge(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    // B6:D6 across the frozen column A and B, its button at D6's edge.
    update(&harness, window, cx, |grid, cx| {
        grid.delegate_mut().cells.insert(
            cell(5, 1),
            CellView::text("合并").decoration(CellDecoration::Filter),
        );
        grid.set_merges(vec![GridRange::new(cell(5, 1), cell(5, 3))], cx);
        grid.set_frozen(0, 2, cx);
    });
    let merge = bounds_of(&harness, cx, cell(5, 1));
    let button = button_of(&harness, cx, cell(5, 2)).expect("the merge's button");
    assert_eq!(button.right(), merge.right() - px(1.));
    // Scrolled right, the part in the scrolled pane moves with it: the
    // button with the merge's right edge.
    update(&harness, window, cx, |grid, cx| {
        let mut scroll = grid.scroll.borrow_mut();
        scroll.jump(32., 0.);
        drop(scroll);
        cx.notify();
    });
    let moved = button_of(&harness, cx, cell(5, 1)).expect("still drawn");
    assert_eq!(moved.right(), button.right() - px(32.));
    let drawn = frame(&harness, window, cx);
    let parts: Vec<_> = drawn
        .panes
        .iter()
        .flat_map(|pane| &pane.buttons)
        .filter(|button| button.cell == cell(5, 1))
        .collect();
    assert_eq!(parts.len(), 1, "drawn by the pane its right edge is in");
}

#[gpui_kit::test]
async fn the_rows_a_filter_keeps_have_their_numbers_in_the_accent(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    // Rows 3 to 30 are the filter's (row 2 is its header); 5 and 6 it hid.
    update(&harness, window, cx, |grid, cx| {
        grid.set_rows(
            super::super::AxisSizes::uniform(1 << 20, 20.).with([(4, 0.), (5, 0.)]),
            cx,
        );
        grid.set_filtered_rows([20..30, 2..12, 10..21], cx);
    });
    let grid = grid(&harness, cx);
    cx.update(|cx| {
        let grid = grid.read(cx);
        assert_eq!(grid.filtered_rows().len(), 1, "kept sorted and joined");
        assert_eq!(grid.filtered_rows()[0], 2..30);
        assert!(!grid.is_row_filtered(1));
        assert!(grid.is_row_filtered(2) && grid.is_row_filtered(29));
        assert!(!grid.is_row_filtered(30));
    });
    let drawn = frame(&harness, window, cx);
    let ink_of = |row: u32| {
        drawn
            .row_headers
            .iter()
            .find(|label| label.text.text == format!("{}", row + 1))
            .map(|label| label.ink)
    };
    let inks = drawn.inks;
    assert_eq!(ink_of(1), Some(inks.header_text), "the header row is not");
    assert_eq!(ink_of(2), Some(inks.filtered_text));
    assert_eq!(ink_of(3), Some(inks.filtered_text));
    assert_eq!(ink_of(4), None, "hidden by the filter");
    assert_eq!(ink_of(6), Some(inks.filtered_text));
    assert_eq!(ink_of(0), Some(inks.picked_text), "A1's row is picked");
    assert_ne!(inks.filtered_text, inks.header_text);
    // A picked row keeps the accent, readable on the pick.
    update(&harness, window, cx, |grid, cx| {
        grid.set_selection(GridSelection::cell(cell(3, 0)), cx)
    });
    let drawn = frame(&harness, window, cx);
    let picked = drawn
        .row_headers
        .iter()
        .find(|label| label.text.text == "4")
        .expect("row 4's header");
    assert_eq!(picked.picked, 1);
    assert_eq!(picked.ink, drawn.inks.filtered_picked);
    // No filter on: the numbers are as ever.
    update(&harness, window, cx, |grid, cx| {
        grid.set_filtered_rows(std::iter::empty(), cx)
    });
    let drawn = frame(&harness, window, cx);
    assert!(
        drawn
            .row_headers
            .iter()
            .all(|label| label.ink != drawn.inks.filtered_text
                && label.ink != drawn.inks.filtered_picked)
    );
}
