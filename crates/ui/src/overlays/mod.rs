// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What opens next to the thing that asks for it: a menu of commands
//! ([`Menu`], dropped from a button or opened with a right click), a note
//! while the pointer rests ([`Tooltip`]), and a panel of controls
//! ([`Popover`]).
//!
//! How they behave is the kit's: the menu is its popup menu, with its keys,
//! submenus and check marks; the popover is its unstyled popover, which owns
//! opening, dismissal and focus. What they look like, how they come in and
//! what a screen reader calls them is set here.
//!
//! Anything that must be answered before going on (a confirmation, a form
//! of its own) is a dialog, not one of these.

pub(crate) mod flip;
mod menu;
mod popover;
#[cfg(test)]
mod tests;
mod tooltip;

pub use menu::{
    ContextMenuArea, ContextMenuExt, DropdownMenu, DropdownMenuPopover, Menu, MenuItem, PointMenu,
    menu_picker, more_button, track_open_row,
};
pub use popover::{Popover, PopoverPanel};
pub use tooltip::{Tooltip, tooltip};

use std::time::Duration;

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;
use neo_look::{Motion, ease_out_quint, radius_lg};

/// How strong the hairline round a floating surface is, and its shadow: the
/// kit's popup surfaces' (`popover_ring`, `popover_shadow`).
const RING_INK: f32 = 0.1;
const SHADOW_INK: f32 = 0.1;

/// How far a popover or a tooltip rises into place as it comes in: as far as
/// the launcher's own panels rose before they were popovers of their own.
pub(crate) const RISE: Rems = Rems(0.25);

/// The surface a popover or a tooltip floats on, its edge and shadow at
/// `strength` of their full ink, as it comes in.
///
/// The kit's popup surface (`popover_style`), drawn here so the shadow can
/// come in with it: GPUI fades each part of a faded surface on its own, so a
/// shadow at full ink would show through a surface still half there.
pub(crate) fn surface(strength: f32, cx: &App) -> Div {
    let theme = cx.theme();
    let strength = strength.clamp(0., 1.);
    let ring = theme.foreground.alpha(RING_INK * strength);
    let ink = hsla(0., 0., 0., SHADOW_INK * strength);
    div()
        .bg(theme.popover)
        .text_color(theme.popover_foreground)
        .rounded(radius_lg(cx))
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), ring)
                .blur_radius(px(0.))
                .spread_radius(px(1.)),
            BoxShadow::new(px(0.), px(4.), ink)
                .blur_radius(px(3.))
                .spread_radius(px(-1.)),
            BoxShadow::new(px(0.), px(2.), ink)
                .blur_radius(px(2.))
                .spread_radius(px(-2.)),
        ])
}

/// How far a surface has come in as it opens, `duration` after it was first
/// drawn under `key`.
///
/// It fades in while it slides the last stretch towards where it rests: on
/// [`Motion::Reduced`] it only fades, on [`Motion::Off`] it is there at once.
/// Each time it is drawn after a frame without it, it comes in again, and
/// once in place it asks for no more frames.
pub(crate) fn entrance(
    key: impl Into<ElementId>,
    duration: Duration,
    window: &mut Window,
    cx: &mut App,
) -> Entrance {
    let motion = neo_look::motion(cx);
    if motion == Motion::Off || duration.is_zero() {
        return Entrance::IN;
    }
    let now = cx.background_executor().now();
    let started = *window.use_keyed_state(key, cx, |_, _| now).read(cx);
    let along = (now.saturating_duration_since(started).as_secs_f32() / duration.as_secs_f32())
        .clamp(0., 1.);
    if along < 1. {
        window.request_animation_frame();
    }
    let eased = ease_out_quint(along);
    Entrance {
        shown: eased,
        to_go: if motion == Motion::Reduced {
            0.
        } else {
            1. - eased
        },
    }
}

/// See [`entrance`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Entrance {
    /// How opaque it is, from `0` to `1`.
    pub shown: f32,
    /// The part of its slide still to go, from `1` at the start to `0`.
    pub to_go: f32,
}

impl Entrance {
    pub const IN: Self = Self {
        shown: 1.,
        to_go: 0.,
    };

    /// How strong its shadow is: kept out of sight until the surface is
    /// nearly opaque enough to cover it, as the kit's dropdowns do.
    pub fn shadow(self) -> f32 {
        self.shown * self.shown * self.shown
    }
}
