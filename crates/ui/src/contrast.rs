// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! How far apart two colours stand, as WCAG reckons it, and an accent taken
//! towards the ink until it stands out from what it is drawn on: for the
//! marks and text that must show whatever look is chosen.

use gpui_kit::Hsla;

/// What a line or a frame needs against what is behind it (WCAG's 3:1 for
/// the parts of a control).
pub(crate) const MARK_CONTRAST: f32 = 3.;

/// What text needs against what is behind it (WCAG's 4.5:1).
pub(crate) const TEXT_CONTRAST: f32 = 4.5;

/// The contrast of two colours, as WCAG reckons it: from 1 (the same) to 21
/// (black on white).
pub(crate) fn contrast(one: Hsla, other: Hsla) -> f32 {
    let luminance = |colour: Hsla| {
        let rgba = gpui_kit::Rgba::from(colour);
        let linear = |part: f32| {
            if part <= 0.04045 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * linear(rgba.r) + 0.7152 * linear(rgba.g) + 0.0722 * linear(rgba.b)
    };
    let (a, b) = (luminance(one), luminance(other));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// `accent`, taken towards `ink` until it stands out from `paper` as a line
/// must; an accent that already does is kept as it is.
pub(crate) fn readable_on(accent: Hsla, paper: Hsla, ink: Hsla) -> Hsla {
    readable(accent, paper, ink, MARK_CONTRAST)
}

/// `accent`, taken towards `ink` until its contrast with `paper` is
/// `least`; an accent that already has it is kept as it is.
pub(crate) fn readable(accent: Hsla, paper: Hsla, ink: Hsla, least: f32) -> Hsla {
    let mut accent = Hsla { a: 1., ..accent };
    for step in 1..=10 {
        if contrast(accent, paper) >= least {
            break;
        }
        accent = crate::mixed(ink, step as f32 / 10., accent);
    }
    accent
}
