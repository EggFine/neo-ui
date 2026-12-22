// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use std::sync::{Mutex, MutexGuard};

/// `rust-i18n` and the kit keep one locale for the whole process, and
/// `cargo test` runs tests on several threads of it: a test that sets the
/// locale, or checks text drawn in one, holds this while it runs.
static LOCALE: Mutex<()> = Mutex::new(());

pub struct InLocale {
    previous: String,
    _held: MutexGuard<'static, ()>,
}

impl Drop for InLocale {
    fn drop(&mut self) {
        neo_i18n::set_locale(&self.previous);
    }
}

pub fn in_locale(locale: &str) -> InLocale {
    let held = LOCALE
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    let previous = neo_i18n::current_locale();
    neo_i18n::set_locale(locale);
    InLocale {
        previous,
        _held: held,
    }
}
