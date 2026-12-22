// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A setting's row on the page, and the control that picks its value: a
//! few short choices beside or under its name, or choices that need the
//! row's width under it.

use gpui_kit::*;

use super::super::SettingRow;
use crate::Segmented;

/// Minimum measured content width (in rems) where a setting's name and its
/// few short choices (light or dark, the size, the language, motion, the
/// backdrop) share a row, the choices at the right as a [`SettingRow`]'s
/// control is; below it they go under the name. The accent and the tone,
/// whose choices need the row's width, are under their names at any width.
pub(super) const ONE_ROW_REMS: f32 = 36.;

/// The choices of a setting's one short value (light or dark, the size,
/// the language, motion, the backdrop): joined in one row, as [`Segmented`]
/// says a short value is picked.
pub(super) fn short_choices(id: &'static str) -> Segmented {
    Segmented::new(id).joined()
}

/// A setting of a few short choices: at the right of its name, as any
/// setting row's control is, when the page is `wide` enough
/// ([`ONE_ROW_REMS`]); under it if not.
pub(super) fn setting_row(
    label: SharedString,
    note: Option<SharedString>,
    control: impl IntoElement,
    wide: bool,
    cx: &App,
) -> Div {
    SettingRow::new(label)
        .note_opt(note)
        .control(control)
        .wide(wide)
        .into_div(cx)
}

/// A setting whose choices need the row's width (the accent's, the tone's):
/// under its name, however wide the page.
pub(super) fn setting_stacked(
    label: SharedString,
    note: Option<SharedString>,
    control: impl IntoElement,
    cx: &App,
) -> Div {
    SettingRow::new(label)
        .note_opt(note)
        .control(control)
        .stacked()
        .into_div(cx)
}
