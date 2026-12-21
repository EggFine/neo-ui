// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Keyboard shortcuts: a key cap to draw one ([`kbd`]), the words for one
//! on this system (`Ctrl+K`, or `⌘K` on macOS), a label with its shortcut
//! after it, and a binding to `Cmd` on macOS and `Ctrl` elsewhere
//! ([`primary_shortcut`]).

pub use crate::kbd::{
    format_shortcut_chord, format_shortcut_chord_for, kbd, with_shortcut, with_shortcut_for,
};
pub use crate::primary_shortcut;
