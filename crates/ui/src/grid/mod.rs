// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A spreadsheet's grid of cells, as Excel draws one: 1,048,576 rows by
//! 16,384 columns if need be, painted by one element that asks only for the
//! cells in view.
//!
//! [`DataGrid`] holds what is seen (the selection, the scroll, the zoom the
//! owner sets) and is told the sheet's shape: rows and columns with their
//! sizes ([`AxisSizes`]), frozen panes, merges. Its [`GridDelegate`] says
//! what each cell shows ([`CellView`], with a [`CellLook`]) and where the
//! data ends. It tells the owner what the user asks for with [`GridEvent`]:
//! a new selection, columns or rows resized, a menu, a zoom, a fill.
//!
//! The keys are Excel's: arrows (over hidden lines and out of merges in one
//! step), Shift to extend, Ctrl+arrows to the edge of the data, Tab and
//! Enter round a selection of several cells, Home, Ctrl+Home (past frozen
//! panes), Ctrl+End, Page Up and Page Down (with Alt, a screen across),
//! Ctrl+Space, Shift+Space, Ctrl+A and Shift+F10. A click selects a cell or
//! a merge, Shift+click extends, Ctrl+click adds a range, a drag selects
//! and scrolls at the edges; the headers select whole columns and rows,
//! the corner all; a drag on a header's edge resizes, a double click fits.
//! A cell may carry a button ([`CellDecoration`], Excel's filter button on
//! a header row): a click on it, or Alt+Down on the active cell, selects
//! nothing and asks the owner to open its menu
//! ([`GridEvent::CellButtonPressed`]).
//! Where rows or columns are hidden, the headers show a double line, and a
//! drag or a double click just past it opens the last of them.
//! The wheel scrolls (Shift+wheel across), Ctrl+wheel asks to zoom.
//!
//! A screen reader hears a grid with its counts of rows and columns, the
//! active cell by [`GridDelegate::cell_label`], the other cells and the
//! headers in view, and what is selected.
//!
//! Typing into a cell edits it, as do F2, Backspace (from nothing) and a
//! double click; the first character an input method composes starts
//! editing too, and goes on into the field. A field over the cell, or in
//! a [`FormulaBar`] that shares the grid's [`CellEdit`], takes the text;
//! Enter, Tab and the arrows (in Enter mode) keep it through
//! [`GridDelegate::commit`] and move on, Ctrl+Enter keeps it in every
//! selected cell, Escape lets it go. In a formula, an arrow or a click
//! after an operator points at a cell, putting its reference in (Point
//! mode); the references the delegate finds
//! ([`GridDelegate::formula_references`]) are outlined in colours, and the
//! names of [`GridDelegate::function_names`] are offered as one is typed.
//! Ctrl+C, Ctrl+X and Ctrl+V ask the
//! delegate to copy, cut and paste ([`tsv`] writes and reads the text Excel
//! puts on the clipboard); a copied range is outlined until Escape.
//!
//! A lone selection has Excel's fill handle at the bottom right of its
//! outline (not while only read or editing). Dragged down, up, right or
//! left, whichever way the pointer goes farther, it outlines the range it
//! reaches, scrolling on at the edges; dragged back inside, it marks the
//! cells it would clear; a double click reaches down as far as the column
//! beside holds data. Let go of, the grid selects that range and asks the
//! owner to fill it with [`GridEvent::FillRequested`]: the grid never
//! decides what cells hold. Escape ends a drag with nothing asked.
//!
//! The owner's own things, charts and pictures, go over the cells as
//! [`GridFloat`]s ([`DataGrid::set_floats`]): each is pinned to a cell
//! ([`GridAnchor`]) and drawn by the owner's element, which the grid
//! places as the sheet scrolls and its lines change size, over the
//! selection and under the headers, the freeze lines and the scroll bars;
//! the pointer over one is the element's. [`DataGrid::anchor_at`] and
//! [`DataGrid::anchor_position`] turn a point into an anchor and back, so
//! that the owner can move one.

mod a11y;
mod axis;
mod buttons;
mod cells;
mod delegate;
mod edit;
mod editing;
mod element;
mod fill;
mod floats;
mod formula_bar;
mod frame;
mod hit;
mod keys;
mod merges;
mod mouse;
mod paint;
mod point;
mod scroll;
mod selection;
mod text;
pub mod tsv;
mod types;

#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::base::{Scrollbar, ScrollbarAxis, TestSupportExt as _};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

pub use axis::AxisSizes;
pub use delegate::{DATA_EDGE_WALK, GridDelegate, walk_data_edge};
pub use edit::{CellEdit, CellEditEvent, EditCaret, EditMode, EditSurface};
pub use floats::{GridAnchor, GridFloat};
pub use formula_bar::FormulaBar;
pub use selection::GridSelection;
pub use types::{
    BorderStroke, BorderStyle, CellAlign, CellBorders, CellCommit, CellDecoration, CellKind,
    CellLook, CellVAlign, CellView, CommitMove, Direction, FormulaReference, GridCell, GridHit,
    GridPaper, GridRange, a1_cell, a1_column, a1_range,
};

use element::GridElement;
use hit::Geometry;
use keys::{Command, Nav};
use merges::MergeIndex;
pub(crate) use mouse::Drag;
use scroll::{GridScrollbar, ScrollState};

use crate::ui_text;

/// The least and the most zoom a grid draws at.
const LEAST_ZOOM: f32 = 0.1;
const MOST_ZOOM: f32 = 4.;

/// The key context a grid's keys are bound in.
const KEY_CONTEXT: &str = "DataGrid";

actions!(
    data_grid,
    [NextCell, PreviousCell, CopyCells, CutCells, PasteCells]
);

/// Marks the grid's keys as bound, once for the app.
struct GridKeys;

impl Global for GridKeys {}

/// Binds Tab and Shift+Tab inside a grid, where they move the active cell
/// instead of the focus, as in Excel; Ctrl+C, Ctrl+X and Ctrl+V (Cmd on
/// macOS), over whatever the app binds them to; and the keys of the field
/// a cell is edited in. Once for the app.
fn bind_keys(cx: &mut App) {
    if cx.has_global::<GridKeys>() {
        return;
    }
    cx.set_global(GridKeys);
    let mac = cx.platform_info().is_mac();
    let (copy, cut, paste) = if mac {
        ("cmd-c", "cmd-x", "cmd-v")
    } else {
        ("ctrl-c", "ctrl-x", "ctrl-v")
    };
    cx.bind_keys([
        KeyBinding::new("tab", NextCell, Some(KEY_CONTEXT)),
        KeyBinding::new("shift-tab", PreviousCell, Some(KEY_CONTEXT)),
        KeyBinding::new(copy, CopyCells, Some(KEY_CONTEXT)),
        KeyBinding::new(cut, CutCells, Some(KEY_CONTEXT)),
        KeyBinding::new(paste, PasteCells, Some(KEY_CONTEXT)),
    ]);
    edit::bind_editor_keys(cx);
    formula_bar::bind_bar_keys(cx);
}

/// What the user asks of the owner of a [`DataGrid`].
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum GridEvent {
    /// The selection or the active cell changed.
    SelectionChanged,
    /// Columns were dragged, or fitted, to `size` (logical pixels at
    /// 100%; 0 hides them): the owner keeps the size and pushes the columns
    /// again.
    ColumnsResized { cols: Vec<u32>, size: Pixels },
    /// The same for rows.
    RowsResized { rows: Vec<u32>, size: Pixels },
    /// A menu is asked for, at `position` in the window: a right click, or
    /// Shift+F10 or the Menu key at the active cell.
    ContextMenu {
        hit: GridHit,
        position: Point<Pixels>,
    },
    /// Ctrl+wheel: zoom in by this many wheel notches (out when below 0);
    /// the owner keeps the zoom and sets it.
    ZoomBy(f32),
    /// The fill handle, the small square at the bottom right of a lone
    /// selection, was dragged and let go of, or clicked twice: fill `to`
    /// from `from`, by the owner's own rules (copies, series, formulas
    /// moved). The grid never decides what cells hold.
    ///
    /// `from` is the selection as it was, one range; `to` is the whole
    /// range after the fill. Dragged out (down, up, right or left: one way,
    /// whichever the pointer went farther past the selection's edge), `to`
    /// holds `from` and reaches the row or column the pointer was let go
    /// of over, hidden lines passed over and merges taken whole; the cells
    /// of `to` outside `from` are the ones to fill. Dragged back inside the
    /// selection, `to` lies within `from`, with the same top left and fewer
    /// rows or columns: Excel clears the cells of `from` outside `to`, and
    /// the owner may do so, or decline. A double click on the handle fills
    /// down as far as the run of filled cells beside the selection goes
    /// (in the column to its left, or, if that is empty in the selection's
    /// top row, the one to its right), from the selection's top row.
    ///
    /// By the time the owner hears it, the grid has already selected `to`
    /// (keeping the active cell where it is still in it) and said
    /// [`GridEvent::SelectionChanged`]; an owner that refuses selects
    /// `from` again with [`DataGrid::set_selection`]. What the cells hold
    /// then is pushed as usual, or the grid [refreshed](DataGrid::refresh).
    /// Nothing is asked of a grid that is only read, for a drag let go of
    /// where it changes nothing, or for one ended with Escape.
    FillRequested { from: GridRange, to: GridRange },
    /// The button of a cell's [`CellDecoration`] was pressed, or Alt+Down
    /// was pressed on the active cell that has one: open what it is for
    /// (Excel's filter menu) under `bounds`, the button in the window. The
    /// selection stays as it was; `cell` is the cell, or the top left of
    /// the merge, that carries the button.
    CellButtonPressed {
        cell: GridCell,
        bounds: Bounds<Pixels>,
    },
}

/// What a sheet's grid looked like, to come back to: the selection and the
/// scroll. [`DataGrid::view_state`] and [`DataGrid::restore`], one per sheet.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GridViewState {
    selection: GridSelection,
    scroll: (f64, f64),
}

impl GridViewState {
    pub fn selection(&self) -> &GridSelection {
        &self.selection
    }
}

/// Where a search for running text starts: the row, the column at the
/// view's edge, whether it looks forward, and whether it looks across the
/// freeze.
type SpillKey = (u32, u32, bool, bool);

/// A grid of cells; see the [module](self).
pub struct DataGrid<D: GridDelegate> {
    delegate: D,
    rows: AxisSizes,
    cols: AxisSizes,
    frozen: (u32, u32),
    merges: MergeIndex,
    zoom: f32,
    font: Option<SharedString>,
    font_size: Pixels,
    /// The fonts tried for what a cell's font lacks, as given and as the
    /// text system takes them.
    fallbacks: Vec<SharedString>,
    font_fallbacks: Option<FontFallbacks>,
    gridlines: bool,
    headers: bool,
    paper: GridPaper,
    marquee: Option<GridRange>,
    /// Whether what was last copied was cut.
    cut: bool,
    read_only: bool,
    said: Option<SharedString>,
    selection: GridSelection,
    /// The column a run of Tabs started in.
    tab_from: Option<u32>,
    focus: FocusHandle,
    scroll: Rc<RefCell<ScrollState>>,
    /// The grid as it was last laid out.
    geometry: Geometry,
    /// A cell to scroll into view once the grid is laid out.
    reveal: Option<GridCell>,
    drag: Option<Drag>,
    /// Where the pointer takes the fill handle, as last drawn.
    fill_grab: Option<Bounds<Pixels>>,
    /// The buttons of cells' decorations, as last drawn.
    buttons: Vec<buttons::CellButton>,
    /// The rows a filter keeps, sorted and apart.
    filtered: Vec<Range<u32>>,
    /// The pointer of a drag that left the view, and the task that scrolls
    /// towards it.
    pointer: Option<Point<Pixels>>,
    auto_scroll: Option<Task<()>>,
    /// How many cells the delegate was asked for in the last frame.
    asked: usize,
    /// Where text out of view that may run into it was found, by row, the
    /// line at the view's edge and the way looked: kept until the content
    /// or the shape changes.
    spill_found: RefCell<HashMap<SpillKey, Option<u32>>>,
    /// What is being typed, shared with a formula bar.
    edit: Entity<CellEdit>,
    _edit_events: Subscription,
    /// The app's items over the cells, and where they were last drawn.
    floats: Vec<GridFloat>,
    drawn: Vec<floats::Drawn>,
}

impl<D: GridDelegate> EventEmitter<GridEvent> for DataGrid<D> {}

impl<D: GridDelegate> Focusable for DataGrid<D> {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl<D: GridDelegate> DataGrid<D> {
    /// A grid of Excel's size (1,048,576 rows of 20 px, 16,384 columns of
    /// 64 px) showing what `delegate` says, with A1 selected. The first grid
    /// binds Tab and Shift+Tab in the grid's key context (`DataGrid`), where
    /// they move the active cell rather than the focus, as in Excel, the
    /// platform's Ctrl+C, X and V there, and the keys of the field a cell is
    /// edited in (key context `CellEditor`).
    pub fn new(delegate: D, window: &mut Window, cx: &mut Context<Self>) -> Self {
        bind_keys(cx);
        let focus = cx.focus_handle().tab_stop(true);
        let edit = cx.new(|cx| CellEdit::new(window, cx));
        let grid = cx.entity().downgrade();
        let hook: edit::AskHook = Rc::new(move |ask, window, cx| {
            grid.update(cx, |grid, cx| grid.asked(ask, window, cx)).ok();
        });
        edit.update(cx, |edit, _| edit.set_hook(hook, focus.clone()));
        // The references in a formula are looked for as it is typed.
        let edit_events = cx.subscribe(&edit, |grid, _, event: &CellEditEvent, cx| {
            if matches!(event, CellEditEvent::Started | CellEditEvent::Changed) {
                grid.found_references(cx);
                grid.offer_names(cx);
            }
        });
        let mut grid = Self {
            delegate,
            rows: AxisSizes::uniform(1 << 20, 20.),
            cols: AxisSizes::uniform(1 << 14, 64.),
            frozen: (0, 0),
            merges: MergeIndex::default(),
            zoom: 1.,
            font: None,
            font_size: px(14.),
            fallbacks: Vec::new(),
            font_fallbacks: None,
            gridlines: true,
            headers: true,
            paper: GridPaper::Document,
            marquee: None,
            cut: false,
            read_only: false,
            said: None,
            selection: GridSelection::default(),
            tab_from: None,
            focus,
            scroll: Rc::new(RefCell::new(ScrollState::default())),
            geometry: Geometry::default(),
            reveal: None,
            drag: None,
            fill_grab: None,
            buttons: Vec::new(),
            filtered: Vec::new(),
            pointer: None,
            auto_scroll: None,
            asked: 0,
            spill_found: RefCell::new(HashMap::new()),
            edit,
            _edit_events: edit_events,
            floats: Vec::new(),
            drawn: Vec::new(),
        };
        grid.sync_edit(cx);
        grid.fall_back_on(
            neo_look::CJK_FALLBACKS
                .iter()
                .map(|family| (*family).into()),
        );
        grid
    }

    /// What a screen reader calls the grid: "Grid" until told otherwise; a
    /// sheet's name is a good one.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// The rows: how many, and how tall.
    pub fn set_rows(&mut self, rows: AxisSizes, cx: &mut Context<Self>) {
        self.rows = rows;
        self.reshaped(cx);
    }

    /// The columns: how many, and how wide.
    pub fn set_columns(&mut self, cols: AxisSizes, cx: &mut Context<Self>) {
        self.cols = cols;
        self.reshaped(cx);
    }

    pub fn rows(&self) -> &AxisSizes {
        &self.rows
    }

    pub fn columns(&self) -> &AxisSizes {
        &self.cols
    }

    /// Freezes the first `rows` rows and `cols` columns: they stay while the
    /// rest scrolls. Excel's freeze at B2 is (1, 1).
    pub fn set_frozen(&mut self, rows: u32, cols: u32, cx: &mut Context<Self>) {
        self.frozen = (rows, cols);
        self.reshaped(cx);
    }

    pub fn frozen(&self) -> (u32, u32) {
        self.frozen
    }

    /// The merged ranges, which must not overlap (one that overlaps an
    /// earlier one is left out). A merge shows as one cell, with what its
    /// top left cell shows.
    pub fn set_merges(&mut self, merges: Vec<GridRange>, cx: &mut Context<Self>) {
        self.merges = MergeIndex::new(merges);
        self.spill_found.borrow_mut().clear();
        self.selection = self.selection.mapped(|range| self.merges.expand(range));
        self.sync_edit(cx);
        cx.notify();
    }

    pub fn merges(&self) -> &[GridRange] {
        self.merges.ranges()
    }

    /// How large the grid draws: 1.0 is 100%, from 0.1 to 4. The top left of
    /// the view stays where it is.
    pub fn set_zoom(&mut self, zoom: f32, cx: &mut Context<Self>) {
        let zoom = if zoom.is_finite() { zoom } else { 1. };
        self.zoom = zoom.clamp(LEAST_ZOOM, MOST_ZOOM);
        cx.notify();
    }

    pub fn zoom(&self) -> f32 {
        self.zoom
    }

    /// The font and size (logical pixels at 100%) of cells whose look names
    /// none: the UI's font at 14 px until told otherwise.
    pub fn set_default_font(
        &mut self,
        family: impl Into<SharedString>,
        size: Pixels,
        cx: &mut Context<Self>,
    ) {
        self.font = Some(family.into());
        self.font_size = size.max(px(1.));
        cx.notify();
    }

    /// The fonts tried, in order, for characters that a cell's font (its
    /// look's, or the default) has no glyph for, and in the field a cell is
    /// edited in: [`neo_look::CJK_FALLBACKS`] until told otherwise, so that
    /// Chinese text takes Chinese glyphs where the system's language is
    /// another, whose own choice may be a Japanese font. None leaves it to
    /// the system.
    pub fn set_font_fallbacks(
        &mut self,
        families: impl IntoIterator<Item = impl Into<SharedString>>,
        cx: &mut Context<Self>,
    ) {
        self.fall_back_on(families.into_iter().map(Into::into));
        self.spill_found.borrow_mut().clear();
        cx.notify();
    }

    pub fn font_fallbacks(&self) -> &[SharedString] {
        &self.fallbacks
    }

    fn fall_back_on(&mut self, families: impl Iterator<Item = SharedString>) {
        self.fallbacks = families.collect();
        self.font_fallbacks = (!self.fallbacks.is_empty()).then(|| {
            FontFallbacks::from_fonts(self.fallbacks.iter().map(|it| it.to_string()).collect())
        });
    }

    /// Whether the lines between cells show: they do until told otherwise.
    pub fn set_gridlines(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.gridlines = shown;
        cx.notify();
    }

    /// Whether the row and column headers show: they do until told
    /// otherwise.
    pub fn set_headers(&mut self, shown: bool, cx: &mut Context<Self>) {
        self.headers = shown;
        cx.notify();
    }

    /// The rows a filter is on for, whose numbers the row headers show in
    /// the accent, as Excel shows them in blue: for each filter that is on,
    /// the rows of its range under the header row (Excel's AutoFilter
    /// range less its first row). The rows the filter hides stay hidden as
    /// any are (0 tall in [`DataGrid::set_rows`]): those that show are the
    /// ones it keeps. Ranges in any order, overlapping or not (one filter:
    /// `Some(first..end)`); none, as until told otherwise, once no filter is
    /// on.
    pub fn set_filtered_rows(
        &mut self,
        rows: impl IntoIterator<Item = Range<u32>>,
        cx: &mut Context<Self>,
    ) {
        let mut ranges: Vec<Range<u32>> = rows.into_iter().filter(|it| it.start < it.end).collect();
        ranges.sort_by_key(|range| range.start);
        let mut merged: Vec<Range<u32>> = Vec::with_capacity(ranges.len());
        for range in ranges {
            match merged.last_mut() {
                Some(last) if range.start <= last.end => last.end = last.end.max(range.end),
                _ => merged.push(range),
            }
        }
        if merged != self.filtered {
            self.filtered = merged;
            cx.notify();
        }
    }

    /// The rows a filter is on for, as [`DataGrid::set_filtered_rows`]
    /// keeps them: sorted, and joined where they meet.
    pub fn filtered_rows(&self) -> &[Range<u32>] {
        &self.filtered
    }

    /// Whether `row` is among the [filtered rows](DataGrid::set_filtered_rows).
    pub fn is_row_filtered(&self, row: u32) -> bool {
        let after = self.filtered.partition_point(|range| range.start <= row);
        after > 0 && self.filtered[after - 1].contains(&row)
    }

    /// What the cells are drawn on: white paper until told otherwise.
    pub fn set_paper(&mut self, paper: GridPaper, cx: &mut Context<Self>) {
        self.paper = paper;
        cx.notify();
    }

    /// The range that was copied, outlined with dashes until it is let go of.
    /// Ctrl+C and Ctrl+X outline the range they copy themselves; Escape,
    /// editing a cell and pasting what was cut let go of it.
    pub fn set_copy_marquee(&mut self, copied: Option<GridRange>, cx: &mut Context<Self>) {
        self.marquee = copied;
        cx.notify();
    }

    pub fn copy_marquee(&self) -> Option<GridRange> {
        self.marquee
    }

    /// Whether the grid is only read: then nothing in it is changed from the
    /// keys (no cell is edited, Delete, Ctrl+X and Ctrl+V do nothing), no
    /// header can be resized and the fill handle does not show. What was
    /// being typed, or filled, is let go of.
    pub fn set_read_only(&mut self, read_only: bool, cx: &mut Context<Self>) {
        self.read_only = read_only;
        if read_only {
            if matches!(self.drag, Some(Drag::Resize { .. })) {
                self.drag = None;
            }
            self.cancel_fill();
            self.drop_edit(cx);
        }
        self.sync_edit(cx);
        cx.notify();
    }

    pub fn is_read_only(&self) -> bool {
        self.read_only
    }

    /// Draws the cells afresh: what they show changed.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.spill_found.borrow_mut().clear();
        self.sync_edit(cx);
        cx.notify();
    }

    pub fn selection(&self) -> &GridSelection {
        &self.selection
    }

    /// Selects `selection`, kept on the sheet, merges grown over, the active
    /// cell scrolled into view. Nobody is told. What was being typed is let
    /// go of: keep it first with [`DataGrid::commit_edit`].
    pub fn set_selection(&mut self, selection: GridSelection, cx: &mut Context<Self>) {
        self.drop_edit(cx);
        self.cancel_fill();
        let selection = selection.clamped(self.rows.count(), self.cols.count());
        self.selection = selection.mapped(|range| self.merges.expand(range));
        self.tab_from = None;
        self.reveal = Some(self.selection.active());
        self.sync_edit(cx);
        cx.notify();
    }

    /// Scrolls `cell` into view.
    pub fn scroll_to(&mut self, cell: GridCell, cx: &mut Context<Self>) {
        self.reveal = Some(cell);
        cx.notify();
    }

    /// The selection and the scroll, to [restore](Self::restore) later: one
    /// per sheet, as Excel keeps them.
    pub fn view_state(&self) -> GridViewState {
        let scroll = self.scroll.borrow();
        GridViewState {
            selection: self.selection.clone(),
            scroll: (scroll.target_x, scroll.target_y),
        }
    }

    /// Comes back to a [`GridViewState`]; what was being typed is let go
    /// of.
    pub fn restore(&mut self, state: GridViewState, cx: &mut Context<Self>) {
        self.drop_edit(cx);
        self.cancel_fill();
        let selection = state
            .selection
            .clamped(self.rows.count(), self.cols.count());
        self.selection = selection.mapped(|range| self.merges.expand(range));
        self.tab_from = None;
        self.reveal = None;
        let mut scroll = self.scroll.borrow_mut();
        scroll.max_x = scroll.max_x.max(state.scroll.0);
        scroll.max_y = scroll.max_y.max(state.scroll.1);
        scroll.jump(state.scroll.0, state.scroll.1);
        drop(scroll);
        self.sync_edit(cx);
        cx.notify();
    }

    /// What the window point `at` is over, as the grid was last drawn: a
    /// cell's button before the cell.
    pub fn hit_test(&self, at: Point<Pixels>) -> Option<GridHit> {
        match self.button_at(at) {
            Some(cell) => Some(GridHit::CellButton(cell)),
            None => self.geometry.hit(&self.rows, &self.cols, at),
        }
    }

    /// Where the button of `cell`'s [`CellDecoration`] (or its merge's)
    /// was last drawn, in the window; `None` when it has none in view.
    pub fn cell_button_bounds(&self, cell: GridCell) -> Option<Bounds<Pixels>> {
        let start = self.merges.at(cell).map_or(cell, |merge| merge.start);
        self.buttons
            .iter()
            .find(|button| button.cell == start)
            .map(|button| button.bounds)
    }

    /// Where `cell` (or the merge it is in) was last drawn, in the window;
    /// `None` when it is out of view.
    pub fn cell_bounds(&self, cell: GridCell) -> Option<Bounds<Pixels>> {
        let range = self.merges.at(cell).unwrap_or(GridRange::cell(cell));
        let bounds = self.geometry.range_bounds(&self.rows, &self.cols, range);
        let view = self.geometry.bounds;
        let shown = bounds.intersect(&view);
        (self.geometry.bounds.size.width > px(0.)
            && shown.size.width > px(0.)
            && shown.size.height > px(0.))
        .then_some(bounds)
    }

    /// How many cells the delegate was asked for to draw the last frame.
    pub fn cells_asked(&self) -> usize {
        self.asked
    }

    pub fn delegate(&self) -> &D {
        &self.delegate
    }

    pub fn delegate_mut(&mut self) -> &mut D {
        &mut self.delegate
    }

    /// The sheet's shape changed: keep the selection and the frozen lines
    /// on it.
    fn reshaped(&mut self, cx: &mut Context<Self>) {
        self.spill_found.borrow_mut().clear();
        self.frozen = (
            self.frozen.0.min(self.rows.count()),
            self.frozen.1.min(self.cols.count()),
        );
        self.selection = self
            .selection
            .clamped(self.rows.count(), self.cols.count())
            .mapped(|range| self.merges.expand(range));
        let last = GridCell::new(
            self.rows.count().saturating_sub(1),
            self.cols.count().saturating_sub(1),
        );
        self.reveal = self
            .reveal
            .map(|at| GridCell::new(at.row.min(last.row), at.col.min(last.col)));
        self.scroll.borrow_mut().clamp();
        self.sync_edit(cx);
        cx.notify();
    }

    /// Makes `selection` the selection, telling the owner if it changed.
    fn select(&mut self, selection: GridSelection, cx: &mut Context<Self>) {
        if selection != self.selection {
            self.selection = selection;
            cx.emit(GridEvent::SelectionChanged);
        }
        self.sync_edit(cx);
        cx.notify();
    }

    /// Runs `with` on the grid's navigation.
    fn with_nav<R>(&self, cx: &App, with: impl FnOnce(&Nav) -> R) -> R {
        let edge = |from: GridCell, dir: Direction| self.delegate.data_edge(from, dir, cx);
        let nav = Nav {
            rows: &self.rows,
            cols: &self.cols,
            merges: &self.merges,
            frozen: self.frozen,
            page: self.geometry.page(&self.rows, &self.cols),
            used: self.delegate.used_range(cx),
            edge: &edge,
        };
        with(&nav)
    }

    /// A key pressed with the focus on the grid.
    fn keyed(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // The field a cell is edited in has the keys it leaves.
        if self.edit.read(cx).is_editing() {
            return;
        }
        let modifiers = event.keystroke.modifiers;
        let secondary = modifiers.secondary(cx);
        let Some(command) = keys::command(event.keystroke.key.as_str(), modifiers, secondary)
        else {
            return;
        };
        // Alt+Down is the grid's only on a cell with a button.
        if command == Command::Dropdown {
            if let Some((cell, bounds)) = self.active_button(window, cx) {
                cx.stop_propagation();
                self.press_button(cell, bounds, cx);
            }
            return;
        }
        cx.stop_propagation();
        self.run(command, window, cx);
    }

    /// Does what a key asks.
    fn run(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        match command {
            Command::Menu => {
                let active = self.selection.active();
                let position = self
                    .cell_bounds(active)
                    .map(|bounds| bounds.bottom_left())
                    .unwrap_or(self.geometry.bounds.origin);
                cx.emit(GridEvent::ContextMenu {
                    hit: GridHit::Cell(active),
                    position,
                });
            }
            Command::Clear => {
                if !self.read_only {
                    let selection = self.selection.clone();
                    self.delegate.clear(&selection, window, cx);
                    self.marquee = None;
                    self.spill_found.borrow_mut().clear();
                    self.sync_edit(cx);
                    cx.notify();
                }
            }
            Command::Escape => {
                // A drag of the fill handle ends first, with nothing asked.
                if self.cancel_fill() || self.marquee.take().is_some() {
                    cx.notify();
                }
            }
            Command::Edit => {
                self.begin_edit(None, window, cx);
            }
            Command::Dropdown => {
                if let Some((cell, bounds)) = self.active_button(window, cx) {
                    self.press_button(cell, bounds, cx);
                }
            }
            Command::ClearEdit => {
                self.begin_edit(Some(SharedString::default()), window, cx);
            }
            command => {
                let before = self.selection.clone();
                let mut tab_from = self.tab_from;
                let next = self.with_nav(cx, |nav| {
                    keys::apply(&self.selection, command, nav, &mut tab_from)
                });
                self.tab_from = tab_from;
                let Some(next) = next else {
                    return;
                };
                if let Command::Page { dir, extend } = command {
                    self.scroll_page(&before, &next, dir, extend);
                }
                let shown = match command {
                    Command::Extend(_) | Command::ExtendJump(_) => next.lead(),
                    Command::Page { extend: true, .. }
                    | Command::Home { extend: true }
                    | Command::Start { extend: true }
                    | Command::End { extend: true } => next.lead(),
                    _ => next.active(),
                };
                self.reveal = Some(shown);
                self.select(next, cx);
            }
        }
    }

    /// Ctrl+C, or Ctrl+X (`cut`): the delegate copies the selection, which
    /// is outlined until it is let go of.
    fn copy_cells(&mut self, cut: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit.read(cx).is_editing() || (cut && self.read_only) {
            return;
        }
        let selection = self.selection.clone();
        self.delegate.copy(&selection, cut, window, cx);
        self.marquee = (selection.ranges().len() == 1).then(|| selection.last());
        self.cut = cut;
        cx.notify();
    }

    /// Ctrl+V: the delegate pastes into the selection. What was cut is let
    /// go of once it is pasted; what was copied stays outlined.
    fn paste_cells(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.edit.read(cx).is_editing() || self.read_only {
            return;
        }
        let selection = self.selection.clone();
        self.delegate.paste(&selection, window, cx);
        if self.cut {
            self.marquee = None;
            self.cut = false;
        }
        self.spill_found.borrow_mut().clear();
        self.sync_edit(cx);
        cx.notify();
    }

    /// Page Up and Page Down move the view a screen with the cell.
    fn scroll_page(
        &mut self,
        before: &GridSelection,
        after: &GridSelection,
        dir: Direction,
        extend: bool,
    ) {
        let (from, to) = if extend {
            (before.lead(), after.lead())
        } else {
            (before.active(), after.active())
        };
        let mut scroll = self.scroll.borrow_mut();
        if dir.is_vertical() {
            let delta = self.rows.start(to.row) - self.rows.start(from.row);
            let (x, y) = (scroll.target_x, scroll.target_y + delta);
            scroll.jump(x, y);
        } else {
            let delta = self.cols.start(to.col) - self.cols.start(from.col);
            let (x, y) = (scroll.target_x + delta, scroll.target_y);
            scroll.jump(x, y);
        }
    }

    /// The geometry as it will be drawn: the last bounds, today's scroll.
    fn geometry_now(&self) -> Geometry {
        let mut geometry = self.geometry.clone();
        let scroll = self.scroll.borrow();
        geometry.scroll_x = scroll.x;
        geometry.scroll_y = scroll.y;
        geometry.zoom = self.zoom;
        geometry.frozen = self.frozen;
        geometry.frozen_height = self.rows.start(self.frozen.0);
        geometry.frozen_width = self.cols.start(self.frozen.1);
        geometry
    }
}

impl<D: GridDelegate> Render for DataGrid<D> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let said = self.said.clone().unwrap_or_else(|| ui_text!("grid.grid"));
        let header_line = usize::from(self.headers);
        let geometry = self.geometry_now();
        let active = self.selection.active();
        let active_range = self.merges.at(active).unwrap_or(GridRange::cell(active));
        let active_bounds = geometry.range_bounds(&self.rows, &self.cols, active_range);
        let active_button = self.drawn_button(active_range.start);
        let origin = geometry.bounds.origin;
        let free = geometry.free_origin();
        let synthetic = window
            .is_a11y_active()
            .then(|| self.a11y_nodes(&geometry, window.scale_factor(), cx));
        let scrollbar = GridScrollbar(self.scroll.clone());
        let grid = cx.entity();
        let editor = self.editor_overlay(&geometry, window, cx);

        div()
            .id("data-grid")
            .test_support()
            .role(Role::Grid)
            .aria_label(said)
            .aria_row_count(self.rows.count() as usize + header_line)
            .aria_column_count(self.cols.count() as usize + header_line)
            .when_some(synthetic, |this, nodes| {
                this.a11y_synthetic_children(move |builder| a11y::push(nodes, builder))
            })
            .track_focus(&self.focus)
            .key_context(KEY_CONTEXT)
            .on_key_down(cx.listener(Self::keyed))
            .on_action(cx.listener(|this, _: &NextCell, window, cx| {
                this.run(Command::Tab { back: false }, window, cx)
            }))
            .on_action(cx.listener(|this, _: &PreviousCell, window, cx| {
                this.run(Command::Tab { back: true }, window, cx)
            }))
            .on_action(
                cx.listener(|this, _: &CopyCells, window, cx| this.copy_cells(false, window, cx)),
            )
            .on_action(
                cx.listener(|this, _: &CutCells, window, cx| this.copy_cells(true, window, cx)),
            )
            .on_action(cx.listener(|this, _: &PasteCells, window, cx| this.paste_cells(window, cx)))
            .relative()
            .size_full()
            .min_w_0()
            .min_h_0()
            .overflow_hidden()
            .child(GridElement::new(grid))
            .child(
                div()
                    .id("grid-active-cell")
                    .test_support()
                    .role(Role::GridCell)
                    .aria_label(self.delegate.cell_label(active, cx))
                    .aria_selected(true)
                    .aria_row_index(active.row as usize + header_line)
                    .aria_column_index(active.col as usize + header_line)
                    .aria_active_descendant()
                    .when_some(active_button, |this, said| {
                        this.aria_description(said)
                            .aria_keyshortcuts(a11y::BUTTON_KEY)
                    })
                    .absolute()
                    .left(active_bounds.left() - origin.x)
                    .top(active_bounds.top() - origin.y)
                    .w(active_bounds.size.width.max(px(1.)))
                    .h(active_bounds.size.height.max(px(1.))),
            )
            .children(editor)
            .child(
                div()
                    .absolute()
                    .left(free.x)
                    .top(free.y)
                    .right_0()
                    .bottom_0()
                    .child(
                        Scrollbar::new(&scrollbar)
                            .id("grid-scrollbar")
                            .axis(ScrollbarAxis::Both)
                            .viewport_from_layout(),
                    ),
            )
    }
}
