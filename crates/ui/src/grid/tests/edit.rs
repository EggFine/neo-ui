// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Editing in a grid's cells, driven from the keys, the mouse and an input
//! method: what the delegate is asked to keep, where the active cell goes,
//! who has the focus.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::test::{TestInput, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Context, ElementInputHandler, Entity, Focusable,
    IntoElement, ParentElement, Render, Role, SharedString, Styled, Subscription, TestAppContext,
    Window, WindowBounds, WindowOptions, div, px, size,
};
use neo_look::{Look, Motion};

use super::super::{
    CellCommit, CellEdit, CellEditEvent, CellView, CommitMove, DataGrid, EditMode, EditSurface,
    FormulaBar, FormulaReference, GridCell, GridDelegate, GridRange, GridSelection,
};

pub(super) fn cell(row: u32, col: u32) -> GridCell {
    GridCell::new(row, col)
}

/// A sheet that keeps what is typed, and says what it was asked.
pub(super) struct Book {
    pub(super) cells: HashMap<GridCell, String>,
    pub(super) commits: Vec<CellCommit>,
    pub(super) copies: Vec<(GridSelection, bool)>,
    pub(super) pastes: Vec<GridSelection>,
    /// A text the sheet will not keep.
    pub(super) refused: Option<String>,
    /// A cell that may not be edited.
    pub(super) locked: Option<GridCell>,
    names: Vec<SharedString>,
}

impl Book {
    fn new() -> Self {
        let mut cells = HashMap::new();
        cells.insert(cell(0, 0), "苹果".to_owned());
        cells.insert(cell(0, 1), "=A1&\"派\"".to_owned());
        cells.insert(cell(1, 0), "42".to_owned());
        Self {
            cells,
            commits: Vec::new(),
            copies: Vec::new(),
            pastes: Vec::new(),
            refused: None,
            locked: None,
            names: ["AVERAGE", "COUNT", "SUM", "SUMIF"]
                .into_iter()
                .map(SharedString::from)
                .collect(),
        }
    }
}

impl GridDelegate for Book {
    fn cell(&self, at: GridCell, _: &App) -> Option<CellView> {
        self.cells.get(&at).map(|text| CellView::text(text.clone()))
    }

    fn used_range(&self, _: &App) -> Option<GridRange> {
        Some(GridRange::new(cell(0, 0), cell(40, 20)))
    }

    fn commit(
        &mut self,
        commit: CellCommit,
        _: &mut Window,
        _: &mut Context<DataGrid<Self>>,
    ) -> Result<(), SharedString> {
        if self.refused.as_deref() == Some(commit.text.as_str()) {
            return Err("这里只能填数字".into());
        }
        self.cells.insert(commit.cell, commit.text.clone());
        self.commits.push(commit);
        Ok(())
    }

    fn is_editable(&self, at: GridCell, _: &App) -> bool {
        self.locked != Some(at)
    }

    fn copy(
        &mut self,
        selection: &GridSelection,
        cut: bool,
        _: &mut Window,
        _: &mut Context<DataGrid<Self>>,
    ) {
        self.copies.push((selection.clone(), cut));
    }

    fn paste(
        &mut self,
        selection: &GridSelection,
        _: &mut Window,
        _: &mut Context<DataGrid<Self>>,
    ) {
        self.pastes.push(selection.clone());
    }

    fn function_names(&self) -> &[SharedString] {
        &self.names
    }

    /// Each run of capitals then digits, as "B2", or two with a colon.
    fn formula_references(&self, text: &str, _: &App) -> Vec<FormulaReference> {
        let bytes = text.as_bytes();
        let cell_at = |from: usize| -> Option<(usize, GridCell)> {
            let mut at = from;
            let mut col = 0u32;
            while at < bytes.len() && bytes[at].is_ascii_uppercase() {
                col = col * 26 + u32::from(bytes[at] - b'A') + 1;
                at += 1;
            }
            let letters = at;
            let mut row = 0u32;
            while at < bytes.len() && bytes[at].is_ascii_digit() {
                row = row * 10 + u32::from(bytes[at] - b'0');
                at += 1;
            }
            (letters > from && at > letters && row > 0).then(|| (at, cell(row - 1, col - 1)))
        };
        let mut found = Vec::new();
        let mut at = 0;
        while at < bytes.len() {
            let after_word = at > 0 && bytes[at - 1].is_ascii_alphanumeric();
            match cell_at(at).filter(|_| !after_word) {
                Some((end, start)) => {
                    let (end, range) = match bytes.get(end) {
                        Some(b':') => match cell_at(end + 1) {
                            Some((far, last)) => (far, GridRange::new(start, last)),
                            None => (end, GridRange::cell(start)),
                        },
                        _ => (end, GridRange::cell(start)),
                    };
                    found.push(FormulaReference {
                        span: at..end,
                        range,
                        this_sheet: true,
                    });
                    at = end;
                }
                None => at += 1,
            }
        }
        found
    }
}

/// The grid, with a formula bar over it when asked for.
pub(super) struct Harness {
    pub(super) grid: Entity<DataGrid<Book>>,
    pub(super) bar: bool,
    pub(super) expanded: bool,
    pub(super) went: Rc<RefCell<Vec<String>>>,
    pub(super) heard: Vec<CellEditEvent>,
    _subscription: Subscription,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let edit = self.grid.read(cx).edit();
        let went = self.went.clone();
        let grid = self.grid.clone();
        let me = cx.entity();
        div()
            .w(px(800.))
            .h(px(540.))
            .flex()
            .flex_col()
            .when_bar(self.bar, || {
                FormulaBar::new("bar", &edit)
                    .names(Rc::from(vec![SharedString::from("预算"), "季度".into()]))
                    .expanded(self.expanded)
                    .on_expand_change(move |expanded, _, cx| {
                        me.update(cx, |this, cx| {
                            this.expanded = expanded;
                            cx.notify();
                        });
                    })
                    .on_go_to(move |name, _, cx| {
                        went.borrow_mut().push(name.to_owned());
                        if name == "C5" {
                            grid.update(cx, |grid, cx| {
                                grid.set_selection(GridSelection::cell(cell(4, 2)), cx)
                            });
                            Ok(())
                        } else {
                            Err(format!("找不到“{name}”").into())
                        }
                    })
            })
            .child(div().w(px(800.)).h(px(480.)).child(self.grid.clone()))
    }
}

/// `child` only when `bar`.
trait WhenBar: ParentElement + Sized {
    fn when_bar<E: IntoElement>(self, bar: bool, child: impl FnOnce() -> E) -> Self {
        if bar { self.child(child()) } else { self }
    }
}

impl<T: ParentElement> WhenBar for T {}

pub(super) async fn open(cx: &mut TestAppContext, bar: bool) -> (AnyWindowHandle, Entity<Harness>) {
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
                        size(px(820.), px(560.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |window, cx| {
                    let grid = cx.new(|cx| DataGrid::new(Book::new(), window, cx));
                    let edit = grid.read(cx).edit();
                    let harness = cx.new(|cx| Harness {
                        grid: grid.clone(),
                        bar,
                        expanded: false,
                        went: Rc::default(),
                        heard: Vec::new(),
                        _subscription: cx.subscribe(
                            &edit,
                            |this: &mut Harness, _, event: &CellEditEvent, _| {
                                this.heard.push(*event);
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
    // The grid has the focus, as after a click.
    let grid = cx.update(|cx| harness.read(cx).grid.clone());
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

pub(super) fn grid(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Entity<DataGrid<Book>> {
    cx.update(|cx| harness.read(cx).grid.clone())
}

pub(super) fn edit(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Entity<CellEdit> {
    let grid = grid(harness, cx);
    cx.update(|cx| grid.read(cx).edit())
}

pub(super) fn book<R>(
    harness: &Entity<Harness>,
    cx: &mut TestAppContext,
    f: impl FnOnce(&Book) -> R,
) -> R {
    let grid = grid(harness, cx);
    cx.update(|cx| f(grid.read(cx).delegate()))
}

pub(super) fn press(keys: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    for key in keys.split_whitespace() {
        with_window(window, cx, |window, cx| window.press(key, cx));
        settle(window, cx);
    }
}

pub(super) fn type_text(text: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    with_window(window, cx, |window, cx| window.input(text, cx));
    settle(window, cx);
}

pub(super) fn active(harness: &Entity<Harness>, cx: &mut TestAppContext) -> GridCell {
    let grid = grid(harness, cx);
    cx.update(|cx| grid.read(cx).selection().active())
}

/// Whether editing, in which mode and where, and the text.
pub(super) fn state(
    harness: &Entity<Harness>,
    cx: &mut TestAppContext,
) -> (Option<EditMode>, Option<EditSurface>, String) {
    let edit = edit(harness, cx);
    cx.update(|cx| {
        let edit = edit.read(cx);
        (edit.mode(), edit.surface(), edit.text(cx).to_string())
    })
}

/// Where the caret is in the field, in bytes.
pub(super) fn caret(harness: &Entity<Harness>, cx: &mut TestAppContext) -> usize {
    let edit = edit(harness, cx);
    cx.update(|cx| edit.read(cx).input().read(cx).cursor())
}

/// Whether the field has the focus, and whether the grid has.
pub(super) fn focus(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> (bool, bool) {
    let grid = grid(harness, cx);
    with_window(window, cx, |window, cx| {
        let grid = grid.read(cx);
        let field = grid.edit().read(cx).input().read(cx).focus_handle(cx);
        (
            field.is_focused(window),
            grid.focus_handle(cx).is_focused(window),
        )
    })
}

/// What the edit told, but where the caret moved.
fn heard(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<CellEditEvent> {
    let mut heard = all_heard(harness, cx);
    heard.retain(|event| *event != CellEditEvent::CaretMoved);
    heard
}

/// Everything the edit told since last asked.
pub(super) fn all_heard(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<CellEditEvent> {
    cx.update(|cx| harness.update(cx, |this, _| std::mem::take(&mut this.heard)))
}

#[gpui_kit::test]
async fn typing_a_starts_editing_and_enter_keeps_it_through_the_delegate_and_moves_down(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx, false).await;
    type_text("a", window, cx);
    assert_eq!(
        state(&harness, cx),
        (
            Some(EditMode::Enter),
            Some(EditSurface::Cell),
            "a".to_owned()
        ),
        "typing replaces what the cell held"
    );
    assert_eq!(focus(&harness, window, cx), (true, false));
    with_window(window, cx, |window, _| {
        let editor = window.find("grid-editor");
        assert!(editor.visible());
    });
    type_text("b", window, cx);
    press("enter", window, cx);
    assert_eq!(
        book(&harness, cx, |book| book.commits.clone()),
        vec![CellCommit {
            cell: cell(0, 0),
            text: "ab".into(),
            to_selection: false,
            ranges: Vec::new(),
            then: CommitMove::Down,
        }]
    );
    assert_eq!(state(&harness, cx).0, None);
    assert_eq!(active(&harness, cx), cell(1, 0));
    assert_eq!(focus(&harness, window, cx), (false, true));
    assert_eq!(
        heard(&harness, cx),
        vec![
            CellEditEvent::Started,
            CellEditEvent::Changed,
            CellEditEvent::Changed,
            CellEditEvent::Committed
        ]
    );
    with_window(window, cx, |window, _| {
        assert!(window.try_find("grid-editor").is_none());
    });

    // Shift+Enter up, Tab right, Shift+Tab left.
    type_text("1", window, cx);
    press("shift-enter", window, cx);
    assert_eq!(active(&harness, cx), cell(0, 0));
    type_text("2", window, cx);
    press("tab", window, cx);
    assert_eq!(active(&harness, cx), cell(0, 1));
    type_text("3", window, cx);
    press("shift-tab", window, cx);
    assert_eq!(active(&harness, cx), cell(0, 0));
    let thens: Vec<CommitMove> = book(&harness, cx, |book| {
        book.commits.iter().map(|c| c.then).collect()
    });
    assert_eq!(
        thens,
        vec![
            CommitMove::Down,
            CommitMove::Up,
            CommitMove::Right,
            CommitMove::Left
        ]
    );
}

#[gpui_kit::test]
async fn in_enter_mode_the_arrows_keep_the_text_and_move(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    type_text("x", window, cx);
    press("right", window, cx);
    assert_eq!(state(&harness, cx).0, None);
    assert_eq!(active(&harness, cx), cell(0, 1));
    let commit = book(&harness, cx, |book| book.commits[0].clone());
    assert_eq!((commit.cell, commit.text.as_str()), (cell(0, 0), "x"));
    assert_eq!(commit.then, CommitMove::Right);
}

#[gpui_kit::test]
async fn f2_edits_and_the_arrows_move_the_caret_not_the_cell(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    press("f2", window, cx);
    assert_eq!(
        state(&harness, cx),
        (
            Some(EditMode::Edit),
            Some(EditSurface::Cell),
            "苹果".to_owned()
        )
    );
    assert_eq!(caret(&harness, cx), "苹果".len(), "the caret at the end");
    press("left", window, cx);
    assert_eq!(caret(&harness, cx), "苹".len());
    assert_eq!(active(&harness, cx), cell(0, 0), "the cell stays");
    type_text("青", window, cx);
    assert_eq!(state(&harness, cx).2, "苹青果");
    press("up down", window, cx);
    assert_eq!(state(&harness, cx).0, Some(EditMode::Edit));
    assert_eq!(active(&harness, cx), cell(0, 0));
    // F2 again: Enter mode, where the arrows keep the text and move on.
    press("f2", window, cx);
    assert_eq!(state(&harness, cx).0, Some(EditMode::Enter));
    press("down", window, cx);
    assert_eq!(active(&harness, cx), cell(1, 0));
    assert_eq!(
        book(&harness, cx, |book| book.cells[&cell(0, 0)].clone()),
        "苹青果"
    );
    assert_eq!(
        heard(&harness, cx),
        vec![
            CellEditEvent::Started,
            CellEditEvent::Changed,
            CellEditEvent::ModeChanged,
            CellEditEvent::Committed
        ]
    );
}

#[gpui_kit::test]
async fn escape_lets_the_text_go(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    type_text("不要", window, cx);
    press("escape", window, cx);
    assert_eq!(state(&harness, cx), (None, None, "苹果".to_owned()));
    assert!(book(&harness, cx, |book| book.commits.is_empty()));
    assert_eq!(active(&harness, cx), cell(0, 0));
    assert_eq!(focus(&harness, window, cx), (false, true));
    assert_eq!(heard(&harness, cx).last(), Some(&CellEditEvent::Cancelled));
}

#[gpui_kit::test]
async fn backspace_clears_and_edits_and_alt_enter_breaks_the_line(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    press("backspace", window, cx);
    assert_eq!(
        state(&harness, cx),
        (
            Some(EditMode::Enter),
            Some(EditSurface::Cell),
            String::new()
        )
    );
    type_text("上", window, cx);
    press("alt-enter", window, cx);
    type_text("下", window, cx);
    assert_eq!(state(&harness, cx).2, "上\n下");
    press("enter", window, cx);
    assert_eq!(
        book(&harness, cx, |book| book.cells[&cell(0, 0)].clone()),
        "上\n下"
    );
}

#[gpui_kit::test]
async fn ctrl_enter_keeps_the_text_in_every_selected_cell(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    press("shift-right shift-down", window, cx);
    let grid = grid(&harness, cx);
    let selected = cx.update(|cx| grid.read(cx).selection().clone());
    type_text("7", window, cx);
    press("secondary-enter", window, cx);
    assert_eq!(
        book(&harness, cx, |book| book.commits.clone()),
        vec![CellCommit {
            cell: cell(0, 0),
            text: "7".into(),
            to_selection: true,
            ranges: vec![GridRange::new(cell(0, 0), cell(1, 1))],
            then: CommitMove::Stay,
        }]
    );
    let after = cx.update(|cx| grid.read(cx).selection().clone());
    assert_eq!(after, selected, "the selection stays");
}

#[gpui_kit::test]
async fn a_run_of_tabs_then_enter_returns_to_the_column_it_started_in(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    press("down down", window, cx);
    type_text("a", window, cx);
    press("tab", window, cx);
    type_text("b", window, cx);
    press("tab", window, cx);
    type_text("c", window, cx);
    press("enter", window, cx);
    assert_eq!(active(&harness, cx), cell(3, 0));
}

#[gpui_kit::test]
async fn what_the_delegate_refuses_stays_in_the_field_with_why(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx, false).await;
    let grid = grid(&harness, cx);
    cx.update(|cx| {
        grid.update(cx, |grid, _| {
            grid.delegate_mut().refused = Some("abc".into())
        })
    });
    type_text("abc", window, cx);
    press("enter", window, cx);
    assert_eq!(
        state(&harness, cx),
        (
            Some(EditMode::Enter),
            Some(EditSurface::Cell),
            "abc".to_owned()
        )
    );
    assert_eq!(
        focus(&harness, window, cx),
        (true, false),
        "the field keeps the focus"
    );
    assert_eq!(active(&harness, cx), cell(0, 0), "the cell stays");
    let edit = edit(&harness, cx);
    assert_eq!(
        cx.update(|cx| edit.read(cx).error()),
        Some("这里只能填数字".into())
    );
    with_window(window, cx, |window, _| {
        let said = window.find("grid-edit-error");
        assert_eq!(said.role(), Some(Role::Alert));
        assert_eq!(said.label(), Some("这里只能填数字"));
    });
    // A click elsewhere is refused the same way.
    let b3 = cx.update(|cx| grid.read(cx).cell_bounds(cell(2, 1)).expect("B3 in view"));
    with_window(window, cx, |window, cx| {
        window.click_at(
            "data-grid",
            b3.center() - window.find("data-grid").bounds().origin,
            cx,
        )
    });
    settle(window, cx);
    assert_eq!(active(&harness, cx), cell(0, 0));
    assert!(state(&harness, cx).0.is_some());
    // Typing again: the message goes, and the text is kept.
    with_window(window, cx, |window, cx| window.press("backspace", cx));
    type_text("1", window, cx);
    assert_eq!(cx.update(|cx| edit.read(cx).error()), None);
    with_window(window, cx, |window, _| {
        assert!(window.try_find("grid-edit-error").is_none());
    });
    press("enter", window, cx);
    assert_eq!(state(&harness, cx).0, None);
    assert_eq!(
        book(&harness, cx, |book| book.cells[&cell(0, 0)].clone()),
        "ab1"
    );
}

#[gpui_kit::test]
async fn a_click_elsewhere_keeps_the_text_and_a_double_click_edits(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    let grid = grid(&harness, cx);
    type_text("留", window, cx);
    let b3 = cx.update(|cx| grid.read(cx).cell_bounds(cell(2, 1)).expect("B3 in view"));
    let origin = with_window(window, cx, |window, _| {
        window.find("data-grid").bounds().origin
    });
    with_window(window, cx, |window, cx| {
        window.click_at("data-grid", b3.center() - origin, cx)
    });
    settle(window, cx);
    assert_eq!(state(&harness, cx).0, None);
    assert_eq!(active(&harness, cx), cell(2, 1));
    let commit = book(&harness, cx, |book| book.commits[0].clone());
    assert_eq!(
        (commit.cell, commit.text.as_str(), commit.then),
        (cell(0, 0), "留", CommitMove::Stay)
    );
    let a2 = cx.update(|cx| grid.read(cx).cell_bounds(cell(1, 0)).expect("A2 in view"));
    with_window(window, cx, |window, cx| {
        window.double_click_at_offset(a2.center() - origin, cx)
    });
    settle(window, cx);
    assert_eq!(
        state(&harness, cx),
        (
            Some(EditMode::Edit),
            Some(EditSurface::Cell),
            "42".to_owned()
        )
    );
    assert_eq!(active(&harness, cx), cell(1, 0));
}

/// A double click at `at` from the grid's top left.
trait DoubleClickAt {
    fn double_click_at_offset(&mut self, at: gpui_kit::Point<gpui_kit::Pixels>, cx: &mut App);
}

impl DoubleClickAt for Window {
    fn double_click_at_offset(&mut self, at: gpui_kit::Point<gpui_kit::Pixels>, cx: &mut App) {
        self.click_with_options(
            "data-grid",
            gpui_kit::test::ClickOptions::new()
                .with_offset(at)
                .with_count(2),
            cx,
        );
    }
}

#[gpui_kit::test]
async fn a_grid_only_read_and_a_locked_cell_are_not_edited(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    let grid = grid(&harness, cx);
    cx.update(|cx| grid.update(cx, |grid, cx| grid.set_read_only(true, cx)));
    settle(window, cx);
    type_text("a", window, cx);
    press("f2 backspace", window, cx);
    assert_eq!(state(&harness, cx).0, None);
    let started = with_window(window, cx, |window, cx| {
        grid.update(cx, |grid, cx| grid.begin_edit(None, window, cx))
    });
    assert!(!started);
    assert_eq!(focus(&harness, window, cx), (false, true));

    cx.update(|cx| {
        grid.update(cx, |grid, cx| {
            grid.set_read_only(false, cx);
            grid.delegate_mut().locked = Some(cell(0, 0));
        })
    });
    settle(window, cx);
    type_text("a", window, cx);
    press("f2", window, cx);
    assert_eq!(state(&harness, cx).0, None);
    press("down", window, cx);
    type_text("a", window, cx);
    assert_eq!(state(&harness, cx).0, Some(EditMode::Enter));
    // Made read only while editing: the text is let go of.
    cx.update(|cx| grid.update(cx, |grid, cx| grid.set_read_only(true, cx)));
    settle(window, cx);
    assert_eq!(state(&harness, cx).0, None);
    assert!(book(&harness, cx, |book| book.commits.is_empty()));
}

#[gpui_kit::test]
async fn the_first_composition_of_an_input_method_starts_editing_and_goes_on_in_the_field(
    cx: &mut TestAppContext,
) {
    let (window, harness) = open(cx, false).await;
    let grid = grid(&harness, cx);
    let edit = edit(&harness, cx);
    let bounds = cx.update(|cx| grid.read(cx).cell_bounds(cell(0, 0)).expect("A1 in view"));
    // The platform's text input goes to the grid while it has the focus.
    with_window(window, cx, |window, cx| {
        let mut ime = TestInput::new(ElementInputHandler::new(bounds, grid.clone()), window);
        assert_eq!(ime.marked_text_range(cx), None);
        ime.compose_text(None, "n", Some(1..1), cx);
        assert_eq!(
            ime.marked_text_range(cx),
            Some(0..1),
            "the grid passes it on"
        );
    });
    settle(window, cx);
    assert_eq!(
        state(&harness, cx),
        (
            Some(EditMode::Enter),
            Some(EditSurface::Cell),
            "n".to_owned()
        )
    );
    assert_eq!(focus(&harness, window, cx), (true, false));
    // Once the field is drawn, the platform talks to it: the composition
    // is there, marked, and goes on.
    let input = cx.update(|cx| edit.read(cx).input().clone());
    with_window(window, cx, |window, cx| {
        let mut ime = TestInput::new(ElementInputHandler::new(bounds, input.clone()), window);
        assert_eq!(ime.marked_text_range(cx), Some(0..1));
        ime.compose_text(None, "ni", Some(2..2), cx);
        assert_eq!(ime.marked_text_range(cx), Some(0..2));
        ime.commit_text("你", cx);
        assert_eq!(ime.marked_text_range(cx), None);
    });
    settle(window, cx);
    assert_eq!(state(&harness, cx).2, "你");
    type_text("好", window, cx);
    press("enter", window, cx);
    assert_eq!(
        book(&harness, cx, |book| book.cells[&cell(0, 0)].clone()),
        "你好"
    );

    // A whole text committed at once, as an input method's first word.
    with_window(window, cx, |window, cx| {
        let bounds = grid.read(cx).cell_bounds(cell(1, 0)).expect("A2 in view");
        let mut ime = TestInput::new(ElementInputHandler::new(bounds, grid.clone()), window);
        ime.commit_text("中文", cx);
    });
    settle(window, cx);
    assert_eq!(state(&harness, cx).2, "中文");
    press("escape", window, cx);

    // Only read: the grid takes no text.
    cx.update(|cx| grid.update(cx, |grid, cx| grid.set_read_only(true, cx)));
    settle(window, cx);
    with_window(window, cx, |window, cx| {
        let mut ime = TestInput::new(ElementInputHandler::new(bounds, grid.clone()), window);
        ime.compose_text(None, "n", Some(1..1), cx);
        assert_eq!(ime.marked_text_range(cx), None);
    });
    assert_eq!(state(&harness, cx).0, None);
}

#[gpui_kit::test]
async fn the_copy_keys_ask_the_delegate_and_outline_what_was_copied(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    let grid = grid(&harness, cx);
    press("shift-down", window, cx);
    press("secondary-c", window, cx);
    let copied = GridRange::new(cell(0, 0), cell(1, 0));
    let (copies, marquee) = cx.update(|cx| {
        let grid = grid.read(cx);
        (grid.delegate().copies.clone(), grid.copy_marquee())
    });
    assert_eq!(copies.len(), 1);
    assert!(!copies[0].1, "copied, not cut");
    assert_eq!(copies[0].0.last(), copied);
    assert_eq!(marquee, Some(copied));
    press("escape", window, cx);
    assert_eq!(cx.update(|cx| grid.read(cx).copy_marquee()), None);

    press("secondary-x", window, cx);
    assert!(book(&harness, cx, |book| book.copies[1].1), "cut");
    press("right", window, cx);
    press("secondary-v", window, cx);
    let (pastes, marquee) = cx.update(|cx| {
        let grid = grid.read(cx);
        (grid.delegate().pastes.clone(), grid.copy_marquee())
    });
    assert_eq!(pastes.len(), 1);
    assert_eq!(pastes[0].active(), cell(0, 1));
    assert_eq!(marquee, None, "what was cut is let go of once pasted");

    // While editing, the keys are the field's.
    press("secondary-c", window, cx);
    type_text("q", window, cx);
    assert_eq!(
        cx.update(|cx| grid.read(cx).copy_marquee()),
        None,
        "editing lets it go"
    );
    press("secondary-a secondary-c secondary-v", window, cx);
    assert_eq!(
        book(&harness, cx, |book| (book.copies.len(), book.pastes.len())),
        (3, 1)
    );
    press("escape", window, cx);

    // Only read: copying still works, cutting and pasting do not.
    cx.update(|cx| grid.update(cx, |grid, cx| grid.set_read_only(true, cx)));
    settle(window, cx);
    press("secondary-x secondary-v secondary-c", window, cx);
    assert_eq!(
        book(&harness, cx, |book| (book.copies.len(), book.pastes.len())),
        (4, 1)
    );
}

#[gpui_kit::test]
async fn a_screen_reader_hears_the_field_named_by_its_cell(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    press("right", window, cx);
    type_text("k", window, cx);
    let _ = harness;
    with_window(window, cx, |window, _| {
        use gpui_kit::test::TestQueryExt as _;
        let fields = window.find_all_by_role(Role::TextInput);
        assert_eq!(fields.len(), 1);
        assert_eq!(fields[0].label(), Some("B1"));
        assert_eq!(fields[0].value(), Some("k"));
    });
}

/// The field's height, and how tall one line of the grid's text is, at the
/// grid's zoom.
fn field_and_line(
    harness: &Entity<Harness>,
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
) -> (Bounds<gpui_kit::Pixels>, gpui_kit::Pixels) {
    let grid = grid(harness, cx);
    let zoom = cx.update(|cx| grid.read(cx).zoom());
    let field = with_window(window, cx, |window, _| window.find("grid-editor").bounds());
    (field, px(14. * 1.25) * zoom)
}

#[gpui_kit::test]
async fn the_field_over_a_cell_fits_its_text_on_one_line_at_every_zoom(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    let grid = grid(&harness, cx);
    for zoom in [0.75, 1., 1.25, 1.5, 2.] {
        cx.update(|cx| grid.update(cx, |grid, cx| grid.set_zoom(zoom, cx)));
        settle(window, cx);
        for text in [
            "=sum(b2:b5)/round(e6,",
            "=A1",
            "苹果和香蕉的价钱",
            "=IF(A1>0,\"是\",\"否\")",
            "Wwwwwwwwwwwwww",
        ] {
            with_window(window, cx, |window, cx| {
                grid.update(cx, |grid, cx| {
                    grid.begin_edit(Some(text.into()), window, cx)
                });
            });
            settle(window, cx);
            let (field, line) = field_and_line(&harness, window, cx);
            let cell = cx
                .update(|cx| grid.read(cx).cell_bounds(cell(0, 0)))
                .expect("A1 is in view");
            assert!(
                field.size.height < line * 1.5,
                "{text:?} at {zoom}: the field is {:?} tall, a line {line:?}",
                field.size.height
            );
            // Wider than its cell, the field grows over the next ones.
            assert!(field.left() >= cell.left() - px(1.));
            if text != "=A1" {
                assert!(field.size.width > cell.size.width, "{text:?} at {zoom}");
            }
            press("escape", window, cx);
        }
    }
}

#[gpui_kit::test]
async fn the_field_wraps_only_at_the_grids_right_edge(cx: &mut TestAppContext) {
    let (window, harness) = open(cx, false).await;
    let grid = grid(&harness, cx);
    // A cell near the right edge of the view: the formula reaches it.
    cx.update(|cx| {
        grid.update(cx, |grid, cx| {
            grid.set_selection(GridSelection::cell(cell(3, 10)), cx)
        })
    });
    settle(window, cx);
    let view = with_window(window, cx, |window, _| window.find("data-grid").bounds());
    with_window(window, cx, |window, cx| {
        grid.update(cx, |grid, cx| {
            grid.begin_edit(Some("=sum(b2:b5)/round(e6,2)*100".into()), window, cx)
        });
    });
    settle(window, cx);
    let (field, line) = field_and_line(&harness, window, cx);
    assert!(field.size.height > line * 1.5, "it wraps: {field:?}");
    assert!(
        field.right() <= view.right() + px(1.) && field.right() > view.right() - px(16.),
        "as wide as the room to the grid's edge: {field:?} in {view:?}"
    );
}
