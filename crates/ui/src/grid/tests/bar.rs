// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A formula bar over a grid: what it shows as the selection moves, typing
//! there and moving between it and the cell, ✓ ✗ and the name box.

use gpui_kit::test::{TestEventExt as _, TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    ElementId, InputEvent as _, Modifiers, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, Role, TestAppContext, px,
};

use super::super::{CommitMove, EditMode, EditSurface};
use super::edit::{
    active, book, caret, cell, edit, focus, grid, open, press, settle, state, type_text,
    with_window,
};

fn part(part: &'static str) -> ElementId {
    (ElementId::from("bar"), part).into()
}

/// A press and release of the left button at `at`, in the window.
fn click_point(
    window: gpui_kit::AnyWindowHandle,
    cx: &mut TestAppContext,
    at: gpui_kit::Point<gpui_kit::Pixels>,
) {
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

fn name(harness: &gpui_kit::Entity<super::edit::Harness>, cx: &mut TestAppContext) -> String {
    let edit = edit(harness, cx);
    cx.update(|cx| edit.read(cx).name().to_string())
}

#[gpui_kit::test]
async fn the_name_box_and_the_field_follow_the_selection(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx, true).await;
    assert_eq!(name(&harness, cx), "A1");
    assert_eq!(state(&harness, cx).2, "苹果");
    with_window(window, cx, |window, _| {
        assert_eq!(window.find_by_label("名称框").value(), Some("A1"));
        assert_eq!(window.find_by_label("编辑栏").value(), Some("苹果"));
    });
    press("right", window, cx);
    assert_eq!(name(&harness, cx), "B1");
    // A formula shows with its =.
    with_window(window, cx, |window, _| {
        assert_eq!(window.find_by_label("编辑栏").value(), Some("=A1&\"派\""));
    });
    // A range picked (A1:B2) shows its active cell, as Excel's name box
    // does.
    press("shift-down shift-left", window, cx);
    assert_eq!(name(&harness, cx), "B1");

    // While a range is dragged out, its size.
    let grid = grid(&harness, cx);
    let (from, to) = cx.update(|cx| {
        let grid = grid.read(cx);
        (
            grid.cell_bounds(cell(2, 0)).expect("A3").center(),
            grid.cell_bounds(cell(4, 1)).expect("B5").center(),
        )
    });
    with_window(window, cx, |window, cx| {
        window.dispatch_event(
            MouseMoveEvent {
                position: from,
                pressed_button: None,
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseDownEvent {
                button: MouseButton::Left,
                position: from,
                modifiers: Modifiers::default(),
                click_count: 1,
                first_mouse: false,
            }
            .to_platform_input(),
            cx,
        );
        window.dispatch_event(
            MouseMoveEvent {
                position: to,
                pressed_button: Some(MouseButton::Left),
                modifiers: Modifiers::default(),
            }
            .to_platform_input(),
            cx,
        );
    });
    settle(window, cx);
    assert_eq!(name(&harness, cx), "3 行 × 2 列");
    with_window(window, cx, |window, cx| {
        window.dispatch_event(
            MouseUpEvent {
                button: MouseButton::Left,
                position: to,
                modifiers: Modifiers::default(),
                click_count: 1,
            }
            .to_platform_input(),
            cx,
        );
    });
    settle(window, cx);
    assert_eq!(name(&harness, cx), "A3", "let go: the active cell");
}

/// Presses the left button at `at` and moves it, held, to `to`.
fn drag_to(
    window: gpui_kit::AnyWindowHandle,
    cx: &mut TestAppContext,
    at: gpui_kit::Point<gpui_kit::Pixels>,
    to: gpui_kit::Point<gpui_kit::Pixels>,
) {
    with_window(window, cx, |window, cx| {
        window.pointer_move(at, None, cx);
        window.pointer_down(at, MouseButton::Left, cx);
        window.pointer_move(to, Some(MouseButton::Left), cx);
    });
    settle(window, cx);
}

#[gpui_kit::test]
async fn whole_columns_rows_and_the_sheet_show_their_active_cell_in_the_name_box(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx, true).await;
    let grid = grid(&harness, cx);
    let (geometry, [a1, b1, d1, a5, c3]) = cx.update(|cx| {
        let grid = grid.read(cx);
        let centre = |at| grid.cell_bounds(at).expect("in view").center();
        (
            grid.geometry.clone(),
            [(0, 0), (0, 1), (0, 3), (4, 0), (2, 2)].map(|(row, col)| centre(cell(row, col))),
        )
    });
    let in_columns = |x| gpui_kit::point(x, geometry.bounds.top() + geometry.header.height / 2.);
    // Column D: "D1", not "D1:D1048576".
    click_point(window, cx, in_columns(d1.x));
    assert_eq!(name(&harness, cx), "D1");
    with_window(window, cx, |window, _| {
        assert_eq!(window.find_by_label("名称框").value(), Some("D1"));
    });
    // Row 5: "A5".
    let row_5 = gpui_kit::point(geometry.bounds.left() + geometry.header.width / 2., a5.y);
    click_point(window, cx, row_5);
    assert_eq!(name(&harness, cx), "A5");
    // The corner, from A1: everything, and "A1".
    click_point(window, cx, a1);
    click_point(
        window,
        cx,
        geometry.bounds.origin
            + gpui_kit::point(geometry.header.width / 2., geometry.header.height / 2.),
    );
    assert_eq!(name(&harness, cx), "A1");
    // Ctrl+A keeps the active cell, as in Excel, and the box shows it.
    click_point(window, cx, c3);
    press("secondary-a", window, cx);
    assert_eq!(name(&harness, cx), "C3");
    // While columns B to D are dragged out, their size; let go, "B1".
    drag_to(window, cx, in_columns(b1.x), in_columns(d1.x));
    assert_eq!(name(&harness, cx), "1048576 行 × 3 列");
    with_window(window, cx, |window, cx| {
        window.pointer_up(in_columns(d1.x), MouseButton::Left, cx)
    });
    settle(window, cx);
    assert_eq!(name(&harness, cx), "B1");
    // A merged cell shows its top left, wherever it is clicked.
    cx.update(|cx| {
        grid.update(cx, |grid, cx| {
            grid.set_merges(
                vec![super::super::GridRange::new(cell(6, 1), cell(7, 2))],
                cx,
            )
        })
    });
    settle(window, cx);
    let c8 = cx.update(|cx| grid.read(cx).cell_bounds(cell(7, 2)).expect("in view"));
    let corner = c8.bottom_right() - gpui_kit::point(px(3.), px(3.));
    click_point(window, cx, corner);
    assert_eq!(name(&harness, cx), "B7");
}

#[gpui_kit::test]
async fn typing_in_the_cell_shows_in_the_bar_and_moving_there_keeps_text_and_caret(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx, true).await;
    type_text("abc", window, cx);
    with_window(window, cx, |window, _| {
        let mirror = window.find(part("formula-mirror"));
        assert!(mirror.visible());
        assert!(
            window.try_find(part("formula")).is_none(),
            "one field at a time"
        );
    });
    // F2, then the caret two to the left.
    press("f2 left left", window, cx);
    assert_eq!(caret(&harness, cx), 1);
    with_window(window, cx, |window, cx| {
        window.click(part("formula-mirror"), cx)
    });
    settle(window, cx);
    assert_eq!(
        state(&harness, cx),
        (
            Some(EditMode::Edit),
            Some(EditSurface::Bar),
            "abc".to_owned()
        )
    );
    assert_eq!(caret(&harness, cx), 1, "the caret stays where it was");
    assert_eq!(focus(&harness, window, cx), (true, false));
    with_window(window, cx, |window, _| {
        assert!(window.try_find("grid-editor").is_none());
        assert!(window.find("grid-edit-mirror").visible());
        assert!(window.find(part("formula")).visible());
    });
    type_text("X", window, cx);
    assert_eq!(state(&harness, cx).2, "aXbc");
    // In the bar the arrows move the caret.
    press("right", window, cx);
    assert_eq!(caret(&harness, cx), 3);
    assert_eq!(active(&harness, cx), cell(0, 0));
    // And back to the cell, still editing.
    with_window(window, cx, |window, cx| {
        window.click("grid-edit-mirror", cx)
    });
    settle(window, cx);
    assert_eq!(state(&harness, cx).1, Some(EditSurface::Cell));
    assert_eq!(caret(&harness, cx), 3);
    with_window(window, cx, |window, _| {
        assert!(window.find("grid-editor").visible());
    });
}

#[gpui_kit::test]
async fn a_click_in_the_bar_edits_there_and_enter_and_check_keep_it_the_same_way(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx, true).await;
    with_window(window, cx, |window, cx| window.click(part("formula"), cx));
    settle(window, cx);
    assert_eq!(
        state(&harness, cx),
        (
            Some(EditMode::Edit),
            Some(EditSurface::Bar),
            "苹果".to_owned()
        )
    );
    type_text("1", window, cx);
    press("enter", window, cx);
    assert_eq!(state(&harness, cx).0, None);
    assert_eq!(active(&harness, cx), cell(1, 0));
    assert_eq!(
        focus(&harness, window, cx),
        (false, true),
        "the grid has the focus"
    );

    type_text("2", window, cx);
    with_window(window, cx, |window, cx| window.click(part("enter"), cx));
    settle(window, cx);
    assert_eq!(state(&harness, cx).0, None);
    assert_eq!(active(&harness, cx), cell(1, 0), "✓ stays");
    let commits = book(&harness, cx, |book| book.commits.clone());
    assert_eq!(commits.len(), 2);
    assert_eq!(
        (commits[0].cell, commits[0].text.as_str(), commits[0].then),
        (cell(0, 0), "苹果1", CommitMove::Down)
    );
    assert_eq!(
        (commits[1].cell, commits[1].text.as_str(), commits[1].then),
        (cell(1, 0), "2", CommitMove::Stay)
    );
    // Tab in the bar: right.
    with_window(window, cx, |window, cx| window.click(part("formula"), cx));
    settle(window, cx);
    press("tab", window, cx);
    assert_eq!(active(&harness, cx), cell(1, 1));
}

#[gpui_kit::test]
async fn cancel_and_escape_let_the_text_go(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, true).await;
    with_window(window, cx, |window, _| {
        assert_eq!(window.find(part("cancel")).disabled(), Some(true));
        assert_eq!(window.find(part("enter")).disabled(), Some(true));
    });
    type_text("丢", window, cx);
    with_window(window, cx, |window, _| {
        assert_ne!(window.find(part("cancel")).disabled(), Some(true));
    });
    with_window(window, cx, |window, cx| window.click(part("cancel"), cx));
    settle(window, cx);
    assert_eq!(state(&harness, cx), (None, None, "苹果".to_owned()));
    assert_eq!(focus(&harness, window, cx), (false, true));

    with_window(window, cx, |window, cx| window.click(part("formula"), cx));
    settle(window, cx);
    type_text("丢", window, cx);
    press("escape", window, cx);
    assert_eq!(state(&harness, cx), (None, None, "苹果".to_owned()));
    assert_eq!(
        focus(&harness, window, cx),
        (false, true),
        "back to the grid"
    );
    assert!(book(&harness, cx, |book| book.commits.is_empty()));
}

#[gpui_kit::test]
async fn the_name_box_goes_to_a_name_or_says_why_not(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx, true).await;
    let at = with_window(window, cx, |window, _| {
        window.find_by_label("名称框").bounds().center()
    });
    click_point(window, cx, at);
    press("secondary-a", window, cx);
    type_text("zz", window, cx);
    press("enter", window, cx);
    let went = cx.update(|cx| harness.read(cx).went.borrow().clone());
    assert_eq!(went, vec!["zz".to_owned()]);

    with_window(window, cx, |window, _| {
        let said = window.find((part("name-box"), "combobox-error"));
        assert_eq!(said.label(), Some("找不到“zz”"));
        assert_eq!(said.role(), Some(Role::Alert));
        assert_eq!(window.find_by_label("名称框").value(), Some("zz"), "kept");
    });
    assert_eq!(active(&harness, cx), cell(0, 0));

    press("secondary-a", window, cx);
    type_text("C5", window, cx);
    press("enter", window, cx);
    assert_eq!(active(&harness, cx), cell(4, 2));
    assert_eq!(name(&harness, cx), "C5");
    assert_eq!(
        focus(&harness, window, cx),
        (false, true),
        "the grid has the focus"
    );
    with_window(window, cx, |window, _| {
        assert_eq!(window.find_by_label("名称框").value(), Some("C5"));
    });
}

#[gpui_kit::test]
async fn the_bar_expands_from_its_arrow_and_ctrl_shift_u(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx, true).await;
    with_window(window, cx, |window, cx| {
        let toggle = window.find(part("expand"));
        assert_eq!(toggle.label(), Some("展开编辑栏"));
        assert_eq!(toggle.expanded(), Some(false));
        window.click(part("expand"), cx);
    });
    settle(window, cx);
    assert!(cx.update(|cx| harness.read(cx).expanded));
    with_window(window, cx, |window, _| {
        assert_eq!(window.find(part("expand")).label(), Some("折叠编辑栏"));
    });
    with_window(window, cx, |window, cx| window.click(part("formula"), cx));
    settle(window, cx);
    press("ctrl-shift-u", window, cx);
    assert!(!cx.update(|cx| harness.read(cx).expanded));
    assert_eq!(
        state(&harness, cx).1,
        Some(EditSurface::Bar),
        "still editing"
    );
}

#[gpui_kit::test]
async fn a_screen_reader_hears_the_bar_and_its_parts(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, _harness) = open(cx, true).await;
    with_window(window, cx, |window, _| {
        let bar = window.find("bar");
        assert_eq!(bar.role(), Some(Role::Toolbar));
        assert_eq!(bar.label(), Some("单元格内容"));
        assert_eq!(
            window.find_by_label("名称框").role(),
            Some(Role::EditableComboBox)
        );
        assert_eq!(window.find_by_label("编辑栏").role(), Some(Role::TextInput));
        assert_eq!(window.find(part("cancel")).label(), Some("取消"));
        assert_eq!(window.find(part("enter")).label(), Some("输入"));
        assert_eq!(window.find(part("function")).label(), Some("插入函数"));
    });
}

/// One line of the formula, the name in the name box and ✗ ✓ fx sit on one
/// line: the formula's text was a few pixels higher than the name and fx.
#[gpui_kit::test]
async fn the_formula_the_name_and_the_buttons_share_a_line(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, _) = open(cx, true).await;
    with_window(window, cx, |window, _| {
        let middle = |bounds: gpui_kit::Bounds<gpui_kit::Pixels>| bounds.center().y;
        let name = middle(window.find_by_label("名称框").bounds());
        let formula = middle(window.find_by_label("编辑栏").bounds());
        let function = middle(window.find(part("function")).bounds());
        for (what, at) in [("the formula", formula), ("fx", function)] {
            assert!(
                (at - name).abs() <= px(1.),
                "{what} is centred at {at:?}, the name at {name:?}"
            );
        }
    });
}

/// The field's coloured runs: where each is, and its colour.
fn coloured_runs(
    harness: &gpui_kit::Entity<super::edit::Harness>,
    cx: &mut TestAppContext,
) -> Vec<(std::ops::Range<usize>, gpui_kit::Hsla)> {
    let edit = edit(harness, cx);
    cx.update(|cx| {
        edit.read(cx)
            .input()
            .read(cx)
            .decorations()
            .iter()
            .filter_map(|run| Some((run.range.clone(), run.style.color?)))
            .collect()
    })
}

#[gpui_kit::test]
async fn a_formulas_references_take_their_boxes_colours_in_the_cell_and_the_bar(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx, true).await;
    type_text("=A2+B3*2", window, cx);
    let runs = coloured_runs(&harness, cx);
    let spans: Vec<_> = runs.iter().map(|(span, _)| span.clone()).collect();
    assert_eq!(
        spans,
        vec![1..3, 4..6],
        "A2 and B3; the operators and 2 plain"
    );
    // Each in its box's colour on the sheet.
    let grid = grid(&harness, cx);
    let boxes = with_window(window, cx, |window, cx| {
        let bounds = grid.read(cx).geometry.bounds;
        let frame = grid.update(cx, |grid, cx| grid.prepare(bounds, window, cx));
        frame
            .panes
            .iter()
            .flat_map(|pane| pane.references.iter().map(|(_, ink)| *ink))
            .collect::<Vec<_>>()
    });
    for (_, colour) in &runs {
        assert!(boxes.contains(colour), "{colour:?} is a box's: {boxes:?}");
    }
    assert_ne!(runs[0].1, runs[1].1);
    // What shows the text in the bar is coloured too; moved there, the field
    // keeps its colours, readable on the bar.
    with_window(window, cx, |window, cx| {
        window.click(part("formula-mirror"), cx)
    });
    settle(window, cx);
    assert_eq!(state(&harness, cx).1, Some(EditSurface::Bar));
    let in_bar = coloured_runs(&harness, cx);
    assert_eq!(
        in_bar
            .iter()
            .map(|(span, _)| span.clone())
            .collect::<Vec<_>>(),
        vec![1..3, 4..6]
    );
    // Typing on moves them with the text.
    press("home right", window, cx);
    type_text("(", window, cx);
    let moved: Vec<_> = coloured_runs(&harness, cx)
        .into_iter()
        .map(|(span, _)| span)
        .collect();
    assert_eq!(moved, vec![2..4, 5..7]);
    // Kept, nothing is coloured.
    press("enter", window, cx);
    assert_eq!(coloured_runs(&harness, cx), Vec::new());
}

/// Where the caret is, as the edit tells it.
fn caret_at(
    harness: &gpui_kit::Entity<super::edit::Harness>,
    cx: &mut TestAppContext,
) -> Option<super::super::EditCaret> {
    let edit = edit(harness, cx);
    cx.update(|cx| edit.read(cx).caret(cx))
}

/// How many times the edit told that the caret moved, since last asked.
fn moves(harness: &gpui_kit::Entity<super::edit::Harness>, cx: &mut TestAppContext) -> usize {
    super::edit::all_heard(harness, cx)
        .into_iter()
        .filter(|event| *event == super::super::CellEditEvent::CaretMoved)
        .count()
}

#[gpui_kit::test]
async fn the_app_reads_where_the_caret_is_and_hears_when_it_moves(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, true).await;
    assert_eq!(caret_at(&harness, cx), None, "nothing is edited");
    type_text("=SUM(A2,", window, cx);
    let typed = caret_at(&harness, cx).expect("editing");
    assert_eq!((typed.offset, typed.chars), (8, 8));
    assert_eq!(typed.surface, EditSurface::Cell);
    assert!(moves(&harness, cx) >= 1);
    let field = with_window(window, cx, |window, _| window.find("grid-editor").bounds());
    let at = typed.bounds.expect("drawn");
    assert!(
        field.contains(&at.origin) && at.size.height > px(0.),
        "{at:?} in {field:?}"
    );
    // F2, then two to the left: the caret moves, the text stays.
    press("f2 left left", window, cx);
    let back = caret_at(&harness, cx).expect("editing");
    assert_eq!(back.offset, 6);
    assert!(back.bounds.expect("drawn").left() < at.left());
    assert!(moves(&harness, cx) >= 1);
    // Nothing moves, nothing is told.
    settle(window, cx);
    assert_eq!(moves(&harness, cx), 0);
    // Characters, not bytes, before it.
    press("end", window, cx);
    type_text("苹果", window, cx);
    let wide = caret_at(&harness, cx).expect("editing");
    assert_eq!((wide.offset, wide.chars), (14, 10));
    // In the bar, it is the bar's caret.
    with_window(window, cx, |window, cx| {
        window.click(part("formula-mirror"), cx)
    });
    settle(window, cx);
    let in_bar = caret_at(&harness, cx).expect("editing");
    assert_eq!(in_bar.surface, EditSurface::Bar);
    assert_eq!(in_bar.offset, 14);
    let bar = with_window(window, cx, |window, _| {
        window.find(part("formula")).bounds()
    });
    let shown = in_bar.bounds.expect("drawn in the bar");
    assert!(bar.contains(&shown.origin), "{shown:?} in {bar:?}");
    assert!(moves(&harness, cx) >= 1);
    // Kept, there is no caret.
    press("enter", window, cx);
    assert_eq!(caret_at(&harness, cx), None);
}
