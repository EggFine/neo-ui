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
