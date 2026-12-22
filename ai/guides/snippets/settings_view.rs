// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use std::rc::Rc;

use gpui_kit::*;
use neo_ui::prelude::*;
use neo_ui::{Select, SelectOption};

/// A view: an entity that keeps its state and draws it. The controls in it
/// are element builders, made afresh on every frame from that state.
pub struct Settings {
    wifi: bool,
    sizes: Rc<[SelectOption<u32>]>,
    size: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            wifi: true,
            sizes: vec![
                SelectOption::new(12, "Small"),
                SelectOption::new(14, "Medium"),
                SelectOption::new(18, "Large"),
            ]
            .into(),
            size: 14,
        }
    }
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_3()
            .child(
                // A stable id: what the control keeps between frames (its
                // focus, its hover) is kept under it.
                Switch::new("wifi")
                    .label("Wi-Fi")
                    .checked(self.wifi)
                    // cx.listener hands the view to the handler.
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.wifi = *on;
                        cx.notify();
                    })),
            )
            .child(
                Select::new("text-size", self.sizes.clone())
                    .selected(Some(self.size))
                    .accessibility_label("Text size")
                    .on_change(cx.listener(|this, size: &u32, _, cx| {
                        this.size = *size;
                        cx.notify();
                    }))
                    .w(rems(12.)),
            )
    }
}

/// Opening it in a window: the window holds the entity.
pub fn open(cx: &mut App) {
    gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
        cx.new(|_| Settings::default())
    })
    .detach();
}
