// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The two 0.1 hover helpers still kept under this path, until the apps
//! that use them have moved to [`crate::HoverRow`]. The rest of the 0.1
//! chrome left in 0.3: see [`crate::chrome`].

use gpui_kit::{App, ElementId, Entity, StatefulInteractiveElement, Window};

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
