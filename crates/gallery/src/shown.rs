// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A sample's code as a reader sees it: each `say!("key")` in the source
//! becomes the text the key has in one language, written as the string
//! literal an app would write, and each `say!("key", name = value)` the
//! `format!` that makes the same text. The gallery shows its samples so in
//! the language it is shown in; the AI catalog publishes them so in English.
//!
//! The standard library only: `neo-ui-mcp` builds this same file.

/// `code` with every `say!(..)` written out by `text`, which gives a key's
/// words (with `%{name}` where a value goes in). A call that does not read
/// as one, or whose key `text` does not know, is left as it is.
pub fn shown(code: &str, text: impl Fn(&str) -> Option<String>) -> String {
    let bytes = code.as_bytes();
    let mut out = String::with_capacity(code.len());
    let mut copied = 0;
    let mut at = 0;
    while at < bytes.len() {
        let rest = &code[at..];
        if rest.starts_with("//") {
            at += rest.find('\n').unwrap_or(rest.len());
        } else if let Some(end) = literal_end(code, at) {
            at = end;
        } else if rest.starts_with("say!(") && !ident_before(code, at) {
            if let Some((call, end)) = call(code, at + "say!(".len())
                && let Some(words) = text(call.key)
            {
                out.push_str(&code[copied..at]);
                out.push_str(&written(&words, &call.values));
                copied = end;
                at = end;
            } else {
                at += "say!(".len();
            }
        } else {
            at += rest.chars().next().map_or(1, char::len_utf8);
        }
    }
    out.push_str(&code[copied..]);
    out
}

/// One `say!` call: its key, and its values by name, as written.
struct Call<'a> {
    key: &'a str,
    values: Vec<(&'a str, &'a str)>,
}

/// The call whose arguments start at `at`, and where it ends.
fn call(code: &str, at: usize) -> Option<(Call<'_>, usize)> {
    let mut at = skip_space(code, at);
    let key_end = code[at..].strip_prefix('"')?.find('"')? + at + 1;
    let key = &code[at + 1..key_end];
    at = skip_space(code, key_end + 1);
    let mut values = Vec::new();
    loop {
        match code[at..].chars().next()? {
            ')' => return Some((Call { key, values }, at + 1)),
            ',' => at = skip_space(code, at + 1),
            _ => return None,
        }
        if code[at..].starts_with(')') {
            return Some((Call { key, values }, at + 1));
        }
        let name_end = code[at..]
            .find(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
            .map(|n| at + n)?;
        let name = &code[at..name_end];
        at = skip_space(code, name_end);
        if name.is_empty() || !code[at..].starts_with('=') {
            return None;
        }
        let value_start = skip_space(code, at + 1);
        let value_end = expression_end(code, value_start)?;
        values.push((name, code[value_start..value_end].trim()));
        at = value_end;
    }
}

/// Where the expression from `at` ends: at the first `,` or `)` outside
/// brackets, strings and characters.
fn expression_end(code: &str, mut at: usize) -> Option<usize> {
    let bytes = code.as_bytes();
    let mut depth = 0usize;
    while at < bytes.len() {
        if let Some(end) = literal_end(code, at) {
            at = end;
            continue;
        }
        match bytes[at] {
            b'(' | b'[' | b'{' => depth += 1,
            b')' | b']' | b'}' if depth > 0 => depth -= 1,
            b',' | b')' if depth == 0 => return Some(at),
            _ => {}
        }
        at += code[at..].chars().next().map_or(1, char::len_utf8);
    }
    None
}

/// Where the string or character literal at `at` ends, if one starts there.
pub(crate) fn literal_end(code: &str, at: usize) -> Option<usize> {
    let bytes = code.as_bytes();
    let rest = &code[at..];
    if rest.starts_with('r') && !ident_before(code, at) {
        let hashes = rest[1..].bytes().take_while(|b| *b == b'#').count();
        if rest[1 + hashes..].starts_with('"') {
            let close = format!("\"{}", "#".repeat(hashes));
            let body = at + 2 + hashes;
            return Some(
                code[body..]
                    .find(&close)
                    .map_or(code.len(), |n| body + n + close.len()),
            );
        }
        return None;
    }
    match bytes[at] {
        b'"' => {
            let mut end = at + 1;
            while end < bytes.len() && bytes[end] != b'"' {
                end += if bytes[end] == b'\\' { 2 } else { 1 };
            }
            Some((end + 1).min(bytes.len()))
        }
        // A character, not a lifetime: `'a'`, `'\n'`, `'"'`.
        b'\'' => {
            let mut chars = rest[1..].char_indices();
            let (_, first) = chars.next()?;
            if first == '\\' {
                // Past the escaped character: `'\''` is a quote.
                let close = rest.get(3..)?.find('\'')?;
                return Some(at + 3 + close + 1);
            }
            let (next, after) = chars.next()?;
            (after == '\'').then_some(at + 1 + next + 1)
        }
        _ => None,
    }
}

/// Whether a name runs on into `at`, as `ok_say!(` or `br"` would.
fn ident_before(code: &str, at: usize) -> bool {
    code[..at]
        .chars()
        .next_back()
        .is_some_and(|ch| ch.is_alphanumeric() || ch == '_')
}

fn skip_space(code: &str, at: usize) -> usize {
    code[at..]
        .find(|ch: char| !ch.is_whitespace())
        .map_or(code.len(), |n| at + n)
}

/// `words` as code: a string literal, or with values a `format!` of them.
fn written(words: &str, values: &[(&str, &str)]) -> String {
    if values.is_empty() {
        return literal(words);
    }
    let mut template = String::new();
    let mut after = Vec::new();
    let mut rest = words;
    while let Some(open) = rest.find("%{") {
        template.push_str(&braces(&rest[..open]));
        let tail = &rest[open + 2..];
        let Some(close) = tail.find('}') else {
            rest = &rest[open..];
            break;
        };
        let name = &tail[..close];
        match values.iter().find(|(named, _)| *named == name) {
            // `say!(.., said = said)` reads as `format!("..{said}")`.
            Some((_, value)) if value == &name => {
                template.push('{');
                template.push_str(name);
                template.push('}');
            }
            Some((_, value)) => {
                // A value formatted on its own, `format!("{:.0}", x)`, keeps
                // its format in the whole: `format!("Zoom {:.0}%", x)`.
                let (spec, value) = formatted(value).unwrap_or(("", value));
                template.push('{');
                template.push_str(spec);
                template.push('}');
                after.push(value);
            }
            None => template.push_str(&braces(&rest[open..open + 2 + close + 1])),
        }
        rest = &tail[close + 1..];
    }
    template.push_str(&braces(rest));
    let mut out = format!("format!({}", literal(&template));
    for value in after {
        out.push_str(", ");
        out.push_str(value);
    }
    out.push(')');
    out
}

/// The format and the value of `format!("{:spec}", value)`.
fn formatted(value: &str) -> Option<(&str, &str)> {
    let inner = value.strip_prefix("format!(\"{")?.strip_suffix(')')?;
    let (spec, rest) = inner.split_once("}\"")?;
    let value = rest.trim_start().strip_prefix(',')?.trim();
    (spec.starts_with(':') && !spec.contains(['{', '}', '"']) && !value.is_empty())
        .then_some((spec, value))
}

/// `text` with its braces doubled, as a format string holds them.
fn braces(text: &str) -> String {
    text.replace('{', "{{").replace('}', "}}")
}

/// `text` as a Rust string literal: a raw one over several lines, as a
/// sample writes a document; otherwise one with `\"`, `\\` and `\n`.
fn literal(text: &str) -> String {
    if text.matches('\n').count() >= 2 {
        let mut hashes = 1;
        while text.contains(&format!("\"{}", "#".repeat(hashes))) {
            hashes += 1;
        }
        let fence = "#".repeat(hashes);
        return format!("r{fence}\"{text}\"{fence}");
    }
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            ch => out.push(ch),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::shown;

    fn words(key: &str) -> Option<String> {
        Some(
            match key {
                "a.title" => "Rename album",
                "a.album" => "Album: %{album}",
                "a.quote" => "Say \"hi\" \\ bye",
                "a.zoom" => "Zoom %{zoom}%",
                "a.said" => "Last picked: %{said}",
                "a.two" => "%{width} by %{height} {px}",
                "a.doc" => "## Notes\n\nOne line.\nTwo \"#lines.",
                "a.short" => "read({\"at\": 2})\n→ 3",
                _ => return None,
            }
            .to_string(),
        )
    }

    #[::core::prelude::v1::test]
    fn a_key_becomes_its_text_as_a_literal() {
        assert_eq!(
            shown(r#".title(say!("a.title"))"#, words),
            r#".title("Rename album")"#
        );
        assert_eq!(
            shown(r#".label(say!( "a.quote" ))"#, words),
            r#".label("Say \"hi\" \\ bye")"#
        );
        assert_eq!(
            shown(r#"say!("a.short")"#, words),
            r#""read({\"at\": 2})\n→ 3""#
        );
    }

    #[::core::prelude::v1::test]
    fn values_become_a_format() {
        assert_eq!(
            shown(r#".child(say!("a.album", album = self.album))"#, words),
            r#".child(format!("Album: {}", self.album))"#
        );
        assert_eq!(
            shown(r#"say!("a.said", said = said)"#, words),
            r#"format!("Last picked: {said}")"#
        );
        assert_eq!(
            shown(
                r#"say!("a.zoom", zoom = format!("{:.0}", grid.zoom() * 100.),)"#,
                words
            ),
            r#"format!("Zoom {:.0}%", grid.zoom() * 100.)"#
        );
        assert_eq!(
            shown(
                r#"say!("a.two", height = f(a, (b, c)), width = w[0])"#,
                words
            ),
            r#"format!("{} by {} {{px}}", w[0], f(a, (b, c)))"#
        );
    }

    #[::core::prelude::v1::test]
    fn a_document_stays_on_its_lines() {
        assert_eq!(
            shown(r#"md(say!("a.doc"))"#, words),
            "md(r##\"## Notes\n\nOne line.\nTwo \"#lines.\"##)"
        );
    }

    #[::core::prelude::v1::test]
    fn comments_strings_unknown_keys_and_other_macros_are_left() {
        let code = "// say!(\"a.title\")\nlet s = \"say!(\\\"a.title\\\")\";\nsay!(\"a.none\");\nnot_say!(\"a.title\")\nsay!(\"a.title\" + 1)";
        assert_eq!(shown(code, words), code);
    }
}
