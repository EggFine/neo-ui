// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The migration table from `CHANGELOG.md`: the `### Migrating …` section
//! under `## [Unreleased]`, a table of what an app wrote before and what it
//! writes now.

use std::path::Path;

use crate::catalog::{Migration, MigrationRow};

/// The table, if the Unreleased section has one.
pub fn migration(root: &Path) -> Option<Migration> {
    let text = std::fs::read_to_string(root.join("CHANGELOG.md")).ok()?;
    parse(&text)
}

pub fn parse(text: &str) -> Option<Migration> {
    let mut lines = text.lines();
    lines
        .by_ref()
        .find(|line| line.trim_start().starts_with("## [Unreleased]"))?;
    let unreleased: Vec<&str> = lines.take_while(|line| !line.starts_with("## ")).collect();
    let start = unreleased
        .iter()
        .position(|line| line.starts_with("### Migrating"))?;
    let title = unreleased[start].trim_start_matches('#').trim().to_string();
    let section: Vec<&str> = unreleased[start + 1..]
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
