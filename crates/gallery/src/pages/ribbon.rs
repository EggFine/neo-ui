// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The ribbon: tabs and groups, folding to fit, its buttons, its gallery and
//! the backstage its File tab opens.

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::*;
use neo_ui::ribbon::{
    Backstage, BackstageItem, Ribbon, RibbonButton, RibbonGallery, RibbonGalleryItem, RibbonGroup,
    RibbonSplitButton, RibbonTab, ribbon_row, ribbon_rows,
};
use neo_ui::{Button, Checkbox, DropdownMenu as _, Select, SelectSize, with_shortcut};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::say;

impl Gallery {
    pub(super) fn ribbon_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "ribbon_tabs",
                include_str!("samples/ribbon_tabs.rs"),
                include!("samples/ribbon_tabs.rs"),
            ),
            Sample::new(
                "ribbon_narrow",
                include_str!("samples/ribbon_narrow.rs"),
                include!("samples/ribbon_narrow.rs"),
            ),
            Sample::new(
                "ribbon_buttons",
                include_str!("samples/ribbon_buttons.rs"),
                include!("samples/ribbon_buttons.rs"),
            ),
            Sample::new(
                "ribbon_gallery",
                include_str!("samples/ribbon_gallery.rs"),
                include!("samples/ribbon_gallery.rs"),
            ),
            Sample::new(
                "ribbon_gallery_icons",
                include_str!("samples/ribbon_gallery_icons.rs"),
                include!("samples/ribbon_gallery_icons.rs"),
            ),
            Sample::new(
                "ribbon_backstage",
                include_str!("samples/ribbon_backstage.rs"),
                include!("samples/ribbon_backstage.rs"),
            ),
        ]
    }
}
