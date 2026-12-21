// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Point mode: references put into a formula from the arrows and clicks;
//! the references of a formula outlined on the sheet; the names of
//! functions offered as one is typed.

use std::collections::BTreeSet;

use gpui_kit::test::{ClickOptions, TestWindowExt as _};
use gpui_kit::{Modifiers, TestAppContext};

use super::super::{EditMode, GridRange};
use super::edit::{
    active, book, cell, edit, grid, open, press, settle, state, type_text, with_window,
};

#[gpui_kit::test]
async fn an_arrow_after_an_operator_points_and_typing_ends_it(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    type_text("=", window, cx);
    press("right", window, cx);
    assert_eq!(state(&harness, cx).2, "=B1");
    assert_eq!(state(&harness, cx).0, Some(EditMode::Point));
    assert_eq!(active(&harness, cx), cell(0, 0), "the cell edited stays");
    press("right", window, cx);
    assert_eq!(state(&harness, cx).2, "=C1");
    // At the sheet's edge the reference stays, still pointing.
    press("up", window, cx);
    assert_eq!(state(&harness, cx).2, "=C1");
    assert_eq!(state(&harness, cx).0, Some(EditMode::Point));
    press("shift-down", window, cx);
    assert_eq!(state(&harness, cx).2, "=C1:C2");
    type_text("+", window, cx);
    assert_eq!(state(&harness, cx).0, Some(EditMode::Enter));
    press("down", window, cx);
    assert_eq!(state(&harness, cx).2, "=C1:C2+A2");
    press("enter", window, cx);
    assert_eq!(
        book(&harness, cx, |book| book.cells[&cell(0, 0)].clone()),
        "=C1:C2+A2"
    );
    assert_eq!(active(&harness, cx), cell(1, 0));

    // After something that is no operator, the arrow keeps and moves.
    type_text("=1", window, cx);
    press("right", window, cx);
    assert_eq!(state(&harness, cx).0, None);
    assert_eq!(active(&harness, cx), cell(1, 1));
    // Not a formula: the same.
    type_text("1+", window, cx);
    press("down", window, cx);
    assert_eq!(active(&harness, cx), cell(2, 1));
    // F2 in Point mode: Edit mode, the arrows move the caret.
    type_text("=", window, cx);
    press("up f2 left", window, cx);
    let (mode, _, text) = state(&harness, cx);
    assert_eq!((mode, text.as_str()), (Some(EditMode::Edit), "=B2"));
    assert_eq!(active(&harness, cx), cell(2, 1));
}

#[gpui_kit::test]
async fn a_click_after_an_operator_points_and_shift_click_stretches(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    let grid = grid(&harness, cx);
    type_text("=SUM(", window, cx);
    let origin = with_window(window, cx, |window, _| {
        window.find("data-grid").bounds().origin
    });
    let at = |row, col, cx: &mut TestAppContext| {
        cx.update(|cx| grid.read(cx).cell_bounds(cell(row, col)).expect("in view"))
            .center()
            - origin
    };
    let b3 = at(2, 1, cx);
    with_window(window, cx, |window, cx| {
        window.click_at("data-grid", b3, cx)
    });
    settle(window, cx);
    assert_eq!(state(&harness, cx).2, "=SUM(B3");
    assert_eq!(state(&harness, cx).0, Some(EditMode::Point));
    let b5 = at(4, 1, cx);
    let shift = Modifiers {
        shift: true,
        ..Default::default()
    };
    with_window(window, cx, |window, cx| {
        window.click_with_options(
            "data-grid",
            ClickOptions::new().with_offset(b5).with_modifiers(shift),
            cx,
        )
    });
    settle(window, cx);
    assert_eq!(state(&harness, cx).2, "=SUM(B3:B5");
    // A plain click points afresh.
    let c2 = at(1, 2, cx);
    with_window(window, cx, |window, cx| {
        window.click_at("data-grid", c2, cx)
    });
    settle(window, cx);
    assert_eq!(state(&harness, cx).2, "=SUM(C2");
    type_text(")", window, cx);
    press("enter", window, cx);
    assert_eq!(
        book(&harness, cx, |book| book.cells[&cell(0, 0)].clone()),
        "=SUM(C2)"
    );
    assert_eq!(active(&harness, cx), cell(1, 0));
}

#[gpui_kit::test]
async fn the_references_of_a_formula_are_outlined_in_their_colours(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    let grid = grid(&harness, cx);
    let edit = edit(&harness, cx);
    type_text("=A3+B2:C4", window, cx);
    let found: Vec<GridRange> = cx.update(|cx| {
        edit.read(cx)
            .references()
            .iter()
            .map(|reference| reference.range)
            .collect()
    });
    assert_eq!(
        found,
        vec![
            GridRange::cell(cell(2, 0)),
            GridRange::new(cell(1, 1), cell(3, 2))
        ]
    );
    let inks = |cx: &mut TestAppContext| {
        with_window(window, cx, |window, cx| {
            let bounds = grid.read(cx).geometry.bounds;
            grid.update(cx, |grid, cx| {
                let frame = grid.prepare(bounds, window, cx);
                let mut inks = BTreeSet::new();
                let mut sides = 0;
                for pane in &frame.panes {
                    for (_, ink) in &pane.references {
                        inks.insert(format!("{ink:?}"));
                        sides += 1;
                    }
                }
                (inks.len(), sides)
            })
        })
    };
    assert_eq!(inks(cx), (2, 8), "two references, four sides each");
    // Pointing adds a dashed range, in the next colour.
    type_text("+", window, cx);
    press("down", window, cx);
    assert_eq!(state(&harness, cx).2, "=A3+B2:C4+A2");
    let (colours, sides) = inks(cx);
    assert_eq!(colours, 3);
    assert!(sides > 12, "{sides}: solid ones, and the dashes");
    press("escape", window, cx);
    assert_eq!(inks(cx), (0, 0), "none once editing ends");
}

/// The names offered, and the one the keys are on.
fn offered(window: gpui_kit::AnyWindowHandle, cx: &mut TestAppContext) -> Vec<(String, bool)> {
    with_window(window, cx, |window, _| {
        (0..8usize)
            .filter_map(|ix| window.try_find(("grid-edit-name", ix)))
            .map(|row| {
                (
                    row.label().unwrap_or_default().to_owned(),
                    row.selected() == Some(true),
                )
            })
            .collect()
    })
}

#[gpui_kit::test]
async fn a_function_name_being_typed_offers_the_names_that_start_so(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx, false).await;
    type_text("=su", window, cx);
    assert_eq!(
        offered(window, cx),
        vec![("SUM".into(), true), ("SUMIF".into(), false)]
    );
    with_window(window, cx, |window, _| {
        let list = window.find("grid-edit-names");
        assert_eq!(list.role(), Some(gpui_kit::Role::ListBox));
        assert_eq!(list.label(), Some("函数"));
    });
    // Up and Down choose, and keep editing.
    press("down", window, cx);
    assert_eq!(
        offered(window, cx),
        vec![("SUM".into(), false), ("SUMIF".into(), true)]
    );
    press("up up", window, cx);
    assert_eq!(
        offered(window, cx)[1],
        ("SUMIF".into(), true),
        "round again"
    );
    assert_eq!(active(&harness, cx), cell(0, 0));
    // Tab puts the name in, with its bracket.
    press("tab", window, cx);
    assert_eq!(state(&harness, cx).2, "=SUMIF(");
    assert!(offered(window, cx).is_empty());
    assert_eq!(state(&harness, cx).0, Some(EditMode::Enter));
    // Then an arrow points, after the bracket.
    press("down", window, cx);
    assert_eq!(state(&harness, cx).2, "=SUMIF(A2");

    // Escape lets the names go first, then the text.
    type_text(",a", window, cx);
    assert_eq!(offered(window, cx), vec![("AVERAGE".into(), true)]);
    press("escape", window, cx);
    assert!(offered(window, cx).is_empty());
    assert_eq!(state(&harness, cx).2, "=SUMIF(A2,a");
    press("escape", window, cx);
    assert_eq!(state(&harness, cx).0, None);

    // A click on a name puts it in.
    type_text("=c", window, cx);
    with_window(window, cx, |window, cx| {
        window.click(("grid-edit-name", 0usize), cx)
    });
    settle(window, cx);
    assert_eq!(state(&harness, cx).2, "=COUNT(");
    // Not in a formula, and not after an operator: nothing offered.
    press("escape", window, cx);
    type_text("su", window, cx);
    assert!(offered(window, cx).is_empty());
    press("escape", window, cx);
    type_text("=A1su", window, cx);
    assert!(offered(window, cx).is_empty());
}
