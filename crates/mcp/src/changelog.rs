// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The migration table from `CHANGELOG.md`: the `### Migrating …` section
//! of `## [Unreleased]`, or, once that has none, of the newest release
//! that has one (right after a release, the table moves under its version):
//! a table of what an app wrote before and what it writes now, with the
//! paragraphs under it. The older releases' sections come after it.

use std::path::Path;

use crate::catalog::{Migration, MigrationRow};

/// The newest table: Unreleased's, or the latest release's.
pub fn migration(root: &Path) -> Option<Migration> {
    migrations(root).into_iter().next()
}

/// Every version's table, newest first: Unreleased's or the latest
/// release's, then the older ones.
pub fn migrations(root: &Path) -> Vec<Migration> {
    std::fs::read_to_string(root.join("CHANGELOG.md"))
        .map(|text| parse_all(&text))
        .unwrap_or_default()
}

/// The newest table in a changelog's text.
pub fn parse(text: &str) -> Option<Migration> {
    parse_all(text).into_iter().next()
}

/// Every table in a changelog's text, newest first.
pub fn parse_all(text: &str) -> Vec<Migration> {
    // The version sections (`## [Unreleased]`, `## [0.2.0] - …`), newest
    // first, as a changelog keeps them.
    let lines: Vec<&str> = text.lines().collect();
    let versions: Vec<usize> = (0..lines.len())
        .filter(|&at| lines[at].starts_with("## ["))
        .collect();
    versions
        .iter()
        .filter_map(|&from| {
            let body: Vec<&str> = lines[from + 1..]
                .iter()
                .take_while(|line| !line.starts_with("## "))
                .copied()
                .collect();
            table_in(&body)
        })
        .collect()
}

/// The `### Migrating …` table among one version's lines.
fn table_in(version: &[&str]) -> Option<Migration> {
    let start = version
        .iter()
        .position(|line| line.starts_with("### Migrating"))?;
    let title = version[start].trim_start_matches('#').trim().to_string();
    let section: Vec<&str> = version[start + 1..]
        .iter()
        .take_while(|line| !line.starts_with("### "))
        .copied()
        .collect();
    let mut intro = Vec::new();
    let mut rows = Vec::new();
    let mut notes: Vec<String> = Vec::new();
    let mut in_note = false;
    let mut header_seen = false;
    for line in section {
        let trimmed = line.trim();
        if header_seen && !trimmed.starts_with('|') {
            // A paragraph under the table; a blank line ends it.
            if trimmed.is_empty() {
                in_note = false;
            } else if in_note && let Some(note) = notes.last_mut() {
                note.push(' ');
                note.push_str(trimmed);
            } else {
                notes.push(trimmed.to_string());
                in_note = true;
            }
            continue;
        }
        if trimmed.starts_with('|') {
            let cells = cells(trimmed);
            if !header_seen {
                header_seen = true;
                continue;
            }
            if cells
                .iter()
                .all(|cell| cell.chars().all(|ch| matches!(ch, '-' | ':' | ' ')))
            {
                continue;
            }
            if let [from, to, ..] = cells.as_slice() {
                rows.push(MigrationRow {
                    from: from.clone(),
                    to: to.clone(),
                });
            }
        } else if !header_seen && !trimmed.is_empty() {
            intro.push(trimmed);
        }
    }
    Some(Migration {
        title,
        intro: intro.join(" "),
        rows,
        notes,
    })
}

/// A table row's cells, `\|` read as a `|` inside a cell.
fn cells(row: &str) -> Vec<String> {
    let inner = row.trim().trim_start_matches('|');
    let inner = inner.strip_suffix('|').unwrap_or(inner);
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut chars = inner.chars().peekable();
    while let Some(ch) = chars.next() {
        match ch {
            '\\' if chars.peek() == Some(&'|') => {
                cell.push('|');
                chars.next();
            }
            '|' => cells.push(std::mem::take(&mut cell).trim().to_string()),
            ch => cell.push(ch),
        }
    }
    cells.push(cell.trim().to_string());
    cells
}
