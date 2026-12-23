// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A grid in a window, driven as a person drives it: keys, clicks, drags,
//! the wheel; what it asks of its delegate; what a screen reader hears.

use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::test::{TestEventExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Context, Entity, InputEvent as _, IntoElement,
    Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, ParentElement, Pixels,
    Point, Render, Role, ScrollDelta, ScrollEvent, ScrollSource, Styled, Subscription,
    TestAppContext, TouchPhase, VisualTestContext, Window, WindowBounds, WindowOptions, div, point,
    px, size,
};
use neo_look::{Look, Motion};

use super::super::frame::{Frame, PaneFrame, Shaped, TextItem};
use super::super::{
    AxisSizes, CellAlign, CellKind, CellLook, CellVAlign, CellView, DataGrid, Direction, GridCell,
    GridDelegate, GridEvent, GridHit, GridRange, GridSelection,
};

pub(super) fn cell(row: u32, col: u32) -> GridCell {
    GridCell::new(row, col)
}

/// A sparse sheet as a workbook keeps one, with indexes by row and column
/// for Ctrl+arrows, and a count of how often a cell is asked for.
pub(super) struct Sheet {
    cells: HashMap<GridCell, CellView>,
    by_col: BTreeMap<u32, BTreeSet<u32>>,
    by_row: BTreeMap<u32, BTreeSet<u32>>,
    asked: Rc<Cell<usize>>,
    cleared: Vec<GridSelection>,
    fitted: Vec<u32>,
}

impl Sheet {
    fn new() -> Self {
        let mut sheet = Self {
            cells: HashMap::new(),
            by_col: BTreeMap::new(),
            by_row: BTreeMap::new(),
            asked: Rc::new(Cell::new(0)),
            cleared: Vec::new(),
            fitted: Vec::new(),
        };
        sheet.put(cell(0, 0), CellView::text("名称"));
        sheet.put(cell(0, 1), CellView::text("数量"));
        for row in 1..=30 {
            sheet.put(cell(row, 0), CellView::text(format!("项目 {row}")));
            sheet.put(cell(row, 1), CellView::number(format!("{}", row * 7)));
        }
        // Down at the far corner, so the used range is the whole sheet.
        sheet.put(cell(1_048_575, 16_383), CellView::text("末尾"));
        sheet.put(
            cell(1_048_570, 16_380),
            CellView::text("一段很长很长的文字，跑到右边"),
        );
        sheet
    }

    fn put(&mut self, at: GridCell, view: CellView) {
        self.cells.insert(at, view);
        self.by_col.entry(at.col).or_default().insert(at.row);
        self.by_row.entry(at.row).or_default().insert(at.col);
    }
}

impl GridDelegate for Sheet {
    fn cell(&self, at: GridCell, _: &App) -> Option<CellView> {
        self.asked.set(self.asked.get() + 1);
        self.cells.get(&at).cloned()
    }

    fn used_range(&self, _: &App) -> Option<GridRange> {
        Some(GridRange::new(cell(0, 0), cell(1_048_575, 16_383)))
    }

    fn data_edge(&self, from: GridCell, dir: Direction, _: &App) -> GridCell {
        let (line, along) = if dir.is_vertical() {
            (self.by_col.get(&from.col), from.row)
        } else {
            (self.by_row.get(&from.row), from.col)
        };
        let filled = |ix: u32| line.is_some_and(|line| line.contains(&ix));
        let make = |ix: u32| {
            if dir.is_vertical() {
                cell(ix, from.col)
            } else {
                cell(from.row, ix)
            }
        };
        let forward = dir.is_forward();
        let step = |ix: u32| {
            if forward {
                ix.checked_add(1)
            } else {
                ix.checked_sub(1)
            }
        };
        let Some(next) = step(along) else {
            return from;
        };
        if filled(along) && filled(next) {
            let mut last = next;
            while let Some(further) = step(last).filter(|ix| filled(*ix)) {
                last = further;
            }
            return make(last);
        }
        let found = line.and_then(|line| {
            if forward {
                line.range(next..).next().copied()
            } else {
                line.range(..=next).next_back().copied()
            }
        });
        make(found.unwrap_or(if forward { u32::MAX } else { 0 }))
    }

    fn clear(
        &mut self,
        selection: &GridSelection,
        _: &mut Window,
        _: &mut Context<DataGrid<Self>>,
    ) {
        self.cleared.push(selection.clone());
    }

    fn fit_column(
        &mut self,
        col: u32,
        _: &mut Window,
        _: &mut Context<DataGrid<Self>>,
    ) -> Option<Pixels> {
        self.fitted.push(col);
        Some(px(120.))
    }
}

/// The grid in a pane, and what it told.
pub(super) struct Harness {
    pub(super) grid: Entity<DataGrid<Sheet>>,
    heard: Vec<GridEvent>,
    _subscription: Subscription,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(800.)).h(px(500.)).child(self.grid.clone())
    }
}

pub(super) async fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    open_with(Motion::Off, cx).await
}

async fn open_with(motion: Motion, cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(motion), cx);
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
                    let grid = cx.new(|cx| {
                        DataGrid::new(Sheet::new(), window, cx).accessibility_label("一月")
                    });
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

pub(super) fn grid(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Entity<DataGrid<Sheet>> {
    cx.update(|cx| harness.read(cx).grid.clone())
}

pub(super) fn read<R>(
    harness: &Entity<Harness>,
    cx: &mut TestAppContext,
    f: impl FnOnce(&DataGrid<Sheet>) -> R,
) -> R {
    let grid = grid(harness, cx);
    cx.update(|cx| f(grid.read(cx)))
}

pub(super) fn update(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut DataGrid<Sheet>, &mut Context<DataGrid<Sheet>>),
) {
    let grid = grid(harness, cx);
    cx.update(|cx| grid.update(cx, f));
    settle(window, cx);
}

pub(super) fn selection(harness: &Entity<Harness>, cx: &mut TestAppContext) -> GridSelection {
    read(harness, cx, |grid| grid.selection().clone())
}

pub(super) fn active(harness: &Entity<Harness>, cx: &mut TestAppContext) -> (u32, u32) {
    let active = selection(harness, cx).active();
    (active.row, active.col)
}

pub(super) fn heard(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<GridEvent> {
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

/// Where `at` was drawn, in the window.
pub(super) fn centre(
    harness: &Entity<Harness>,
    cx: &mut TestAppContext,
    at: GridCell,
) -> Point<Pixels> {
    read(harness, cx, |grid| grid.cell_bounds(at))
        .unwrap_or_else(|| panic!("{at:?} is in view"))
        .center()
}

fn secondary() -> Modifiers {
    Modifiers {
        control: !cfg!(target_os = "macos"),
        platform: cfg!(target_os = "macos"),
        ..Default::default()
    }
}

fn shift() -> Modifiers {
    Modifiers {
        shift: true,
        ..Default::default()
    }
}

/// A press and release of `button` at `at`, `count` clicks in.
pub(super) fn click_at(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    at: Point<Pixels>,
    modifiers: Modifiers,
    button: MouseButton,
    count: usize,
) {
    with_window(window, cx, |window, cx| {
        window.dispatch_event(
            MouseMoveEvent {
                position: at,
                pressed_button: None,
                modifiers,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseDownEvent {
                button,
                position: at,
                modifiers,
                click_count: count,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseUpEvent {
                button,
                position: at,
                modifiers,
                click_count: count,
            }
            .to_platform_input(),
            cx,
        );
        // The keys held for the click are let go of.
        window.change_modifiers(Modifiers::default(), cx);
    });
    settle(window, cx);
}

pub(super) fn click(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    at: Point<Pixels>,
    modifiers: Modifiers,
) {
    click_at(window, cx, at, modifiers, MouseButton::Left, 1);
}

pub(super) fn wheel(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    at: Point<Pixels>,
    delta: ScrollDelta,
    modifiers: Modifiers,
) {
    send_wheel(window, cx, at, delta, modifiers);
    settle(window, cx);
}

/// A turn of the wheel, with no frame drawn after it.
fn send_wheel(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    at: Point<Pixels>,
    delta: ScrollDelta,
    modifiers: Modifiers,
) {
    with_window(window, cx, |window, cx| {
        window.dispatch_event(
            ScrollEvent {
                position: at,
                delta,
                modifiers,
                touch_phase: TouchPhase::Moved,
                source: ScrollSource::Pointer,
            }
            .to_platform_input(),
            cx,
        );
    });
    cx.run_until_parked();
}

/// One frame as the platform gives it: what was asked for on the frame
/// before runs, then the window draws what changed. Returns how many asks
/// for this frame there were.
fn next_frame(window: AnyWindowHandle, cx: &mut TestAppContext) -> usize {
    let asked = with_window(window, cx, |window, cx| {
        let asked = window.simulate_next_frame(cx);
        window.draw(cx).clear(cx);
        asked
    });
    cx.run_until_parked();
    asked
}

/// Draws frames a sixtieth of a second apart until none is asked for, at
/// most a second's worth: how many each asked for.
fn drain_frames(window: AnyWindowHandle, cx: &mut TestAppContext) -> Vec<usize> {
    let mut asks = Vec::new();
    for _ in 0..60 {
        std::thread::sleep(Duration::from_millis(16));
        asks.push(next_frame(window, cx));
        if asks.last() == Some(&0) {
            return asks;
        }
    }
    panic!("frames are still asked for: {asks:?}");
}

pub(super) fn scroll(harness: &Entity<Harness>, cx: &mut TestAppContext) -> (f64, f64) {
    read(harness, cx, |grid| {
        let scroll = grid.scroll.borrow();
        (scroll.x, scroll.y)
    })
}

/// Clicks A1, which gives the grid the focus.
pub(super) fn focus(harness: &Entity<Harness>, window: AnyWindowHandle, cx: &mut TestAppContext) {
    let a1 = centre(harness, cx, cell(0, 0));
    click(window, cx, a1, Modifiers::default());
    heard(harness, cx);
}

#[gpui_kit::test]
async fn a_screen_reader_hears_a_grid_its_counts_the_active_cell_and_the_cells_in_view(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx).await;
    let mut visual = VisualTestContext::from_window(window, cx);
    visual.simulate_accessibility_activation();
    for _ in 0..3 {
        visual.update(|window, cx| window.draw(cx).clear(cx));
        visual.run_until_parked();
    }
    with_window(window, cx, |window, _| {
        let grid = window.find("data-grid");
        assert_eq!(grid.role(), Some(Role::Grid));
        assert_eq!(grid.label(), Some("一月"));
        let active = window.find("grid-active-cell");
        assert_eq!(active.role(), Some(Role::GridCell));
        assert_eq!(active.label(), Some("A1, 名称"));
        assert_eq!(active.selected(), Some(true));
    });
    let tree = visual
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility tree");
    let nodes: Vec<&str> = tree.split("\"aria\"").collect();
    let count = |role: &str| {
        nodes
            .iter()
            .filter(|node| node.contains(&format!("\"role\": \"{role}\"")))
            .count()
    };
    assert!(
        tree.contains("\"row_count\": 1048577"),
        "rows and the header row"
    );
    assert!(tree.contains("\"column_count\": 16385"));
    assert!(
        count("GridCell") > 100,
        "the cells in view: {}",
        count("GridCell")
    );
    assert!(count("ColumnHeader") >= 10 && count("RowHeader") >= 20);
    let has = |role: &str, said: &str| {
        nodes
            .iter()
            .any(|node| node.contains(&format!("\"role\": \"{role}\"")) && node.contains(said))
    };
    assert!(has("GridCell", "\"B2, 7\""), "{tree}");
    assert!(has("ColumnHeader", "\"label\": \"B\""));
    assert!(has("RowHeader", "\"label\": \"3\""));
    // A range selected is said once, politely.
    update(&harness, window, cx, |grid, cx| {
        grid.set_selection(GridSelection::range(cell(1, 1), cell(4, 3)), cx)
    });
    for _ in 0..2 {
        visual.update(|window, cx| window.draw(cx).clear(cx));
        visual.run_until_parked();
    }
    let tree = visual
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility tree");
    assert!(tree.contains("已选择 B2:D5"), "{tree}");
    with_window(window, cx, |window, _| {
        assert_eq!(window.find("grid-active-cell").label(), Some("B2, 7"));
    });
}

#[gpui_kit::test]
async fn the_keys_move_extend_jump_and_ask_for_the_menu(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus(&harness, window, cx);
    press("down right", window, cx);
    assert_eq!(active(&harness, cx), (1, 1));
    press("shift-down shift-down shift-right", window, cx);
    assert_eq!(
        selection(&harness, cx).ranges(),
        &[GridRange::new(cell(1, 1), cell(3, 2))]
    );
    press("tab tab", window, cx);
    assert_eq!(active(&harness, cx), (2, 1), "round the selection");
    press("left secondary-down", window, cx);
    assert_eq!(active(&harness, cx), (30, 0), "to the end of the data");
    press("secondary-down", window, cx);
    assert_eq!(active(&harness, cx), (1_048_575, 0));
    press("secondary-home", window, cx);
    assert_eq!(active(&harness, cx), (0, 0));
    press("secondary-a", window, cx);
    assert_eq!(
        selection(&harness, cx).ranges(),
        &[GridRange::new(cell(0, 0), cell(1_048_575, 16_383))]
    );
    press("down", window, cx);
    heard(&harness, cx);
    press("shift-f10", window, cx);
    let asked = heard(&harness, cx);
    let bounds = read(&harness, cx, |grid| grid.cell_bounds(cell(1, 0))).expect("in view");
    assert_eq!(
        asked,
        [GridEvent::ContextMenu {
            hit: GridHit::Cell(cell(1, 0)),
            position: bounds.bottom_left()
        }]
    );
    // Ctrl+Page Down is the owner's: it goes on up.
    press("secondary-pagedown", window, cx);
    assert_eq!(active(&harness, cx), (1, 0));
    press("pagedown", window, cx);
    let (row, _) = active(&harness, cx);
    assert!(row > 15, "a screen down: {row}");
    assert!(scroll(&harness, cx).1 > 0., "and the view with it");
}

#[gpui_kit::test]
async fn at_the_bottom_right_of_a_million_by_sixteen_thousand_only_cells_in_view_are_asked_for(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    focus(&harness, window, cx);
    press("secondary-end", window, cx);
    assert_eq!(active(&harness, cx), (1_048_575, 16_383));
    let asked = read(&harness, cx, |grid| grid.delegate().asked.clone());
    let grid = grid(&harness, cx);
    // A frame drawn: what the delegate counted is what the grid counted,
    // and the active cell's label for a screen reader.
    asked.set(0);
    with_window(window, cx, |window, cx| window.render_frame(cx));
    let drawn = asked.get();
    let counted = read(&harness, cx, |grid| grid.cells_asked());
    assert!(
        drawn == counted || drawn == counted + 1,
        "{drawn} asked, {counted} counted"
    );
    let (visible, rows) = read(&harness, cx, |grid| {
        let panes = grid.geometry.panes(&grid.rows, &grid.cols);
        let visible: usize = panes
            .iter()
            .map(|pane| {
                (pane.rows.end - pane.rows.start) as usize
                    * (pane.cols.end - pane.cols.start) as usize
            })
            .sum();
        let rows: usize = panes
            .iter()
            .map(|pane| (pane.rows.end - pane.rows.start) as usize)
            .sum();
        (visible, rows)
    });
    // A frame with nothing kept from earlier ones: each row in view may look
    // left past the view for text that runs in, as far as 2048 px (32
    // columns of 64 px, and the one that passes it); nothing runs in from
    // the right of the last column.
    let frame_asks = |clear: bool, window: AnyWindowHandle, cx: &mut TestAppContext| {
        with_window(window, cx, |window, cx| {
            let bounds = grid.read(cx).geometry.bounds;
            grid.update(cx, |grid, cx| {
                if clear {
                    grid.spill_found.borrow_mut().clear();
                }
                grid.prepare(bounds, window, cx).asked
            })
        })
    };
    let one_frame = frame_asks(true, window, cx);
    assert!(
        one_frame <= visible + rows * 33,
        "{one_frame} asked for {visible} cells in view and {rows} rows"
    );
    assert!(one_frame >= visible, "{one_frame} < {visible}");
    // What the looking found is kept: the next frame asks for the cells in
    // view alone.
    let next_frame = frame_asks(false, window, cx);
    assert_eq!(next_frame, visible, "the next frame");
    let last = read(&harness, cx, |grid| {
        grid.cell_bounds(cell(1_048_575, 16_383))
    })
    .expect("the last cell is in view");
    let grid_bounds = read(&harness, cx, |grid| grid.geometry.bounds);
    assert!(last.right() <= grid_bounds.right() + px(0.5));
    assert!(last.bottom() <= grid_bounds.bottom() + px(0.5));
    assert_eq!(last.size.height, px(20.), "exact, 21 million pixels down");
    // The row header is wide enough for seven digits.
    let header = read(&harness, cx, |grid| grid.geometry.header);
    assert!(header.width > px(30.), "{header:?}");
    eprintln!(
        "bottom right: {one_frame} cells asked for {visible} in view, {rows} rows; then {next_frame}; a drawn frame {drawn}"
    );
}

#[gpui_kit::test]
async fn clicks_shift_and_ctrl_clicks_and_drags_select(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let b2 = centre(&harness, cx, cell(1, 1));
    click(window, cx, b2, Modifiers::default());
    assert_eq!(selection(&harness, cx), GridSelection::cell(cell(1, 1)));
    let d5 = centre(&harness, cx, cell(4, 3));
    click(window, cx, d5, shift());
    assert_eq!(
        selection(&harness, cx).ranges(),
        &[GridRange::new(cell(1, 1), cell(4, 3))]
    );
    assert_eq!(active(&harness, cx), (1, 1), "the active cell stays");
    let f1 = centre(&harness, cx, cell(0, 5));
    click(window, cx, f1, secondary());
    let picked = selection(&harness, cx);
    assert_eq!(picked.ranges().len(), 2, "Ctrl adds a range");
    assert_eq!(picked.active(), cell(0, 5));
    // A drag from A10 to C12.
    let from = centre(&harness, cx, cell(9, 0));
    let to = centre(&harness, cx, cell(11, 2));
    with_window(window, cx, |window, cx| window.drag(from, to, cx));
    settle(window, cx);
    assert_eq!(
        selection(&harness, cx).ranges(),
        &[GridRange::new(cell(9, 0), cell(11, 2))]
    );
    // A merge is selected whole by a click on any of it.
    update(&harness, window, cx, |grid, cx| {
        grid.set_merges(vec![GridRange::new(cell(2, 4), cell(3, 6))], cx)
    });
    let inside = centre(&harness, cx, cell(3, 5));
    click(window, cx, inside, Modifiers::default());
    assert_eq!(
        selection(&harness, cx).ranges(),
        &[GridRange::new(cell(2, 4), cell(3, 6))]
    );
    assert_eq!(active(&harness, cx), (2, 4));
    // A right click outside the selection selects first; inside, keeps it.
    heard(&harness, cx);
    let h1 = centre(&harness, cx, cell(0, 7));
    click_at(window, cx, h1, Modifiers::default(), MouseButton::Right, 1);
    assert_eq!(active(&harness, cx), (0, 7));
    assert!(matches!(
        heard(&harness, cx).as_slice(),
        [GridEvent::ContextMenu {
            hit: GridHit::Cell(GridCell { row: 0, col: 7 }),
            ..
        }]
    ));
}

#[gpui_kit::test]
async fn the_headers_and_the_corner_select_whole_lines(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let (b2, geometry) = (
        centre(&harness, cx, cell(1, 1)),
        read(&harness, cx, |grid| grid.geometry.clone()),
    );
    let header = geometry.header;
    let column_c = point(
        centre(&harness, cx, cell(0, 2)).x,
        geometry.bounds.top() + header.height / 2.,
    );
    click(window, cx, column_c, Modifiers::default());
    assert_eq!(
        selection(&harness, cx).ranges(),
        &[GridRange::new(cell(0, 2), cell(1_048_575, 2))]
    );
    let column_e = point(centre(&harness, cx, cell(0, 4)).x, column_c.y);
    click(window, cx, column_e, shift());
    assert_eq!(
        selection(&harness, cx).ranges(),
        &[GridRange::new(cell(0, 2), cell(1_048_575, 4))]
    );
    let row_4 = point(
        geometry.bounds.left() + header.width / 2.,
        centre(&harness, cx, cell(3, 0)).y,
    );
    click(window, cx, row_4, Modifiers::default());
    assert_eq!(
        selection(&harness, cx).ranges(),
        &[GridRange::new(cell(3, 0), cell(3, 16_383))]
    );
    let row_7 = point(row_4.x, centre(&harness, cx, cell(6, 0)).y);
    click(window, cx, row_7, secondary());
    assert_eq!(selection(&harness, cx).ranges().len(), 2);
    // A drag down the row headers takes whole rows.
    let row_2 = point(row_4.x, b2.y);
    let row_5 = point(row_4.x, centre(&harness, cx, cell(4, 0)).y);
    with_window(window, cx, |window, cx| window.drag(row_2, row_5, cx));
    settle(window, cx);
    assert_eq!(
        selection(&harness, cx).ranges(),
        &[GridRange::new(cell(1, 0), cell(4, 16_383))]
    );
    let corner = geometry.bounds.origin + point(header.width / 2., header.height / 2.);
    click(window, cx, corner, Modifiers::default());
    assert_eq!(
        selection(&harness, cx).ranges(),
        &[GridRange::new(cell(0, 0), cell(1_048_575, 16_383))]
    );
}

#[gpui_kit::test]
async fn a_header_edge_dragged_resizes_and_a_double_click_fits(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let geometry = read(&harness, cx, |grid| grid.geometry.clone());
    let b = read(&harness, cx, |grid| grid.cell_bounds(cell(0, 1))).expect("B1 in view");
    let edge = point(
        b.right() - px(1.),
        geometry.bounds.top() + geometry.header.height / 2.,
    );
    with_window(window, cx, |window, cx| {
        window.pointer_move(edge, None, cx);
        window.pointer_down(edge, MouseButton::Left, cx);
        window.pointer_move(edge + point(px(30.), px(0.)), Some(MouseButton::Left), cx);
        window.pointer_up(edge + point(px(30.), px(0.)), MouseButton::Left, cx);
    });
    settle(window, cx);
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::ColumnsResized {
            cols: vec![1],
            size: px(94.)
        }]
    );
    assert_eq!(
        selection(&harness, cx),
        GridSelection::cell(cell(0, 0)),
        "no selection change"
    );
    // Whole columns selected resize together.
    update(&harness, window, cx, |grid, cx| {
        grid.set_selection(GridSelection::range(cell(0, 1), cell(1_048_575, 3)), cx)
    });
    with_window(window, cx, |window, cx| {
        window.pointer_move(edge, None, cx);
        window.pointer_down(edge, MouseButton::Left, cx);
        window.pointer_move(edge - point(px(100.), px(0.)), Some(MouseButton::Left), cx);
        window.pointer_up(edge - point(px(100.), px(0.)), MouseButton::Left, cx);
    });
    settle(window, cx);
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::ColumnsResized {
            cols: vec![1, 2, 3],
            size: px(0.)
        }],
        "dragged past its start: hidden"
    );
    // A double click asks the delegate for the width, and tells it.
    click_at(window, cx, edge, Modifiers::default(), MouseButton::Left, 2);
    assert_eq!(
        read(&harness, cx, |grid| grid.delegate().fitted.clone()),
        [1]
    );
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::ColumnsResized {
            cols: vec![1, 2, 3],
            size: px(120.)
        }]
    );
    // A row's bottom edge, in its header.
    let row_2 = read(&harness, cx, |grid| grid.cell_bounds(cell(1, 0))).expect("row 2 in view");
    let bottom = point(
        geometry.bounds.left() + geometry.header.width / 2.,
        row_2.bottom() - px(1.),
    );
    with_window(window, cx, |window, cx| {
        window.pointer_move(bottom, None, cx);
        window.pointer_down(bottom, MouseButton::Left, cx);
        window.pointer_move(bottom + point(px(0.), px(10.)), Some(MouseButton::Left), cx);
        window.pointer_up(bottom + point(px(0.), px(10.)), MouseButton::Left, cx);
    });
    settle(window, cx);
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::RowsResized {
            rows: vec![1],
            size: px(30.)
        }]
    );
    // Read only: the edges do nothing.
    update(&harness, window, cx, |grid, cx| {
        grid.set_read_only(true, cx)
    });
    with_window(window, cx, |window, cx| {
        window.pointer_down(edge, MouseButton::Left, cx);
        window.pointer_move(edge + point(px(30.), px(0.)), Some(MouseButton::Left), cx);
        window.pointer_up(edge + point(px(30.), px(0.)), MouseButton::Left, cx);
    });
    settle(window, cx);
    assert!(heard(&harness, cx).is_empty());
}

#[gpui_kit::test]
async fn the_wheel_scrolls_both_ways_and_ctrl_wheel_asks_to_zoom(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let b2 = centre(&harness, cx, cell(1, 1));
    wheel(
        window,
        cx,
        b2,
        ScrollDelta::Lines(point(0., -2.)),
        Modifiers::default(),
    );
    assert_eq!(
        scroll(&harness, cx),
        (0., 120.),
        "two notches, three rows each"
    );
    wheel(window, cx, b2, ScrollDelta::Lines(point(0., -1.)), shift());
    assert_eq!(scroll(&harness, cx), (64., 120.), "Shift: sideways");
    wheel(
        window,
        cx,
        b2,
        ScrollDelta::Pixels(point(px(0.), px(-25.))),
        Modifiers::default(),
    );
    assert_eq!(
        scroll(&harness, cx),
        (64., 145.),
        "a touchpad's pixels as they come"
    );
    wheel(
        window,
        cx,
        b2,
        ScrollDelta::Lines(point(0., 100.)),
        Modifiers::default(),
    );
    assert_eq!(scroll(&harness, cx), (64., 0.), "not above the top");
    heard(&harness, cx);
    wheel(
        window,
        cx,
        b2,
        ScrollDelta::Lines(point(0., 1.)),
        secondary(),
    );
    wheel(
        window,
        cx,
        b2,
        ScrollDelta::Lines(point(0., -2.)),
        secondary(),
    );
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::ZoomBy(1.), GridEvent::ZoomBy(-2.)]
    );
    assert_eq!(
        scroll(&harness, cx),
        (64., 0.),
        "Ctrl+wheel does not scroll"
    );
    // At half the zoom, the same notch moves the same rows.
    update(&harness, window, cx, |grid, cx| grid.set_zoom(0.5, cx));
    wheel(
        window,
        cx,
        b2,
        ScrollDelta::Lines(point(0., -1.)),
        Modifiers::default(),
    );
    assert_eq!(scroll(&harness, cx), (64., 60.));
    // The scroll bars reach past what is in use and a screen on.
    let reach = read(&harness, cx, |grid| grid.scroll.borrow().reach_y);
    assert!(reach > 60., "{reach}");
}

#[gpui_kit::test]
async fn with_motion_on_a_wheel_notch_eases_down_over_frames_and_then_stops(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open_with(Motion::Full, cx).await;
    assert_eq!(cx.update(|cx| neo_look::motion(cx)), Motion::Full);
    let b2 = centre(&harness, cx, cell(1, 1));
    // A mouse's wheel: two notches down, given as lines.
    send_wheel(
        window,
        cx,
        b2,
        ScrollDelta::Lines(point(0., -2.)),
        Modifiers::default(),
    );
    // The frame drawn for the turn: the first step of the way.
    let (_, first) = scroll(&harness, cx);
    assert!(first > 0. && first < 60., "eased, not a jump: {first}");
    let mut tops = vec![first];
    let mut asks = Vec::new();
    for _ in 0..120 {
        std::thread::sleep(Duration::from_millis(16));
        asks.push(next_frame(window, cx));
        let (x, y) = scroll(&harness, cx);
        assert_eq!(x, 0.);
        tops.push(y);
        if y >= 120. {
            break;
        }
    }
    assert_eq!(
        tops.last(),
        Some(&120.),
        "two notches, three rows each: {tops:?}"
    );
    assert!(
        tops.len() >= 3,
        "over several frames, not in one jump: {tops:?}"
    );
    assert!(
        tops.windows(2).all(|pair| pair[0] < pair[1]),
        "down and down: {tops:?}"
    );
    // Each frame while it eased asked for the one after it, and the frame
    // that got there asked for none: what still asks is the scroll bar
    // coming into sight, and that ends too.
    assert!(asks.iter().all(|asked| *asked > 0), "{asks:?}");
    assert!(!read(&harness, cx, |grid| grid.scroll.borrow().easing));
    let settled = drain_frames(window, cx);
    assert!(
        settled[0] < asks[asks.len() - 1],
        "{asks:?} then {settled:?}"
    );
    assert_eq!(scroll(&harness, cx), (0., 120.));
}

#[gpui_kit::test]
async fn with_motion_on_a_touchpad_still_scrolls_as_the_fingers_move(cx: &mut TestAppContext) {
    let (window, harness) = open_with(Motion::Full, cx).await;
    let b2 = centre(&harness, cx, cell(1, 1));
    send_wheel(
        window,
        cx,
        b2,
        ScrollDelta::Pixels(point(px(0.), px(-25.))),
        Modifiers::default(),
    );
    assert_eq!(scroll(&harness, cx), (0., 25.), "at once, not eased");
    assert!(!read(&harness, cx, |grid| grid.scroll.borrow().easing));
    drain_frames(window, cx);
    assert_eq!(scroll(&harness, cx), (0., 25.));
}

#[gpui_kit::test]
async fn a_drag_past_the_edge_scrolls_on_both_ways(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let b2 = centre(&harness, cx, cell(1, 1));
    let bounds = read(&harness, cx, |grid| grid.geometry.bounds);
    let past = point(bounds.right() + px(40.), bounds.bottom() + px(40.));
    with_window(window, cx, |window, cx| {
        window.pointer_move(b2, None, cx);
        window.pointer_down(b2, MouseButton::Left, cx);
        window.pointer_move(past, Some(MouseButton::Left), cx);
    });
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.run_until_parked();
    }
    settle(window, cx);
    let (x, y) = scroll(&harness, cx);
    assert!(x > 0. && y > 0., "scrolled on both ways: {x}, {y}");
    let picked = selection(&harness, cx);
    let range = picked.ranges()[0];
    assert_eq!(range.start, cell(1, 1));
    assert!(range.end.row > 25 && range.end.col > 12, "{range:?}");
    with_window(window, cx, |window, cx| {
        window.pointer_up(past, MouseButton::Left, cx)
    });
    settle(window, cx);
    let stopped = scroll(&harness, cx);
    cx.executor().advance_clock(Duration::from_millis(200));
    cx.run_until_parked();
    assert_eq!(scroll(&harness, cx), stopped, "the release stops it");
}

#[gpui_kit::test]
async fn frozen_panes_stay_put_and_ctrl_home_goes_past_them(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    update(&harness, window, cx, |grid, cx| grid.set_frozen(1, 1, cx));
    focus(&harness, window, cx);
    let a1 = read(&harness, cx, |grid| grid.cell_bounds(cell(0, 0))).expect("A1");
    press("secondary-down", window, cx);
    press("pagedown pagedown", window, cx);
    let (row, _) = active(&harness, cx);
    assert!(row > 40);
    assert_eq!(
        read(&harness, cx, |grid| grid.cell_bounds(cell(0, 0))),
        Some(a1),
        "the frozen corner stays"
    );
    assert!(
        read(&harness, cx, |grid| grid.cell_bounds(cell(2, 1))).is_none(),
        "row 3 scrolled away"
    );
    press("secondary-home", window, cx);
    assert_eq!(active(&harness, cx), (1, 1), "B2, past the freeze");
    assert_eq!(scroll(&harness, cx), (0., 0.));
    // Clicks in the frozen panes find their cells.
    let a1_centre = centre(&harness, cx, cell(0, 0));
    click(window, cx, a1_centre, Modifiers::default());
    assert_eq!(active(&harness, cx), (0, 0));
}

#[gpui_kit::test]
async fn delete_asks_the_delegate_to_clear_unless_only_read(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus(&harness, window, cx);
    press("shift-down delete", window, cx);
    assert_eq!(read(&harness, cx, |grid| grid.delegate().cleared.len()), 1);
    update(&harness, window, cx, |grid, cx| {
        grid.set_read_only(true, cx)
    });
    press("delete", window, cx);
    assert_eq!(read(&harness, cx, |grid| grid.delegate().cleared.len()), 1);
    // Escape lets go of the copied range.
    update(&harness, window, cx, |grid, cx| {
        grid.set_copy_marquee(Some(GridRange::new(cell(0, 0), cell(2, 2))), cx)
    });
    press("escape", window, cx);
    assert_eq!(read(&harness, cx, |grid| grid.copy_marquee()), None);
}

#[gpui_kit::test]
async fn a_view_state_brings_back_the_selection_and_the_scroll(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus(&harness, window, cx);
    press("secondary-down secondary-right secondary-right", window, cx);
    let state = read(&harness, cx, |grid| grid.view_state());
    let at = scroll(&harness, cx);
    assert!(at.0 > 0. && at.1 > 0.);
    press("secondary-home", window, cx);
    assert_eq!(scroll(&harness, cx), (0., 0.));
    update(&harness, window, cx, |grid, cx| {
        grid.restore(state.clone(), cx)
    });
    assert_eq!(scroll(&harness, cx), at);
    assert_eq!(selection(&harness, cx), *state.selection());
}

#[gpui_kit::test]
async fn text_runs_on_over_empty_neighbours_and_wide_numbers_show_hashes(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    update(&harness, window, cx, |grid, cx| {
        let sheet = grid.delegate_mut();
        sheet.put(cell(40, 2), CellView::text("一段会跑到右边去的很长的文字"));
        sheet.put(cell(40, 3), CellView::text("挡住"));
        sheet.put(cell(41, 2), CellView::number("123456789012345"));
        let wrap = Arc::new(CellLook {
            wrap: true,
            ..CellLook::default()
        });
        sheet.put(
            cell(42, 2),
            CellView::text("一段换行的很长的文字").look(wrap),
        );
        sheet.put(cell(43, 2), CellView::text("TRUE").kind(CellKind::Logical));
        grid.set_selection(GridSelection::cell(cell(43, 2)), cx);
    });
    let grid = grid(&harness, cx);
    let frame = with_window(window, cx, |window, cx| {
        let bounds = grid.read(cx).geometry.bounds;
        grid.update(cx, |grid, cx| grid.prepare(bounds, window, cx))
    });
    let c41 = read(&harness, cx, |grid| grid.cell_bounds(cell(40, 2))).expect("C41");
    let d41 = read(&harness, cx, |grid| grid.cell_bounds(cell(40, 3))).expect("D41");
    let texts: Vec<_> = frame
        .panes
        .iter()
        .flat_map(|pane| pane.texts.iter())
        .collect();
    let line = |text: &str| {
        texts
            .iter()
            .find(|item| match &item.shaped {
                super::super::frame::Shaped::Line(line) => line.text.as_ref() == text,
                _ => false,
            })
            .unwrap_or_else(|| panic!("{text} is laid out"))
    };
    let long = line("一段会跑到右边去的很长的文字");
    assert_eq!(long.clip.left(), c41.left());
    assert_eq!(long.clip.right(), d41.left(), "up to the next filled cell");
    let hashes = texts
        .iter()
        .find_map(|item| match &item.shaped {
            super::super::frame::Shaped::Line(line) if line.text.starts_with('#') => {
                Some(line.text.clone())
            }
            _ => None,
        })
        .expect("the number shows as #s");
    assert!(hashes.chars().all(|ch| ch == '#'));
    let truth = line("TRUE");
    let d44 = read(&harness, cx, |grid| grid.cell_bounds(cell(43, 2))).expect("C44");
    assert!(
        truth.origin.x > d44.left() + px(2.),
        "a logical value is centred"
    );
    assert!(
        texts
            .iter()
            .any(|item| matches!(item.shaped, super::super::frame::Shaped::Wrapped(..))),
        "wrapped text wraps"
    );
    // Below 3 px, nothing is drawn.
    update(&harness, window, cx, |grid, cx| grid.set_zoom(0.1, cx));
    let frame = with_window(window, cx, |window, cx| {
        let bounds = grid.read(cx).geometry.bounds;
        grid.update(cx, |grid, cx| grid.prepare(bounds, window, cx))
    });
    assert!(frame.panes.iter().all(|pane| pane.texts.is_empty()));
}

#[gpui_kit::test]
async fn rows_and_columns_pushed_again_keep_the_selection_on_the_sheet(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    update(&harness, window, cx, |grid, cx| {
        grid.set_selection(GridSelection::cell(cell(500, 300)), cx);
        grid.set_rows(AxisSizes::uniform(100, 20.), cx);
        grid.set_columns(AxisSizes::uniform(50, 64.).with([(3, 0.)]), cx);
    });
    assert_eq!(active(&harness, cx), (99, 49));
    // A hidden column is passed over by the keys and drawn by nobody.
    update(&harness, window, cx, |grid, cx| {
        grid.set_selection(GridSelection::cell(cell(0, 0)), cx)
    });
    focus(&harness, window, cx);
    press("right right right", window, cx);
    assert_eq!(active(&harness, cx), (0, 4));
    assert!(
        read(&harness, cx, |grid| grid.cell_bounds(cell(0, 3)))
            .is_none_or(|bounds| bounds.size.width == px(0.))
    );
}

#[gpui_kit::test]
async fn how_long_a_full_view_takes_to_draw(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let look = Arc::new(CellLook {
        bold: true,
        fill: Some(gpui_kit::rgb(0xfff2cc).into()),
        borders: super::super::CellBorders {
            bottom: Some(super::super::BorderStroke::new(
                super::super::BorderStyle::Thin,
            )),
            ..Default::default()
        },
        ..CellLook::default()
    });
    update(&harness, window, cx, |grid, _| {
        let sheet = grid.delegate_mut();
        for row in 0..400 {
            for col in 0..120 {
                let view = if (row + col) % 3 == 0 {
                    CellView::number(format!("{}", row * col))
                } else {
                    CellView::text(format!("R{row}C{col}"))
                };
                let view = if (row * col) % 7 == 0 {
                    view.look(look.clone())
                } else {
                    view
                };
                sheet.put(cell(row, col), view);
            }
        }
    });
    let grid = grid(&harness, cx);
    for zoom in [1., 0.25] {
        update(&harness, window, cx, |grid, cx| grid.set_zoom(zoom, cx));
        let frames = 10;
        let started = std::time::Instant::now();
        let mut asked = 0;
        for _ in 0..frames {
            asked = with_window(window, cx, |window, cx| {
                let bounds = grid.read(cx).geometry.bounds;
                grid.update(cx, |grid, cx| grid.prepare(bounds, window, cx).asked)
            });
        }
        let prepared = started.elapsed() / frames;
        let started = std::time::Instant::now();
        for _ in 0..frames {
            with_window(window, cx, |window, cx| window.render_frame(cx));
        }
        let drawn = started.elapsed() / frames;
        eprintln!(
            "zoom {zoom}: {asked} cells; frame worked out in {prepared:?}, the window drawn in {drawn:?} (test platform)"
        );
    }
}

/// A drag with the left button from `from`, `by` on.
fn drag_by(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    from: Point<Pixels>,
    by: Point<Pixels>,
) {
    with_window(window, cx, |window, cx| {
        window.pointer_move(from, None, cx);
        window.pointer_down(from, MouseButton::Left, cx);
        window.pointer_move(from + by, Some(MouseButton::Left), cx);
        window.pointer_up(from + by, MouseButton::Left, cx);
    });
    settle(window, cx);
}

/// The frame the grid draws now.
fn frame(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> super::super::frame::Frame {
    let grid = grid(harness, cx);
    with_window(window, cx, |window, cx| {
        let bounds = grid.read(cx).geometry.bounds;
        grid.update(cx, |grid, cx| grid.prepare(bounds, window, cx))
    })
}

/// Whether a grip of `frame` takes the pointer at `at`.
fn grabs(frame: &super::super::frame::Frame, at: Point<Pixels>) -> bool {
    frame.grips.iter().any(|(bounds, _)| bounds.contains(&at))
}

#[gpui_kit::test]
async fn a_hidden_column_shows_a_double_line_and_opens_from_just_past_it(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    update(&harness, window, cx, |grid, cx| {
        grid.set_columns(AxisSizes::uniform(1 << 14, 64.).with([(2, 0.)]), cx)
    });
    let geometry = read(&harness, cx, |grid| grid.geometry.clone());
    let b = read(&harness, cx, |grid| grid.cell_bounds(cell(0, 1))).expect("B1 in view");
    let d = read(&harness, cx, |grid| grid.cell_bounds(cell(0, 3))).expect("D1 in view");
    let boundary = b.right();
    assert_eq!(d.left(), boundary, "C takes no room");
    // One mark, where C sits between B and D; none for the rows.
    let drawn = frame(&harness, window, cx);
    assert_eq!(drawn.col_marks, [boundary]);
    assert!(drawn.row_marks.is_empty());
    let y = geometry.bounds.top() + geometry.header.height / 2.;
    let (near, far) = (point(boundary - px(2.), y), point(boundary + px(2.), y));
    assert!(
        grabs(&drawn, near) && grabs(&drawn, far),
        "the resize cursor shows"
    );
    // Just past the line, a drag opens C; just before it, it resizes B.
    drag_by(window, cx, far, point(px(30.), px(0.)));
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::ColumnsResized {
            cols: vec![2],
            size: px(30.)
        }]
    );
    drag_by(window, cx, near, point(px(30.), px(0.)));
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::ColumnsResized {
            cols: vec![1],
            size: px(94.)
        }]
    );
    assert_eq!(
        selection(&harness, cx),
        GridSelection::cell(cell(0, 0)),
        "no selection change"
    );
    // A drag the wrong way leaves it hidden.
    drag_by(window, cx, far, point(px(-20.), px(0.)));
    assert!(heard(&harness, cx).is_empty());
    // A double click there fits C, as the delegate says.
    click_at(window, cx, far, Modifiers::default(), MouseButton::Left, 2);
    assert_eq!(
        read(&harness, cx, |grid| grid.delegate().fitted.clone()),
        [2]
    );
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::ColumnsResized {
            cols: vec![2],
            size: px(120.)
        }]
    );
    // The keys still pass over it.
    focus(&harness, window, cx);
    press("right right", window, cx);
    assert_eq!(active(&harness, cx), (0, 3));
}

#[gpui_kit::test]
async fn hidden_columns_together_open_the_last_and_the_first_opens_from_the_left(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    // C and D hidden together: one mark, and a drag opens D.
    update(&harness, window, cx, |grid, cx| {
        grid.set_columns(
            AxisSizes::uniform(1 << 14, 64.).with([(2, 0.), (3, 0.)]),
            cx,
        )
    });
    let geometry = read(&harness, cx, |grid| grid.geometry.clone());
    let y = geometry.bounds.top() + geometry.header.height / 2.;
    let boundary = read(&harness, cx, |grid| grid.cell_bounds(cell(0, 1)))
        .expect("B1 in view")
        .right();
    assert_eq!(frame(&harness, window, cx).col_marks, [boundary]);
    drag_by(
        window,
        cx,
        point(boundary + px(2.), y),
        point(px(40.), px(0.)),
    );
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::ColumnsResized {
            cols: vec![3],
            size: px(40.)
        }]
    );
    // A hidden: the mark is at B's left, and opens A.
    update(&harness, window, cx, |grid, cx| {
        grid.set_columns(AxisSizes::uniform(1 << 14, 64.).with([(0, 0.)]), cx)
    });
    let left = geometry.bounds.left() + geometry.header.width;
    let drawn = frame(&harness, window, cx);
    assert_eq!(drawn.col_marks, [left]);
    assert!(grabs(&drawn, point(left + px(2.), y)));
    drag_by(window, cx, point(left + px(2.), y), point(px(50.), px(0.)));
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::ColumnsResized {
            cols: vec![0],
            size: px(50.)
        }]
    );
}

#[gpui_kit::test]
async fn a_hidden_row_shows_a_double_line_and_opens_at_the_default_size_unfitted(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    update(&harness, window, cx, |grid, cx| {
        grid.set_rows(AxisSizes::uniform(1 << 20, 20.).with([(3, 0.)]), cx)
    });
    let geometry = read(&harness, cx, |grid| grid.geometry.clone());
    let boundary = read(&harness, cx, |grid| grid.cell_bounds(cell(2, 0)))
        .expect("A3 in view")
        .bottom();
    let drawn = frame(&harness, window, cx);
    assert_eq!(drawn.row_marks, [boundary]);
    assert!(drawn.col_marks.is_empty());
    let x = geometry.bounds.left() + geometry.header.width / 2.;
    let (near, far) = (point(x, boundary - px(2.)), point(x, boundary + px(2.)));
    assert!(grabs(&drawn, near) && grabs(&drawn, far));
    drag_by(window, cx, far, point(px(0.), px(10.)));
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::RowsResized {
            rows: vec![3],
            size: px(10.)
        }]
    );
    drag_by(window, cx, near, point(px(0.), px(10.)));
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::RowsResized {
            rows: vec![2],
            size: px(30.)
        }]
    );
    // The delegate fits no rows: a hidden one opens at the default size, a
    // shown one stays as it is.
    click_at(window, cx, far, Modifiers::default(), MouseButton::Left, 2);
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::RowsResized {
            rows: vec![3],
            size: px(20.)
        }]
    );
    click_at(window, cx, near, Modifiers::default(), MouseButton::Left, 2);
    assert!(heard(&harness, cx).is_empty());
    focus(&harness, window, cx);
    press("down down down", window, cx);
    assert_eq!(active(&harness, cx), (4, 0), "the keys pass over row 4");
}

#[gpui_kit::test]
async fn hidden_columns_at_the_freeze_line_open_from_just_past_it(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    update(&harness, window, cx, |grid, cx| {
        grid.set_columns(AxisSizes::uniform(1 << 14, 64.).with([(1, 0.)]), cx);
        grid.set_frozen(0, 2, cx);
    });
    let geometry = read(&harness, cx, |grid| grid.geometry.clone());
    let freeze = geometry.bounds.left() + geometry.header.width + px(64.);
    let y = geometry.bounds.top() + geometry.header.height / 2.;
    // Scrolled on: the columns past the freeze line are not C's neighbours.
    update(&harness, window, cx, |grid, _| {
        grid.scroll.borrow_mut().jump(200., 0.)
    });
    assert_eq!(scroll(&harness, cx).0, 200.);
    assert_eq!(frame(&harness, window, cx).col_marks, [freeze]);
    drag_by(
        window,
        cx,
        point(freeze + px(2.), y),
        point(px(30.), px(0.)),
    );
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::ColumnsResized {
            cols: vec![1],
            size: px(30.)
        }]
    );
    // C, the first that scrolls, hidden: scrolled away, no mark; back at
    // the start, its mark is at the freeze line and opens it.
    update(&harness, window, cx, |grid, cx| {
        grid.set_columns(AxisSizes::uniform(1 << 14, 64.).with([(2, 0.)]), cx);
        grid.scroll.borrow_mut().jump(200., 0.);
    });
    let freeze = freeze + px(64.);
    assert!(frame(&harness, window, cx).col_marks.is_empty());
    update(&harness, window, cx, |grid, _| {
        grid.scroll.borrow_mut().jump(0., 0.)
    });
    assert_eq!(frame(&harness, window, cx).col_marks, [freeze]);
    drag_by(
        window,
        cx,
        point(freeze + px(2.), y),
        point(px(30.), px(0.)),
    );
    assert_eq!(
        heard(&harness, cx),
        [GridEvent::ColumnsResized {
            cols: vec![2],
            size: px(30.)
        }]
    );
}

#[gpui_kit::test]
fn the_double_line_for_hidden_lines_shows_on_the_headers_in_every_look(cx: &mut TestAppContext) {
    use super::super::GridPaper;
    use super::super::frame::Inks;
    use crate::contrast::{MARK_CONTRAST, contrast};
    use neo_look::{Accent, Mode, Tone};
    cx.update(|cx| {
        gpui_kit::init(cx);
        for &mode in Mode::ALL {
            for &accent in Accent::ALL {
                for &tone in Tone::ALL {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    neo_look::choose(look, cx);
                    for paper in [GridPaper::Document, GridPaper::Theme] {
                        let inks = Inks::new(paper, cx);
                        let what = format!("{mode:?} {accent:?} {tone:?} {paper:?}");
                        let mark = contrast(inks.hidden_mark, inks.header);
                        assert!(mark >= MARK_CONTRAST, "{mark:.2}:1, {what}");
                        assert!(
                            mark >= contrast(inks.header_line, inks.header),
                            "it stands out from the lines between headers, {what}"
                        );
                    }
                }
            }
        }
    });
}

/// Where the fill handle was drawn, if it shows: the selection's corner.
fn fill_handle(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> Option<Point<Pixels>> {
    frame(harness, window, cx)
        .fill_handle
        .map(|handle| handle.square.center())
}

fn select(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    selection: GridSelection,
) {
    update(harness, window, cx, |grid, cx| {
        grid.set_selection(selection, cx)
    });
    heard(harness, cx);
}

/// The fill handle taken and held, the pointer moved to `to`.
fn hold_handle(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    to: Point<Pixels>,
) {
    let from = fill_handle(harness, window, cx).expect("the fill handle shows");
    with_window(window, cx, |window, cx| {
        window.pointer_move(from, None, cx);
        window.pointer_down(from, MouseButton::Left, cx);
        window.pointer_move(to, Some(MouseButton::Left), cx);
    });
    settle(window, cx);
}

fn let_go(window: AnyWindowHandle, cx: &mut TestAppContext, at: Point<Pixels>) {
    with_window(window, cx, |window, cx| {
        window.pointer_up(at, MouseButton::Left, cx)
    });
    settle(window, cx);
}

/// The fill handle dragged to `to` and let go of there.
fn drag_handle(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    to: Point<Pixels>,
) {
    hold_handle(harness, window, cx, to);
    let_go(window, cx, to);
}

fn double_click(window: AnyWindowHandle, cx: &mut TestAppContext, at: Point<Pixels>) {
    click_at(window, cx, at, Modifiers::default(), MouseButton::Left, 2);
}

fn fill(from: GridRange, to: GridRange) -> GridEvent {
    GridEvent::FillRequested { from, to }
}

fn range(start: (u32, u32), end: (u32, u32)) -> GridRange {
    GridRange::new(cell(start.0, start.1), cell(end.0, end.1))
}

/// The cell the window point `at` is over.
fn cell_at(harness: &Entity<Harness>, cx: &mut TestAppContext, at: Point<Pixels>) -> GridCell {
    match read(harness, cx, |grid| grid.hit_test(at)) {
        Some(GridHit::Cell(found)) => found,
        other => panic!("{at:?} is over {other:?}"),
    }
}

#[gpui_kit::test]
async fn the_fill_handle_shows_at_a_lone_selections_corner_with_a_cross_where_it_can_be_used(
    cx: &mut TestAppContext,
) {
    use gpui_kit::CursorStyle;
    let (window, harness) = open(cx).await;
    select(
        &harness,
        window,
        cx,
        GridSelection::range(cell(1, 1), cell(3, 2)),
    );
    let corner = read(&harness, cx, |grid| grid.cell_bounds(cell(3, 2)))
        .expect("C4 in view")
        .bottom_right();
    let drawn = frame(&harness, window, cx);
    let handle = drawn.fill_handle.expect("the fill handle shows");
    assert_eq!(handle.square.center(), corner, "at the outline's corner");
    assert_eq!(handle.square.size, size(px(6.), px(6.)));
    assert!(
        handle.ring.contains(&handle.square.origin) && handle.ring.size.width > px(6.),
        "a ring of paper round it"
    );
    assert!(
        drawn
            .grips
            .iter()
            .any(|(grip, cursor)| *cursor == CursorStyle::Crosshair && grip.contains(&corner)),
        "the cursor is a cross over it"
    );
    // Twice as large at 200%.
    update(&harness, window, cx, |grid, cx| grid.set_zoom(2., cx));
    let doubled = frame(&harness, window, cx)
        .fill_handle
        .expect("still shows");
    assert_eq!(doubled.square.size, size(px(12.), px(12.)));
    update(&harness, window, cx, |grid, cx| grid.set_zoom(1., cx));
    // Not for two ranges, nor while only read.
    select(
        &harness,
        window,
        cx,
        GridSelection::range(cell(1, 1), cell(3, 2)).with_earlier([GridRange::cell(cell(8, 0))]),
    );
    assert_eq!(fill_handle(&harness, window, cx), None, "two ranges");
    select(&harness, window, cx, GridSelection::cell(cell(1, 1)));
    assert!(fill_handle(&harness, window, cx).is_some());
    update(&harness, window, cx, |grid, cx| {
        grid.set_read_only(true, cx)
    });
    assert_eq!(fill_handle(&harness, window, cx), None, "only read");
    update(&harness, window, cx, |grid, cx| {
        grid.set_read_only(false, cx)
    });
    // Not while a cell is edited.
    let b2 = centre(&harness, cx, cell(1, 1));
    click(window, cx, b2, Modifiers::default());
    press("f2", window, cx);
    let grid_entity = grid(&harness, cx);
    assert!(cx.update(|cx| grid_entity.read(cx).edit().read(cx).is_editing()));
    assert_eq!(fill_handle(&harness, window, cx), None, "editing");
    press("escape", window, cx);
    assert!(fill_handle(&harness, window, cx).is_some());
    // A whole column's corner is at the sheet's last row, out of view.
    select(
        &harness,
        window,
        cx,
        GridSelection::range(cell(0, 3), cell(1_048_575, 3)),
    );
    assert_eq!(fill_handle(&harness, window, cx), None, "a whole column");
    // Scrolled away, it goes with the corner.
    select(&harness, window, cx, GridSelection::cell(cell(1, 1)));
    update(&harness, window, cx, |grid, _| {
        grid.scroll.borrow_mut().jump(0., 2000.)
    });
    assert_eq!(fill_handle(&harness, window, cx), None, "scrolled away");
    // Under the frozen rows, it is not seen; in them, it is.
    update(&harness, window, cx, |grid, cx| {
        grid.set_frozen(3, 0, cx);
        grid.scroll.borrow_mut().jump(0., 0.);
    });
    assert!(
        fill_handle(&harness, window, cx).is_some(),
        "in the frozen rows"
    );
    select(&harness, window, cx, GridSelection::cell(cell(4, 1)));
    assert!(fill_handle(&harness, window, cx).is_some());
    update(&harness, window, cx, |grid, _| {
        grid.scroll.borrow_mut().jump(0., 40.)
    });
    assert_eq!(
        fill_handle(&harness, window, cx),
        None,
        "scrolled under the frozen rows"
    );
}

#[gpui_kit::test]
async fn the_fill_handle_dragged_down_or_right_asks_to_fill_and_selects_what_it_reached(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    // Down, from B2:B3 to row 7: the press takes the handle, not the cell
    // at the corner.
    select(
        &harness,
        window,
        cx,
        GridSelection::range(cell(1, 1), cell(2, 1)),
    );
    let b7 = centre(&harness, cx, cell(6, 1));
    drag_handle(&harness, window, cx, b7);
    assert_eq!(
        heard(&harness, cx),
        [fill(range((1, 1), (2, 1)), range((1, 1), (6, 1)))]
    );
    assert_eq!(selection(&harness, cx).ranges(), &[range((1, 1), (6, 1))]);
    assert_eq!(active(&harness, cx), (1, 1));
    // Right, from B2 to E2.
    select(&harness, window, cx, GridSelection::cell(cell(1, 1)));
    let e2 = centre(&harness, cx, cell(1, 4));
    drag_handle(&harness, window, cx, e2);
    assert_eq!(
        heard(&harness, cx),
        [fill(GridRange::cell(cell(1, 1)), range((1, 1), (1, 4)))]
    );
    assert_eq!(selection(&harness, cx).ranges(), &[range((1, 1), (1, 4))]);
    // The active cell stays where it was.
    select(
        &harness,
        window,
        cx,
        GridSelection::range(cell(1, 1), cell(2, 2)).with_active(cell(2, 1)),
    );
    let c5 = centre(&harness, cx, cell(4, 2));
    drag_handle(&harness, window, cx, c5);
    assert_eq!(
        heard(&harness, cx),
        [fill(range((1, 1), (2, 2)), range((1, 1), (4, 2)))]
    );
    assert_eq!(active(&harness, cx), (2, 1));
    // Up and left go from the selection's top and left edges.
    select(&harness, window, cx, GridSelection::cell(cell(6, 3)));
    let d3 = centre(&harness, cx, cell(2, 3));
    drag_handle(&harness, window, cx, d3);
    assert_eq!(
        heard(&harness, cx),
        [fill(GridRange::cell(cell(6, 3)), range((2, 3), (6, 3)))]
    );
    assert_eq!(active(&harness, cx), (6, 3));
    select(&harness, window, cx, GridSelection::cell(cell(6, 3)));
    let a7 = centre(&harness, cx, cell(6, 0));
    drag_handle(&harness, window, cx, a7);
    assert_eq!(
        heard(&harness, cx),
        [fill(GridRange::cell(cell(6, 3)), range((6, 0), (6, 3)))]
    );
    // A merge it reaches is taken whole.
    update(&harness, window, cx, |grid, cx| {
        grid.set_merges(vec![range((8, 1), (9, 2))], cx)
    });
    select(&harness, window, cx, GridSelection::cell(cell(6, 1)));
    let b9 = centre(&harness, cx, cell(8, 1));
    drag_handle(&harness, window, cx, b9);
    assert_eq!(
        heard(&harness, cx),
        [fill(GridRange::cell(cell(6, 1)), range((6, 1), (9, 2)))]
    );
}

#[gpui_kit::test]
async fn a_diagonal_drag_of_the_fill_handle_goes_the_way_it_moved_farther(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let from = GridSelection::range(cell(1, 1), cell(2, 2));
    select(&harness, window, cx, from.clone());
    let corner = fill_handle(&harness, window, cx).expect("the fill handle shows");
    // Farther right than down: across.
    let across = corner + point(px(150.), px(30.));
    let reached = cell_at(&harness, cx, across);
    drag_handle(&harness, window, cx, across);
    assert_eq!(
        heard(&harness, cx),
        [fill(range((1, 1), (2, 2)), range((1, 1), (2, reached.col)))]
    );
    assert!(reached.col > 2 && reached.row > 2);
    // Farther down than right: down.
    select(&harness, window, cx, from);
    let down = corner + point(px(40.), px(100.));
    let reached = cell_at(&harness, cx, down);
    drag_handle(&harness, window, cx, down);
    assert_eq!(
        heard(&harness, cx),
        [fill(range((1, 1), (2, 2)), range((1, 1), (reached.row, 2)))]
    );
    assert!(reached.row > 2 && reached.col > 2);
}

#[gpui_kit::test]
async fn the_fill_handle_dragged_back_inside_asks_to_clear_and_let_go_where_it_began_asks_nothing(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    // B2:B6 back up to B4: B5 and B6 are washed over while it is held.
    select(
        &harness,
        window,
        cx,
        GridSelection::range(cell(1, 1), cell(5, 1)),
    );
    let b4 = centre(&harness, cx, cell(3, 1));
    hold_handle(&harness, window, cx, b4);
    let drawn = frame(&harness, window, cx);
    let b5 = read(&harness, cx, |grid| grid.cell_bounds(cell(4, 1))).expect("B5 in view");
    assert!(
        drawn.panes.iter().any(|pane| pane
            .fill_clears
            .iter()
            .any(|wash| wash.contains(&b5.center()))),
        "the cells it would clear are washed over"
    );
    assert!(drawn.panes.iter().any(|pane| !pane.fill_preview.is_empty()));
    let_go(window, cx, b4);
    assert_eq!(
        heard(&harness, cx),
        [fill(range((1, 1), (5, 1)), range((1, 1), (3, 1)))]
    );
    assert_eq!(selection(&harness, cx).ranges(), &[range((1, 1), (3, 1))]);
    assert_eq!(active(&harness, cx), (1, 1));
    let drawn = frame(&harness, window, cx);
    assert!(
        drawn
            .panes
            .iter()
            .all(|pane| pane.fill_clears.is_empty() && pane.fill_preview.is_empty()),
        "the preview goes once let go of"
    );
    // Across: B2:E2 back to C2.
    select(
        &harness,
        window,
        cx,
        GridSelection::range(cell(1, 1), cell(1, 4)),
    );
    let c2 = centre(&harness, cx, cell(1, 2));
    drag_handle(&harness, window, cx, c2);
    assert_eq!(
        heard(&harness, cx),
        [fill(range((1, 1), (1, 4)), range((1, 1), (1, 2)))]
    );
    // Let go of where it began, or still in the selection's last cell:
    // nothing is asked and nothing changes.
    let picked = GridSelection::range(cell(1, 1), cell(2, 1));
    select(&harness, window, cx, picked.clone());
    let corner = fill_handle(&harness, window, cx).expect("the fill handle shows");
    drag_handle(&harness, window, cx, corner);
    drag_handle(&harness, window, cx, corner - point(px(4.), px(4.)));
    assert!(heard(&harness, cx).is_empty());
    assert_eq!(selection(&harness, cx), picked);
}

#[gpui_kit::test]
async fn escape_ends_a_drag_of_the_fill_handle_with_nothing_asked(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    focus(&harness, window, cx);
    select(&harness, window, cx, GridSelection::cell(cell(1, 1)));
    let b8 = centre(&harness, cx, cell(7, 1));
    hold_handle(&harness, window, cx, b8);
    assert!(
        frame(&harness, window, cx)
            .panes
            .iter()
            .any(|pane| !pane.fill_preview.is_empty()),
        "what it reaches is outlined"
    );
    press("escape", window, cx);
    assert!(
        frame(&harness, window, cx)
            .panes
            .iter()
            .all(|pane| pane.fill_preview.is_empty())
    );
    let_go(window, cx, b8);
    assert!(heard(&harness, cx).is_empty());
    assert_eq!(selection(&harness, cx), GridSelection::cell(cell(1, 1)));
}

#[gpui_kit::test]
async fn a_double_click_on_the_fill_handle_fills_down_as_far_as_the_column_beside(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    // C2: column B, to its left, is filled from row 2 to row 31.
    select(&harness, window, cx, GridSelection::cell(cell(1, 2)));
    let corner = fill_handle(&harness, window, cx).expect("the fill handle shows");
    double_click(window, cx, corner);
    assert_eq!(
        heard(&harness, cx),
        [fill(GridRange::cell(cell(1, 2)), range((1, 2), (30, 2)))]
    );
    assert_eq!(selection(&harness, cx).ranges(), &[range((1, 2), (30, 2))]);
    assert_eq!(active(&harness, cx), (1, 2));
    // E3: D, to its left, is empty there, so F, to its right, says how far.
    update(&harness, window, cx, |grid, _| {
        for row in 2..=8 {
            grid.delegate_mut()
                .put(cell(row, 5), CellView::number(format!("{row}")));
        }
    });
    select(&harness, window, cx, GridSelection::cell(cell(2, 4)));
    let corner = fill_handle(&harness, window, cx).expect("the fill handle shows");
    double_click(window, cx, corner);
    assert_eq!(
        heard(&harness, cx),
        [fill(GridRange::cell(cell(2, 4)), range((2, 4), (8, 4)))]
    );
    // Already as far down as the run: nothing.
    let corner = fill_handle(&harness, window, cx).expect("the fill handle shows");
    double_click(window, cx, corner);
    assert!(heard(&harness, cx).is_empty());
    // Nothing beside: nothing.
    let picked = GridSelection::cell(cell(2, 10));
    select(&harness, window, cx, picked.clone());
    let corner = fill_handle(&harness, window, cx).expect("the fill handle shows");
    double_click(window, cx, corner);
    assert!(heard(&harness, cx).is_empty());
    assert_eq!(selection(&harness, cx), picked);
}

#[gpui_kit::test]
async fn a_drag_of_the_fill_handle_passes_over_hidden_rows_and_scrolls_on_at_the_edge(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    // Row 4 hidden: just past B3 is row 5.
    update(&harness, window, cx, |grid, cx| {
        grid.set_rows(AxisSizes::uniform(1 << 20, 20.).with([(3, 0.)]), cx)
    });
    select(
        &harness,
        window,
        cx,
        GridSelection::range(cell(1, 1), cell(2, 1)),
    );
    let corner = fill_handle(&harness, window, cx).expect("the fill handle shows");
    drag_handle(&harness, window, cx, corner + point(px(0.), px(6.)));
    assert_eq!(
        heard(&harness, cx),
        [fill(range((1, 1), (2, 1)), range((1, 1), (4, 1)))]
    );
    // Held past the bottom, it scrolls on, and only down.
    select(&harness, window, cx, GridSelection::cell(cell(1, 1)));
    let bounds = read(&harness, cx, |grid| grid.geometry.bounds);
    let past = point(
        centre(&harness, cx, cell(1, 1)).x,
        bounds.bottom() + px(40.),
    );
    hold_handle(&harness, window, cx, past);
    for _ in 0..10 {
        cx.executor().advance_clock(Duration::from_millis(16));
        cx.run_until_parked();
    }
    settle(window, cx);
    assert!(scroll(&harness, cx).1 > 0., "scrolled on");
    let_go(window, cx, past);
    match heard(&harness, cx).as_slice() {
        [GridEvent::FillRequested { from, to }] => {
            assert_eq!(*from, GridRange::cell(cell(1, 1)));
            assert_eq!((to.start, to.end.col), (cell(1, 1), 1));
            assert!(to.end.row > 25, "{to:?}");
        }
        other => panic!("{other:?}"),
    }
}

#[gpui_kit::test]
fn the_fill_preview_stands_out_from_the_paper_in_every_look(cx: &mut TestAppContext) {
    use super::super::GridPaper;
    use super::super::frame::Inks;
    use crate::contrast::{MARK_CONTRAST, contrast};
    use neo_look::{Accent, Mode, Tone};
    cx.update(|cx| {
        gpui_kit::init(cx);
        for &mode in Mode::ALL {
            for &accent in Accent::ALL {
                for &tone in Tone::ALL {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    neo_look::choose(look, cx);
                    for paper in [GridPaper::Document, GridPaper::Theme] {
                        let inks = Inks::new(paper, cx);
                        let what = format!("{mode:?} {accent:?} {tone:?} {paper:?}");
                        let dashes = contrast(inks.fill_preview, inks.paper);
                        assert!(dashes >= MARK_CONTRAST, "{dashes:.2}:1, {what}");
                    }
                }
            }
        }
    });
}

/// A title merged across A1:D1, over the freeze line after column A, with
/// two rows frozen: centred in the merge, it starts in A (or before) and
/// ends past the freeze line.
const ACROSS: &str = "冻结线两边各有一半的标题，跨过冻结线也连在一起";

fn merged_across_the_freeze(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) {
    update(harness, window, cx, |grid, cx| {
        let centred = Arc::new(CellLook {
            align: CellAlign::Center,
            ..CellLook::default()
        });
        grid.delegate_mut()
            .put(cell(0, 0), CellView::text(ACROSS).look(centred));
        grid.set_frozen(2, 1, cx);
        grid.set_merges(vec![GridRange::new(cell(0, 0), cell(0, 3))], cx);
    });
}

/// The pane of `frame` that shows the window point `at`.
fn pane_at(frame: &Frame, at: Point<Pixels>) -> &PaneFrame {
    frame
        .panes
        .iter()
        .find(|pane| pane.clip.contains(&at))
        .unwrap_or_else(|| panic!("a pane shows {at:?}"))
}

/// `text` as `pane` lays it out on one line, and how wide it is.
fn laid_out<'a>(pane: &'a PaneFrame, text: &str) -> Option<(&'a TextItem, Pixels)> {
    pane.texts.iter().find_map(|item| match &item.shaped {
        Shaped::Line(line) if line.text.as_ref() == text => Some((item, line.width())),
        _ => None,
    })
}

/// How many gridlines `pane` draws inside `merge` (where the pane places
/// it), its own right and bottom edges aside, where the pane shows them;
/// each must be under one of the pane's covers, as the merge's paper or
/// fill hides it.
fn gridlines_covered(pane: &PaneFrame, merge: Bounds<Pixels>) -> usize {
    let inside = Bounds::from_corners(merge.origin, merge.bottom_right() - point(px(1.), px(1.)))
        .intersect(&pane.clip);
    if inside.size.width <= px(0.) || inside.size.height <= px(0.) {
        return 0;
    }
    let mut lines = Vec::new();
    for col in &pane.cols {
        let x = col.end() - px(1.);
        if x >= inside.left() && x < inside.right() {
            lines.push(Bounds::from_corners(
                point(x, inside.top()),
                point(x + px(1.), inside.bottom()),
            ));
        }
    }
    for row in &pane.rows {
        let y = row.end() - px(1.);
        if y >= inside.top() && y < inside.bottom() {
            lines.push(Bounds::from_corners(
                point(inside.left(), y),
                point(inside.right(), y + px(1.)),
            ));
        }
    }
    for line in &lines {
        assert!(
            pane.covers
                .iter()
                .any(|(cover, _)| cover.left() <= line.left()
                    && cover.top() <= line.top()
                    && cover.right() >= line.right()
                    && cover.bottom() >= line.bottom()),
            "the gridline at {line:?} shows through the merge"
        );
    }
    lines.len()
}

/// The parts of `pane`'s outline that show, up and down or across.
fn outline_shown(pane: &PaneFrame, upright: bool) -> Vec<Bounds<Pixels>> {
    pane.outlines
        .iter()
        .map(|side| side.intersect(&pane.clip))
        .filter(|side| side.size.width > px(0.) && side.size.height > px(0.))
        .filter(|side| (side.size.height > side.size.width) == upright)
        .collect()
}

/// How many cells the panes of the grid as last laid out show.
fn cells_in_view(harness: &Entity<Harness>, cx: &mut TestAppContext) -> usize {
    read(harness, cx, |grid| {
        grid.geometry
            .panes(&grid.rows, &grid.cols)
            .iter()
            .map(|pane| {
                (pane.rows.end - pane.rows.start) as usize
                    * (pane.cols.end - pane.cols.start) as usize
            })
            .sum()
    })
}

/// How many cells a frame worked out now asks of the delegate.
fn frame_asked(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> usize {
    frame(harness, window, cx).asked
}

/// A note in a frozen column runs on over the empty cells past the freeze
/// line while those are scrolled to their start, as Excel's does: each pane
/// draws its part, laid out from the same place so that the parts meet.
/// Scrolled on, the columns past the line are not its neighbours, and the
/// note stops at the line.
const NOTE: &str = "说明：金额以元计，冻结线右边的空格子也照样写得下";

#[gpui_kit::test]
async fn text_in_a_frozen_column_runs_on_past_the_freeze_until_scrolled(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    update(&harness, window, cx, |grid, cx| {
        // In row 3, with B3 emptied: C3 on are empty already.
        let sheet = grid.delegate_mut();
        sheet.put(cell(2, 0), CellView::text(NOTE));
        sheet.put(cell(2, 1), CellView::text(""));
        grid.set_frozen(1, 1, cx);
    });
    let drawn = frame(&harness, window, cx);
    let note = read(&harness, cx, |grid| grid.cell_bounds(cell(2, 0))).expect("A3");
    let freeze = drawn.freeze_x.expect("a column is frozen");
    let y = note.center().y;
    let (left, right) = (
        pane_at(&drawn, point(freeze - px(1.), y)),
        pane_at(&drawn, point(freeze, y)),
    );
    let (in_left, width) = laid_out(left, NOTE).expect("in the frozen column");
    let x = in_left.origin.x;
    assert!(
        x + width > freeze,
        "the note {x:?}, {width:?} wide, is longer than A"
    );
    assert_eq!(
        in_left.clip.right(),
        freeze,
        "the frozen pane draws up to the line"
    );
    let (in_right, _) = laid_out(right, NOTE).expect("the note runs on past the freeze line");
    assert_eq!(
        in_right.origin, in_left.origin,
        "laid out from the same place"
    );
    assert_eq!(in_right.clip.left(), freeze);
    assert!(
        in_right.clip.right() >= x + width,
        "it shows whole over the empty cells: {:?} to {:?}",
        in_right.clip,
        x + width
    );

    // Scrolled on, the cells past the line are far columns: the note stops.
    update(&harness, window, cx, |grid, cx| {
        grid.scroll_to(cell(2, 40), cx)
    });
    let scrolled = frame(&harness, window, cx);
    let right = pane_at(&scrolled, point(freeze, y));
    assert!(
        laid_out(right, NOTE).is_none(),
        "no part of the note past the freeze line once scrolled"
    );
    let left = pane_at(&scrolled, point(freeze - px(1.), y));
    assert!(
        laid_out(left, NOTE).is_some(),
        "the frozen pane still has it"
    );

    // Back at the start, it runs on again.
    update(&harness, window, cx, |grid, cx| {
        grid.scroll_to(cell(2, 1), cx)
    });
    let back = frame(&harness, window, cx);
    let right = pane_at(&back, point(freeze, y));
    assert!(laid_out(right, NOTE).is_some(), "it runs on again");
}

#[gpui_kit::test]
async fn a_merge_across_the_freeze_line_is_drawn_in_each_pane_it_reaches(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    merged_across_the_freeze(&harness, window, cx);
    let drawn = frame(&harness, window, cx);
    let merge = read(&harness, cx, |grid| grid.cell_bounds(cell(0, 0))).expect("A1:D1");
    let freeze = drawn.freeze_x.expect("a column is frozen");
    let y = merge.center().y;
    let left = pane_at(&drawn, point(freeze - px(1.), y));
    let right = pane_at(&drawn, point(freeze, y));
    // Each pane covers its part: no gridline shows inside the merge.
    assert_eq!(gridlines_covered(left, merge), 1, "A's right edge");
    assert_eq!(gridlines_covered(right, merge), 2, "B's and C's");
    // The title is laid out against the whole merge in both, so that the
    // halves meet at the freeze line.
    let (in_left, width) = laid_out(left, ACROSS).expect("in the frozen column");
    let (in_right, _) = laid_out(right, ACROSS).expect("past the freeze line");
    assert_eq!(in_left.origin, in_right.origin);
    let x = in_left.origin.x;
    assert!(
        x < freeze && x + width > freeze,
        "{x:?} and {width:?} wide, over {freeze:?}"
    );
    assert!(
        (x + width / 2. - merge.center().x).abs() < px(0.5),
        "centred in A1:D1"
    );
    assert_eq!(
        (in_left.clip.left(), in_left.clip.right()),
        (merge.left(), freeze)
    );
    assert_eq!(
        (in_right.clip.left(), in_right.clip.right()),
        (freeze, merge.right())
    );
    // B1:D1 are never asked for, and A1 once a frame.
    let visible = cells_in_view(&harness, cx);
    assert_eq!(frame_asked(&harness, window, cx), visible - 3);
    // To a screen reader the merge is one cell, A1, whichever panes draw it.
    let mut visual = VisualTestContext::from_window(window, cx);
    visual.simulate_accessibility_activation();
    for _ in 0..2 {
        visual.update(|window, cx| window.draw(cx).clear(cx));
        visual.run_until_parked();
    }
    let tree = visual
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("accessibility tree");
    assert!(tree.contains("\"E1\""), "E1 beside it is a cell");
    for under in ["\"B1, ", "\"C1\"", "\"D1\""] {
        assert!(!tree.contains(under), "{under} is under the merge");
    }
    let said = format!("A1, {ACROSS}");
    with_window(window, cx, |window, _| {
        assert_eq!(window.find("grid-active-cell").label(), Some(said.as_str()));
    });
    // A click on B1 selects the merge, outlined round all of it.
    click(window, cx, point(freeze + px(10.), y), Modifiers::default());
    assert_eq!(
        selection(&harness, cx).ranges(),
        &[GridRange::new(cell(0, 0), cell(0, 3))]
    );
    assert_eq!(active(&harness, cx), (0, 0));
    let clicked = frame(&harness, window, cx);
    let left = pane_at(&clicked, point(freeze - px(1.), y));
    let right = pane_at(&clicked, point(freeze, y));
    let bottom = |side: &&Bounds<Pixels>| side.top() == merge.bottom() - px(1.);
    let across_left: Vec<_> = outline_shown(left, false);
    let across_right: Vec<_> = outline_shown(right, false);
    assert!(
        across_left
            .iter()
            .filter(bottom)
            .any(|side| side.left() == merge.left() && side.right() == freeze),
        "{across_left:?}"
    );
    assert!(
        across_right
            .iter()
            .filter(bottom)
            .any(|side| side.left() == freeze && side.right() == merge.right() + px(1.)),
        "{across_right:?}"
    );
    assert_eq!(
        outline_shown(left, true)
            .iter()
            .map(|side| side.right())
            .collect::<Vec<_>>(),
        [merge.left() + px(1.)],
        "only the left side in the frozen column"
    );
    assert_eq!(
        outline_shown(right, true)
            .iter()
            .map(|side| side.left())
            .collect::<Vec<_>>(),
        [merge.right() - px(1.)],
        "only the right side past it"
    );
}

#[gpui_kit::test]
async fn a_merge_across_the_frozen_rows_or_both_lines_is_drawn_in_each_pane_it_reaches(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    // Text large enough to stand over the freeze line after row 2 too.
    let big = Arc::new(CellLook {
        size: Some(px(32.)),
        align: CellAlign::Center,
        v_align: CellVAlign::Center,
        ..CellLook::default()
    });
    update(&harness, window, cx, |grid, cx| {
        let sheet = grid.delegate_mut();
        sheet.put(cell(1, 0), CellView::text("跨线").look(big.clone()));
        sheet.put(cell(1, 3), CellView::text("行").look(big));
        grid.set_frozen(2, 1, cx);
        grid.set_merges(
            vec![
                GridRange::new(cell(1, 0), cell(3, 1)),
                GridRange::new(cell(1, 3), cell(3, 3)),
            ],
            cx,
        );
        grid.set_selection(GridSelection::cell(cell(10, 5)), cx);
    });
    let drawn = frame(&harness, window, cx);
    let freeze_x = drawn.freeze_x.expect("a column is frozen");
    let freeze_y = drawn.freeze_y.expect("rows are frozen");
    // A2:B4 reaches all four panes: each draws its part, the text laid out
    // alike in all of them.
    let both = read(&harness, cx, |grid| grid.cell_bounds(cell(1, 0))).expect("A2:B4");
    let mut laid = Vec::new();
    let mut covered = 0;
    for at in [
        point(freeze_x - px(1.), freeze_y - px(1.)),
        point(freeze_x, freeze_y - px(1.)),
        point(freeze_x - px(1.), freeze_y),
        point(freeze_x, freeze_y),
    ] {
        let pane = pane_at(&drawn, at);
        let (item, width) =
            laid_out(pane, "跨线").unwrap_or_else(|| panic!("in the pane at {at:?}"));
        assert_eq!(item.clip, both.intersect(&pane.clip), "at {at:?}");
        laid.push((item.origin, width, item.line_height));
        covered += gridlines_covered(pane, both);
    }
    assert!(laid.windows(2).all(|pair| pair[0] == pair[1]), "{laid:?}");
    let (origin, width, height) = laid[0];
    assert!(
        origin.x < freeze_x && origin.x + width > freeze_x,
        "{laid:?}"
    );
    assert!(
        origin.y < freeze_y && origin.y + height > freeze_y,
        "{laid:?}"
    );
    // A's right edge and row 2's bottom, in each pane they pass through.
    assert_eq!(covered, 6);
    // D2:D4 reaches the panes above and below the freeze line.
    let rows = read(&harness, cx, |grid| grid.cell_bounds(cell(1, 3))).expect("D2:D4");
    let x = rows.center().x;
    let above = pane_at(&drawn, point(x, freeze_y - px(1.)));
    let below = pane_at(&drawn, point(x, freeze_y));
    let (up, _) = laid_out(above, "行").expect("in the frozen rows");
    let (down, _) = laid_out(below, "行").expect("under them");
    assert_eq!(up.origin, down.origin);
    assert_eq!(
        (
            up.clip.top(),
            up.clip.bottom(),
            down.clip.top(),
            down.clip.bottom()
        ),
        (rows.top(), freeze_y, freeze_y, rows.bottom())
    );
    assert_eq!(gridlines_covered(above, rows), 1, "row 2's bottom");
    assert_eq!(gridlines_covered(below, rows), 1, "row 3's");
    // Under the merges, only their top left cells are asked for.
    let visible = cells_in_view(&harness, cx);
    assert_eq!(frame_asked(&harness, window, cx), visible - 5 - 2);
}

#[gpui_kit::test]
async fn scrolled_on_the_parts_of_a_merge_across_the_freeze_line_draw_apart(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx).await;
    merged_across_the_freeze(&harness, window, cx);
    let unscrolled = frame(&harness, window, cx);
    let merge = read(&harness, cx, |grid| grid.cell_bounds(cell(0, 0))).expect("A1:D1");
    let freeze = unscrolled.freeze_x.expect("a column is frozen");
    let y = merge.center().y;
    let (title, _) = laid_out(pane_at(&unscrolled, point(freeze, y)), ACROSS).expect("laid out");
    let title = title.origin.x;
    // Past B: what scrolls shows the end of C and D, at the scroll; the
    // frozen column stays as it was.
    update(&harness, window, cx, |grid, _| {
        grid.scroll.borrow_mut().jump(100., 0.)
    });
    assert_eq!(scroll(&harness, cx).0, 100.);
    let shift = point(px(100.), px(0.));
    let moved = Bounds::new(merge.origin - shift, merge.size);
    let scrolled = frame(&harness, window, cx);
    let left = pane_at(&scrolled, point(freeze - px(1.), y));
    let right = pane_at(&scrolled, point(freeze, y));
    let (in_left, _) = laid_out(left, ACROSS).expect("in the frozen column");
    let (in_right, _) = laid_out(right, ACROSS).expect("past the freeze line");
    assert_eq!(in_left.origin.x, title);
    assert!(
        (in_right.origin.x - (title - shift.x)).abs() < px(0.01),
        "{:?} moved from {title:?}",
        in_right.origin.x
    );
    assert_eq!(
        (in_left.clip.left(), in_left.clip.right()),
        (merge.left(), freeze)
    );
    assert_eq!(
        (in_right.clip.left(), in_right.clip.right()),
        (freeze, moved.right())
    );
    assert_eq!(gridlines_covered(left, merge), 1, "A's right edge");
    assert_eq!(gridlines_covered(right, moved), 1, "C's");
    assert!(
        right
            .covers
            .iter()
            .filter(|(cover, _)| cover.top() < merge.bottom())
            .all(|(cover, _)| cover.right() <= moved.right() - px(1.)),
        "D's right edge shows"
    );
    // The selection's outline: each pane its own sides, where it puts them.
    assert_eq!(
        outline_shown(left, true)
            .iter()
            .map(|side| side.right())
            .collect::<Vec<_>>(),
        [merge.left() + px(1.)],
        "only the left side in the frozen column"
    );
    assert_eq!(
        outline_shown(right, true)
            .iter()
            .map(|side| side.left())
            .collect::<Vec<_>>(),
        [moved.right() - px(1.)],
        "the right side, at the scroll"
    );
}

/// The families `font` falls back on.
fn fallbacks_of(font: &gpui_kit::Font) -> Vec<String> {
    font.fallbacks
        .as_ref()
        .map(|fallbacks| fallbacks.fallback_list().to_vec())
        .unwrap_or_default()
}

#[gpui_kit::test]
async fn cells_fall_back_on_chinese_fonts_for_what_their_font_lacks(cx: &mut TestAppContext) {
    let (window, harness) = open(cx).await;
    let chinese: Vec<String> = neo_look::CJK_FALLBACKS
        .iter()
        .map(|family| (*family).to_owned())
        .collect();
    assert!(chinese.iter().any(|family| family == "Microsoft YaHei"));
    // The font the cells' text is shaped in, over the cell and in the
    // field it is edited in: the default, and a look's own, bold.
    read(&harness, cx, |grid| {
        let plain = grid.cell_font(None, "Arial".into());
        assert_eq!(plain.family.as_ref(), "Arial");
        assert_eq!(fallbacks_of(&plain), chinese);
        let look = CellLook {
            font: Some("Calibri".into()),
            bold: true,
            ..CellLook::default()
        };
        let font = grid.cell_font(Some(&look), "Arial".into());
        assert_eq!(font.family.as_ref(), "Calibri");
        assert_eq!(font.weight, gpui_kit::FontWeight::BOLD);
        assert_eq!(fallbacks_of(&font), chinese);
        assert_eq!(grid.font_fallbacks().len(), chinese.len());
    });
    // An app's own list, or none.
    update(&harness, window, cx, |grid, cx| {
        grid.set_font_fallbacks(["Noto Sans CJK JP"], cx)
    });
    read(&harness, cx, |grid| {
        let font = grid.cell_font(None, "Arial".into());
        assert_eq!(fallbacks_of(&font), vec!["Noto Sans CJK JP".to_owned()]);
    });
    update(&harness, window, cx, |grid, cx| {
        grid.set_font_fallbacks(Vec::<gpui_kit::SharedString>::new(), cx)
    });
    read(&harness, cx, |grid| {
        assert!(grid.cell_font(None, "Arial".into()).fallbacks.is_none());
    });
}
