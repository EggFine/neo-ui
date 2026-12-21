// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Menus of commands: one dropped from a button ([`DropdownMenu`]), one
//! opened with a right click ([`ContextMenuExt`]) and one at a point, such
//! as a text caret ([`PointMenu`]), all filled with [`Menu`] and
//! [`MenuItem`].
//!
//! [`Menu`] and [`MenuItem`] are not in [`crate::prelude`]: GPUI's own
//! application menu types have the same names, and `gpui_kit::*` brings
//! those in.

pub use crate::overlays::{
    ContextMenuArea, ContextMenuExt, DropdownMenu, DropdownMenuPopover, Menu, MenuItem, PointMenu,
    menu_picker, more_button, track_open_row,
};

/// Which side of a row its check mark stands on: [`Menu::check_side`].
pub use gpui_kit::component::Side;
