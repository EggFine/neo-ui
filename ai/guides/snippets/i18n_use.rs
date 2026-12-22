// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::prelude::*;

use crate::app_text;

pub fn greeting(name: &str) -> SharedString {
    app_text!("app.greeting", name = name)
}

pub fn save_button() -> Button {
    // `common.*` comes from neo-i18n, shared by every app.
    Button::new("save")
        .primary()
        .label(app_text!("common.actions.save"))
}

/// Switches rust-i18n and the kit together, then redraws.
pub fn switch_to_chinese(cx: &mut App) {
    neo_i18n::set_locale("zh-CN");
    cx.refresh_windows();
}
