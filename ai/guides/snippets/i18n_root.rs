// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

// In the crate's lib.rs or main.rs: the app's dictionary, locales/*.yml,
// and a text macro over it that also knows neo-i18n's common words.
rust_i18n::i18n!("locales", fallback = "en");
neo_i18n::define_crate_text_macro!(app_text);
