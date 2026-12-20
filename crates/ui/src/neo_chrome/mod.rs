// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared Neo Desktop Design System Chrome & Layout Skeletons.
//!
//! Physically enforces 1:1 visual unity between NeoCraft Launcher (`NCL`) and
//! NeoServer Launcher (`NSL`) across four reusable modules:
//! - [`titlebar`]: Frameless desktop titlebar matching NCL's exact proportions,
//!   drag region, channel pill, history controls, centered command-palette pill,
//!   dark/light reveal toggle, and native window controls.
//! - [`hero`]: Atmospheric [`NeoHeroBanner`] (`OverviewHero` aesthetic) and
//!   spatial [`NeoEntityHeader`] (`InstanceHeader` aesthetic) sitting flush
//!   above [`crate::PageTabs`].
//! - [`metrics`]: Smooth GPU-rendered [`render_sparkline`] (`PathBuilder` fill
//!   + anti-aliased stroke) and open-editorial [`render_neo_task_row`].
//! - [`layout`]: Open-editorial [`render_open_section_header`] and soft
//!   summary [`render_kpi_strip`].

pub mod channel_pill;
pub mod hero;
pub mod layout;
pub mod metrics;
pub mod titlebar;

pub use channel_pill::{
    ChannelPill, ChannelPopoverProps, NeoChannelFooterBuilder, NeoChannelOpenChangeCallback,
    render_channel_popover,
};
pub use hero::{
    NeoBreadcrumbItem, NeoEntityHeader, NeoEntityIcon, NeoHeroBanner, NeoStatusIndicator,
    monogram_initials, render_neo_entity_header, render_neo_hero_banner,
};
pub use layout::{NeoKpiItem, render_kpi_strip, render_open_section_header};
pub use metrics::{
    NeoTaskRowProps, NeoTaskStatus, SparklineProps, build_neo_task_progress,
    normalize_sparkline_samples, render_neo_task_row, render_neo_task_status_icon,
    render_sparkline, sparkline_points,
};
pub use titlebar::{
    NEO_TITLEBAR_CAPTION_WIDTH, NEO_TITLEBAR_CAPTIONS_WIDTH, NEO_TITLEBAR_HEIGHT,
    NeoTitlebarCallbacks, NeoTitlebarHistory, NeoTitlebarProps, render_neo_titlebar,
};

use std::rc::Rc;

use gpui_kit::base::{Transition, transition};
use gpui_kit::*;
use neo_look::{FAST, Motion, ease_out_quint, motion};

/// Zero-argument UI callback shared across `neo_chrome` controls.
pub type NeoChromeCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// Occludes native window drag hit-testing (`HTCLIENT` instead of `HTCAPTION`)
/// and prevents left mouse-down bubbling for interactive controls hosted inside
/// a frameless titlebar.
pub fn keeps_the_press<E: InteractiveElement>(holder: E) -> E {
    holder
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// Samples a `120ms ease_out_quint` hover progress factor (`0.0..=1.0`) keyed
/// to `id`, honoring [`neo_look::motion`] and requesting zero frames at
/// rest.
pub fn hover_progress(
    id: &ElementId,
    window: &mut Window,
    cx: &mut App,
) -> (f32, Entity<bool>) {
    let hovered = window.use_keyed_state((id.clone(), "neo-chrome-hover"), cx, |_, _| false);
    let is_hovered = *hovered.read(cx);
    let target = if is_hovered { 1.0_f32 } else { 0.0_f32 };
    let t = if motion(cx) == Motion::Full {
        transition(
            (id.clone(), "neo-chrome-hover-t"),
            target,
            Transition::new(FAST).ease(ease_out_quint),
            window,
            cx,
        )
        .clamp(0.0, 1.0)
    } else {
        target
    };
    (t, hovered)
}

/// Connects hover state updates on `element` to the entity returned by
/// [`hover_progress`].
pub fn track_hover<E: StatefulInteractiveElement>(
    element: E,
    hovered: Entity<bool>,
) -> E {
    element.on_hover(move |over: &bool, _, cx| {
        if *hovered.read(cx) != *over {
            hovered.update(cx, |s, cx| {
                *s = *over;
                cx.notify();
            });
        }
    })
}
