// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A pane's cells for a frame: each in view asked of the delegate once,
//! merges as one block (one across the freeze drawn in part by each pane it
//! reaches), fills, text laid out by Excel's rules (running on over empty
//! neighbours, from out of view too), borders, the selection's tint,
//! outline and marquee, and what a drag of the fill handle reaches.

use std::cell::{Cell, RefCell};

use gpui_kit::{
    App, Bounds, Font, FontStyle, FontWeight, Hsla, Pixels, Point, SharedString,
    StrikethroughStyle, TextAlign, TextRun, UnderlineStyle, Window, point, px, size,
};

use super::axis::AxisSizes;
use super::buttons::button_of;
use super::delegate::GridDelegate;
use super::frame::{
    CELL_PAD, Inks, LINE_HEIGHT, Line, PaneFrame, Shaped, TextItem, measure, shown, single_line,
};
use super::hit::{Geometry, Pane};
use super::point::ReferenceBox;
use super::text::{self, Across, Fit, LEAST_TEXT, SPILL_COLUMNS, SPILL_REACH};
use super::types::{
    BorderStroke, BorderStyle, CellAlign, CellLook, CellVAlign, CellView, GridCell, GridRange,
};
use super::{DataGrid, Drag};

/// How many finds of text out of view are kept before they are let go of.
const SPILL_KEPT: usize = 8192;
/// The selection's outline.
const OUTLINE: f32 = 2.;

/// What every pane of a frame is laid out against, and how many cells the
/// delegate has been asked for so far.
pub(crate) struct Lay<'a> {
    pub(crate) geometry: &'a Geometry,
    pub(crate) inks: &'a Inks,
    pub(crate) used: Option<GridRange>,
    /// The font of cells whose look names none.
    pub(crate) family: SharedString,
    pub(crate) asked: Cell<usize>,
    /// The references of a formula being typed, to outline.
    pub(crate) references: Vec<ReferenceBox>,
    /// What the top left cells of merges showed this frame: a merge across
    /// the freeze is drawn by each pane it reaches, and asked for once.
    pub(crate) merged: RefCell<Vec<(GridCell, Option<CellView>)>>,
    /// How large a cell's button is, on screen.
    pub(crate) button_side: Pixels,
}

impl Lay<'_> {
    fn ask(&self) {
        self.asked.set(self.asked.get() + 1);
    }
}

/// A pane's lines and cells in view.
struct InView<'a> {
    pane: &'a Pane,
    rows: &'a [Line],
    cols: &'a [Line],
    slots: &'a Slots,
}

/// A cell's text shaped on one line, in its font, size and colour: shaped
/// once, for how wide it is and, mostly, to draw.
struct Shaping {
    font: Font,
    size: Pixels,
    color: Hsla,
    underline: bool,
    strike: bool,
    single: SharedString,
    /// Boxed: a shaped line is a few kilobytes, moved about here.
    line: Box<gpui_kit::ShapedLine>,
}

impl Shaping {
    fn width(&self) -> Pixels {
        self.line.width()
    }

    fn run(&self, len: usize) -> TextRun {
        TextRun {
            len,
            font: self.font.clone(),
            color: self.color,
            background_color: None,
            underline: self.underline.then_some(UnderlineStyle {
                thickness: px(1.),
                color: Some(self.color),
                wavy: false,
            }),
            strikethrough: self.strike.then_some(StrikethroughStyle {
                thickness: px(1.),
                color: Some(self.color),
            }),
        }
    }
}

/// Where a cell's text goes: the cell, where it may show, and whether the
/// cell is a merge's.
#[derive(Clone, Copy)]
struct Place {
    cell: Bounds<Pixels>,
    span: Bounds<Pixels>,
    merged: bool,
}

/// What the frame knows of one cell in view.
#[derive(Default)]
struct Slot {
    view: Option<CellView>,
    /// Hidden under a merge whose top left is elsewhere.
    covered: bool,
}

impl Slot {
    fn free(&self) -> bool {
        !self.covered && self.view.as_ref().is_none_or(CellView::is_blank)
    }
}

/// The cells in view of a pane, row by row.
struct Slots {
    slots: Vec<Slot>,
    width: usize,
}

impl Slots {
    fn get(&self, r: usize, c: usize) -> &Slot {
        &self.slots[r * self.width + c]
    }
}

impl<D: GridDelegate> DataGrid<D> {
    /// The pane `pane`: its lines, cells, text, fills, borders and selection.
    pub(crate) fn prepare_pane(
        &self,
        pane: &Pane,
        lay: &Lay,
        window: &mut Window,
        cx: &App,
    ) -> PaneFrame {
        let (geometry, inks) = (lay.geometry, lay.inks);
        let origin = geometry.bounds.origin;
        let z = f64::from(geometry.zoom);
        let rows: Vec<Line> = shown(&self.rows, pane.rows.clone())
            .map(|row| Line {
                ix: row,
                start: origin.y + px(geometry.row_top(&self.rows, row) as f32),
                size: px((f64::from(self.rows.size(row)) * z) as f32),
            })
            .collect();
        let cols: Vec<Line> = shown(&self.cols, pane.cols.clone())
            .map(|col| Line {
                ix: col,
                start: origin.x + px(geometry.col_left(&self.cols, col) as f32),
                size: px((f64::from(self.cols.size(col)) * z) as f32),
            })
            .collect();
        let mut frame = PaneFrame {
            clip: pane.clip,
            ..PaneFrame::default()
        };
        if rows.is_empty() || cols.is_empty() {
            frame.rows = rows;
            frame.cols = cols;
            return frame;
        }
        let lines = GridRange::new(
            GridCell::new(pane.rows.start, pane.cols.start),
            GridCell::new(pane.rows.end - 1, pane.cols.end - 1),
        );
        // Every merge in view, across the freeze or not: each pane draws its
        // part, as Excel does.
        let merges: Vec<GridRange> = self.merges.overlapping(lines).collect();

        // Each cell in view, asked once; those under a merge not at all.
        let width = cols.len();
        let mut slots: Vec<Slot> = Vec::with_capacity(rows.len() * width);
        for row in &rows {
            let row_merges: Vec<GridRange> = merges
                .iter()
                .filter(|merge| merge.rows().contains(&row.ix))
                .copied()
                .collect();
            for col in &cols {
                let at = GridCell::new(row.ix, col.ix);
                let merge = row_merges.iter().find(|merge| merge.contains(at));
                if merge.is_some_and(|merge| merge.start != at) {
                    slots.push(Slot {
                        view: None,
                        covered: true,
                    });
                    continue;
                }
                let view = if merge.is_some() {
                    self.merge_view(at, lay, cx)
                } else {
                    lay.ask();
                    self.delegate.cell(at, cx)
                };
                slots.push(Slot {
                    view,
                    covered: false,
                });
            }
        }
        let slots = Slots { slots, width };
        let in_view = InView {
            pane,
            rows: &rows,
            cols: &cols,
            slots: &slots,
        };
        let slot = |r: usize, c: usize| slots.get(r, c);
        let cell_box = |r: usize, c: usize| {
            Bounds::new(
                point(cols[c].start, rows[r].start),
                size(cols[c].size, rows[r].size),
            )
        };

        // Merges as one block: their own fill, or paper over the gridlines
        // inside them. Each is placed whole, as this pane puts its lines,
        // and its text laid out against all of it, so that the parts of one
        // across the freeze meet while nothing is scrolled.
        for merge in &merges {
            let view = self.merge_view(merge.start, lay, cx);
            let bounds = geometry.range_bounds_in(&self.rows, &self.cols, *merge, pane);
            let fill = view
                .as_ref()
                .and_then(|view| view.look.as_ref())
                .and_then(|look| look.fill);
            match fill {
                Some(fill) => frame.covers.push((grow_back(bounds), fill)),
                None => frame.covers.push((shrink(bounds), inks.paper)),
            }
            if let Some(view) = view {
                let look = view.look.clone();
                let place = Place {
                    cell: bounds,
                    span: bounds,
                    merged: true,
                };
                if let Some(shaping) = self.shape_cell(&view, lay, window) {
                    self.lay_text(&mut frame, &view, shaping, place, lay, window);
                }
                if let Some(look) = look {
                    push_borders(&mut frame.borders, &look, bounds, inks.ink, None);
                }
                frame.buttons.extend(button_of(
                    merge.start,
                    &view,
                    bounds,
                    lay.button_side,
                    pane.clip,
                ));
            }
        }

        // Fills, then text; the cells' buttons over it.
        for (r, row) in rows.iter().enumerate() {
            for (c, _) in cols.iter().enumerate() {
                let Some(view) = &slot(r, c).view else {
                    continue;
                };
                let at = GridCell::new(row.ix, cols[c].ix);
                if merges.iter().any(|merge| merge.start == at) {
                    continue;
                }
                if let Some(fill) = view.look.as_ref().and_then(|look| look.fill) {
                    frame.covers.push((grow_back(cell_box(r, c)), fill));
                }
                frame.buttons.extend(button_of(
                    at,
                    view,
                    cell_box(r, c),
                    lay.button_side,
                    pane.clip,
                ));
            }
        }
        for (r, row) in rows.iter().enumerate() {
            for (c, col) in cols.iter().enumerate() {
                let Some(view) = &slot(r, c).view else {
                    continue;
                };
                if view.is_blank()
                    || merges
                        .iter()
                        .any(|merge| merge.start == GridCell::new(row.ix, col.ix))
                {
                    continue;
                }
                let Some(shaping) = self.shape_cell(view, lay, window) else {
                    continue;
                };
                let cell = cell_box(r, c);
                let place = Place {
                    cell,
                    span: self.span(&in_view, (r, c), view, shaping.width(), lay),
                    merged: false,
                };
                self.lay_text(&mut frame, view, shaping, place, lay, window);
            }
            // Text from out of view that runs on into it.
            self.probe(&mut frame, &in_view, r, lay, window, cx);
        }

        // Borders: each cell draws its top and left sides, the thicker of
        // its own and its neighbour's, and the last row and column their far
        // sides too.
        let ink = inks.ink;
        for r in 0..rows.len() {
            for c in 0..cols.len() {
                let here = slot(r, c);
                if here.covered {
                    continue;
                }
                let look = here.view.as_ref().and_then(|view| view.look.as_ref());
                let above = (r > 0)
                    .then(|| {
                        slot(r - 1, c)
                            .view
                            .as_ref()
                            .and_then(|view| view.look.as_ref())
                    })
                    .flatten();
                let before = (c > 0)
                    .then(|| {
                        slot(r, c - 1)
                            .view
                            .as_ref()
                            .and_then(|view| view.look.as_ref())
                    })
                    .flatten();
                if look.is_none() && above.is_none() && before.is_none() {
                    continue;
                }
                let at = GridCell::new(rows[r].ix, cols[c].ix);
                if merges.iter().any(|merge| merge.start == at) {
                    continue;
                }
                let bounds = cell_box(r, c);
                let neighbours = Neighbours {
                    top: above.and_then(|look| look.borders.bottom),
                    left: before.and_then(|look| look.borders.right),
                    last_row: r + 1 == rows.len(),
                    last_col: c + 1 == cols.len(),
                };
                match look {
                    Some(look) => {
                        push_borders(&mut frame.borders, look, bounds, ink, Some(neighbours))
                    }
                    None => push_borders(
                        &mut frame.borders,
                        &CellLook::default(),
                        bounds,
                        ink,
                        Some(neighbours),
                    ),
                }
            }
        }

        // The selection: a tint over all but the active cell, the outline of
        // a lone range, and the copied range's marquee.
        let ranges = self.selection.ranges();
        let active = self
            .merges
            .at(self.selection.active())
            .unwrap_or(GridRange::cell(self.selection.active()));
        let active_box = clipped_bounds(geometry, &self.rows, &self.cols, active, pane);
        for range in ranges {
            if !range.intersects(&lines) {
                continue;
            }
            let bounds = clipped_bounds(geometry, &self.rows, &self.cols, *range, pane);
            if range.is_cell() || Some(*range) == self.merges.at(range.start) {
                continue;
            }
            if range.intersects(&active) {
                frame.tints.extend(subtract(bounds, active_box));
            } else {
                frame.tints.push(bounds);
            }
        }
        let outlined = if ranges.len() == 1 { ranges[0] } else { active };
        if outlined.intersects(&lines) {
            let bounds = clipped_bounds(geometry, &self.rows, &self.cols, outlined, pane);
            let width = if ranges.len() == 1 { OUTLINE } else { 1. };
            frame.outlines.extend(outline(bounds, px(width)));
        }
        if let Some(copied) = self.marquee.filter(|copied| copied.intersects(&lines)) {
            let bounds = clipped_bounds(geometry, &self.rows, &self.cols, copied, pane);
            frame.marquee.extend(dashed_outline(bounds));
        }
        // A drag of the fill handle: dashes round what it reaches, and,
        // dragged back inside, a wash over the cells it would clear.
        if let Some(Drag::Fill { from, to }) = self.drag
            && to != from
        {
            let reach = clipped_bounds(geometry, &self.rows, &self.cols, to, pane);
            if from.covers(&to) && from.intersects(&lines) {
                let whole = clipped_bounds(geometry, &self.rows, &self.cols, from, pane);
                if to.intersects(&lines) {
                    frame.fill_clears.extend(subtract(whole, reach));
                } else {
                    frame.fill_clears.push(whole);
                }
            }
            if to.intersects(&lines) {
                frame.fill_preview.extend(dashed_outline(reach));
            }
        }
        for reference in lay
            .references
            .iter()
            .filter(|it| it.range.intersects(&lines))
        {
            let bounds = clipped_bounds(geometry, &self.rows, &self.cols, reference.range, pane);
            let ink = reference.ink;
            if reference.dashed {
                frame
                    .references
                    .extend(dashed_outline(bounds).into_iter().map(|dash| (dash, ink)));
            } else {
                frame
                    .references
                    .extend(outline(bounds, px(2.)).into_iter().map(|side| (side, ink)));
            }
        }
        frame.rows = rows;
        frame.cols = cols;
        frame
    }

    /// What the top left cell of a merge shows, asked of the delegate once
    /// a frame however many panes draw the merge.
    fn merge_view(&self, start: GridCell, lay: &Lay, cx: &App) -> Option<CellView> {
        let kept = lay
            .merged
            .borrow()
            .iter()
            .find(|(at, _)| *at == start)
            .map(|(_, view)| view.clone());
        if let Some(view) = kept {
            return view;
        }
        lay.ask();
        let view = self.delegate.cell(start, cx);
        lay.merged.borrow_mut().push((start, view.clone()));
        view
    }

    /// Where the text of the cell at slot (`r`, `c`) may show: the cell,
    /// or more of the row when it runs on over empty neighbours or is
    /// centred across them.
    fn span(
        &self,
        in_view: &InView,
        (r, c): (usize, usize),
        view: &CellView,
        width: Pixels,
        lay: &Lay,
    ) -> Bounds<Pixels> {
        let (cols, pane, geometry) = (in_view.cols, in_view.pane, lay.geometry);
        let slot = |r: usize, c: usize| in_view.slots.get(r, c);
        let cell = Bounds::new(
            point(cols[c].start, in_view.rows[r].start),
            size(cols[c].size, in_view.rows[r].size),
        );
        let look = view.look.as_deref();
        let align = look.map(|look| look.align).unwrap_or_default();
        let wrap = look.is_some_and(|look| look.wrap);
        let pad = px(CELL_PAD * geometry.zoom);
        let room = f32::from(cell.size.width - pad * 2.);
        let fit = text::fit(view.kind, align, wrap, false, f32::from(width), room);
        let mut left = cell.left();
        let mut right = cell.right();
        match fit {
            Fit::Line {
                across,
                spill: true,
            } => {
                let need_right = match across {
                    Across::Left => cell.left() + pad + width + pad,
                    Across::Center => cell.center().x + width / 2. + pad,
                    Across::Right => cell.right(),
                };
                let need_left = match across {
                    Across::Right => cell.right() - pad - width - pad,
                    Across::Center => cell.center().x - width / 2. - pad,
                    Across::Left => cell.left(),
                };
                let mut k = c + 1;
                while right < need_right {
                    if k >= cols.len() {
                        right = right.max(pane.clip.right());
                        break;
                    }
                    if !slot(r, k).free() || k - c > SPILL_COLUMNS as usize {
                        break;
                    }
                    right = cols[k].end();
                    k += 1;
                }
                let mut k = c;
                while left > need_left {
                    if k == 0 {
                        left = left.min(pane.clip.left());
                        break;
                    }
                    k -= 1;
                    if !slot(r, k).free() || c - k > SPILL_COLUMNS as usize {
                        break;
                    }
                    left = cols[k].start;
                }
            }
            Fit::CenterAcross => {
                let mut k = c + 1;
                while k < cols.len()
                    && slot(r, k).free()
                    && slot(r, k)
                        .view
                        .as_ref()
                        .and_then(|view| view.look.as_ref())
                        .is_some_and(|look| look.align == CellAlign::CenterAcross)
                {
                    right = cols[k].end();
                    k += 1;
                }
            }
            _ => {}
        }
        Bounds::from_corners(point(left, cell.top()), point(right, cell.bottom()))
    }

    /// For the slot row `r`: text in a cell out of view to the left that
    /// runs on rightwards into it, or from the right leftwards. Asks at most
    /// [`SPILL_COLUMNS`] cells either way, no further than [`SPILL_REACH`],
    /// and only inside the used range.
    fn probe(
        &self,
        frame: &mut PaneFrame,
        in_view: &InView,
        r: usize,
        lay: &Lay,
        window: &mut Window,
        cx: &App,
    ) {
        let Some(used) = lay.used else {
            return;
        };
        let (rows, cols, pane, geometry) = (in_view.rows, in_view.cols, in_view.pane, lay.geometry);
        let slot = |r: usize, c: usize| in_view.slots.get(r, c);
        let row = rows[r].ix;
        if !used.rows().contains(&row) {
            return;
        }
        // The panes run text across the freeze only while the columns past
        // it are scrolled to their start, as Excel's do: then the frozen
        // ones and those past them are neighbours, and each pane draws its
        // part of a cell's text from where the cell is. Scrolled on, they
        // are not, and text stops at the freeze line.
        let across = lay.geometry.scroll_x * f64::from(lay.geometry.zoom) < 0.5;
        let low = if pane.cols.start >= self.frozen.1 && !across {
            self.frozen.1
        } else {
            0
        };
        let high = if across {
            self.cols.count()
        } else {
            pane_col_end(pane, &self.cols, self.frozen.1)
        };
        for forward in [false, true] {
            let edge = if forward { cols.len() - 1 } else { 0 };
            if !slot(r, edge).free() {
                continue;
            }
            let key = (row, cols[edge].ix, forward, across);
            let kept = self.spill_found.borrow().get(&key).copied();
            let (at, view) = match kept {
                Some(None) => continue,
                Some(Some(at)) => {
                    lay.ask();
                    match self.delegate.cell(GridCell::new(row, at), cx) {
                        Some(view) if !view.is_blank() => (at, view),
                        _ => continue,
                    }
                }
                None => {
                    let from = GridCell::new(row, cols[edge].ix);
                    let found = self.look_for_spill(from, forward, (low, high), lay, cx);
                    let mut kept = self.spill_found.borrow_mut();
                    if kept.len() > SPILL_KEPT {
                        kept.clear();
                    }
                    kept.insert(key, found.as_ref().map(|(at, _)| *at));
                    match found {
                        Some(found) => found,
                        None => continue,
                    }
                }
            };
            let look = view.look.as_deref();
            let align = look.map(|look| look.align).unwrap_or_default();
            let wrap = look.is_some_and(|look| look.wrap);
            let z = f64::from(geometry.zoom);
            let left = geometry.bounds.origin.x + px(geometry.col_left(&self.cols, at) as f32);
            let width = px((f64::from(self.cols.size(at)) * z) as f32);
            let cell = Bounds::new(point(left, rows[r].start), size(width, rows[r].size));
            let Some(shaping) = self.shape_cell(&view, lay, window) else {
                continue;
            };
            let text_width = shaping.width();
            let pad = px(CELL_PAD * geometry.zoom);
            let fit = text::fit(
                view.kind,
                align,
                wrap,
                false,
                f32::from(text_width),
                f32::from(width - pad * 2.),
            );
            let Fit::Line {
                across,
                spill: true,
            } = fit
            else {
                continue;
            };
            let runs_in = match across {
                Across::Left => !forward,
                Across::Right => forward,
                Across::Center => true,
            };
            if !runs_in {
                continue;
            }
            // It runs over the empty cells between it and the view, and on
            // over the empty ones in view.
            let span = if forward {
                let mut k = cols.len();
                while k > 0 && slot(r, k - 1).free() {
                    k -= 1;
                }
                let start = if k < cols.len() {
                    cols[k].start
                } else {
                    pane.clip.left()
                };
                Bounds::from_corners(point(start, cell.top()), point(cell.right(), cell.bottom()))
            } else {
                let mut k = 0;
                while k < cols.len() && slot(r, k).free() {
                    k += 1;
                }
                let end = if k > 0 {
                    cols[k - 1].end()
                } else {
                    pane.clip.right()
                };
                Bounds::from_corners(point(cell.left(), cell.top()), point(end, cell.bottom()))
            };
            let place = Place {
                cell,
                span,
                merged: false,
            };
            self.lay_text(frame, &view, shaping, place, lay, window);
        }
    }

    /// Looks along the row from `from`, the cell at the view's edge, away
    /// from the view, for the first filled cell: at most [`SPILL_COLUMNS`]
    /// shown columns, no further than [`SPILL_REACH`], inside the used range
    /// and the pane's columns (`low` to `high`).
    fn look_for_spill(
        &self,
        from: GridCell,
        forward: bool,
        (low, high): (u32, u32),
        lay: &Lay,
        cx: &App,
    ) -> Option<(u32, CellView)> {
        let used = lay.used?;
        let row = from.row;
        let mut at = from.col;
        let mut reach = 0.;
        for _ in 0..SPILL_COLUMNS {
            let next = self.cols.next_shown(at, forward)?;
            if (forward && (next >= high || next > used.end.col))
                || (!forward && (next < low || next < used.start.col))
            {
                return None;
            }
            at = next;
            let here = GridCell::new(row, at);
            if self.merges.at(here).is_some() {
                return None;
            }
            lay.ask();
            if let Some(view) = self.delegate.cell(here, cx).filter(|view| !view.is_blank()) {
                return Some((at, view));
            }
            reach += f64::from(self.cols.size(at));
            if reach > SPILL_REACH {
                return None;
            }
        }
        None
    }

    /// `view`'s text shaped on one line, unless there is none or it would
    /// be drawn smaller than [`LEAST_TEXT`].
    fn shape_cell(&self, view: &CellView, lay: &Lay, window: &mut Window) -> Option<Shaping> {
        if view.is_blank() {
            return None;
        }
        let look = view.look.as_deref();
        let (font, size, color) = self.font_of(look, lay);
        if f32::from(size) < LEAST_TEXT {
            return None;
        }
        let mut shaping = Shaping {
            font,
            size,
            color: color.unwrap_or(lay.inks.ink),
            underline: look.is_some_and(|look| look.underline),
            strike: look.is_some_and(|look| look.strike),
            single: single_line(&view.text),
            line: Box::default(),
        };
        let run = shaping.run(shaping.single.len());
        *shaping.line = window
            .text_system()
            .shape_line(shaping.single.clone(), size, &[run], None);
        Some(shaping)
    }

    /// Lays out `view`'s text, already `shaping`, in its place.
    fn lay_text(
        &self,
        frame: &mut PaneFrame,
        view: &CellView,
        shaping: Shaping,
        place: Place,
        lay: &Lay,
        window: &mut Window,
    ) {
        let Place { cell, span, merged } = place;
        let geometry = lay.geometry;
        let look = view.look.as_deref();
        let align = look.map(|look| look.align).unwrap_or_default();
        let wrap = look.is_some_and(|look| look.wrap);
        let pad = px(CELL_PAD * geometry.zoom);
        let room = cell.size.width - pad * 2.;
        let text_size = shaping.size;
        let line_height = text_size * LINE_HEIGHT;
        let width = shaping.width();
        let fit = text::fit(
            view.kind,
            align,
            wrap,
            merged,
            f32::from(width),
            f32::from(room),
        );
        let v_align = look.map(|look| look.v_align).unwrap_or_default();
        let place_y = |block: Pixels| match v_align {
            CellVAlign::Top => cell.top() + px(1.) * geometry.zoom,
            CellVAlign::Center => cell.top() + (cell.size.height - block) / 2.,
            CellVAlign::Bottom => cell.bottom() - block - px(1.5) * geometry.zoom,
        };
        let clip = span.intersect(&frame.clip);
        let line_at = |across: Across, left: Pixels, right: Pixels, width: Pixels| {
            let x = text::start_x(
                across,
                f32::from(left),
                f32::from(right),
                f32::from(pad),
                f32::from(width),
            );
            point(px(x), place_y(line_height))
        };
        let (shaped, origin) = match fit {
            Fit::Line { across, .. } => (
                Shaped::Line(shaping.line),
                line_at(across, cell.left(), cell.right(), width),
            ),
            Fit::CenterAcross => (
                Shaped::Line(shaping.line),
                line_at(Across::Center, span.left(), span.right(), width),
            ),
            Fit::Wrap { across } => {
                let wrap_width = room.max(px(1.));
                let text: SharedString = view.text.clone();
                let Ok(lines) = window.text_system().shape_text(
                    text.clone(),
                    text_size,
                    &[shaping.run(text.len())],
                    Some(wrap_width),
                    None,
                ) else {
                    return;
                };
                let count: usize = lines
                    .iter()
                    .map(|line| line.wrap_boundaries.len() + 1)
                    .sum();
                let block = line_height * count as f32;
                let align = match across {
                    Across::Left => TextAlign::Left,
                    Across::Center => TextAlign::Center,
                    Across::Right => TextAlign::Right,
                };
                (
                    Shaped::Wrapped(lines.into_iter().collect(), align, wrap_width),
                    point(cell.left() + pad, place_y(block)),
                )
            }
            Fit::Hashes { across } => {
                let hash = measure(window, "#", &shaping.font, text_size);
                let count = text::hashes(f32::from(room), f32::from(hash));
                if count == 0 {
                    return;
                }
                let hashes: SharedString = "#".repeat(count).into();
                let line = window.text_system().shape_line(
                    hashes.clone(),
                    text_size,
                    &[shaping.run(hashes.len())],
                    None,
                );
                let origin = line_at(across, cell.left(), cell.right(), line.width());
                (Shaped::Line(Box::new(line)), origin)
            }
            Fit::Repeat => {
                let times = text::repeats(f32::from(room), f32::from(width));
                let repeated: SharedString = shaping.single.repeat(times).into();
                let line = window.text_system().shape_line(
                    repeated.clone(),
                    text_size,
                    &[shaping.run(repeated.len())],
                    None,
                );
                (
                    Shaped::Line(Box::new(line)),
                    point(cell.left() + pad, place_y(line_height)),
                )
            }
        };
        frame.texts.push(TextItem {
            shaped,
            origin,
            line_height,
            clip,
        });
    }

    /// The font, size on screen and colour of text with `look`.
    fn font_of(&self, look: Option<&CellLook>, lay: &Lay) -> (Font, Pixels, Option<Hsla>) {
        let zoom = lay.geometry.zoom;
        let font = self.cell_font(look, lay.family.clone());
        let size = look.and_then(|look| look.size).unwrap_or(self.font_size) * zoom;
        (font, size, look.and_then(|look| look.color))
    }

    /// The font text with `look` is shaped in, over a cell or in the field
    /// it is edited in: the look's family, or `family`, the default; bold
    /// and italic as the look says; and the grid's fallbacks.
    pub(crate) fn cell_font(&self, look: Option<&CellLook>, family: SharedString) -> Font {
        let family = look.and_then(|look| look.font.clone()).unwrap_or(family);
        let mut font = gpui_kit::font(family);
        if look.is_some_and(|look| look.bold) {
            font.weight = FontWeight::BOLD;
        }
        if look.is_some_and(|look| look.italic) {
            font.style = FontStyle::Italic;
        }
        font.fallbacks = self.font_fallbacks.clone();
        font
    }
}

/// Where the columns of `pane` end: the frozen ones, or the sheet's end.
fn pane_col_end(pane: &Pane, cols: &AxisSizes, frozen: u32) -> u32 {
    if pane.cols.start < frozen {
        frozen
    } else {
        cols.count()
    }
}

/// `range` on screen as `pane` puts it (see [`Geometry::range_bounds_in`]),
/// cut to the lines just round the pane so that a range a million rows long
/// keeps exact edges near the view.
fn clipped_bounds(
    geometry: &Geometry,
    rows: &AxisSizes,
    cols: &AxisSizes,
    range: GridRange,
    pane: &Pane,
) -> Bounds<Pixels> {
    let row_lo = pane.rows.start.saturating_sub(1);
    let col_lo = pane.cols.start.saturating_sub(1);
    let near = GridRange::new(
        GridCell::new(
            range.start.row.clamp(row_lo, pane.rows.end),
            range.start.col.clamp(col_lo, pane.cols.end),
        ),
        GridCell::new(
            range.end.row.clamp(row_lo, pane.rows.end),
            range.end.col.clamp(col_lo, pane.cols.end),
        ),
    );
    geometry.range_bounds_in(rows, cols, near, pane)
}

/// `bounds` grown a pixel back over the gridlines before it, as a fill
/// covers them.
fn grow_back(bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    Bounds::from_corners(bounds.origin - point(px(1.), px(1.)), bounds.bottom_right())
}

/// `bounds` less its own gridlines at the right and the bottom.
fn shrink(bounds: Bounds<Pixels>) -> Bounds<Pixels> {
    Bounds::from_corners(bounds.origin, bounds.bottom_right() - point(px(1.), px(1.)))
}

/// `whole` less `hole`, as up to four boxes.
fn subtract(whole: Bounds<Pixels>, hole: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
    let mut parts = Vec::with_capacity(4);
    let hole = hole.intersect(&whole);
    if hole.size.width <= px(0.) || hole.size.height <= px(0.) {
        parts.push(whole);
        return parts;
    }
    let mut push = |a: Point<Pixels>, b: Point<Pixels>| {
        if b.x > a.x && b.y > a.y {
            parts.push(Bounds::from_corners(a, b));
        }
    };
    push(whole.origin, point(whole.right(), hole.top()));
    push(point(whole.left(), hole.bottom()), whole.bottom_right());
    push(
        point(whole.left(), hole.top()),
        point(hole.left(), hole.bottom()),
    );
    push(
        point(hole.right(), hole.top()),
        point(whole.right(), hole.bottom()),
    );
    parts
}

/// The four sides of an outline `width` wide round `bounds`, over the
/// gridlines at its edge.
fn outline(bounds: Bounds<Pixels>, width: Pixels) -> [Bounds<Pixels>; 4] {
    let outer = Bounds::from_corners(
        bounds.origin - point(px(1.), px(1.)),
        bounds.bottom_right() + point(width - px(1.), width - px(1.)),
    );
    [
        Bounds::new(outer.origin, size(outer.size.width, width)),
        Bounds::new(
            point(outer.left(), outer.bottom() - width),
            size(outer.size.width, width),
        ),
        Bounds::new(outer.origin, size(width, outer.size.height)),
        Bounds::new(
            point(outer.right() - width, outer.top()),
            size(width, outer.size.height),
        ),
    ]
}

/// A dashed outline round `bounds`: the copied range.
fn dashed_outline(bounds: Bounds<Pixels>) -> Vec<Bounds<Pixels>> {
    let mut dashes = Vec::new();
    let outer = Bounds::from_corners(
        bounds.origin - point(px(1.), px(1.)),
        bounds.bottom_right() + point(px(1.), px(1.)),
    );
    let (dash, gap, width) = (px(4.), px(3.), px(2.));
    let mut x = outer.left();
    while x < outer.right() {
        let length = dash.min(outer.right() - x);
        dashes.push(Bounds::new(point(x, outer.top()), size(length, width)));
        dashes.push(Bounds::new(
            point(x, outer.bottom() - width),
            size(length, width),
        ));
        x += dash + gap;
    }
    let mut y = outer.top();
    while y < outer.bottom() {
        let length = dash.min(outer.bottom() - y);
        dashes.push(Bounds::new(point(outer.left(), y), size(width, length)));
        dashes.push(Bounds::new(
            point(outer.right() - width, y),
            size(width, length),
        ));
        y += dash + gap;
    }
    dashes
}

/// What lies round a cell for its borders: the line its neighbours above
/// and to the left draw on the shared sides, and whether it is the last in
/// view either way.
#[derive(Clone, Copy)]
struct Neighbours {
    top: Option<BorderStroke>,
    left: Option<BorderStroke>,
    last_row: bool,
    last_col: bool,
}

/// The quads of `look`'s borders round `bounds`; with `neighbours`, only
/// the top and left (each the thicker of the two) and the far sides of the
/// last in view.
fn push_borders(
    out: &mut Vec<(Bounds<Pixels>, Hsla)>,
    look: &CellLook,
    bounds: Bounds<Pixels>,
    ink: Hsla,
    neighbours: Option<Neighbours>,
) {
    let thicker = |a: Option<BorderStroke>, b: Option<BorderStroke>| match (a, b) {
        (Some(a), Some(b)) if b.style.weight() > a.style.weight() => Some(b),
        (Some(a), _) => Some(a),
        (None, b) => b,
    };
    let borders = &look.borders;
    let (top, left, bottom, right) = match neighbours {
        Some(near) => (
            thicker(borders.top, near.top),
            thicker(borders.left, near.left),
            borders.bottom.filter(|_| near.last_row),
            borders.right.filter(|_| near.last_col),
        ),
        None => (borders.top, borders.left, borders.bottom, borders.right),
    };
    // Each side on the gridline it stands for: the pixel before the cell's
    // top and left, the cell's own last pixel at the bottom and right.
    let sides = [
        (top, true, bounds.top() - px(1.)),
        (bottom, true, bounds.bottom() - px(1.)),
        (left, false, bounds.left() - px(1.)),
        (right, false, bounds.right() - px(1.)),
    ];
    for (stroke, across, at) in sides {
        let Some(stroke) = stroke else {
            continue;
        };
        let colour = stroke.color.unwrap_or(ink);
        let weight = stroke.style.weight();
        let start = at - px(((weight - 1.) / 2.).floor());
        let (from, to) = if across {
            (bounds.left() - px(1.), bounds.right())
        } else {
            (bounds.top() - px(1.), bounds.bottom())
        };
        let mut piece = |offset: Pixels, thick: Pixels, a: Pixels, b: Pixels| {
            let quad = if across {
                Bounds::from_corners(point(a, start + offset), point(b, start + offset + thick))
            } else {
                Bounds::from_corners(point(start + offset, a), point(start + offset + thick, b))
            };
            out.push((quad, colour));
        };
        match stroke.style {
            BorderStyle::Dashed | BorderStyle::Dotted => {
                let (on, off) = if stroke.style == BorderStyle::Dashed {
                    (px(3.), px(2.))
                } else {
                    (px(1.), px(1.))
                };
                let mut a = from;
                while a < to {
                    piece(px(0.), px(1.), a, (a + on).min(to));
                    a += on + off;
                }
            }
            BorderStyle::Double => {
                piece(px(0.), px(1.), from, to);
                piece(px(2.), px(1.), from, to);
            }
            _ => piece(px(0.), px(weight), from, to),
        }
    }
}
