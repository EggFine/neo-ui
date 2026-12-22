// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_look::{Accent, BODY, CONTROL, Mode, radius_lg};
use neo_ui::prelude::*;

/// A chip as tall as a control, with the look's corner, colours and type:
/// no length or colour is written out, so it follows the look.
pub fn chip(label: &'static str, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .h(CONTROL)
        .px_3()
        .flex()
        .items_center()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(theme.border)
        .bg(neo_look::card(cx))
        .text_size(BODY)
        .text_color(theme.foreground)
        .child(label)
}

/// Another look for the whole interface; every control follows.
pub fn go_dark(cx: &mut App) {
    let look = neo_look::chosen(cx)
        .with_mode(Mode::Dark)
        .with_accent(Accent::Sky);
    neo_look::choose(look, cx);
}
