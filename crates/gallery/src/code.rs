// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Rust source, set in the theme's monospace face with a light colouring:
//! comments, strings, numbers, keywords and type names.

use std::ops::Range;

use gpui_kit::component::{ActiveTheme as _, h_flex};
use gpui_kit::*;
use neo_look::{CAPTION, CONTROL_2XS, radius_lg};
use neo_ui::CopyButton;

use crate::ui_text;

/// What a run of source is, for its colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Comment,
    String,
    Number,
    Keyword,
    Type,
    Macro,
}

const KEYWORDS: &[&str] = &[
    "as", "async", "await", "else", "false", "fn", "for", "if", "impl", "in", "let", "match",
    "move", "mut", "pub", "ref", "return", "self", "Self", "true", "use", "where", "while",
];

/// The coloured runs of `source`, in order and apart.
pub fn runs(source: &str) -> Vec<(Range<usize>, Kind)> {
    let bytes = source.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let rest = &source[at..];
        let start = at;
        let line_start = source[..at].rfind('\n').map_or(0, |n| n + 1);
        let toml_comment = rest.starts_with('#')
            && !rest.starts_with("#[")
            && source[line_start..at].trim().is_empty();
        if rest.starts_with("//") || toml_comment {
            let end = rest.find('\n').map_or(source.len(), |n| at + n);
            out.push((start..end, Kind::Comment));
            at = end;
        } else if bytes[at] == b'"' {
            let mut end = at + 1;
            while end < bytes.len() && bytes[end] != b'"' {
                end += if bytes[end] == b'\\' { 2 } else { 1 };
            }
            let end = (end + 1).min(bytes.len());
            out.push((start..end, Kind::String));
            at = end;
        } else if bytes[at].is_ascii_digit() {
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '.' || c == '_'))
                .map_or(source.len(), |n| at + n);
            out.push((start..end, Kind::Number));
            at = end;
        } else if bytes[at].is_ascii_alphabetic() || bytes[at] == b'_' {
            let end = rest
                .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_'))
                .map_or(source.len(), |n| at + n);
            let word = &source[start..end];
            let kind = if source[end..].starts_with('!') {
                Some(Kind::Macro)
            } else if KEYWORDS.contains(&word) {
                Some(Kind::Keyword)
            } else if word.starts_with(|c: char| c.is_ascii_uppercase()) {
                Some(Kind::Type)
            } else {
                None
            };
            if let Some(kind) = kind {
                out.push((start..end, kind));
            }
            at = end;
        } else {
            // One whole character: what follows may be past a multi-byte one.
            at += rest.chars().next().map_or(1, char::len_utf8);
        }
    }
    out
}

impl Kind {
    /// The name the look's highlight theme gives this kind's colour, the
    /// one a Markdown code block takes for it too.
    fn highlight(self) -> &'static str {
        match self {
            Kind::Comment => "comment",
            Kind::String => "string",
            Kind::Number => "number",
            Kind::Keyword => "keyword",
            Kind::Type => "type",
            // A macro is called, as a function is.
            Kind::Macro => "function",
        }
    }
}

/// How `kind` is drawn: the look's own colours for code, so that a sample
/// and a Markdown code block beside it colour the same words alike.
fn style(kind: Kind, cx: &App) -> HighlightStyle {
    cx.theme()
        .highlight_theme
        .style(kind.highlight())
        .unwrap_or_default()
}

/// `source`, coloured, as one block of text.
pub fn highlighted(source: impl Into<SharedString>, cx: &App) -> StyledText {
    let source: SharedString = source.into();
    let highlights: Vec<(Range<usize>, HighlightStyle)> = runs(&source)
        .into_iter()
        .map(|(range, kind)| (range, style(kind, cx)))
        .collect();
    StyledText::new(source).with_highlights(highlights)
}

/// An element id under `key`: the panels on a page each have their own.
fn keyed(key: &str, part: &str) -> ElementId {
    ElementId::Name(format!("{key}-{part}").into())
}

/// The panel a sample's source sits in: the code, and a button that copies it.
/// It is drawn as neo-ui's Markdown draws a code block, on the same fill with
/// the same copy button and with long lines wrapped, so that the two kinds on
/// one page look like one.
///
/// What it shows, and what the button copies, has each `say!` of a sample
/// written out in the gallery's language (see [`crate::sample_text`]).
pub fn code_panel(key: &str, source: &str, cx: &App) -> Stateful<Div> {
    let theme = cx.theme();
    let source = SharedString::from(crate::sample_text::shown_now(source.trim()));
    let fill = theme.muted;
    h_flex()
        .id(keyed(key, "panel"))
        .w_full()
        .items_start()
        .gap_2()
        .px_4()
        .py_3()
        .bg(fill)
        .child(
            div()
                .id(keyed(key, "code"))
                .flex_1()
                .min_w_0()
                .font_family(theme.mono_font_family.clone())
                .text_size(CAPTION)
                .line_height(rems(1.35))
                .text_color(theme.foreground)
                // A line too long for the panel wraps, as in Markdown's code
                // blocks: one cut off under the copy button reads as all
                // there is.
                .child(highlighted(source.clone(), cx)),
        )
        .child(
            CopyButton::new(keyed(key, "copy"), source)
                .tooltip(ui_text!("ui.copy"))
                .accessibility_label(ui_text!("ui.copy"))
                .size(CONTROL_2XS),
        )
}

/// A source block on its own, framed: for the first page's steps.
pub fn code_block(key: &str, source: &str, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .w_full()
        .overflow_hidden()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(theme.border)
        .child(code_panel(key, source, cx))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(source: &str) -> Vec<(&str, Kind)> {
        runs(source)
            .into_iter()
            .map(|(r, k)| (&source[r], k))
            .collect()
    }

    #[::core::prelude::v1::test]
    fn colours_strings_comments_keywords_types_and_macros() {
        let got = kinds("// 按钮\nlet b = Button::new(\"save\").label(ui_text!(\"x\")); 42");
        assert_eq!(
            got,
            vec![
                ("// 按钮", Kind::Comment),
                ("let", Kind::Keyword),
                ("Button", Kind::Type),
                ("\"save\"", Kind::String),
                ("ui_text", Kind::Macro),
                ("\"x\"", Kind::String),
                ("42", Kind::Number),
            ]
        );
    }

    #[::core::prelude::v1::test]
    fn walks_over_non_ascii_text_without_splitting_it() {
        let got = kinds("\"保存\" 和 Save");
        assert_eq!(got, vec![("\"保存\"", Kind::String), ("Save", Kind::Type)]);
    }

    #[::core::prelude::v1::test]
    fn a_hash_at_the_start_of_a_line_is_a_toml_comment_but_an_attribute_is_not() {
        assert_eq!(
            kinds("# Until 0.1.24\nx = 1"),
            vec![("# Until 0.1.24", Kind::Comment), ("1", Kind::Number)]
        );
        assert_eq!(kinds("#[derive(Clone)]"), vec![("Clone", Kind::Type)]);
    }

    #[::core::prelude::v1::test]
    fn an_unclosed_string_runs_to_the_end() {
        assert_eq!(kinds("\"abc"), vec![("\"abc", Kind::String)]);
    }
}
