// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The parts of a spreadsheet's and a presentation's window: the sheet
//! tabs.

use gpui_kit::component::v_flex;
use gpui_kit::*;
use neo_ui::{MenuItem, SheetTab, SheetTabs};

use crate::gallery::Gallery;
use crate::sample::Sample;

impl Gallery {
    pub(super) fn sheet_tab_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "sheet_tabs_workbook",
                include_str!("samples/sheet_tabs_workbook.rs"),
                include!("samples/sheet_tabs_workbook.rs"),
            ),
            Sample::new(
                "sheet_tabs_many",
                include_str!("samples/sheet_tabs_many.rs"),
                include!("samples/sheet_tabs_many.rs"),
            ),
        ]
    }
}
