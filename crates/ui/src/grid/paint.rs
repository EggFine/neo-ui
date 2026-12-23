// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Paints a [`Frame`]: in each pane, clipped to it, the paper, gridlines,
//! merges as one block and fills (over the gridlines, which they hide),
//! the selection's tint, text, borders, the cells' buttons, the copied
//! range's marquee, what a drag of the fill handle reaches, the
//! selection's outline and the references of a formula being typed; then,
//! over the cells, the fill handle ([`paint_cells`]); then, over the app's
//! items on the cells, the freeze lines and the headers, with the selected
//! rows and columns picked out and a double line where hidden ones sit
//! ([`paint_chrome`]).

use gpui_kit::{App, Bounds, ContentMask, Pixels, TextAlign, Window, fill, point, px, size};

use super::buttons::paint_button;
use super::frame::{Frame, HeaderLabel, PaneFrame, Shaped, TextItem};

/// The desk, each pane's cells and the fill handle: what the app's items
/// are painted over.
pub(crate) fn paint_cells(
    frame: &Frame,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let inks = frame.inks;
    window.paint_quad(fill(bounds, inks.desk));
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        for pane in &frame.panes {
            window.with_content_mask(Some(ContentMask { bounds: pane.clip }), |window| {
                paint_pane(frame, pane, window, cx);
            });
        }
        if let Some(handle) = frame.fill_handle {
            let cells = frame.geometry.cells_area();
            window.with_content_mask(Some(ContentMask { bounds: cells }), |window| {
                window.paint_quad(fill(handle.ring, inks.paper));
                window.paint_quad(fill(handle.square, inks.outline));
            });
        }
    });
}

/// What is painted over the cells and the app's items on them: the freeze
/// lines, the headers and a header edge being dragged.
pub(crate) fn paint_chrome(
    frame: &Frame,
    bounds: Bounds<Pixels>,
    window: &mut Window,
    cx: &mut App,
) {
    let inks = frame.inks;
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        if let Some(x) = frame.freeze_x {
            let top = bounds.top() + frame.geometry.header.height;
            window.paint_quad(fill(
                Bounds::new(point(x - px(1.), top), size(px(1.), bounds.bottom() - top)),
                inks.freeze,
            ));
        }
        if let Some(y) = frame.freeze_y {
            let left = bounds.left() + frame.geometry.header.width;
            window.paint_quad(fill(
                Bounds::new(point(left, y - px(1.)), size(bounds.right() - left, px(1.))),
                inks.freeze,
            ));
        }
        paint_headers(frame, bounds, window, cx);
        if let Some(line) = frame.resize_line {
            window.paint_quad(fill(line, inks.outline));
        }
    });
}

fn paint_pane(frame: &Frame, pane: &PaneFrame, window: &mut Window, cx: &mut App) {
    let inks = frame.inks;
    let clip = pane.clip;
    let (Some(first_row), Some(last_row), Some(first_col), Some(last_col)) = (
        pane.rows.first(),
        pane.rows.last(),
        pane.cols.first(),
        pane.cols.last(),
    ) else {
        return;
    };
    // The paper reaches as far as the sheet does, and no further.
    let sheet = Bounds::from_corners(
        point(first_col.start, first_row.start),
        point(
            last_col.start + last_col.size,
            last_row.start + last_row.size,
        ),
    )
    .intersect(&clip);
    window.paint_quad(fill(sheet, inks.paper));
    if frame.gridlines {
        for col in &pane.cols {
            let x = col.start + col.size - px(1.);
            window.paint_quad(fill(
                Bounds::new(point(x, sheet.top()), size(px(1.), sheet.size.height)),
                inks.gridline,
            ));
        }
        for row in &pane.rows {
            let y = row.start + row.size - px(1.);
            window.paint_quad(fill(
                Bounds::new(point(sheet.left(), y), size(sheet.size.width, px(1.))),
                inks.gridline,
            ));
        }
    }
    for (bounds, colour) in &pane.covers {
        window.paint_quad(fill(*bounds, *colour));
    }
    for tint in &pane.tints {
        window.paint_quad(fill(*tint, inks.tint));
    }
    for text in &pane.texts {
        paint_text(text, window, cx);
    }
    for (bounds, colour) in &pane.borders {
        window.paint_quad(fill(*bounds, *colour));
    }
    for button in &pane.buttons {
        let mask = ContentMask {
            bounds: button.clip,
        };
        window.with_content_mask(Some(mask), |window| paint_button(button, &inks, window));
    }
    for cleared in &pane.fill_clears {
        window.paint_quad(fill(*cleared, inks.fill_clear));
    }
    for dash in &pane.marquee {
        window.paint_quad(fill(*dash, inks.outline));
    }
    for dash in &pane.fill_preview {
        window.paint_quad(fill(*dash, inks.fill_preview));
    }
    for side in &pane.outlines {
        window.paint_quad(fill(*side, inks.outline));
    }
    for (side, ink) in &pane.references {
        window.paint_quad(fill(*side, *ink));
    }
}

fn paint_text(text: &TextItem, window: &mut Window, cx: &mut App) {
    if text.clip.size.width <= px(0.) || text.clip.size.height <= px(0.) {
        return;
    }
    window.with_content_mask(
        Some(ContentMask { bounds: text.clip }),
        |window| match &text.shaped {
            Shaped::Line(line) => {
                let _ = line.paint(
                    text.origin,
                    text.line_height,
                    TextAlign::Left,
                    None,
                    window,
                    cx,
                );
            }
            Shaped::Wrapped(lines, align, width) => {
                let mut origin = text.origin;
                for line in lines {
                    let bounds = Bounds::new(origin, size(*width, text.line_height));
                    let _ = line.paint(origin, text.line_height, *align, Some(bounds), window, cx);
                    origin.y += text.line_height * (line.wrap_boundaries.len() + 1) as f32;
                }
            }
        },
    );
}

fn paint_headers(frame: &Frame, bounds: Bounds<Pixels>, window: &mut Window, cx: &mut App) {
    let geometry = &frame.geometry;
    let header = geometry.header;
    if header.width <= px(0.) && header.height <= px(0.) {
        return;
    }
    let inks = frame.inks;
    let col_band = Bounds::new(
        point(bounds.left() + header.width, bounds.top()),
        size(
            (bounds.size.width - header.width).max(px(0.)),
            header.height,
        ),
    );
    let row_band = Bounds::new(
        point(bounds.left(), bounds.top() + header.height),
        size(
            header.width,
            (bounds.size.height - header.height).max(px(0.)),
        ),
    );
    let corner = Bounds::new(bounds.origin, header);
    window.paint_quad(fill(col_band, inks.header));
    window.paint_quad(fill(row_band, inks.header));
    window.paint_quad(fill(corner, inks.header));
    let line = |window: &mut Window, bounds: Bounds<Pixels>| {
        window.paint_quad(fill(bounds, inks.header_line));
    };
    window.with_content_mask(Some(ContentMask { bounds: col_band }), |window| {
        for label in &frame.col_headers {
            paint_header(frame, label, true, window, cx);
        }
        for x in &frame.col_marks {
            for at in mark_lines(*x, col_band.left()) {
                window.paint_quad(fill(
                    Bounds::new(point(at, col_band.top()), size(px(1.), header.height)),
                    inks.hidden_mark,
                ));
            }
        }
    });
    window.with_content_mask(Some(ContentMask { bounds: row_band }), |window| {
        for label in &frame.row_headers {
            paint_header(frame, label, false, window, cx);
        }
        for y in &frame.row_marks {
            for at in mark_lines(*y, row_band.top()) {
                window.paint_quad(fill(
                    Bounds::new(point(row_band.left(), at), size(header.width, px(1.))),
                    inks.hidden_mark,
                ));
            }
        }
    });
    // The headers' edges against the cells.
    line(
        window,
        Bounds::new(
            point(bounds.left(), bounds.top() + header.height - px(1.)),
            size(bounds.size.width, px(1.)),
        ),
    );
    line(
        window,
        Bounds::new(
            point(bounds.left() + header.width - px(1.), bounds.top()),
            size(px(1.), bounds.size.height),
        ),
    );
    // The corner's mark: a triangle's worth, as a small square, that
    // selects all.
    let mark = (header.height * 0.4).min(header.width * 0.4).max(px(3.));
    window.paint_quad(fill(
        Bounds::new(
            point(
                corner.right() - mark - px(3.),
                corner.bottom() - mark - px(3.),
            ),
            size(mark, mark),
        ),
        inks.header_line,
    ));
}

/// Where the two lines of the mark for hidden lines at `at` go, as Excel
/// draws it: one where the separator would be, the other two pixels on,
/// both inside the band that starts at `band`.
fn mark_lines(at: Pixels, band: Pixels) -> [Pixels; 2] {
    let first = (at - px(1.)).max(band);
    [first, first + px(3.)]
}

fn paint_header(
    frame: &Frame,
    label: &HeaderLabel,
    across: bool,
    window: &mut Window,
    cx: &mut App,
) {
    let inks = frame.inks;
    let bounds = label.bounds;
    match label.picked {
        1 => window.paint_quad(fill(bounds, inks.header_picked)),
        2 => window.paint_quad(fill(bounds, inks.header_whole)),
        _ => {}
    }
    // The line between headers, and under a picked one the outline's colour
    // on the side towards the cells.
    if across {
        window.paint_quad(fill(
            Bounds::new(
                point(bounds.right() - px(1.), bounds.top()),
                size(px(1.), bounds.size.height),
            ),
            inks.header_line,
        ));
        if label.picked > 0 {
            window.paint_quad(fill(
                Bounds::new(
                    point(bounds.left(), bounds.bottom() - px(2.)),
                    size(bounds.size.width, px(2.)),
                ),
                inks.header_mark,
            ));
        }
    } else {
        window.paint_quad(fill(
            Bounds::new(
                point(bounds.left(), bounds.bottom() - px(1.)),
                size(bounds.size.width, px(1.)),
            ),
            inks.header_line,
        ));
        if label.picked > 0 {
            window.paint_quad(fill(
                Bounds::new(
                    point(bounds.right() - px(2.), bounds.top()),
                    size(px(2.), bounds.size.height),
                ),
                inks.header_mark,
            ));
        }
    }
    if bounds.size.width < px(4.) || bounds.size.height < px(4.) {
        return;
    }
    let text = &label.text;
    let height = frame.header_line_height.max(px(1.)).min(bounds.size.height);
    let origin = point(
        bounds.center().x - text.width() / 2.,
        bounds.center().y - height / 2.,
    );
    window.with_content_mask(Some(ContentMask { bounds }), |window| {
        let _ = text.paint(origin, height, TextAlign::Left, None, window, cx);
    });
}
