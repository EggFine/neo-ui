// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
// `Menu` and `MenuItem` are named here: `gpui_kit::*` has an app menu of the same names.
use neo_ui::menu::{Menu, MenuItem};
// The prelude brings the `DropdownMenu` trait, whose `.dropdown_menu` this calls.
use neo_ui::prelude::*;

pub fn file_button() -> impl IntoElement {
    Button::new("file")
        .label("File")
        // The arrow that says it opens a menu.
        .caret()
        .dropdown_menu(|menu: Menu, _: &mut Window, _: &mut App| {
            menu.item(MenuItem::new("Open").icon(IconName::FolderOpen).hint("Ctrl+O"))
                .item(MenuItem::new("Export").icon(IconName::Download))
                .separator()
                .item(MenuItem::new("Delete").icon(IconName::Trash).danger())
        })
}

/// An icon alone says nothing to a screen reader: give it a name.
pub fn settings_button() -> Button {
    Button::new("settings")
        .ghost()
        .icon(IconName::Settings)
        .tooltip("Settings")
        .accessibility_label("Settings")
}
