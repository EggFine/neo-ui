// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Point mode, as in Excel: while a formula is typed over a cell, an arrow
//! or a click after an operator puts a cell's reference into the text, and
//! the arrows (Shift to stretch) or a drag move it; the references a
//! formula holds, outlined in their colours on the sheet and their text in
//! the same colours where the formula is typed; and the names of
//! functions offered as one is typed.

use std::ops::Range;

use gpui_kit::{Context, EntityInputHandler as _, Hsla, Window, rgb};

use super::DataGrid;
use super::delegate::GridDelegate;
use super::edit::{Complete, Completion, EditSurface, Pointing};
use super::frame::Inks;
use super::keys::{self, Command};
use super::selection::GridSelection;
use super::types::{Direction, FormulaReference, GridCell, GridRange};
use crate::contrast::{TEXT_CONTRAST, readable};

/// The most function names offered at once.
const MOST_NAMES: usize = 8;

/// The word of a function's name that ends at `caret` in a formula, and
/// where it starts: letters, digits, `.` and `_`, starting with a letter,
/// after `=` or an operator.
fn name_before(text: &str, caret: usize) -> Option<(usize, &str)> {
    if !text.starts_with('=') {
        return None;
    }
    let before = text.get(..caret)?;
    let start = before
        .char_indices()
        .rev()
        .take_while(|(_, ch)| ch.is_alphanumeric() || *ch == '.' || *ch == '_')
        .last()
        .map(|(at, _)| at)?;
    let word = &before[start..];
    let first = word.chars().next()?;
    (first.is_alphabetic() && super::edit::pointable(text, start)).then_some((start, word))
}

/// The colours references are outlined in, one after another, as Excel
/// gives them: the boxes on the sheet and the references' text in the
/// field.
const REFERENCE_INKS: [u32; 7] = [
    0x1f6fd1, 0xd13438, 0x8a3ffc, 0x107c10, 0x00838f, 0xca5010, 0xc239b3,
];

/// The colour of a formula's `ix`th reference on this sheet, taken towards
/// `ink` (the text's colour there) as far as text needs to read on
/// `background`: on white paper each is as Excel gives it.
pub(crate) fn reference_ink(ix: usize, background: Hsla, ink: Hsla) -> Hsla {
    let base = Hsla::from(rgb(REFERENCE_INKS[ix % REFERENCE_INKS.len()]));
    readable(base, background, ink, TEXT_CONTRAST)
}

/// Where each reference on this sheet is in the formula `text`, and its
/// colour on `background` with `ink` for the rest of the text: what the
/// field, or what shows its text, colours. Spans that no longer fall on
/// the text's characters are left out.
pub(crate) fn reference_runs(
    text: &str,
    references: &[FormulaReference],
    background: Hsla,
    ink: Hsla,
) -> Vec<(Range<usize>, Hsla)> {
    references
        .iter()
        .filter(|reference| reference.this_sheet)
        .enumerate()
        .filter(|(_, reference)| {
            let span = &reference.span;
            span.start < span.end
                && span.end <= text.len()
                && text.is_char_boundary(span.start)
                && text.is_char_boundary(span.end)
        })
        .map(|(ix, reference)| (reference.span.clone(), reference_ink(ix, background, ink)))
        .collect()
}

/// A range to outline for a reference: its colour, and whether it is
/// dashed, as the one being pointed at is.
pub(crate) struct ReferenceBox {
    pub(crate) range: GridRange,
    pub(crate) ink: Hsla,
    pub(crate) dashed: bool,
}

impl<D: GridDelegate> DataGrid<D> {
    /// An arrow that points: from what is pointed at, or from the cell
    /// being edited; with `extend`, the anchor stays and the range
    /// stretches.
    pub(crate) fn point(
        &mut self,
        dir: Direction,
        extend: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (pointing, cell, caret) = {
            let edit = self.edit.read(cx);
            (
                edit.pointing().cloned(),
                edit.editing_cell(),
                edit.input().read(cx).cursor(),
            )
        };
        let Some(cell) = cell else {
            return;
        };
        let (anchor, lead, span) = match pointing {
            Some(pointing) => (pointing.anchor, pointing.lead, pointing.span),
            None => (cell, cell, caret..caret),
        };
        let moved = self
            .with_nav(cx, |nav| {
                keys::apply(
                    &GridSelection::cell(lead),
                    Command::Move(dir),
                    nav,
                    &mut None,
                )
            })
            .map_or(lead, |moved| moved.active());
        let anchor = if extend { anchor } else { moved };
        self.point_at(anchor, moved, span, window, cx);
    }

    /// A click on `at` while a formula may point: its reference goes in
    /// (with `shift`, the range from what was pointed at). Returns whether
    /// the click pointed.
    pub(crate) fn point_click(
        &mut self,
        at: GridCell,
        shift: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        let (can, pointing, caret) = {
            let edit = self.edit.read(cx);
            (
                edit.can_point(cx),
                edit.pointing().cloned(),
                edit.input().read(cx).cursor(),
            )
        };
        if !can {
            return false;
        }
        let (anchor, span) = match pointing {
            Some(pointing) => (if shift { pointing.anchor } else { at }, pointing.span),
            None => (at, caret..caret),
        };
        self.point_at(anchor, at, span, window, cx);
        true
    }

    /// A drag that started pointing, now over `at`.
    pub(crate) fn point_drag(&mut self, at: GridCell, window: &mut Window, cx: &mut Context<Self>) {
        let Some(pointing) = self.edit.read(cx).pointing().cloned() else {
            return;
        };
        if pointing.lead != at {
            self.point_at(pointing.anchor, at, pointing.span, window, cx);
        }
    }

    /// Puts the reference of `anchor` to `lead` (grown over merges) in
    /// place of `span` in the text, the caret after it.
    fn point_at(
        &mut self,
        anchor: GridCell,
        lead: GridCell,
        span: std::ops::Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.merges.expand(GridRange::new(anchor, lead));
        let reference = self.delegate.reference_text(range, cx);
        let input = self.edit.read(cx).input().clone();
        let same = input.read(cx).value().get(span.clone()) == Some(reference.as_ref());
        if same {
            // At the sheet's edge: the text stays as it is.
            input.update(cx, |input, cx| {
                input.set_selected_range(span.end..span.end, cx)
            });
        } else {
            self.edit.update(cx, |edit, _| edit.expect_change());
            input.update(cx, |input, cx| {
                input.set_selected_range(span.clone(), cx);
                input.replace_text_in_range(None, &reference, window, cx);
            });
        }
        let pointing = Pointing {
            span: span.start..span.start + reference.len(),
            anchor,
            lead,
        };
        self.edit.update(cx, |edit, cx| edit.pointed(pointing, cx));
        self.reveal = Some(lead);
        cx.notify();
    }

    /// Offers the function names that start with the word being typed,
    /// over the cell.
    pub(crate) fn offer_names(&self, cx: &mut Context<Self>) {
        let edit = self.edit.read(cx);
        let input = edit.input().read(cx);
        let (text, caret) = (input.value(), input.cursor());
        let over_cell = edit.surface() == Some(EditSurface::Cell);
        let offered = over_cell
            .then(|| name_before(&text, caret))
            .flatten()
            .and_then(|(start, word)| {
                let word = word.to_uppercase();
                let names: Vec<_> = self
                    .delegate
                    .function_names()
                    .iter()
                    .filter(|name| name.to_uppercase().starts_with(&word))
                    .take(MOST_NAMES)
                    .cloned()
                    .collect();
                // A name typed out in full needs no offer.
                let whole = names.len() == 1 && names[0].to_uppercase() == word;
                (!names.is_empty() && !whole).then_some(Completion {
                    start,
                    names,
                    at: 0,
                })
            });
        self.edit
            .update(cx, |edit, cx| edit.set_completion(offered, cx));
    }

    /// What the keys, or a click, ask of the names offered.
    pub(crate) fn complete(&mut self, ask: Complete, window: &mut Window, cx: &mut Context<Self>) {
        let Some(offered) = self.edit.read(cx).completion().cloned() else {
            return;
        };
        let count = offered.names.len();
        let pick = match ask {
            Complete::Next | Complete::Previous => {
                let at = if ask == Complete::Next {
                    (offered.at + 1) % count
                } else {
                    (offered.at + count - 1) % count
                };
                let moved = Completion { at, ..offered };
                self.edit
                    .update(cx, |edit, cx| edit.set_completion(Some(moved), cx));
                return;
            }
            Complete::Close => {
                self.edit
                    .update(cx, |edit, cx| edit.set_completion(None, cx));
                return;
            }
            Complete::Accept => offered.at,
            Complete::Pick(at) => at,
        };
        let input = self.edit.read(cx).input().clone();
        let caret = input.read(cx).cursor();
        let name = offered.names.get(pick).cloned();
        let still = name_before(&input.read(cx).value(), caret)
            .is_some_and(|(start, _)| start == offered.start);
        self.edit
            .update(cx, |edit, cx| edit.set_completion(None, cx));
        if let Some(name) = name.filter(|_| still) {
            input.update(cx, |input, cx| {
                input.set_selected_range(offered.start..caret, cx);
                input.replace_text_in_range(None, &format!("{name}("), window, cx);
            });
        }
    }

    /// The ranges to outline for the formula being typed: each reference
    /// the delegate finds, in its colour, and what is pointed at, dashed.
    pub(crate) fn reference_boxes(&self, cx: &gpui_kit::App) -> Vec<ReferenceBox> {
        let edit = self.edit.read(cx);
        if !edit.is_editing() {
            return Vec::new();
        }
        let inks = Inks::new(self.paper, cx);
        let ink = |ix: usize| reference_ink(ix, inks.paper, inks.ink);
        let mut boxes: Vec<ReferenceBox> = edit
            .references()
            .iter()
            .filter(|reference| reference.this_sheet)
            .enumerate()
            .map(|(ix, reference)| ReferenceBox {
                range: reference.range,
                ink: ink(ix),
                dashed: false,
            })
            .collect();
        if let Some(pointing) = edit.pointing() {
            let range = self
                .merges
                .expand(GridRange::new(pointing.anchor, pointing.lead));
            let ix = edit
                .references()
                .iter()
                .filter(|reference| reference.this_sheet)
                .position(|reference| reference.span == pointing.span)
                .unwrap_or(boxes.len());
            boxes.push(ReferenceBox {
                range,
                ink: ink(ix),
                dashed: true,
            });
        }
        boxes
    }
}
