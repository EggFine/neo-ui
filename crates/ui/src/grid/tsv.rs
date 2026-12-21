// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The text a spreadsheet puts on the clipboard, as Excel writes and reads
//! it: cells split by tabs, rows by line ends (CRLF, written after every
//! row), and a cell that holds a tab, a line break or starts with a quote
//! put between quotes, its quotes doubled.
//!
//! A [`GridDelegate`](super::GridDelegate) uses these in its `copy` and
//! `paste`, with GPUI's clipboard:
//!
//! ```ignore
//! fn copy(&mut self, selection: &GridSelection, cut: bool, _: &mut Window,
//!         cx: &mut Context<DataGrid<Self>>) {
//!     let range = selection.last();
//!     let rows: Vec<Vec<String>> = range.rows()
//!         .map(|row| range.cols().map(|col| self.input_text(row, col)).collect())
//!         .collect();
//!     cx.write_to_clipboard(ClipboardItem::new_string(tsv::encode(&rows)));
//!     self.cut_from = cut.then_some(range);
//! }
//!
//! fn paste(&mut self, selection: &GridSelection, _: &mut Window,
//!          cx: &mut Context<DataGrid<Self>>) {
//!     let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) else {
//!         return;
//!     };
//!     let at = selection.last().start;
//!     for (r, row) in tsv::decode(&text).into_iter().enumerate() {
//!         for (c, cell) in row.into_iter().enumerate() {
//!             self.set_input(at.row + r as u32, at.col + c as u32, cell);
//!         }
//!     }
//!     cx.notify(); // and push the content to the grid: grid.refresh(cx)
//! }
//! ```

/// The rows of cells as clipboard text: tabs between cells, CRLF after
/// every row (the last too, as Excel writes it).
pub fn encode(rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    for row in rows {
        for (at, cell) in row.iter().enumerate() {
            if at > 0 {
                out.push('\t');
            }
            push_cell(&mut out, cell);
        }
        out.push_str("\r\n");
    }
    out
}

/// One cell, between quotes when it must be.
fn push_cell(out: &mut String, cell: &str) {
    let quoted = cell.starts_with('"') || cell.contains(['\t', '\n', '\r']);
    if !quoted {
        out.push_str(cell);
        return;
    }
    out.push('"');
    for ch in cell.chars() {
        if ch == '"' {
            out.push('"');
        }
        out.push(ch);
    }
    out.push('"');
}

/// Clipboard text as rows of cells. Rows end with CRLF, LF or CR; one line
/// end at the very end makes no empty row after it. A cell that starts with
/// a quote is read to its closing quote, over tabs and line breaks, `""`
/// being one quote; a quote never closed is read as it stands. Rows keep
/// as many cells as they have; no text is no rows.
pub fn decode(text: &str) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    if text.is_empty() {
        return rows;
    }
    let mut row = Vec::new();
    let mut rest = text;
    loop {
        let (cell, end) = read_cell(rest);
        row.push(cell);
        match end {
            End::Cell(next) => rest = next,
            End::Row(next) => {
                rows.push(std::mem::take(&mut row));
                if next.is_empty() {
                    return rows;
                }
                rest = next;
            }
            End::Text => {
                rows.push(row);
                return rows;
            }
        }
    }
}

/// What ends a cell, and the text after it.
enum End<'a> {
    Cell(&'a str),
    Row(&'a str),
    Text,
}

/// The cell at the start of `text`, and what ends it.
fn read_cell(text: &str) -> (String, End<'_>) {
    if let Some(quoted) = text.strip_prefix('"')
        && let Some((cell, after)) = read_quoted(quoted)
    {
        // What follows the closing quote, up to the cell's end, is kept as
        // it stands.
        let (tail, end) = read_plain(after);
        return (cell + &tail, end);
    }
    read_plain(text)
}

/// Up to the next tab or line end.
fn read_plain(text: &str) -> (String, End<'_>) {
    match text.find(['\t', '\r', '\n']) {
        None => (text.to_owned(), End::Text),
        Some(at) => {
            let cell = text[..at].to_owned();
            let after = &text[at..];
            if let Some(next) = after.strip_prefix('\t') {
                (cell, End::Cell(next))
            } else if let Some(next) = after.strip_prefix("\r\n") {
                (cell, End::Row(next))
            } else {
                (cell, End::Row(&after[1..]))
            }
        }
    }
}

/// The text of a quoted cell, `""` being one quote, and what follows its
/// closing quote; `None` when it never closes.
fn read_quoted(text: &str) -> Option<(String, &str)> {
    let mut cell = String::new();
    let mut chars = text.char_indices().peekable();
    while let Some((at, ch)) = chars.next() {
        if ch != '"' {
            cell.push(ch);
            continue;
        }
        if chars.peek().is_some_and(|(_, next)| *next == '"') {
            chars.next();
            cell.push('"');
            continue;
        }
        return Some((cell, &text[at + 1..]));
    }
    None
}
