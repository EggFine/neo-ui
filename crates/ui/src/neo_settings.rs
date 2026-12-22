// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The two 0.1 settings helpers still kept under this path (and under its
//! `chrome` and `appearance` paths), until the apps that use them have
//! moved to [`crate::HoverRow`] and [`crate::settings::Appearance`]'s own
//! layout of their theme cards. The rest of the 0.1 settings left in 0.3:
//! see [`crate::settings`].

use gpui_kit::{App, Div, ElementId, Pixels, Stateful, Window};

/// [`crate::settings::nav_row`], also saying whether the pointer is over it
/// and how far its hover has eased in.
#[deprecated(
    since = "0.2.0",
    note = "use `neo_ui::HoverRow::new(id, window, cx).selected(active)`, and `row.hover_state()` for `hovered` and `progress`"
)]
pub fn neo_chrome_row_state(
    id: impl Into<ElementId>,
    active: bool,
    window: &mut Window,
    cx: &mut App,
) -> (Stateful<Div>, bool, f32) {
    crate::settings::sidebar::nav_row_state(id, active, window, cx)
}

/// Responsive theme card grid column count for a measured content width.
#[deprecated(
    since = "0.2.0",
    note = "give the cards to `Appearance::extra_theme_cards`, or to `Appearance::extra_theme_group(title, cards)` for a group of their own: either lays them out in the built-in cards' columns"
)]
pub fn neo_theme_grid_columns(content_width: Pixels, rem: Pixels) -> u16 {
    crate::settings::appearance::theme_grid_columns(content_width, rem)
}

/// The 0.1 path of the Appearance page's helper.
pub mod appearance {
    #[allow(deprecated)]
    pub use super::neo_theme_grid_columns;
}

/// The 0.1 path of the settings sidebar's helper.
pub mod chrome {
    #[allow(deprecated)]
    pub use super::neo_chrome_row_state;
}
