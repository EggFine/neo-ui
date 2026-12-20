// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The app's own shell: entity headers and banners, metrics and task rows,
//! and the About page.

use gpui_kit::assets::IconName;
use gpui_kit::component::{ActiveTheme as _, v_flex};
use gpui_kit::*;
use neo_ui::Button;
use neo_ui::neo_chrome::{
    NeoBreadcrumbItem, NeoEntityHeader, NeoEntityIcon, NeoHeroBanner, NeoKpiItem,
    NeoStatusIndicator, NeoTaskRowProps, NeoTaskStatus, SparklineProps, render_kpi_strip,
    render_neo_entity_header, render_neo_hero_banner, render_neo_task_row,
    render_open_section_header, render_sparkline,
};
use neo_ui::neo_settings::{
    NeoAboutActions, NeoAboutIcon, NeoAboutLink, NeoAboutProduct, render_neo_about,
};

use crate::app_icon;
use crate::gallery::Gallery;
use crate::sample::Sample;

impl Gallery {
    pub(super) fn header_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "entity_header",
                include_str!("samples/entity_header.rs"),
                include!("samples/entity_header.rs"),
            ),
            Sample::new(
                "hero_banner",
                include_str!("samples/hero_banner.rs"),
                include!("samples/hero_banner.rs"),
            ),
            Sample::new(
                "section_header",
                include_str!("samples/section_header.rs"),
                include!("samples/section_header.rs"),
            ),
        ]
    }

    pub(super) fn metric_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "kpi_strip",
                include_str!("samples/kpi_strip.rs"),
                include!("samples/kpi_strip.rs"),
            ),
            Sample::new(
                "sparkline",
                include_str!("samples/sparkline.rs"),
                include!("samples/sparkline.rs"),
            ),
            Sample::new(
                "task_rows",
                include_str!("samples/task_rows.rs"),
                include!("samples/task_rows.rs"),
            ),
        ]
    }

    pub(super) fn about_samples(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Sample> {
        vec![Sample::new(
            "about_page",
            include_str!("samples/about_page.rs"),
            include!("samples/about_page.rs"),
        )]
    }
}
