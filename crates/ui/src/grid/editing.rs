// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Editing in a grid's cells: starting (a key typed, F2, Backspace, a
//! double click, the first character an input method composes), the field
//! over the cell, keeping the text through the delegate and moving on, or
//! letting it go.
//!
//! While the grid has the focus and nothing is edited, it takes text from
//! the platform itself, as a text field does: so a typed key, and the first
//! composition of an input method, start editing and go on into the field.

use std::ops::Range;

use gpui_kit::base::{InputBase, RoleOverride, TestSupportExt as _, Textarea as BaseTextarea};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, radius_sm};

use super::delegate::GridDelegate;
use super::edit::{
    CellEdit, CellEditEvent, Complete, EDITOR_CONTEXT, EditAsk, EditMode, EditSurface,
};
use super::frame::{CELL_PAD, Inks, LINE_HEIGHT, measure};
use super::hit::Geometry;
use super::keys::Command;
use super::types::{CellCommit, CommitMove, Direction, GridRange, a1_cell};
use super::{DataGrid, Drag};
use crate::input::field_accessibility;
use crate::ui_text;

/// The most rows the field over a cell grows to before it scrolls.
const MOST_ROWS: usize = 40;

/// The room the kit's text field keeps at its right for the caret: it wraps
/// its text this far short of its width (the kit's `RIGHT_MARGIN`).
const CARET_ROOM: f32 = 10.;

/// How much wider than its text the field over a cell must be for the text
/// to stay on one line: the padding (`pad`) and the border on both sides,
/// the caret's room, and a pixel for what measuring rounds away.
fn field_frame(pad: Pixels) -> Pixels {
    pad * 2. + px(2.) + px(CARET_ROOM) + px(1.)
}

impl<D: GridDelegate> DataGrid<D> {
    /// What is being typed into a cell, to show in a
    /// [`FormulaBar`](super::FormulaBar) or to watch.
    pub fn edit(&self) -> Entity<CellEdit> {
        self.edit.clone()
    }

    /// Starts editing the active cell: from `initial`, replacing what the
    /// cell holds (Enter mode, as typing does), or with `None` from
    /// [`GridDelegate::edit_text`], the caret at its end (Edit mode, as F2
    /// does). Returns whether it started: not while editing already, in a
    /// grid that is only read, or in a cell that
    /// [`GridDelegate::is_editable`] refuses.
    pub fn begin_edit(
        &mut self,
        initial: Option<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        self.start_edit(initial, EditSurface::Cell, window, cx)
    }

    /// Lets go of what is being typed: the cell keeps what it held, and the
    /// grid takes the focus back.
    pub fn cancel_edit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit.read(cx).is_editing() {
            self.end_edit(CellEditEvent::Cancelled, window, cx);
        }
    }

    /// Keeps what is being typed, as Enter does with `CommitMove::Down`:
    /// the delegate's [`commit`](GridDelegate::commit), then the active cell
    /// moves `then`. An `Err` keeps the field open, saying why.
    pub fn commit_edit(
        &mut self,
        then: CommitMove,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), SharedString> {
        let after = match then {
            CommitMove::Down => Some(Command::Enter { back: false }),
            CommitMove::Up => Some(Command::Enter { back: true }),
            CommitMove::Right => Some(Command::Tab { back: false }),
            CommitMove::Left => Some(Command::Tab { back: true }),
            CommitMove::Stay => None,
        };
        self.commit_with(then, false, after, window, cx)
    }

    /// What a field's keys or the formula bar ask.
    pub(crate) fn asked(&mut self, ask: EditAsk, window: &mut Window, cx: &mut Context<Self>) {
        match ask {
            EditAsk::Commit {
                then,
                to_selection: true,
            } => {
                self.commit_with(then, true, None, window, cx).ok();
            }
            EditAsk::Commit { then, .. } => {
                self.commit_edit(then, window, cx).ok();
            }
            EditAsk::Arrow(dir) => {
                let then = match dir {
                    Direction::Up => CommitMove::Up,
                    Direction::Down => CommitMove::Down,
                    Direction::Left => CommitMove::Left,
                    Direction::Right => CommitMove::Right,
                };
                self.commit_with(then, false, Some(Command::Move(dir)), window, cx)
                    .ok();
            }
            EditAsk::Point { dir, extend } => self.point(dir, extend, window, cx),
            EditAsk::Complete(ask) => self.complete(ask, window, cx),
            EditAsk::Cancel if self.edit.read(cx).is_editing() => self.cancel_edit(window, cx),
            // Escape in the bar while nothing is edited: back to the grid.
            EditAsk::Cancel => window.focus(&self.focus, cx),
            EditAsk::ToggleMode => {
                let next = match self.edit.read(cx).mode() {
                    Some(EditMode::Edit) => EditMode::Enter,
                    Some(_) => EditMode::Edit,
                    None => return,
                };
                self.edit.update(cx, |edit, cx| edit.set_mode(next, cx));
            }
            EditAsk::Surface(surface) => {
                if self.edit.read(cx).is_editing() {
                    self.edit
                        .update(cx, |edit, cx| edit.set_surface(surface, cx));
                    cx.notify();
                } else {
                    self.start_edit(None, surface, window, cx);
                }
            }
        }
    }

    pub(crate) fn start_edit(
        &mut self,
        initial: Option<SharedString>,
        surface: EditSurface,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let cell = self.selection.active();
        if self.edit.read(cx).is_editing() || self.read_only || !self.delegate.is_editable(cell, cx)
        {
            return false;
        }
        let (mode, text) = match initial {
            Some(text) if surface == EditSurface::Cell => (EditMode::Enter, text),
            Some(text) => (EditMode::Edit, text),
            None => (EditMode::Edit, self.delegate.edit_text(cell, cx)),
        };
        // Editing lets go of what was copied, as in Excel.
        self.marquee = None;
        self.edit.update(cx, |edit, cx| {
            edit.start(cell, mode, surface, text, window, cx)
        });
        let input = self.edit.read(cx).input().clone();
        input.update(cx, |input, cx| input.focus(window, cx));
        self.reveal = Some(cell);
        cx.notify();
        true
    }

    /// Keeps the text, then runs `after` from the cell it was kept in.
    fn commit_with(
        &mut self,
        then: CommitMove,
        to_selection: bool,
        after: Option<Command>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Result<(), SharedString> {
        let (cell, text) = {
            let edit = self.edit.read(cx);
            (edit.editing_cell(), edit.text(cx))
        };
        let Some(cell) = cell else {
            return Ok(());
        };
        let ranges = if to_selection {
            self.selection.ranges().to_vec()
        } else {
            Vec::new()
        };
        let commit = CellCommit {
            cell,
            text: text.to_string(),
            to_selection,
            ranges,
            then,
        };
        match self.delegate.commit(commit, window, cx) {
            Ok(()) => {
                self.end_edit(CellEditEvent::Committed, window, cx);
                if let Some(command) = after {
                    self.run(command, window, cx);
                }
                Ok(())
            }
            Err(message) => {
                self.edit
                    .update(cx, |edit, cx| edit.fail(message.clone(), cx));
                let input = self.edit.read(cx).input().clone();
                input.update(cx, |input, cx| input.focus(window, cx));
                cx.notify();
                Err(message)
            }
        }
    }

    /// Ends editing with `event`; the grid takes the focus back.
    fn end_edit(&mut self, event: CellEditEvent, window: &mut Window, cx: &mut Context<Self>) {
        self.edit.update(cx, |edit, cx| edit.finish(event, cx));
        self.spill_found.borrow_mut().clear();
        window.focus(&self.focus, cx);
        self.sync_edit(cx);
        cx.notify();
    }

    /// Ends editing without a word, when the grid is changed under it.
    pub(crate) fn drop_edit(&mut self, cx: &mut Context<Self>) {
        self.edit
            .update(cx, |edit, cx| edit.finish(CellEditEvent::Cancelled, cx));
    }

    /// Tells the edit what the bar shows while nothing is edited.
    pub(crate) fn sync_edit(&self, cx: &mut Context<Self>) {
        let target = self.selection.active();
        let shown = self.delegate.edit_text(target, cx);
        let editable = !self.read_only && self.delegate.is_editable(target, cx);
        let name = self.name_text();
        self.edit
            .update(cx, |edit, cx| edit.sync(target, shown, name, editable, cx));
    }

    /// What the name box shows, as Excel's does: the size of the range a
    /// drag is making while it is made, and otherwise the active cell, the
    /// top left of a merge (a whole column shows its active cell too).
    pub(crate) fn name_text(&self) -> SharedString {
        let single = self.selection.is_single(&self.merges);
        if !single && matches!(self.drag, Some(Drag::Cells | Drag::Columns | Drag::Rows)) {
            let last = self.selection.last();
            let rows = u64::from(last.end.row - last.start.row) + 1;
            let cols = u64::from(last.end.col - last.start.col) + 1;
            ui_text!("grid.size", rows = rows, cols = cols)
        } else {
            a1_cell(self.selection.active())
        }
    }

    /// The references in a formula being typed, for colouring them.
    pub(crate) fn found_references(&self, cx: &mut Context<Self>) {
        let text = self.edit.read(cx).text(cx);
        let references = if text.starts_with('=') {
            self.delegate.formula_references(&text, cx)
        } else {
            Vec::new()
        };
        self.edit
            .update(cx, |edit, cx| edit.set_references(references, cx));
    }

    /// The field over the cell being edited, growing right as its text
    /// does; or, while the formula bar has it, the text the bar is typing.
    pub(crate) fn editor_overlay(
        &mut self,
        geometry: &Geometry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let (cell, surface, error, input, text, offered) = {
            let edit = self.edit.read(cx);
            (
                edit.editing_cell()?,
                edit.surface()?,
                edit.error(),
                edit.input().clone(),
                edit.text(cx),
                edit.completion().cloned(),
            )
        };
        let range = self.merges.at(cell).unwrap_or(GridRange::cell(cell));
        let bounds = geometry.range_bounds(&self.rows, &self.cols, range);
        let view = geometry.bounds;
        let origin = view.origin;
        let zoom = self.zoom;
        let look = self.delegate.cell(cell, cx).and_then(|view| view.look);
        let inks = Inks::new(self.paper, cx);
        let family = look
            .as_ref()
            .and_then(|look| look.font.clone())
            .or_else(|| self.font.clone())
            .unwrap_or_else(|| window.text_style().font_family.clone());
        let size = look
            .as_ref()
            .and_then(|look| look.size)
            .unwrap_or(self.font_size)
            * zoom;
        let mut font = gpui_kit::font(family.clone());
        if look.as_ref().is_some_and(|look| look.bold) {
            font.weight = FontWeight::BOLD;
        }
        if look.as_ref().is_some_and(|look| look.italic) {
            font.style = FontStyle::Italic;
        }
        let fill = look
            .as_ref()
            .and_then(|look| look.fill)
            .unwrap_or(inks.paper);
        let ink = look
            .as_ref()
            .and_then(|look| look.color)
            .unwrap_or(inks.ink);
        let wrap = look.as_ref().is_some_and(|look| look.wrap);
        let pad = px(CELL_PAD * zoom);
        // As wide as the cell, or as the text with the field's frame round
        // it, growing right over the next cells as far as the grid's right
        // edge, where it wraps; a cell that wraps keeps its width.
        let widest = text
            .split('\n')
            .map(|line| measure(window, line, &font, size))
            .fold(px(0.), Pixels::max);
        let room = (view.right() - bounds.left()).max(bounds.size.width);
        let width = if wrap {
            bounds.size.width
        } else {
            (widest + field_frame(pad))
                .ceil()
                .max(bounds.size.width)
                .min(room)
        };
        let left = bounds.left() - origin.x;
        let near_bottom = bounds.bottom() + px(48.) > view.bottom();

        let edit = self.edit.clone();
        let body = match surface {
            EditSurface::Cell => {
                self.edit
                    .update(cx, |edit, cx| edit.set_rows(1, MOST_ROWS, cx));
                // The references in the colours of their boxes, readable on
                // the cell.
                CellEdit::colour_field(&self.edit, fill, ink, cx);
                let focused = input.read(cx).focus_handle(cx).is_focused(window);
                let said = a1_cell(cell);
                input.update(cx, |state, _| {
                    let accessibility =
                        field_accessibility(&state.presentation(), Role::TextInput, Some(said));
                    state.set_accessibility(accessibility);
                });
                let field = InputBase::new(("grid-editor-field", input.entity_id().as_u64()))
                    .focused(focused)
                    .w_full()
                    .min_w_0()
                    .flex()
                    .role(RoleOverride::Presentational)
                    .child(BaseTextarea::new(&input));
                super::edit::with_editor_keys(
                    div()
                        .id("grid-editor")
                        .test_support()
                        .key_context(EDITOR_CONTEXT),
                    &edit,
                )
                .child(field)
                .into_any_element()
            }
            // The bar has the field: the cell shows what it types, and a
            // click brings the field back.
            EditSurface::Bar => div()
                .id("grid-edit-mirror")
                .test_support()
                .cursor_text()
                .whitespace_normal()
                .child(self.edit.read(cx).mirror(fill, ink, cx))
                .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                    cx.stop_propagation();
                    CellEdit::ask(&edit, EditAsk::Surface(EditSurface::Cell), window, cx);
                })
                .into_any_element(),
        };
        let editor = div()
            .w(width)
            .min_h(bounds.size.height)
            .px(pad)
            .bg(fill)
            .text_color(ink)
            .text_size(size)
            .font_family(family)
            .when(font.weight == FontWeight::BOLD, |this| {
                this.font_weight(FontWeight::BOLD)
            })
            .when(font.style == FontStyle::Italic, |this| this.italic())
            .line_height(relative(LINE_HEIGHT))
            .border_1()
            .border_color(inks.outline)
            .occlude()
            .child(body);
        let theme = cx.theme();
        let (danger, danger_text) = (theme.danger, theme.danger_foreground);
        let (popover, popover_text, border) =
            (theme.popover, theme.popover_foreground, theme.border);
        let (accent, accent_text) = (theme.accent, theme.accent_foreground);
        // The function names that start with the word being typed.
        let names = offered
            .filter(|_| surface == EditSurface::Cell)
            .map(|offered| {
                let rows = offered.names.iter().enumerate().map(|(ix, name)| {
                    let edit = self.edit.clone();
                    let on = ix == offered.at;
                    div()
                        .id(("grid-edit-name", ix))
                        .test_support()
                        .role(Role::ListBoxOption)
                        .aria_label(name.clone())
                        .aria_selected(on)
                        .px_2()
                        .when(on, |this| this.bg(accent).text_color(accent_text))
                        .child(name.clone())
                        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                            window.prevent_default();
                            cx.stop_propagation();
                            let ask = EditAsk::Complete(Complete::Pick(ix));
                            CellEdit::ask(&edit, ask, window, cx);
                        })
                });
                div()
                    .id("grid-edit-names")
                    .test_support()
                    .role(Role::ListBox)
                    .aria_label(ui_text!("grid.functions"))
                    .min_w(rems(10.))
                    .py_1()
                    .rounded(radius_sm(cx))
                    .border_1()
                    .border_color(border)
                    .bg(popover)
                    .text_color(popover_text)
                    .text_size(CAPTION)
                    .shadow_md()
                    .occlude()
                    .children(rows)
            });
        // Said at once, as an alert is, by the field.
        let said_wrong = error.map(|message| {
            div()
                .id("grid-edit-error")
                .test_support()
                .role(Role::Alert)
                .aria_label(message.clone())
                .child(message)
                .max_w(rems(24.))
                .px_2()
                .py_1()
                .rounded(radius_sm(cx))
                .bg(danger)
                .text_color(danger_text)
                .text_size(CAPTION)
        });
        Some(
            div()
                .absolute()
                .left(left)
                .when(near_bottom, |this| {
                    this.bottom(view.bottom() - bounds.bottom())
                        .flex()
                        .flex_col_reverse()
                })
                .when(!near_bottom, |this| {
                    this.top(bounds.top() - origin.y).flex().flex_col()
                })
                .items_start()
                .gap_1()
                .child(editor)
                .children(names)
                .children(said_wrong)
                .into_any_element(),
        )
    }

    /// The field, while editing: what the platform's text input goes to.
    fn editing_input(&self, cx: &App) -> Option<Entity<gpui_kit::base::input::TextareaState>> {
        let edit = self.edit.read(cx);
        edit.is_editing().then(|| edit.input().clone())
    }

    /// Text from the platform while nothing is edited: start editing from
    /// nothing, and give the field the text.
    fn typed_in(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.edit.read(cx).is_editing() {
            return true;
        }
        self.start_edit(Some(SharedString::default()), EditSurface::Cell, window, cx)
    }
}

/// The grid's own text input, while it has the focus: the first text typed,
/// or composed by an input method, starts editing and goes into the field;
/// while editing, all of it is the field's.
impl<D: GridDelegate> EntityInputHandler for DataGrid<D> {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<String> {
        let input = self.editing_input(cx)?;
        input.update(cx, |input, cx| {
            input.text_for_range(range, adjusted, window, cx)
        })
    }

    fn selected_text_range(
        &mut self,
        ignore_disabled_input: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        match self.editing_input(cx) {
            Some(input) => input.update(cx, |input, cx| {
                input.selected_text_range(ignore_disabled_input, window, cx)
            }),
            None => Some(UTF16Selection {
                range: 0..0,
                reversed: false,
            }),
        }
    }

    fn marked_text_range(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Range<usize>> {
        let input = self.editing_input(cx)?;
        input.update(cx, |input, cx| input.marked_text_range(window, cx))
    }

    fn unmark_text(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(input) = self.editing_input(cx) {
            input.update(cx, |input, cx| input.unmark_text(window, cx));
        }
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let started = !self.edit.read(cx).is_editing();
        // A line or a tab is a key of the grid's, never the start of text.
        if started && (text.is_empty() || text.contains(['\n', '\r', '\t'])) {
            return;
        }
        if !self.typed_in(window, cx) {
            return;
        }
        let range = if started { None } else { range };
        if let Some(input) = self.editing_input(cx) {
            input.update(cx, |input, cx| {
                input.replace_text_in_range(range, text, window, cx)
            });
        }
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        new_text: &str,
        new_selected_range: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let started = !self.edit.read(cx).is_editing();
        if started && new_text.is_empty() {
            return;
        }
        // The first composition starts editing from nothing, and goes on
        // in the field as it is: the field holds it marked, so what the
        // input method sends next goes on with it there.
        if !self.typed_in(window, cx) {
            return;
        }
        let range = if started { None } else { range };
        if let Some(input) = self.editing_input(cx) {
            input.update(cx, |input, cx| {
                input.replace_and_mark_text_in_range(
                    range,
                    new_text,
                    new_selected_range,
                    window,
                    cx,
                )
            });
        }
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        element_bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        match self.editing_input(cx) {
            Some(input) => input.update(cx, |input, cx| {
                input.bounds_for_range(range_utf16, element_bounds, window, cx)
            }),
            // Where the input method's window goes: by the active cell.
            None => self.cell_bounds(self.selection.active()),
        }
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<usize> {
        let input = self.editing_input(cx)?;
        input.update(cx, |input, cx| {
            input.character_index_for_point(point, window, cx)
        })
    }

    fn accepts_text_input(&self, _: &mut Window, cx: &mut Context<Self>) -> bool {
        !self.read_only && self.delegate.is_editable(self.selection.active(), cx)
    }
}
