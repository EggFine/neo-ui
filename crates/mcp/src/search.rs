// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Keyword search across the catalog: items, guide sections, samples and
//! tokens. Every word of the query has to be found; a word in a name counts
//! for more than one in a summary, and one in a summary more than one in
//! the body.

use crate::catalog::Catalog;
use crate::render::clip;

#[derive(Clone, Debug, PartialEq)]
pub struct Hit {
    /// `component`, `guide`, `example` or `token`.
    pub kind: &'static str,
    /// What to ask for next: an item's path, `guide topic`, a sample's id.
    pub id: String,
    pub title: String,
    pub line: String,
    pub score: u32,
}

struct Doc<'a> {
    kind: &'static str,
    id: String,
    title: String,
    name: &'a str,
    summary: String,
    body: String,
}

fn words(query: &str) -> Vec<String> {
    query
        .split(|ch: char| ch.is_whitespace() || ch == ',' || ch == '`')
        .flat_map(|word| word.split("::"))
        .map(|word| word.trim().to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

fn score(doc: &Doc<'_>, words: &[String]) -> Option<u32> {
    let name = doc.name.to_lowercase();
    let title = doc.title.to_lowercase();
    let summary = doc.summary.to_lowercase();
    let body = doc.body.to_lowercase();
    let mut total = 0;
    for word in words {
        let mut best = 0;
        if name == *word {
            best = 12;
        } else if name.contains(word.as_str()) {
            best = 7;
        } else if title.contains(word.as_str()) {
            best = 5;
        } else if summary.contains(word.as_str()) {
            best = 3;
        } else if body.contains(word.as_str()) {
            best = 1;
        }
        if best == 0 {
            return None;
        }
        total += best;
    }
    Some(total)
}

/// The line of `text` that holds the most of `words`.
fn best_line(text: &str, words: &[String]) -> String {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with("```"))
        .max_by_key(|line| {
            let lower = line.to_lowercase();
            words
                .iter()
                .filter(|word| lower.contains(word.as_str()))
                .count()
        })
        .map(|line| clip(line, 160))
        .unwrap_or_default()
}

/// The `limit` best hits for `query`.
pub fn search(catalog: &Catalog, query: &str, limit: usize) -> Vec<Hit> {
    let words = words(query);
    if words.is_empty() {
        return Vec::new();
    }
    let mut docs = Vec::new();
    for item in &catalog.items {
        let mut body = item.docs.clone();
        for method in item.constructors.iter().chain(&item.methods) {
            body.push('\n');
            body.push_str(&method.name);
            body.push(' ');
            body.push_str(&method.summary);
        }
        for field in &item.fields {
            body.push('\n');
            body.push_str(&field.name);
            body.push(' ');
            body.push_str(&field.summary);
        }
        docs.push(Doc {
            kind: "component",
            id: item.path.clone(),
            title: format!("{} ({})", item.path, item.kind.word()),
            name: &item.name,
            summary: item.summary.clone(),
            body,
        });
    }
    for guide in &catalog.guides {
        let mut section = String::new();
        let mut heading = guide.title.clone();
        let flush = |heading: &str, section: &mut String, docs: &mut Vec<Doc<'_>>| {
            if !section.trim().is_empty() {
                docs.push(Doc {
                    kind: "guide",
                    id: guide.topic.clone(),
                    title: format!("{} › {heading}", guide.title),
                    name: "",
                    summary: heading.to_string(),
                    body: std::mem::take(section),
                });
            }
            section.clear();
        };
        for line in guide.body.lines() {
            if let Some(next) = line.strip_prefix("## ") {
                flush(&heading, &mut section, &mut docs);
                heading = next.trim().to_string();
            } else {
                section.push_str(line);
                section.push('\n');
            }
        }
        flush(&heading, &mut section, &mut docs);
    }
    for sample in &catalog.samples {
        docs.push(Doc {
            kind: "example",
            id: sample.id.clone(),
            title: format!("{}: {}", sample.id, sample.title.en),
            name: &sample.id,
            summary: format!(
                "{} {} {}",
                sample.note.en, sample.title.zh_cn, sample.note.zh_cn
            ),
            body: format!("{}\n{}", sample.code, sample.uses.join(" ")),
        });
    }
    for token in &catalog.tokens {
        docs.push(Doc {
            kind: "token",
            id: token.group.clone(),
            title: format!("{} ({}, {})", token.name, token.group, token.ty),
            name: &token.name,
            summary: token.summary.clone(),
            body: token.value.clone(),
        });
    }
    let mut hits: Vec<Hit> = docs
        .iter()
        .filter_map(|doc| {
            let score = score(doc, &words)?;
            let line = if doc.summary.is_empty() || doc.kind == "guide" {
                best_line(&doc.body, &words)
            } else {
                clip(&doc.summary, 160)
            };
            Some(Hit {
                kind: doc.kind,
                id: doc.id.clone(),
                title: doc.title.clone(),
                line,
                score,
            })
        })
        .collect();
    hits.sort_by(|a, b| b.score.cmp(&a.score).then_with(|| a.title.cmp(&b.title)));
    hits.truncate(limit);
    hits
}
