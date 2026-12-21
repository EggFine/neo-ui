// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The window's own chrome, the same in every app built on neo-ui:
//! - [`Titlebar`]: the frameless title bar (drag region, channel pill,
//!   history buttons, the centred search pill, the light/dark reveal toggle
//!   and the window buttons), and the options a window that draws it opens
//!   with ([`window_options`], [`titlebar_options`]).
//! - The atmospheric hero banner and the entity header that sit flush above
//!   [`crate::PageTabs`].
//! - Sparklines, task rows, section headers and the summary strip of figures.
//!
//! ```ignore
//! let options = WindowOptions {
//!     titlebar: Some(TitlebarOptions {
//!         title: Some("Notes".into()),
//!         ..neo_ui::chrome::titlebar_options()
//!     }),
//!     ..neo_ui::chrome::window_options()
//! };
//! ```

pub(crate) mod channel_pill;
pub(crate) mod hero;
pub(crate) mod layout;
pub(crate) mod metrics;
pub(crate) mod titlebar;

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
pub use titlebar::{CAPTION_WIDTH, CAPTIONS_WIDTH, TITLEBAR_HEIGHT, Titlebar, TitlebarHistory};

use std::rc::Rc;

use gpui_kit::base::{Transition, transition};
use gpui_kit::component::TitleBar;
use gpui_kit::*;
use neo_look::{FAST, Motion, ease_out_quint, motion};

/// Zero-argument UI callback shared across the chrome's controls.
pub type NeoChromeCallback = Rc<dyn Fn(&mut Window, &mut App)>;

/// The system's title bar, as a window that draws its own wants it: none
/// drawn, and on macOS the window buttons where the drawn bar keeps room
/// for them. It has no title: give the window one over it.
pub fn titlebar_options() -> TitlebarOptions {
    TitleBar::title_bar_options()
}

/// The options of a window that draws its own title bar ([`Titlebar`]):
/// [`titlebar_options`], and the window moved by the app's bar rather than
/// by the system, which on macOS would otherwise take double clicks on the
/// bar for itself and hold back single ones. Set the window's size and its
/// title over these.
pub fn window_options() -> WindowOptions {
    TitleBar::window_options()
}

/// Occludes native window drag hit-testing (`HTCLIENT` instead of `HTCAPTION`)
/// and prevents left mouse-down bubbling for interactive controls hosted inside
/// a frameless titlebar.
pub(crate) fn keeps_the_press<E: InteractiveElement>(holder: E) -> E {
    holder
        .occlude()
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
}

/// Samples a `120ms ease_out_quint` hover progress factor (`0.0..=1.0`) keyed
/// to `id`, honoring [`neo_look::motion`] and requesting zero frames at
/// rest.
pub(crate) fn hover_progress(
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
pub(crate) fn track_hover<E: StatefulInteractiveElement>(element: E, hovered: Entity<bool>) -> E {
    element.on_hover(move |over: &bool, _, cx| {
        if *hovered.read(cx) != *over {
            hovered.update(cx, |s, cx| {
                *s = *over;
                cx.notify();
            });
        }
    })
}

#[cfg(test)]
mod tests {
    use gpui_kit::{TitlebarOptions, point, px};

    use super::{titlebar_options, window_options};

    fn is_drawn_by_the_app(bar: &TitlebarOptions) -> bool {
        bar.title.is_none()
            && bar.appears_transparent
            && bar.traffic_light_position == Some(point(px(9.), px(9.)))
    }

    #[::core::prelude::v1::test]
    fn the_options_are_the_ones_a_window_drawing_its_own_bar_needs() {
        assert!(is_drawn_by_the_app(&titlebar_options()));
        let window = window_options();
        assert!(window.app_owns_titlebar_drag);
        assert!(window.titlebar.as_ref().is_some_and(is_drawn_by_the_app));
    }
}
