// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::Input;
use neo_ui::input::InputState;

/// Where the person pastes the key of an AI service, hidden as it is typed.
pub struct KeyForm {
    key: Entity<InputState>,
}

impl KeyForm {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            // Masked: the field draws dots, and is a password field to a
            // screen reader.
            key: cx.new(|cx| InputState::new(window, cx).masked(true)),
        }
    }

    /// The key as typed, whether it is shown or hidden.
    pub fn key(&self, cx: &App) -> SharedString {
        self.key.read(cx).value()
    }
}

impl Render for KeyForm {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Input::new(&self.key)
            .accessibility_label("API key")
            // An eye at the end shows what is typed, and hides it again.
            .mask_toggle(true)
    }
}
