// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! One frame of the grid, worked out before it is painted: the scroll and
//! the headers' size for the view, each pane's cells (see `cells`), and the
//! headers, with the selected rows and columns picked out.

use std::cell::{Cell, RefCell};
use std::ops::Range;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{
    App, Bounds, Context, CursorStyle, Font, Hsla, Pixels, Point, ShapedLine, SharedString,
    TextAlign, TextRun, Window, WrappedLine, point, px, rgb, size,
};

use super::axis::AxisSizes;
use super::buttons::CellButton;
use super::cells::Lay;
use super::delegate::GridDelegate;
use super::fill::FillHandle;
use super::hit::{Divider, GRIP, Geometry, Pane};
use super::types::{GridCell, GridPaper, GridRange};
use super::{DataGrid, Drag};

/// The room between a cell's sides and its text, logical pixels.
pub(crate) const CELL_PAD: f32 = 2.;
/// A cell's line of text is this many times its size tall.
pub(crate) const LINE_HEIGHT: f32 = 1.25;

/// The colours a frame is painted in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Inks {
    pub(crate) desk: Hsla,
    pub(crate) paper: Hsla,
    pub(crate) ink: Hsla,
    pub(crate) gridline: Hsla,
    pub(crate) header: Hsla,
    pub(crate) header_text: Hsla,
    pub(crate) header_line: Hsla,
    /// The double line where hidden rows or columns sit, on the headers.
    pub(crate) hidden_mark: Hsla,
    pub(crate) header_picked: Hsla,
    pub(crate) header_whole: Hsla,
    /// The line under a picked header, towards the cells: on the headers,
    /// which stand in the interface's colours.
    pub(crate) header_mark: Hsla,
    pub(crate) picked_text: Hsla,
    /// The numbers of the rows a filter keeps, as Excel shows them in blue:
    /// on the headers, and on a picked one.
    pub(crate) filtered_text: Hsla,
    pub(crate) filtered_picked: Hsla,
    /// The selection's tint and outline, on the paper: in the paper's own
    /// accent, so that white paper in a dark interface keeps a visible one.
    pub(crate) tint: Hsla,
    pub(crate) outline: Hsla,
    pub(crate) freeze: Hsla,
    /// The dashed outline of the range a drag of the fill handle reaches,
    /// and the wash over the cells a drag back inside it would clear.
    pub(crate) fill_preview: Hsla,
    pub(crate) fill_clear: Hsla,
    /// A cell's button (Excel's filter button): its edge, face and glyph,
    /// on the paper.
    pub(crate) button_edge: Hsla,
    pub(crate) button_face: Hsla,
    pub(crate) button_glyph: Hsla,
}

impl Inks {
    pub(crate) fn new(paper: GridPaper, cx: &App) -> Self {
        let theme = cx.theme();
        // White paper keeps the accent of the look's light mode, which is
        // made to read on white; the theme's paper takes the theme's own.
        let (sheet, ink, gridline, accent) = match paper {
            GridPaper::Document => (
                rgb(0xffffff).into(),
                rgb(0x000000).into(),
                rgb(0xd9d9d9).into(),
                neo_look::light_primary(cx),
            ),
            GridPaper::Theme => (
                theme.background,
                theme.foreground,
                theme.border,
                theme.primary,
            ),
        };
        let accent = readable_on(accent, sheet, ink);
        let header = crate::mixed(theme.foreground, 0.04, theme.background);
        let mut tint = accent;
        tint.a = 0.14;
        let header_picked = crate::mixed(theme.primary, 0.16, header);
        let header_whole = crate::mixed(theme.primary, 0.32, header);
        // The look's accent, as the headers' marks take it, made to read as
        // text on the headers, picked or not.
        let filtered_text = readable(theme.primary, header, theme.foreground, TEXT_CONTRAST);
        let filtered_picked = [header_whole, header_picked]
            .into_iter()
            .fold(filtered_text, |ink, under| {
                readable(ink, under, theme.foreground, TEXT_CONTRAST)
            });
        Self {
            desk: theme.background,
            paper: sheet,
            ink,
            gridline,
            header,
            header_text: theme.muted_foreground,
            header_line: theme.border,
            hidden_mark: readable_on(theme.border, header, theme.foreground),
            header_picked,
            header_whole,
            header_mark: readable_on(theme.primary, header, theme.foreground),
            picked_text: theme.foreground,
            filtered_text,
            filtered_picked,
            tint,
            outline: accent,
            freeze: crate::mixed(ink, 0.45, sheet),
            fill_preview: crate::mixed(ink, 0.55, sheet),
            fill_clear: Hsla {
                a: 0.22,
                ..crate::mixed(ink, 0.5, sheet)
            },
            button_edge: readable_on(crate::mixed(ink, 0.45, sheet), sheet, ink),
            button_face: crate::mixed(ink, 0.04, sheet),
            button_glyph: crate::mixed(ink, 0.85, sheet),
        }
    }
}

/// The contrast of two colours, as WCAG reckons it: from 1 (the same) to 21
/// (black on white).
pub(crate) fn contrast(one: Hsla, other: Hsla) -> f32 {
    let luminance = |colour: Hsla| {
        let rgba = gpui_kit::Rgba::from(colour);
        let linear = |part: f32| {
            if part <= 0.04045 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(rgba.r) + 0.7152 * linear(rgba.g) + 0.0722 * linear(rgba.b)
    };
    let (a, b) = (luminance(one), luminance(other));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// What a line or a frame needs against what is behind it (WCAG's 3:1 for
/// the parts of a control).
pub(crate) const MARK_CONTRAST: f32 = 3.;

/// What text needs against what is behind it (WCAG's 4.5:1).
pub(crate) const TEXT_CONTRAST: f32 = 4.5;

/// `accent`, taken towards `ink` until it stands out from `paper` as a line
/// must; an accent that already does is kept as it is.
fn readable_on(accent: Hsla, paper: Hsla, ink: Hsla) -> Hsla {
    readable(accent, paper, ink, MARK_CONTRAST)
}

/// `accent`, taken towards `ink` until its contrast with `paper` is
/// `least`; an accent that already has it is kept as it is.
pub(crate) fn readable(accent: Hsla, paper: Hsla, ink: Hsla, least: f32) -> Hsla {
    let mut accent = Hsla { a: 1., ..accent };
    for step in 1..=10 {
        if contrast(accent, paper) >= least {
            break;
        }
        accent = crate::mixed(ink, step as f32 / 10., accent);
    }
    accent
}

/// A line in view: which, and where on screen (window pixels).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Line {
    pub(crate) ix: u32,
    pub(crate) start: Pixels,
    pub(crate) size: Pixels,
}

impl Line {
    pub(crate) fn end(&self) -> Pixels {
        self.start + self.size
    }
}

/// Text, shaped.
pub(crate) enum Shaped {
    Line(Box<ShapedLine>),
    Wrapped(Vec<WrappedLine>, TextAlign, Pixels),
}

/// A cell's text, laid out: drawn from `origin`, kept inside `clip`.
pub(crate) struct TextItem {
    pub(crate) shaped: Shaped,
    pub(crate) origin: Point<Pixels>,
    pub(crate) line_height: Pixels,
    pub(crate) clip: Bounds<Pixels>,
}

/// One pane, ready to paint.
#[derive(Default)]
pub(crate) struct PaneFrame {
    pub(crate) clip: Bounds<Pixels>,
    pub(crate) rows: Vec<Line>,
    pub(crate) cols: Vec<Line>,
    /// Painted over the gridlines: merges as one block, then fills.
    pub(crate) covers: Vec<(Bounds<Pixels>, Hsla)>,
    pub(crate) tints: Vec<Bounds<Pixels>>,
    pub(crate) texts: Vec<TextItem>,
    pub(crate) borders: Vec<(Bounds<Pixels>, Hsla)>,
    pub(crate) marquee: Vec<Bounds<Pixels>>,
    pub(crate) outlines: Vec<Bounds<Pixels>>,
    /// While the fill handle is dragged: the cells a drag back inside the
    /// selection would clear, and the dashes round the range it reaches.
    pub(crate) fill_clears: Vec<Bounds<Pixels>>,
    pub(crate) fill_preview: Vec<Bounds<Pixels>>,
    /// The references of a formula being typed, in their colours.
    pub(crate) references: Vec<(Bounds<Pixels>, Hsla)>,
    /// The buttons of cells' decorations.
    pub(crate) buttons: Vec<CellButton>,
}

/// A heading of a row or a column.
pub(crate) struct HeaderLabel {
    pub(crate) bounds: Bounds<Pixels>,
    pub(crate) text: ShapedLine,
    /// 0: not selected; 1: a cell of it is; 2: all of it is.
    pub(crate) picked: u8,
    /// The colour its text was shaped in, which the tests read.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) ink: Hsla,
}

/// The headers' font and size on screen.
struct HeaderFont {
    font: Font,
    size: Pixels,
}

/// Everything one frame paints.
pub(crate) struct Frame {
    pub(crate) geometry: Geometry,
    pub(crate) inks: Inks,
    pub(crate) panes: Vec<PaneFrame>,
    pub(crate) gridlines: bool,
    pub(crate) col_headers: Vec<HeaderLabel>,
    pub(crate) row_headers: Vec<HeaderLabel>,
    /// Where hidden columns sit, across the window, and hidden rows, down
    /// it: one mark for each run of them, between the shown neighbours.
    pub(crate) col_marks: Vec<Pixels>,
    pub(crate) row_marks: Vec<Pixels>,
    pub(crate) header_line_height: Pixels,
    /// Where the frozen lines end, on screen, if any are frozen.
    pub(crate) freeze_x: Option<Pixels>,
    pub(crate) freeze_y: Option<Pixels>,
    /// A header edge being dragged: where it will go.
    pub(crate) resize_line: Option<Bounds<Pixels>>,
    /// The fill handle at the selection's bottom right, if it shows.
    pub(crate) fill_handle: Option<FillHandle>,
    /// Where the pointer grabs a header edge or the fill handle, and the
    /// cursor it shows.
    pub(crate) grips: Vec<(Bounds<Pixels>, CursorStyle)>,
    /// How many times the delegate was asked for a cell this frame.
    pub(crate) asked: usize,
    /// Whether the wheel is still easing: another frame is wanted.
    pub(crate) animating: bool,
}

impl<D: GridDelegate> DataGrid<D> {
    /// Works out the frame for the grid drawn in `bounds`.
    pub(crate) fn prepare(
        &mut self,
        bounds: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Frame {
        let zoom = self.zoom;
        let inks = Inks::new(self.paper, cx);
        let ui_font = cx.theme().font_family.clone();
        let header_size =
            (neo_look::CAPTION.to_pixels(window.rem_size()) * zoom.clamp(0.5, 2.)).max(px(6.));
        let header_height = if self.headers {
            (neo_look::GRID_HEADER.to_pixels(window.rem_size()) * zoom.clamp(0.5, 2.)).round()
        } else {
            px(0.)
        };
        let used = self.delegate.used_range(cx);
        // Laid out with the row headers as wide as last time, then again if
        // the rows now in view need them wider or narrower.
        let mut geometry = self.layout_geometry(bounds, self.geometry.header.width, header_height);
        let reveal = self.reveal.take();
        let animating = self.fit_scroll(&mut geometry, reveal, true);
        let header_font = HeaderFont {
            font: gpui_kit::font(ui_font.clone()),
            size: header_size,
        };
        let (row_labels, row_header_width) =
            self.measure_row_headers(&geometry, &header_font, &inks, window, cx);
        if row_header_width != geometry.header.width {
            geometry.header.width = row_header_width;
            self.fit_scroll(&mut geometry, reveal, false);
        }
        // Not laid out yet: what was to be seen waits for a view.
        let (view_x, view_y) = geometry.free_view();
        if view_x <= 0. || view_y <= 0. {
            self.reveal = self.reveal.or(reveal);
        }
        self.keep_geometry(&geometry, used.map(|used| used.end));
        let panes = geometry.panes(&self.rows, &self.cols);

        let mut frame = Frame {
            geometry: geometry.clone(),
            inks,
            panes: Vec::with_capacity(panes.len()),
            gridlines: self.gridlines,
            col_headers: Vec::new(),
            row_headers: Vec::new(),
            col_marks: Vec::new(),
            row_marks: Vec::new(),
            header_line_height: header_height,
            freeze_x: (self.frozen.1 > 0).then(|| bounds.origin.x + geometry.free_origin().x),
            freeze_y: (self.frozen.0 > 0).then(|| bounds.origin.y + geometry.free_origin().y),
            resize_line: None,
            fill_handle: None,
            grips: Vec::new(),
            asked: 0,
            animating,
        };
        let lay = Lay {
            geometry: &geometry,
            inks: &inks,
            used,
            family: self
                .font
                .clone()
                .unwrap_or_else(|| window.text_style().font_family.clone()),
            asked: Cell::new(0),
            references: self.reference_boxes(cx),
            merged: RefCell::default(),
            button_side: self.button_side(window),
        };
        for pane in &panes {
            let pane_frame = self.prepare_pane(pane, &lay, window, cx);
            frame.panes.push(pane_frame);
        }
        // The cells' buttons, for the pointer and a screen reader.
        self.buttons = frame
            .panes
            .iter()
            .flat_map(|pane| pane.buttons.iter().copied())
            .collect();
        frame.asked = lay.asked.get();
        if self.headers {
            self.prepare_headers(&mut frame, &panes, row_labels, &header_font, window, cx);
        }
        // The fill handle, over the cells and taking the pointer from them.
        frame.fill_handle = self.fill_handle(&geometry, &panes, cx);
        self.fill_grab = frame.fill_handle.map(|handle| handle.grab);
        if let Some(handle) = frame.fill_handle {
            frame.grips.push((handle.grab, CursorStyle::Crosshair));
        }
        if let Some(Drag::Resize {
            divider, size: now, ..
        }) = &self.drag
        {
            let z = f64::from(zoom);
            frame.resize_line = Some(match divider {
                Divider::Column(col) => {
                    let x = geometry.col_left(&self.cols, *col) + f64::from(*now) * z;
                    Bounds::new(
                        bounds.origin + point(px(x as f32) - px(1.), px(0.)),
                        size(px(1.), bounds.size.height),
                    )
                }
                Divider::Row(row) => {
                    let y = geometry.row_top(&self.rows, *row) + f64::from(*now) * z;
                    Bounds::new(
                        bounds.origin + point(px(0.), px(y as f32) - px(1.)),
                        size(bounds.size.width, px(1.)),
                    )
                }
            });
        }
        frame
    }

    /// The geometry of the grid in `bounds` as it stands, with headers this
    /// large.
    pub(crate) fn layout_geometry(
        &self,
        bounds: Bounds<Pixels>,
        header_width: Pixels,
        header_height: Pixels,
    ) -> Geometry {
        let scroll = self.scroll.borrow();
        Geometry {
            bounds,
            zoom: self.zoom,
            header: size(header_width, header_height),
            frozen: self.frozen,
            frozen_height: self.rows.start(self.frozen.0),
            frozen_width: self.cols.start(self.frozen.1),
            scroll_x: scroll.x,
            scroll_y: scroll.y,
        }
    }

    /// The row headers' labels for the rows `geometry` shows, and how wide
    /// the headers are: as the widest of them, at least four digits.
    fn measure_row_headers(
        &self,
        geometry: &Geometry,
        font: &HeaderFont,
        inks: &Inks,
        window: &mut Window,
        cx: &App,
    ) -> (Vec<(u32, ShapedLine, Hsla)>, Pixels) {
        let (font, text_size) = (&font.font, font.size);
        if !self.headers {
            return (Vec::new(), px(0.));
        }
        let pad = px(6.) * self.zoom.clamp(0.5, 2.);
        let mut width = shape(window, "0000", font, text_size, inks.header_text).width();
        let mut labels = Vec::new();
        let mut seen: Vec<Range<u32>> = Vec::new();
        for pane in geometry.panes(&self.rows, &self.cols) {
            if seen.contains(&pane.rows) {
                continue;
            }
            seen.push(pane.rows.clone());
            for row in shown(&self.rows, pane.rows.clone()) {
                let label = self.delegate.row_label(row, cx);
                let ink = if self.is_row_filtered(row) {
                    inks.filtered_text
                } else {
                    inks.header_text
                };
                let text = shape(window, &label, font, text_size, ink);
                width = width.max(text.width());
                labels.push((row, text, ink));
            }
        }
        (labels, (width + pad * 2.).round())
    }

    /// Keeps the scroll in range for the view `geometry` has, scrolls
    /// `reveal` into view and, with `tick`, eases the wheel on a frame:
    /// returns whether it is still easing.
    fn fit_scroll(
        &mut self,
        geometry: &mut Geometry,
        reveal: Option<GridCell>,
        tick: bool,
    ) -> bool {
        let (view_x, view_y) = geometry.free_view();
        let free_w = self.cols.total() - geometry.frozen_width;
        let free_h = self.rows.total() - geometry.frozen_height;
        {
            let mut scroll = self.scroll.borrow_mut();
            scroll.max_x = (free_w - view_x).max(0.);
            scroll.max_y = (free_h - view_y).max(0.);
            scroll.clamp();
        }
        if let Some(at) = reveal {
            self.reveal_now(at, geometry);
        }
        let mut scroll = self.scroll.borrow_mut();
        let animating = tick && scroll.tick(std::time::Instant::now());
        geometry.scroll_x = scroll.x;
        geometry.scroll_y = scroll.y;
        animating
    }

    /// Keeps `geometry` for hit testing, and tells the scroll bars how far
    /// they reach, the zoom and where the unfrozen part is.
    fn keep_geometry(&mut self, geometry: &Geometry, used: Option<GridCell>) {
        let (view_x, view_y) = geometry.free_view();
        let free_w = self.cols.total() - geometry.frozen_width;
        let free_h = self.rows.total() - geometry.frozen_height;
        let mut scroll = self.scroll.borrow_mut();
        if !scroll.dragging {
            let lead = self.selection.lead();
            let active = self.selection.active();
            let data_x = [used.map(|used| used.col), Some(active.col), Some(lead.col)]
                .into_iter()
                .flatten()
                .map(|col| self.cols.end(col))
                .fold(0., f64::max)
                - geometry.frozen_width;
            let data_y = [used.map(|used| used.row), Some(active.row), Some(lead.row)]
                .into_iter()
                .flatten()
                .map(|row| self.rows.end(row))
                .fold(0., f64::max)
                - geometry.frozen_height;
            scroll.reach_x = super::scroll::reach(free_w, data_x, scroll.x, view_x);
            scroll.reach_y = super::scroll::reach(free_h, data_y, scroll.y, view_y);
        }
        scroll.zoom = geometry.zoom;
        scroll.viewport = geometry.free_bounds();
        drop(scroll);
        self.geometry = geometry.clone();
    }

    /// Scrolls the least that brings `at` (or its merge) into the unfrozen
    /// part's view.
    pub(crate) fn reveal_now(&mut self, at: GridCell, geometry: &Geometry) {
        let range = self.merges.at(at).unwrap_or(GridRange::cell(at));
        let (view_x, view_y) = geometry.free_view();
        let mut scroll = self.scroll.borrow_mut();
        let (mut x, mut y) = (scroll.target_x, scroll.target_y);
        if range.start.col >= self.frozen.1 && view_x > 0. {
            let left = self.cols.start(range.start.col) - geometry.frozen_width;
            let right = self.cols.end(range.end.col) - geometry.frozen_width;
            if left < x {
                x = left;
            } else if right > x + view_x {
                x = (right - view_x).min(left);
            }
        }
        if range.start.row >= self.frozen.0 && view_y > 0. {
            let top = self.rows.start(range.start.row) - geometry.frozen_height;
            let bottom = self.rows.end(range.end.row) - geometry.frozen_height;
            if top < y {
                y = top;
            } else if bottom > y + view_y {
                y = (bottom - view_y).min(top);
            }
        }
        if (x - scroll.target_x).abs() > 0.001 || (y - scroll.target_y).abs() > 0.001 {
            scroll.jump(x, y);
        }
    }

    /// The headings over the columns and beside the rows in view.
    fn prepare_headers(
        &self,
        frame: &mut Frame,
        panes: &[Pane],
        row_labels: Vec<(u32, ShapedLine, Hsla)>,
        font: &HeaderFont,
        window: &mut Window,
        cx: &App,
    ) {
        let (font, text_size) = (&font.font, font.size);
        let geometry = &frame.geometry;
        let origin = geometry.bounds.origin;
        let z = f64::from(geometry.zoom);
        let ranges = self.selection.ranges();
        let all_rows =
            |range: &GridRange| range.start.row == 0 && range.end.row + 1 >= self.rows.count();
        let all_cols =
            |range: &GridRange| range.start.col == 0 && range.end.col + 1 >= self.cols.count();
        let mut seen_cols: Vec<Range<u32>> = Vec::new();
        let mut seen_rows: Vec<Range<u32>> = Vec::new();
        // Where the frozen part ends: what is scrolled under it is not shown.
        let freeze = geometry.free_origin();
        let (mut col_marks, mut row_marks): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
        for pane in panes {
            if !seen_cols.contains(&pane.cols) {
                seen_cols.push(pane.cols.clone());
                let mut lines = Vec::new();
                for col in shown(&self.cols, pane.cols.clone()) {
                    let left = geometry.col_left(&self.cols, col);
                    let width = f64::from(self.cols.size(col)) * z;
                    lines.push((col, left, left + width));
                    let bounds = Bounds::new(
                        origin + point(px(left as f32), px(0.)),
                        size(px(width as f32), geometry.header.height),
                    );
                    let picked = if ranges
                        .iter()
                        .any(|range| range.cols().contains(&col) && all_rows(range))
                    {
                        2
                    } else if ranges.iter().any(|range| range.cols().contains(&col)) {
                        1
                    } else {
                        0
                    };
                    let label = self.delegate.column_label(col, cx);
                    let colour = if picked > 0 {
                        frame.inks.picked_text
                    } else {
                        frame.inks.header_text
                    };
                    let text = shape(window, &label, font, text_size, colour);
                    frame.col_headers.push(HeaderLabel {
                        bounds,
                        text,
                        picked,
                        ink: colour,
                    });
                    let edge = Bounds::new(
                        point(bounds.right() - px(GRIP), bounds.top()),
                        size(px(GRIP * 2.), bounds.size.height),
                    );
                    frame.grips.push((edge, CursorStyle::ResizeLeftRight));
                }
                let under = (self.frozen.1 > 0 && pane.cols.start >= self.frozen.1)
                    .then(|| f64::from(freeze.x));
                hidden_runs(&self.cols, &lines, pane.cols.end, under, &mut col_marks);
            }
            if !seen_rows.contains(&pane.rows) {
                seen_rows.push(pane.rows.clone());
                let mut lines = Vec::new();
                for row in shown(&self.rows, pane.rows.clone()) {
                    let top = geometry.row_top(&self.rows, row);
                    let height = f64::from(self.rows.size(row)) * z;
                    lines.push((row, top, top + height));
                    let bounds = Bounds::new(
                        origin + point(px(0.), px(top as f32)),
                        size(geometry.header.width, px(height as f32)),
                    );
                    let picked = if ranges
                        .iter()
                        .any(|range| range.rows().contains(&row) && all_cols(range))
                    {
                        2
                    } else if ranges.iter().any(|range| range.rows().contains(&row)) {
                        1
                    } else {
                        0
                    };
                    // The rows a filter keeps have their numbers in the
                    // accent, as Excel's are blue.
                    let colour = match (picked > 0, self.is_row_filtered(row)) {
                        (true, true) => frame.inks.filtered_picked,
                        (true, false) => frame.inks.picked_text,
                        (false, true) => frame.inks.filtered_text,
                        (false, false) => frame.inks.header_text,
                    };
                    let text = match row_labels.iter().find(|(kept, ..)| *kept == row) {
                        Some((_, text, ink)) if *ink == colour => text.clone(),
                        _ => {
                            let label = self.delegate.row_label(row, cx);
                            shape(window, &label, font, text_size, colour)
                        }
                    };
                    frame.row_headers.push(HeaderLabel {
                        bounds,
                        text,
                        picked,
                        ink: colour,
                    });
                    let edge = Bounds::new(
                        point(bounds.left(), bounds.bottom() - px(GRIP)),
                        size(bounds.size.width, px(GRIP * 2.)),
                    );
                    frame.grips.push((edge, CursorStyle::ResizeUpDown));
                }
                let under = (self.frozen.0 > 0 && pane.rows.start >= self.frozen.0)
                    .then(|| f64::from(freeze.y));
                hidden_runs(&self.rows, &lines, pane.rows.end, under, &mut row_marks);
            }
        }
        // Each mark, and just past it the edge that opens what is hidden
        // there.
        let header = geometry.header;
        for x in col_marks {
            let x = origin.x + px(x as f32);
            frame.col_marks.push(x);
            let edge = Bounds::new(point(x, origin.y), size(px(GRIP), header.height));
            frame.grips.push((edge, CursorStyle::ResizeLeftRight));
        }
        for y in row_marks {
            let y = origin.y + px(y as f32);
            frame.row_marks.push(y);
            let edge = Bounds::new(point(origin.x, y), size(header.width, px(GRIP)));
            frame.grips.push((edge, CursorStyle::ResizeUpDown));
        }
    }
}

/// Where runs of hidden lines sit among `lines`, the shown lines of a pane
/// with where each starts and ends on screen: at the start of a shown line
/// that hidden ones come just before, and at the end of the last if hidden
/// ones follow it before the pane's lines end at `end`. A mark before
/// `under`, where the frozen part ends, is scrolled under it; one already
/// in `marks` is not found twice.
fn hidden_runs(
    axis: &AxisSizes,
    lines: &[(u32, f64, f64)],
    end: u32,
    under: Option<f64>,
    marks: &mut Vec<f64>,
) {
    let before = lines
        .iter()
        .filter(|(ix, ..)| {
            ix.checked_sub(1)
                .is_some_and(|before| axis.is_hidden(before))
        })
        .map(|(_, start, _)| *start);
    let after = lines
        .last()
        .filter(|(ix, ..)| ix + 1 < end && axis.is_hidden(ix + 1))
        .map(|(_, _, end)| *end);
    for at in before.chain(after) {
        let scrolled_under = under.is_some_and(|edge| at < edge - 0.5);
        if !scrolled_under && !marks.iter().any(|kept| (kept - at).abs() < 0.5) {
            marks.push(at);
        }
    }
}

/// The shown lines of `range`.
pub(crate) fn shown(axis: &AxisSizes, range: Range<u32>) -> impl Iterator<Item = u32> + '_ {
    let mut at = axis
        .shown_from(range.start, true)
        .filter(|ix| *ix < range.end);
    std::iter::from_fn(move || {
        let ix = at?;
        at = axis.next_shown(ix, true).filter(|next| *next < range.end);
        Some(ix)
    })
}

/// `text` shaped as one line.
fn shape(window: &mut Window, text: &str, font: &Font, size: Pixels, color: Hsla) -> ShapedLine {
    let text: SharedString = single_line(text);
    let run = TextRun {
        len: text.len(),
        font: font.clone(),
        color,
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window.text_system().shape_line(text, size, &[run], None)
}

/// How wide `text` is in `font` at `size`.
pub(crate) fn measure(window: &mut Window, text: &str, font: &Font, size: Pixels) -> Pixels {
    let text = single_line(text);
    let run = TextRun {
        len: text.len(),
        font: font.clone(),
        color: Hsla::default(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .layout_line(text.as_ref(), size, &[run], None)
        .width
}

/// `text` on one line: line breaks become spaces, as a cell that does not
/// wrap shows them.
pub(crate) fn single_line(text: &str) -> SharedString {
    if text.contains(['\n', '\r']) {
        text.replace("\r\n", " ").replace(['\n', '\r'], " ").into()
    } else {
        SharedString::from(text.to_owned())
    }
}
