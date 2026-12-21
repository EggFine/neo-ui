// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The window's own chrome: everything [`crate::neo_chrome`] holds, under
//! the same names, and the options a window that draws its own title bar
//! opens with ([`window_options`], [`titlebar_options`]).
//!
//! ```ignore
//! let options = WindowOptions {
//!     titlebar: Some(TitlebarOptions {
//!         title: Some("Notes".into()),
//!         ..neo_ui::chrome::titlebar_options()
//!     }),
//!     ..neo_ui::chrome::window_options()
//! };
//! ```

pub use crate::neo_chrome::*;

use gpui_kit::component::TitleBar;
use gpui_kit::{TitlebarOptions, WindowOptions};

/// The system's title bar, as a window that draws its own wants it: none
/// drawn, and on macOS the window buttons where the drawn bar keeps room
/// for them. It has no title: give the window one over it.
pub fn titlebar_options() -> TitlebarOptions {
    TitleBar::title_bar_options()
}

/// The options of a window that draws its own title bar
/// ([`render_neo_titlebar`]): [`titlebar_options`], and the window moved
/// by the app's bar rather than by the system, which on macOS would
/// otherwise take double clicks on the bar for itself and hold back single
/// ones. Set the window's size and its title over these.
pub fn window_options() -> WindowOptions {
    TitleBar::window_options()
}

#[cfg(test)]
mod tests {
    use gpui_kit::{TitlebarOptions, point, px};

    use super::{titlebar_options, window_options};

    fn is_drawn_by_the_app(bar: &TitlebarOptions) -> bool {
        bar.title.is_none()
            && bar.appears_transparent
            && bar.traffic_light_position == Some(point(px(9.), px(9.)))
    }

    #[::core::prelude::v1::test]
    fn the_options_are_the_ones_a_window_drawing_its_own_bar_needs() {
        assert!(is_drawn_by_the_app(&titlebar_options()));
        let window = window_options();
        assert!(window.app_owns_titlebar_drag);
        assert!(window.titlebar.as_ref().is_some_and(is_drawn_by_the_app));
    }
}
