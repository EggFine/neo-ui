// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The boxes a page is made of (`lib/surfaces.ts`), so that the same kind of
//! box has the same tint, border and padding wherever it stands.

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;
use neo_look::{radius_lg, radius_xl};

/// A box set into a form: a switch with what it does, a few fields that
/// belong to it, a short note.
pub fn inset(cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .p_3()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(theme.border)
        .bg(theme.muted.opacity(0.3))
}

/// A line across, between one part of a page and the next.
pub fn separator(cx: &App) -> Div {
    div().h(px(1.)).w_full().flex_shrink_0().bg(cx.theme().border)
}

/// What floats over the page: a bar of what is not saved yet, a notice.
pub fn floating(cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .rounded(radius_xl(cx))
        .border_1()
        .border_color(theme.border)
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
        .shadow_lg()
}
