// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Text and choosing: fields, the search field, selects, combo boxes and page
//! tabs.

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::*;
use neo_ui::{
    ComboBox, ComboFilter, Input, PageTab, PageTabs, PageTabsVariant, SearchField, Select,
    SelectSize, Switch, Textarea, select, select_small,
};

use crate::gallery::Gallery;
use crate::sample::Sample;

impl Gallery {
    pub(super) fn input_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "input_basic",
                include_str!("samples/input_basic.rs"),
                include!("samples/input_basic.rs"),
            ),
            Sample::new(
                "input_affixes",
                include_str!("samples/input_affixes.rs"),
                include!("samples/input_affixes.rs"),
            ),
            Sample::new(
                "input_password",
                include_str!("samples/input_password.rs"),
                include!("samples/input_password.rs"),
            ),
            Sample::new(
                "textarea_basic",
                include_str!("samples/textarea_basic.rs"),
                include!("samples/textarea_basic.rs"),
            ),
        ]
    }

    pub(super) fn search_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![Sample::new(
            "search_basic",
            include_str!("samples/search_basic.rs"),
            include!("samples/search_basic.rs"),
        )]
    }

    pub(super) fn select_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "select_basic",
                include_str!("samples/select_basic.rs"),
                include!("samples/select_basic.rs"),
            ),
            Sample::new(
                "select_small",
                include_str!("samples/select_small.rs"),
                include!("samples/select_small.rs"),
            ),
            Sample::new(
                "select_typeahead",
                include_str!("samples/select_typeahead.rs"),
                include!("samples/select_typeahead.rs"),
            ),
            Sample::new(
                "select_fonts",
                include_str!("samples/select_fonts.rs"),
                include!("samples/select_fonts.rs"),
            ),
        ]
    }

    pub(super) fn combobox_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "combobox_font_size",
                include_str!("samples/combobox_font_size.rs"),
                include!("samples/combobox_font_size.rs"),
            ),
            Sample::new(
                "combobox_name_box",
                include_str!("samples/combobox_name_box.rs"),
                include!("samples/combobox_name_box.rs"),
            ),
        ]
    }

    pub(super) fn tab_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "tabs_basic",
                include_str!("samples/tabs_basic.rs"),
                include!("samples/tabs_basic.rs"),
            ),
            Sample::new(
                "tabs_compact",
                include_str!("samples/tabs_compact.rs"),
                include!("samples/tabs_compact.rs"),
            ),
        ]
    }
}
