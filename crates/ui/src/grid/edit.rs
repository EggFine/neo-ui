// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What is being typed into a cell, shared by the grid and its formula bar:
//! one text field, shown over the cell or in the bar, never in both; the
//! other shows the same text.
//!
//! [`CellEdit`] is made by the [`DataGrid`](super::DataGrid), which starts
//! and ends editing; [`FormulaBar`](super::FormulaBar) shows it. Both draw
//! the field with the same keys (Excel's): Enter and Shift+Enter keep the
//! text and move down or up, Tab and Shift+Tab right or left, Ctrl+Enter
//! keeps it in every selected cell, Escape lets it go, Alt+Enter breaks the
//! line, F2 switches between Enter mode (the arrows keep the text and move)
//! and Edit mode (they move the caret). In Enter mode, an arrow after an
//! operator of a formula (`= + - * / ^ & ( , : < >`) points at a cell
//! instead (Point mode): its reference goes into the text, and the arrows
//! move it, with Shift stretch it to a range, until something is typed.
//! A function's name being typed in a formula offers the names that start
//! so: Up and Down choose, Tab puts the name in with its `(`, Escape lets
//! the list go. Where the caret is, [`CellEdit::caret`], is told as it
//! moves, for a hint about the argument being typed.

use std::ops::Range;
use std::rc::Rc;

use gpui_kit::base::input::{InputEvent, TextDecoration, TextareaState};
use gpui_kit::*;

use super::point::reference_runs;
use super::types::{CommitMove, Direction, FormulaReference, GridCell};

/// The key context the field is drawn in, over a cell or in the bar.
pub(crate) const EDITOR_CONTEXT: &str = "CellEditor";

/// Text in `colour`, as a reference of a formula is drawn.
fn coloured(colour: Hsla) -> HighlightStyle {
    HighlightStyle {
        color: Some(colour),
        ..HighlightStyle::default()
    }
}

actions!(
    cell_edit,
    [
        CommitDown,
        CommitUp,
        CommitRight,
        CommitLeft,
        CommitSelection,
        CancelEdit,
        LineBreak,
        ToggleMode,
        ArrowUp,
        ArrowDown,
        ArrowLeft,
        ArrowRight,
        ExtendUp,
        ExtendDown,
        ExtendLeft,
        ExtendRight,
    ]
);

/// What a reference may follow in a formula, for an arrow or a click to
/// point at a cell, as in Excel.
const POINT_AFTER: [char; 12] = ['=', '+', '-', '*', '/', '^', '&', '(', ',', ':', '<', '>'];

/// Whether an arrow or a click at `caret` in `text` points at a cell: a
/// formula, right after an operator.
pub(crate) fn pointable(text: &str, caret: usize) -> bool {
    text.starts_with('=')
        && text
            .get(..caret)
            .and_then(|before| before.chars().next_back())
            .is_some_and(|ch| POINT_AFTER.contains(&ch))
}

/// The function names offered for the word before the caret: where the
/// word starts (bytes), the names, and the one the keys are on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Completion {
    pub(crate) start: usize,
    pub(crate) names: Vec<SharedString>,
    pub(crate) at: usize,
}

/// What the keys ask of the names offered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Complete {
    Next,
    Previous,
    /// Tab: the name the keys are on.
    Accept,
    /// A click on a name.
    Pick(usize),
    /// Escape.
    Close,
}

/// The reference being pointed at: where it is in the text (bytes), and
/// the range, from its anchor to its lead.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Pointing {
    pub(crate) span: Range<usize>,
    pub(crate) anchor: GridCell,
    pub(crate) lead: GridCell,
}

/// Binds the field's keys, over the kit's own for a text field. Once, from
/// the grid's [`bind_keys`](super::bind_keys).
pub(crate) fn bind_editor_keys(cx: &mut App) {
    let context = Some("CellEditor > Input");
    let selection = if cx.platform_info().is_mac() {
        "cmd-enter"
    } else {
        "ctrl-enter"
    };
    cx.bind_keys([
        KeyBinding::new("enter", CommitDown, context),
        KeyBinding::new("shift-enter", CommitUp, context),
        KeyBinding::new("tab", CommitRight, context),
        KeyBinding::new("shift-tab", CommitLeft, context),
        KeyBinding::new(selection, CommitSelection, context),
        KeyBinding::new("escape", CancelEdit, context),
        KeyBinding::new("alt-enter", LineBreak, context),
        KeyBinding::new("f2", ToggleMode, context),
        KeyBinding::new("up", ArrowUp, context),
        KeyBinding::new("down", ArrowDown, context),
        KeyBinding::new("left", ArrowLeft, context),
        KeyBinding::new("right", ArrowRight, context),
        KeyBinding::new("shift-up", ExtendUp, context),
        KeyBinding::new("shift-down", ExtendDown, context),
        KeyBinding::new("shift-left", ExtendLeft, context),
        KeyBinding::new("shift-right", ExtendRight, context),
    ]);
}

/// What editing is doing, as Excel's status bar says it (Ready while
/// nothing is being edited: [`CellEdit::mode`] is `None`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EditMode {
    /// Typing replaced what the cell held: the arrows keep the text and
    /// move on, as Enter does.
    #[default]
    Enter,
    /// F2, a double click or the formula bar: the arrows move the caret.
    Edit,
    /// The arrows point at the cells a formula is to refer to.
    Point,
}

/// Where the text is being typed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EditSurface {
    /// Over the cell, growing to the right as the text does.
    #[default]
    Cell,
    /// In the formula bar.
    Bar,
}

/// What happened to the editing, for whoever shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum CellEditEvent {
    /// Editing started.
    Started,
    /// The text changed.
    Changed,
    /// The text was kept.
    Committed,
    /// The text was let go of.
    Cancelled,
    /// The mode or the surface changed.
    ModeChanged,
    /// The caret moved, in the text or on the screen: read
    /// [`CellEdit::caret`]. Told once each frame it was drawn somewhere
    /// else, so where it is on screen is the frame's.
    CaretMoved,
}

/// Where the caret of the field a cell is edited in is, while it is: see
/// [`CellEdit::caret`].
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct EditCaret {
    /// Where it is in the text, in bytes, as
    /// [`FormulaReference::span`] counts them.
    pub offset: usize,
    /// How many characters of the text come before it.
    pub chars: usize,
    /// The caret in the window, a line of text tall, as last drawn: under
    /// it is where a hint about the argument being typed goes. `None` until
    /// the field is drawn.
    pub bounds: Option<Bounds<Pixels>>,
    /// Where the field is: over the cell or in the bar.
    pub surface: EditSurface,
}

/// What a field's keys and the bar's buttons ask of the grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum EditAsk {
    /// Keep the text and move: Enter, Tab and their Shift, Ctrl+Enter, ✓.
    Commit {
        then: CommitMove,
        to_selection: bool,
    },
    /// An arrow in Enter mode where it does not point.
    Arrow(Direction),
    /// An arrow that points at a cell, or with Shift stretches what is
    /// pointed at.
    Point { dir: Direction, extend: bool },
    /// Escape or ✗.
    Cancel,
    /// The function names offered.
    Complete(Complete),
    /// F2.
    ToggleMode,
    /// Edit there: start, or move the field there with its text and caret.
    Surface(EditSurface),
}

/// The grid's way to hear what is asked of it.
pub(crate) type AskHook = Rc<dyn Fn(EditAsk, &mut Window, &mut App)>;

/// The cell being edited, and how.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Editing {
    cell: GridCell,
    mode: EditMode,
    surface: EditSurface,
}

/// What is being typed into a cell, shared by a [`DataGrid`](super::DataGrid)
/// and its [`FormulaBar`](super::FormulaBar): see the [module](self).
///
/// While nothing is edited it holds what the bar shows: the active cell
/// ([`CellEdit::target`]), what editing it starts from
/// ([`CellEdit::text`]) and the name box's text ([`CellEdit::name`]).
pub struct CellEdit {
    input: Entity<TextareaState>,
    editing: Option<Editing>,
    target: GridCell,
    shown: SharedString,
    name: SharedString,
    /// Whether the active cell may be edited.
    editable: bool,
    error: Option<SharedString>,
    references: Vec<FormulaReference>,
    /// The rows the field was last given, least and most.
    rows: (usize, usize),
    /// Whether the field was made read only, while nothing is edited.
    field_read_only: bool,
    pointing: Option<Pointing>,
    completion: Option<Completion>,
    /// Changes to the text the grid makes itself, pointing, which end no
    /// Point mode.
    expected: usize,
    hook: Option<AskHook>,
    /// The grid's focus, given back when editing ends.
    home: Option<FocusHandle>,
    /// The caret as last told with [`CellEditEvent::CaretMoved`].
    told: Option<EditCaret>,
    _events: Subscription,
}

impl EventEmitter<CellEditEvent> for CellEdit {}

impl CellEdit {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| TextareaState::new(window, cx).auto_grow(1, 1));
        let events = cx.subscribe_in(&input, window, |this, _, event, window, cx| {
            this.heard(event, window, cx)
        });
        Self {
            input,
            editing: None,
            target: GridCell::default(),
            shown: SharedString::default(),
            name: "A1".into(),
            editable: true,
            error: None,
            references: Vec::new(),
            rows: (1, 1),
            field_read_only: false,
            pointing: None,
            completion: None,
            expected: 0,
            hook: None,
            home: None,
            told: None,
            _events: events,
        }
    }

    /// Where the caret is while a cell is edited: its offset in the text,
    /// and where it was drawn, over the cell or in the bar; `None` while
    /// nothing is edited. [`CellEditEvent::CaretMoved`] says when it moves.
    pub fn caret(&self, cx: &App) -> Option<EditCaret> {
        let editing = self.editing?;
        let input = self.input.read(cx);
        let offset = input.cursor();
        let text = input.value();
        let chars = text
            .get(..offset)
            .map_or(0, |before| before.chars().count());
        Some(EditCaret {
            offset,
            chars,
            bounds: input.range_to_bounds(&(offset..offset)),
            surface: editing.surface,
        })
    }

    /// Tells whoever watches that the caret moved, if it did since last
    /// told: once a frame, after the field is laid out.
    pub(crate) fn tell_caret(&mut self, cx: &mut Context<Self>) {
        let caret = self.caret(cx);
        if caret != self.told {
            self.told = caret;
            if caret.is_some() {
                cx.emit(CellEditEvent::CaretMoved);
            }
        }
    }

    /// Whether a cell is being edited.
    pub fn is_editing(&self) -> bool {
        self.editing.is_some()
    }

    /// The mode while editing; `None` is Excel's Ready.
    pub fn mode(&self) -> Option<EditMode> {
        self.editing.map(|editing| editing.mode)
    }

    /// Where the text is being typed, while editing.
    pub fn surface(&self) -> Option<EditSurface> {
        self.editing.map(|editing| editing.surface)
    }

    /// The cell being edited, or the active cell, which editing would start
    /// in.
    pub fn target(&self) -> GridCell {
        self.editing.map_or(self.target, |editing| editing.cell)
    }

    /// The text being typed, or what editing the active cell starts from:
    /// a formula with its `=`.
    pub fn text(&self, cx: &App) -> SharedString {
        if self.editing.is_some() {
            self.input.read(cx).value()
        } else {
            self.shown.clone()
        }
    }

    /// What the name box shows: the active cell ("B3"), or "3R × 2C" while
    /// a range is dragged out.
    pub fn name(&self) -> SharedString {
        self.name.clone()
    }

    /// Why the text was not kept: what the grid's delegate said. It shows
    /// by the field until the text changes.
    pub fn error(&self) -> Option<SharedString> {
        self.error.clone()
    }

    /// The references in the formula being typed, as the delegate finds
    /// them.
    pub fn references(&self) -> &[FormulaReference] {
        &self.references
    }

    /// Whether the active cell may be edited.
    pub fn is_editable(&self) -> bool {
        self.editable
    }

    /// The field, drawn by the grid or the bar.
    pub(crate) fn input(&self) -> &Entity<TextareaState> {
        &self.input
    }

    pub(crate) fn editing_cell(&self) -> Option<GridCell> {
        self.editing.map(|editing| editing.cell)
    }

    /// What is being pointed at, while it is.
    pub(crate) fn pointing(&self) -> Option<&Pointing> {
        self.pointing
            .as_ref()
            .filter(|_| self.mode() == Some(EditMode::Point))
    }

    /// Whether an arrow or a click now points at a cell: over the cell, in
    /// Point mode with the caret after what is pointed at, or in Enter
    /// mode after an operator of a formula.
    pub(crate) fn can_point(&self, cx: &App) -> bool {
        if self.surface() != Some(EditSurface::Cell) {
            return false;
        }
        let input = self.input.read(cx);
        let caret = input.cursor();
        match self.mode() {
            Some(EditMode::Point) => self
                .pointing
                .as_ref()
                .is_some_and(|pointing| pointing.span.end == caret),
            Some(EditMode::Enter) => pointable(&input.value(), caret),
            _ => false,
        }
    }

    /// The grid put `pointing`'s reference into the text: Point mode.
    pub(crate) fn pointed(&mut self, pointing: Pointing, cx: &mut Context<Self>) {
        self.pointing = Some(pointing);
        self.set_mode(EditMode::Point, cx);
        cx.notify();
    }

    /// The function names offered, while they are.
    pub(crate) fn completion(&self) -> Option<&Completion> {
        self.completion.as_ref()
    }

    pub(crate) fn set_completion(
        &mut self,
        completion: Option<Completion>,
        cx: &mut Context<Self>,
    ) {
        if self.completion != completion {
            self.completion = completion;
            cx.notify();
        }
    }

    /// The grid is about to change the text itself.
    pub(crate) fn expect_change(&mut self) {
        self.expected += 1;
    }

    pub(crate) fn set_hook(&mut self, hook: AskHook, home: FocusHandle) {
        self.hook = Some(hook);
        self.home = Some(home);
    }

    /// Gives the focus back to the grid.
    pub(crate) fn focus_home(this: &Entity<Self>, window: &mut Window, cx: &mut App) {
        if let Some(home) = this.read(cx).home.clone() {
            window.focus(&home, cx);
        }
    }

    /// Asks the grid for `ask`.
    pub(crate) fn ask(this: &Entity<Self>, ask: EditAsk, window: &mut Window, cx: &mut App) {
        let hook = this.read(cx).hook.clone();
        if let Some(hook) = hook {
            hook(ask, window, cx);
        }
    }

    /// What the bar shows while nothing is edited, from the grid.
    pub(crate) fn sync(
        &mut self,
        target: GridCell,
        shown: SharedString,
        name: SharedString,
        editable: bool,
        cx: &mut Context<Self>,
    ) {
        let changed = self.target != target
            || self.shown != shown
            || self.name != name
            || self.editable != editable;
        if changed {
            self.target = target;
            self.shown = shown;
            self.name = name;
            self.editable = editable;
            cx.notify();
        }
    }

    /// The references the grid found in the text.
    pub(crate) fn set_references(
        &mut self,
        references: Vec<FormulaReference>,
        cx: &mut Context<Self>,
    ) {
        if self.references != references {
            self.references = references;
            cx.notify();
        }
    }

    /// Starts editing `cell` from `text`, the caret at its end.
    pub(crate) fn start(
        &mut self,
        cell: GridCell,
        mode: EditMode,
        surface: EditSurface,
        text: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.editing = Some(Editing {
            cell,
            mode,
            surface,
        });
        self.error = None;
        let keep = surface == EditSurface::Bar && self.input.read(cx).value() == text;
        self.field_read_only = false;
        self.input.update(cx, |input, cx| {
            input.set_readonly(false, cx);
            // From the bar, the text is there already, with the caret
            // where it was clicked.
            if !keep {
                let end = text.len();
                input.set_value(text, window, cx);
                input.set_selected_range(end..end, cx);
            }
        });
        cx.emit(CellEditEvent::Started);
        cx.notify();
    }

    /// Colours the references in the field as the grid outlines them, on
    /// `background` with `ink` for the rest of the text: where the field is
    /// drawn, over the cell or in the bar. Nothing is coloured while
    /// nothing is edited.
    pub(crate) fn colour_field(this: &Entity<Self>, background: Hsla, ink: Hsla, cx: &mut App) {
        let (input, decorations) = {
            let edit = this.read(cx);
            let decorations: Vec<TextDecoration> = if edit.editing.is_some() {
                let text = edit.input.read(cx).value();
                reference_runs(&text, &edit.references, background, ink)
                    .into_iter()
                    .map(|(span, colour)| TextDecoration::new(span, coloured(colour)))
                    .collect()
            } else {
                Vec::new()
            };
            (edit.input.clone(), decorations)
        };
        input.update(cx, |input, cx| input.set_decorations(decorations, cx));
    }

    /// The text being typed, its references coloured as in the field, for
    /// the surface that only shows it.
    pub(crate) fn mirror(&self, background: Hsla, ink: Hsla, cx: &App) -> StyledText {
        let text = self.text(cx);
        let runs: Vec<_> = reference_runs(&text, &self.references, background, ink)
            .into_iter()
            .map(|(span, colour)| (span, coloured(colour)))
            .collect();
        StyledText::new(text).with_highlights(runs)
    }

    /// Ends editing: the text was kept or let go of.
    pub(crate) fn finish(&mut self, event: CellEditEvent, cx: &mut Context<Self>) {
        if self.editing.take().is_some() {
            self.error = None;
            self.references.clear();
            self.input
                .update(cx, |input, cx| input.set_decorations(Vec::new(), cx));
            self.pointing = None;
            self.completion = None;
            self.expected = 0;
            cx.emit(event);
            cx.notify();
        }
    }

    /// The text was not kept, for `message`: editing goes on.
    pub(crate) fn fail(&mut self, message: SharedString, cx: &mut Context<Self>) {
        self.error = Some(message);
        cx.notify();
    }

    pub(crate) fn set_mode(&mut self, mode: EditMode, cx: &mut Context<Self>) {
        if let Some(editing) = &mut self.editing
            && editing.mode != mode
        {
            editing.mode = mode;
            if mode != EditMode::Point {
                self.pointing = None;
            }
            cx.emit(CellEditEvent::ModeChanged);
            cx.notify();
        }
    }

    /// Moves the field to `surface`, with its text and caret. In the bar
    /// the arrows move the caret, as in Edit mode.
    pub(crate) fn set_surface(&mut self, surface: EditSurface, cx: &mut Context<Self>) {
        if let Some(editing) = &mut self.editing
            && editing.surface != surface
        {
            editing.surface = surface;
            if surface == EditSurface::Bar && editing.mode != EditMode::Edit {
                editing.mode = EditMode::Edit;
                self.pointing = None;
            }
            cx.emit(CellEditEvent::ModeChanged);
            cx.notify();
        }
    }

    /// Shows the active cell's text in the field while nothing is edited,
    /// as the bar draws it; read only when the cell may not be edited.
    pub(crate) fn show_in_field(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.editing.is_some() {
            return;
        }
        let (shown, read_only) = (self.shown.clone(), !self.editable);
        let change_read_only = self.field_read_only != read_only;
        self.field_read_only = read_only;
        self.input.update(cx, |input, cx| {
            if input.value() != shown {
                input.set_value(shown, window, cx);
            }
            if change_read_only {
                input.set_readonly(read_only, cx);
            }
        });
    }

    /// Gives the field `least` to `most` rows, if it has others.
    pub(crate) fn set_rows(&mut self, least: usize, most: usize, cx: &mut Context<Self>) {
        if self.rows != (least, most) {
            self.rows = (least, most);
            self.input
                .update(cx, |input, cx| input.set_auto_grow(least, most, cx));
        }
    }

    fn heard(&mut self, event: &InputEvent, window: &mut Window, cx: &mut Context<Self>) {
        match event {
            InputEvent::Change if self.editing.is_some() => {
                self.error = None;
                // Typing ends pointing; what the grid put in does not.
                if self.expected > 0 {
                    self.expected -= 1;
                } else if self.mode() == Some(EditMode::Point) {
                    self.set_mode(EditMode::Enter, cx);
                }
                cx.emit(CellEditEvent::Changed);
                cx.notify();
            }
            // The field took the focus in the bar: edit there.
            InputEvent::Focus if self.editing.is_none() => {
                let this = cx.entity();
                window.defer(cx, move |window, cx| {
                    Self::ask(&this, EditAsk::Surface(EditSurface::Bar), window, cx);
                });
            }
            _ => {}
        }
    }
}

/// The field's keys on `element`, the one that holds it (with the
/// [`EDITOR_CONTEXT`] key context): each asks the grid through `edit`.
pub(crate) fn with_editor_keys<E: InteractiveElement>(element: E, edit: &Entity<CellEdit>) -> E {
    let commit = |then: CommitMove, to_selection: bool| {
        let edit = edit.clone();
        move |window: &mut Window, cx: &mut App| {
            CellEdit::ask(&edit, EditAsk::Commit { then, to_selection }, window, cx)
        }
    };
    let (down, up, left, all) = (
        commit(CommitMove::Down, false),
        commit(CommitMove::Up, false),
        commit(CommitMove::Left, false),
        commit(CommitMove::Stay, true),
    );
    // Tab puts in the name offered, if one is; else it keeps and moves.
    let right = {
        let commit = commit(CommitMove::Right, false);
        let edit = edit.clone();
        move |window: &mut Window, cx: &mut App| {
            if edit.read(cx).completion().is_some() {
                CellEdit::ask(&edit, EditAsk::Complete(Complete::Accept), window, cx);
            } else {
                commit(window, cx);
            }
        }
    };
    let arrow = |dir: Direction, extend: bool| {
        let edit = edit.clone();
        move |window: &mut Window, cx: &mut App| {
            let (mode, surface, point, offered) = {
                let edit = edit.read(cx);
                (
                    edit.mode(),
                    edit.surface(),
                    edit.can_point(cx),
                    edit.completion().is_some(),
                )
            };
            if offered && !extend && dir.is_vertical() {
                let step = if dir == Direction::Up {
                    Complete::Previous
                } else {
                    Complete::Next
                };
                CellEdit::ask(&edit, EditAsk::Complete(step), window, cx);
            } else if point {
                CellEdit::ask(&edit, EditAsk::Point { dir, extend }, window, cx);
            } else if extend || mode == Some(EditMode::Edit) || surface == Some(EditSurface::Bar) {
                // In Edit mode, and in the bar, the caret moves (with
                // Shift, the text is selected): the kit's binding for the
                // key comes next.
                cx.propagate();
            } else {
                CellEdit::ask(&edit, EditAsk::Arrow(dir), window, cx);
            }
        }
    };
    let (go_up, go_down, go_left, go_right) = (
        arrow(Direction::Up, false),
        arrow(Direction::Down, false),
        arrow(Direction::Left, false),
        arrow(Direction::Right, false),
    );
    let (to_up, to_down, to_left, to_right) = (
        arrow(Direction::Up, true),
        arrow(Direction::Down, true),
        arrow(Direction::Left, true),
        arrow(Direction::Right, true),
    );
    let (cancel, toggle, line) = (edit.clone(), edit.clone(), edit.clone());
    element
        .on_action(move |_: &CommitDown, window, cx| down(window, cx))
        .on_action(move |_: &CommitUp, window, cx| up(window, cx))
        .on_action(move |_: &CommitRight, window, cx| right(window, cx))
        .on_action(move |_: &CommitLeft, window, cx| left(window, cx))
        .on_action(move |_: &CommitSelection, window, cx| all(window, cx))
        .on_action(move |_: &CancelEdit, window, cx| {
            // Escape lets the names offered go first.
            let ask = if cancel.read(cx).completion().is_some() {
                EditAsk::Complete(Complete::Close)
            } else {
                EditAsk::Cancel
            };
            CellEdit::ask(&cancel, ask, window, cx)
        })
        .on_action(move |_: &ToggleMode, window, cx| {
            CellEdit::ask(&toggle, EditAsk::ToggleMode, window, cx)
        })
        .on_action(move |_: &LineBreak, window, cx| {
            let input = line.read(cx).input().clone();
            input.update(cx, |input, cx| {
                input.replace_text_in_range(None, "\n", window, cx)
            });
        })
        .on_action(move |_: &ArrowUp, window, cx| go_up(window, cx))
        .on_action(move |_: &ArrowDown, window, cx| go_down(window, cx))
        .on_action(move |_: &ArrowLeft, window, cx| go_left(window, cx))
        .on_action(move |_: &ArrowRight, window, cx| go_right(window, cx))
        .on_action(move |_: &ExtendUp, window, cx| to_up(window, cx))
        .on_action(move |_: &ExtendDown, window, cx| to_down(window, cx))
        .on_action(move |_: &ExtendLeft, window, cx| to_left(window, cx))
        .on_action(move |_: &ExtendRight, window, cx| to_right(window, cx))
}
