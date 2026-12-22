// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The migration table from `CHANGELOG.md`: the `### Migrating …` section
//! of `## [Unreleased]`, or, once that has none, of the newest release
//! that has one (right after a release, the table moves under its version):
//! a table of what an app wrote before and what it writes now.

use std::path::Path;

use crate::catalog::{Migration, MigrationRow};

/// The newest table: Unreleased's, or the latest release's.
pub fn migration(root: &Path) -> Option<Migration> {
    let text = std::fs::read_to_string(root.join("CHANGELOG.md")).ok()?;
    parse(&text)
}

pub fn parse(text: &str) -> Option<Migration> {
    // The version sections (`## [Unreleased]`, `## [0.2.0] - …`), newest
    // first, as a changelog keeps them; the first with a table wins.
    let lines: Vec<&str> = text.lines().collect();
    let versions: Vec<usize> = (0..lines.len())
        .filter(|&at| lines[at].starts_with("## ["))
        .collect();
    versions.iter().find_map(|&from| {
        let body: Vec<&str> = lines[from + 1..]
            .iter()
            .take_while(|line| !line.starts_with("## "))
            .copied()
            .collect();
        table_in(&body)
    })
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
    let mut header_seen = false;
    for line in section {
        let trimmed = line.trim();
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
