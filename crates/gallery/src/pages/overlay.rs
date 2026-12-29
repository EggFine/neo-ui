// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What opens next to what asks for it: menus, tooltips and popovers.

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Side, h_flex, v_flex};
use gpui_kit::*;
use neo_look::{CAPTION, radius_lg};
use neo_ui::{
    Button, ContextMenuExt as _, DropdownMenu as _, Input, Menu, MenuItem, PointMenu, Popover,
    Switch, Tooltip, menu_picker, more_button, tooltip,
};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::say;

impl Gallery {
    pub(super) fn menu_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "menu_dropdown",
                include_str!("samples/menu_dropdown.rs"),
                include!("samples/menu_dropdown.rs"),
            ),
            Sample::new(
                "menu_context",
                include_str!("samples/menu_context.rs"),
                include!("samples/menu_context.rs"),
            ),
            Sample::new(
                "menu_picker",
                include_str!("samples/menu_picker.rs"),
                include!("samples/menu_picker.rs"),
            ),
            Sample::new(
                "menu_at_point",
                include_str!("samples/menu_at_point.rs"),
                include!("samples/menu_at_point.rs"),
            ),
        ]
    }

    pub(super) fn tooltip_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "tooltip_basic",
                include_str!("samples/tooltip_basic.rs"),
                include!("samples/tooltip_basic.rs"),
            ),
            Sample::new(
                "tooltip_shortcut",
                include_str!("samples/tooltip_shortcut.rs"),
                include!("samples/tooltip_shortcut.rs"),
            ),
            Sample::new(
                "tooltip_rich",
                include_str!("samples/tooltip_rich.rs"),
                include!("samples/tooltip_rich.rs"),
            ),
        ]
    }

    pub(super) fn popover_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "popover_basic",
                include_str!("samples/popover_basic.rs"),
                include!("samples/popover_basic.rs"),
            ),
            Sample::new(
                "popover_controlled",
                include_str!("samples/popover_controlled.rs"),
                include!("samples/popover_controlled.rs"),
            ),
        ]
    }
}
