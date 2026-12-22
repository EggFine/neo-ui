// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! How many theme cards share a row, and the groups of an app's own cards
//! laid out in the same columns.

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{StyledExt as _, v_flex};
use gpui_kit::*;
use neo_look::CAPTION;

/// Minimum card width and grid gap in rems, matching NCL's `theme_cards.rs`.
const THEME_CARD_MIN_REMS: f32 = 7.75;
const THEME_CARD_GAP_REMS: f32 = 0.75;

/// A group of the app's own theme cards under the built-in ones: its name,
/// quiet, over a grid of `columns`, the built-in cards' own.
pub(super) fn theme_group(
    place: usize,
    title: SharedString,
    cards: Vec<AnyElement>,
    columns: u16,
    quiet: Hsla,
) -> Div {
    v_flex()
        .gap_2()
        .pt_1()
        .child(
            div()
                .text_size(CAPTION)
                .font_medium()
                .text_color(quiet)
                .child(title.clone()),
        )
        .child(
            div()
                .id(("neo-theme-group", place))
                .test_support()
                .role(Role::Group)
                .aria_label(title)
                .grid()
                .grid_cols(columns)
                .gap_3()
                .children(cards),
        )
}

/// How many theme cards share a row of a page `content_width` wide.
pub(crate) fn theme_grid_columns(content_width: Pixels, rem: Pixels) -> u16 {
    let rem_px = f32::from(rem).max(1.0);
    let across = f32::from(content_width) / rem_px;
    let room = (across.min(48.) - 3.).max(0.);
    (((room + THEME_CARD_GAP_REMS) / (THEME_CARD_MIN_REMS + THEME_CARD_GAP_REMS)).floor() as u16)
        .max(1)
}
