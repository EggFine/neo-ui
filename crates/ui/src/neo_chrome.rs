// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The 0.1 path of [`crate::chrome`], under the 0.1 names, for one release.
//! Each renamed item says what took its place; the items that kept their
//! names are re-exports, which warn nothing.

#![allow(deprecated)]

pub use crate::chrome::channel_pill::{
    ChannelPopoverProps, NeoChannelFooterBuilder, NeoChannelOpenChangeCallback,
    render_channel_popover,
};
pub use crate::chrome::hero::{
    NeoBreadcrumbItem, NeoEntityHeader, NeoEntityIcon, NeoHeroBanner, NeoStatusIndicator,
    render_neo_entity_header, render_neo_hero_banner,
};
pub use crate::chrome::layout::{NeoKpiItem, render_kpi_strip, render_open_section_header};
pub use crate::chrome::metrics::{
    NeoTaskRowProps, NeoTaskStatus, SparklineProps, build_neo_task_progress, render_neo_task_row,
    render_neo_task_status_icon, render_sparkline,
};
pub use crate::chrome::titlebar::{
    NEO_TITLEBAR_CAPTION_WIDTH, NEO_TITLEBAR_CAPTIONS_WIDTH, NEO_TITLEBAR_HEIGHT,
    NeoTitlebarCallbacks, NeoTitlebarHistory, NeoTitlebarProps, render_neo_titlebar,
};
pub use crate::chrome::{ChannelPill, monogram_initials};

use std::rc::Rc;

use gpui_kit::{
    App, Bounds, ElementId, Entity, InteractiveElement, Pixels, Point, StatefulInteractiveElement,
    Window,
};

/// Zero-argument UI callback shared across the chrome's controls.
#[deprecated(
    since = "0.2.0",
    note = "the chrome's setters take `impl Fn(&mut Window, &mut App)`"
)]
pub type NeoChromeCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Occludes native window drag hit-testing and keeps a left press from
/// reaching the title bar under `holder`.
#[deprecated(
    since = "0.2.0",
    note = "neo-ui's own helper: it leaves the API in 0.3"
)]
pub fn keeps_the_press<E: InteractiveElement>(holder: E) -> E {
    crate::chrome::keeps_the_press(holder)
}

/// Samples a hover progress factor (`0.0..=1.0`) keyed to `id`.
#[deprecated(
    since = "0.2.0",
    note = "use `neo_ui::HoverRow::new(id, window, cx)`: `row.hover_state()` has `hovered` and `progress`, and the row keeps its own hover"
)]
pub fn hover_progress(id: &ElementId, window: &mut Window, cx: &mut App) -> (f32, Entity<bool>) {
    crate::chrome::hover_progress(id, window, cx)
}

/// Connects hover state updates on `element` to the entity returned by
/// [`hover_progress`].
#[deprecated(
    since = "0.2.0",
    note = "use `neo_ui::HoverRow`, which keeps its own hover; `HoverRow::on_hover` hears it too"
)]
pub fn track_hover<E: StatefulInteractiveElement>(element: E, hovered: Entity<bool>) -> E {
    crate::chrome::track_hover(element, hovered)
}

/// Normalizes `samples` into `[0.0, 1.0]`, as a sparkline draws them.
#[deprecated(
    since = "0.2.0",
    note = "neo-ui's own helper: it leaves the API in 0.3"
)]
pub fn normalize_sparkline_samples(samples: &[f32], max_value: Option<f32>) -> Vec<f32> {
    crate::chrome::metrics::normalize_sparkline_samples(samples, max_value)
}

/// Projects normalized sparkline values into points inside `bounds`.
#[deprecated(
    since = "0.2.0",
    note = "neo-ui's own helper: it leaves the API in 0.3"
)]
pub fn sparkline_points(
    normalized: &[f32],
    bounds: Bounds<Pixels>,
    stroke_pad_px: f32,
) -> Vec<Point<Pixels>> {
    crate::chrome::metrics::sparkline_points(normalized, bounds, stroke_pad_px)
}

/// The 0.1 path of the title bar.
pub mod titlebar {
    pub use crate::chrome::titlebar::{
        NEO_TITLEBAR_CAPTION_WIDTH, NEO_TITLEBAR_CAPTIONS_WIDTH, NEO_TITLEBAR_HEIGHT,
        NeoTitlebarCallbacks, NeoTitlebarHistory, NeoTitlebarProps, NeoToggleDarkCallback,
        render_neo_titlebar,
    };
}

/// The 0.1 path of the channel pill.
pub mod channel_pill {
    pub use crate::chrome::channel_pill::{
        ChannelPill, ChannelPopoverProps, NeoChannelFooterBuilder, NeoChannelOpenChangeCallback,
        render_channel_popover,
    };
}

/// The 0.1 path of the hero banner and the entity header.
pub mod hero {
    pub use crate::chrome::hero::{COMPACT_ENTITY_ICON_PX, NeoHeroBanner};
}

/// The 0.1 path of the section header and the summary strip.
pub mod layout {
    pub use crate::chrome::layout::{NeoKpiItem, render_kpi_strip, render_open_section_header};
}

/// The 0.1 path of the sparkline and the task rows.
pub mod metrics {
    pub use super::{normalize_sparkline_samples, sparkline_points};
    pub use crate::chrome::metrics::{
        NeoTaskRowProps, NeoTaskStatus, SparklineProps, build_neo_task_progress,
        render_neo_task_row, render_neo_task_status_icon, render_sparkline,
    };
}
