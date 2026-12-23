// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Layout: form fields, setting rows, collapsible sections, rows that light
//! up under the pointer, surfaces and split views.

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, Icon, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, CONTROL, radius_lg};
use neo_ui::settings::SettingRow;
use neo_ui::split::Split;
use neo_ui::{
    Button, Checkbox, CollapsibleSection, HoverRow, Input, RowSurface, Segmented, Switch, field,
    field_set, fields, floating, inset, separator,
};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::say;

impl Gallery {
    pub(super) fn form_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "field_basic",
                include_str!("samples/field_basic.rs"),
                include!("samples/field_basic.rs"),
            ),
            Sample::new(
                "field_set",
                include_str!("samples/field_set.rs"),
                include!("samples/field_set.rs"),
            ),
            Sample::new(
                "field_horizontal",
                include_str!("samples/field_horizontal.rs"),
                include!("samples/field_horizontal.rs"),
            ),
            Sample::new(
                "setting_rows",
                include_str!("samples/setting_rows.rs"),
                include!("samples/setting_rows.rs"),
            ),
        ]
    }

    pub(super) fn container_samples(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Sample> {
        vec![
            Sample::new(
                "collapse_section",
                include_str!("samples/collapse_section.rs"),
                include!("samples/collapse_section.rs"),
            ),
            Sample::new(
                "hover_rows",
                include_str!("samples/hover_rows.rs"),
                include!("samples/hover_rows.rs"),
            ),
            Sample::new(
                "surfaces",
                include_str!("samples/surfaces.rs"),
                include!("samples/surfaces.rs"),
            ),
        ]
    }

    pub(super) fn split_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![Sample::new(
            "split_workspace",
            include_str!("samples/split_workspace.rs"),
            include!("samples/split_workspace.rs"),
        )]
    }
}
