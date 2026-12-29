// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The words inside the samples: their labels, titles and made-up content
//! come from the dictionary's `sample_text.*`, in the language the gallery is
//! shown in. A sample writes `say!("sample_text.dialog_form.title")`, and
//! its code shows `"Rename album"` in English and `"重命名相册"` in Chinese
//! (see [`shown_now`]): what a reader copies is what an app would write.
//!
//! `say!` gives a `&'static str`, as the literal it stands for does, so that
//! a sample's code is the same code either way. With values it gives a
//! `String`: `say!("sample_text.dialog_form.album", album = self.album)`
//! fills each `%{album}` of the text in, and is shown as the `format!` that
//! makes the same text, `format!("Album: {}", self.album)`. A value with a
//! format of its own is written `format!("{:.0}", self.zoom)`, and is shown
//! inside the whole: `format!("Zoom {:.0}%", self.zoom)`.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

pub(crate) use crate::shown::shown;

/// The words `key` of the dictionary has in the gallery's language; with
/// values, a `String` with each `%{name}` filled in. See the module.
macro_rules! say {
    ($key:literal $(,)?) => {
        $crate::sample_text::text($key)
    };
    ($key:literal, $($name:ident = $value:expr),+ $(,)?) => {
        $crate::sample_text::filled(
            $crate::sample_text::text($key),
            &[$((::core::stringify!($name), ($value).to_string())),+],
        )
    };
}
pub(crate) use say;

/// The words `key` has in the language the gallery is shown in.
pub(crate) fn text(key: &str) -> &'static str {
    text_in(key, &rust_i18n::locale())
}

/// The words `key` has in `locale`, kept for as long as the gallery runs: a
/// few hundred keys in two languages at most.
pub(crate) fn text_in(key: &str, locale: &str) -> &'static str {
    static KEPT: LazyLock<Mutex<HashMap<(String, String), &'static str>>> =
        LazyLock::new(Mutex::default);
    let mut kept = KEPT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let at = (locale.to_owned(), key.to_owned());
    if let Some(words) = kept.get(&at) {
        return words;
    }
    let words: &'static str = Box::leak(
        rust_i18n::t!(key, locale = locale)
            .into_owned()
            .into_boxed_str(),
    );
    kept.insert(at, words);
    words
}

/// `template` with each `%{name}` of `values` filled in.
pub(crate) fn filled(template: &str, values: &[(&str, String)]) -> String {
    let values: Vec<(&str, &str)> = values
        .iter()
        .map(|(name, value)| (*name, value.as_str()))
        .collect();
    neo_i18n::substitute(template, &values)
}

/// `code` as the gallery shows it now: each `say!` written out in the
/// gallery's language.
pub(crate) fn shown_now(code: &str) -> String {
    let locale = rust_i18n::locale();
    shown_in(code, &locale)
}

/// `code` with each `say!` written out in `locale`.
pub(crate) fn shown_in(code: &str, locale: &str) -> String {
    shown(code, |key| {
        key.starts_with("sample_text.")
            .then(|| text_in(key, locale).to_string())
    })
}

/// Held by a test that changes the gallery's language, or reads words in
/// the language it is in, so that two such tests do not see each other's.
#[cfg(test)]
pub(crate) fn hold_language() -> std::sync::MutexGuard<'static, ()> {
    static LANGUAGE: Mutex<()> = Mutex::new(());
    LANGUAGE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::shown_in;
    use crate::shown::literal_end;

    /// What marks a literal as Chinese on purpose, in a comment on its line
    /// or the line over it, with the reason after it: a sample of typing
    /// with an input method or of a fallback font needs the text it is about.
    const ON_PURPOSE: &str = "Chinese on purpose:";

    /// Every Rust file of the gallery's source, the samples among them.
    fn sources() -> Vec<PathBuf> {
        fn walk(dir: &Path, found: &mut Vec<PathBuf>) {
            for entry in std::fs::read_dir(dir).expect("a source folder").flatten() {
                let path = entry.path();
                if path.is_dir() {
                    walk(&path, found);
                } else if path.extension().is_some_and(|ext| ext == "rs") {
                    found.push(path);
                }
            }
        }
        let mut found = Vec::new();
        walk(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut found,
        );
        found.sort();
        found
    }

    fn samples() -> Vec<PathBuf> {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/pages/samples");
        sources()
            .into_iter()
            .filter(|path| path.starts_with(&folder))
            .collect()
    }

    fn read(path: &Path) -> String {
        std::fs::read_to_string(path).expect("a source file")
    }

    /// The string literals of `code` outside its comments, by line.
    fn literals(code: &str) -> Vec<(usize, &str)> {
        let mut found = Vec::new();
        let mut at = 0;
        while at < code.len() {
            let rest = &code[at..];
            if rest.starts_with("//") {
                at += rest.find('\n').unwrap_or(rest.len());
            } else if let Some(end) = literal_end(code, at) {
                let line = code[..at].matches('\n').count() + 1;
                found.push((line, &code[at..end]));
                at = end;
            } else {
                at += rest.chars().next().map_or(1, char::len_utf8);
            }
        }
        found
    }

    /// The `sample_text.*` keys `code` names: in `say!`, in a list of keys
    /// a page looks up, or in a `say!` inside code a page shows as text.
    fn keys(code: &str) -> Vec<String> {
        let mut keys: Vec<String> = literals(code)
            .into_iter()
            .filter_map(|(_, literal)| {
                let key = literal.strip_prefix('"')?.strip_suffix('"')?;
                key.starts_with("sample_text.").then(|| key.to_string())
            })
            .collect();
        for (at, _) in code.match_indices("say!(\"sample_text.") {
            let key = &code[at + "say!(\"".len()..];
            keys.extend(key.split('"').next().map(str::to_string));
        }
        // A key is `sample_text.<sample>.<what>`; the bare prefix is not one.
        keys.retain(|key| key.split('.').count() >= 3 && !key.ends_with('.'));
        keys.sort();
        keys.dedup();
        keys
    }

    fn chinese(text: &str) -> bool {
        text.chars().any(|ch| {
            matches!(ch, '\u{3000}'..='\u{303f}' | '\u{3400}'..='\u{4dbf}' | '\u{4e00}'..='\u{9fff}' | '\u{ff00}'..='\u{ffef}')
        })
    }

    #[test]
    fn every_key_the_samples_name_has_words_in_both_languages() {
        // Asked of the table itself: `t!` would quietly fall back to English.
        let table = crate::_rust_i18n_backend();
        let mut named = 0;
        for path in sources() {
            for key in keys(&read(&path)) {
                named += 1;
                for locale in ["en", "zh-CN"] {
                    let words = table.translate(locale, &key);
                    assert!(
                        words.is_some_and(|words| !words.trim().is_empty()),
                        "no {locale} words for {key} ({})",
                        path.display()
                    );
                }
            }
        }
        assert!(named > 300, "only {named} keys named: is the scan right?");
    }

    #[test]
    fn no_sample_writes_chinese_into_its_code() {
        // The samples, and the pages and state that make their content.
        let pages = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/pages");
        let state = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/gallery.rs");
        let mut found = Vec::new();
        let files = sources()
            .into_iter()
            .filter(|path| path.starts_with(&pages) || *path == state);
        for path in files {
            let code = read(&path);
            // A page's own tests may say what the words are in Chinese.
            let code = code
                .split("\n#[cfg(test)]\nmod tests")
                .next()
                .unwrap_or_default();
            let lines: Vec<&str> = code.lines().collect();
            for (line, literal) in literals(code) {
                let marked = |at: usize| {
                    lines
                        .get(at.wrapping_sub(1))
                        .is_some_and(|text| text.contains(ON_PURPOSE))
                };
                if chinese(literal) && !marked(line) && !marked(line - 1) {
                    found.push(format!("{}:{line}: {literal}", path.display()));
                }
            }
        }
        assert!(
            found.is_empty(),
            "Chinese in a sample's code or content; give it a key under sample_text \
             and write say!(\"sample_text.…\"), or mark it with a comment \
             \"{ON_PURPOSE} <why>\":\n{}",
            found.join("\n")
        );
    }

    #[test]
    fn the_code_shown_in_english_says_the_english_words() {
        let table = crate::_rust_i18n_backend();
        for path in samples() {
            let code = read(&path);
            let english = shown_in(&code, "en");
            assert!(
                !english.contains("say!("),
                "{} still shows a say! call:\n{english}",
                path.display()
            );
            for key in keys(&code) {
                let words = table.translate("en", &key).expect("English words");
                // A text with values is shown as a format: its words between
                // the values are there.
                for part in words
                    .split("%{")
                    .map(|part| part.split_once('}').map_or(part, |(_, rest)| rest))
                {
                    let first_line = part.lines().next().unwrap_or_default();
                    let escaped = first_line.replace('\\', "\\\\").replace('"', "\\\"");
                    assert!(
                        english.contains(first_line) || english.contains(&escaped),
                        "{} does not show {key}'s {first_line:?}:\n{english}",
                        path.display()
                    );
                }
            }
            assert!(
                !chinese(
                    &english
                        .lines()
                        .filter(|line| !line.trim_start().starts_with("//"))
                        .collect::<Vec<_>>()
                        .join("\n")
                ) || code.contains(ON_PURPOSE),
                "{} shows Chinese in English:\n{english}",
                path.display()
            );
        }
    }

    #[test]
    fn the_rename_dialog_reads_as_an_app_writes_it() {
        let code = include_str!("pages/samples/dialog_form.rs");
        let english = shown_in(code, "en");
        assert!(english.contains(".title(\"Rename album\")"), "{english}");
        assert!(
            english.contains("format!(\"Album: {}\", self.album)"),
            "{english}"
        );
        let chinese = shown_in(code, "zh-CN");
        assert!(chinese.contains(".title(\"重命名相册\")"), "{chinese}");
        assert!(
            chinese.contains("format!(\"相册：{}\", self.album)"),
            "{chinese}"
        );
    }
}
