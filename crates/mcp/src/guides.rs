// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The hand-written guides (`ai/guides/*.md`) and the Skill's page
//! (`ai/skill.md`). Their Rust is never written into the Markdown: a line
//! `<!-- snippet: name.rs -->` takes in `ai/guides/snippets/name.rs`, which
//! `crates/ui/tests/ai_guides.rs` compiles, so every example a reader copies
//! builds. `name.rs#part` takes in only what lies between
//! `// snippet-start: part` and `// snippet-end: part`.

use std::path::Path;

use anyhow::{Context as _, Result, bail};

use crate::catalog::{Guide, summary_of};

pub const GUIDES: &str = "ai/guides";
pub const SNIPPETS: &str = "ai/guides/snippets";
pub const SKILL_TEMPLATE: &str = "ai/skill.md";
/// The test that compiles every `.rs` snippet.
pub const SNIPPET_TEST: &str = "crates/ui/tests/ai_guides.rs";

/// The guides under `root`, in the order of their file names
/// (`01-getting-started.md` is the topic `getting-started`).
pub fn load(root: &Path) -> Result<Vec<Guide>> {
    let dir = root.join(GUIDES);
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .with_context(|| format!("listing {}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|ext| ext == "md"))
        .collect();
    files.sort();
    check_snippets_compiled(root)?;
    let mut guides = Vec::new();
    for path in files {
        let rel = format!(
            "{GUIDES}/{}",
            path.file_name()
                .map(|name| name.to_string_lossy())
                .unwrap_or_default()
        );
        let source = std::fs::read_to_string(&path).with_context(|| format!("reading {rel}"))?;
        let body = expand(root, &rel, &source)?;
        let stem = path
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
            .unwrap_or_default();
        let topic = match stem.split_once('-') {
            Some((number, rest)) if number.chars().all(|ch| ch.is_ascii_digit()) => {
                rest.to_string()
            }
            _ => stem,
        };
        let title = body
            .lines()
            .find_map(|line| line.strip_prefix("# "))
            .unwrap_or(&topic)
            .trim()
            .to_string();
        let after_title = body
            .split_once('\n')
            .map(|(_, rest)| rest)
            .unwrap_or_default();
        guides.push(Guide {
            summary: summary_of(after_title),
            title,
            topic,
            body,
        });
    }
    Ok(guides)
}

/// The Skill's page, its snippets taken in; `None` if there is no template.
pub fn skill_page(root: &Path) -> Result<Option<String>> {
    let path = root.join(SKILL_TEMPLATE);
    if !path.is_file() {
        return Ok(None);
    }
    let source =
        std::fs::read_to_string(&path).with_context(|| format!("reading {SKILL_TEMPLATE}"))?;
    expand(root, SKILL_TEMPLATE, &source).map(Some)
}

/// Takes the snippets into `source`, and refuses Rust written into it.
pub fn expand(root: &Path, rel: &str, source: &str) -> Result<String> {
    let mut out = String::new();
    let mut in_fence = false;
    for (number, line) in source.lines().enumerate() {
        let trimmed = line.trim();
        if let Some(fence) = trimmed.strip_prefix("```") {
            let language = fence.trim().split(',').next().unwrap_or_default();
            if !in_fence && matches!(language, "rust" | "rs") {
                bail!(
                    "{rel}:{}: Rust is written into the guide; put it in {SNIPPETS}/ (compiled by \
                     {SNIPPET_TEST}) and take it in with <!-- snippet: name.rs -->",
                    number + 1
                );
            }
            in_fence = !in_fence;
        }
        if let Some(name) = trimmed
            .strip_prefix("<!-- snippet:")
            .and_then(|rest| rest.strip_suffix("-->"))
        {
            let name = name.trim();
            let (file, part) = match name.split_once('#') {
                Some((file, part)) => (file, Some(part)),
                None => (name, None),
            };
            let code = snippet(root, file, part)
                .with_context(|| format!("{rel}:{}: snippet {name}", number + 1))?;
            let language = match Path::new(file).extension().and_then(|ext| ext.to_str()) {
                Some("rs") => "rust",
                Some("yml" | "yaml") => "yaml",
                Some("toml") => "toml",
                Some("sh") => "bash",
                _ => "text",
            };
            out.push_str(&format!("```{language}\n{code}\n```\n"));
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    Ok(out)
}

/// One snippet, without its licence header, the part markers and the
/// indentation a part shares.
fn snippet(root: &Path, file: &str, part: Option<&str>) -> Result<String> {
    if file.contains("..") || file.contains('/') || file.contains('\\') {
        bail!("a snippet is named by its file name alone");
    }
    let path = root.join(SNIPPETS).join(file);
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let mut lines: Vec<&str> = text
        .lines()
        .skip_while(|line| {
            line.starts_with("// SPDX-License-Identifier")
                || line.starts_with("// Copyright")
                || line.starts_with("// Licensed under")
                || line.starts_with("# SPDX-License-Identifier")
                || line.starts_with("# Copyright")
                || line.starts_with("# Licensed under")
        })
        .skip_while(|line| line.trim().is_empty())
        .collect();
    if let Some(part) = part {
        let start = format!("snippet-start: {part}");
        let end = format!("snippet-end: {part}");
        let from = lines
            .iter()
            .position(|line| line.trim_start().trim_start_matches(['/', '#']).trim() == start)
            .with_context(|| format!("no `{start}` in {file}"))?;
        let to = lines[from..]
            .iter()
            .position(|line| line.trim_start().trim_start_matches(['/', '#']).trim() == end)
            .map(|at| from + at)
            .with_context(|| format!("no `{end}` in {file}"))?;
        lines = lines[from + 1..to].to_vec();
    }
    let marker = |line: &&str| {
        let bare = line.trim_start().trim_start_matches(['/', '#']).trim();
        bare.starts_with("snippet-start:") || bare.starts_with("snippet-end:")
    };
    lines.retain(|line| !marker(line));
    let indent = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start().len())
        .min()
        .unwrap_or(0);
    let body: Vec<&str> = lines
        .iter()
        .map(|line| {
            if line.len() >= indent {
                &line[indent..]
            } else {
                line.trim_start()
            }
        })
        .collect();
    Ok(body.join("\n").trim_end().to_string())
}

/// Every `.rs` snippet is one the compile test takes in.
fn check_snippets_compiled(root: &Path) -> Result<()> {
    let dir = root.join(SNIPPETS);
    if !dir.is_dir() {
        return Ok(());
    }
    let test = std::fs::read_to_string(root.join(SNIPPET_TEST)).unwrap_or_default();
    let mut missing = Vec::new();
    let mut names: Vec<String> = std::fs::read_dir(&dir)
        .with_context(|| format!("listing {SNIPPETS}"))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".rs"))
        .collect();
    names.sort();
    for name in names {
        if !test.contains(&format!("snippets/{name}\"")) {
            missing.push(name);
        }
    }
    if !missing.is_empty() {
        bail!(
            "{SNIPPET_TEST} does not compile these snippets: {} (add an include! for each)",
            missing.join(", ")
        );
    }
    Ok(())
}
