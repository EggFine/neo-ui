// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_look::radius_lg;
use neo_ui::prelude::*;

/// A control drawn from scratch still has to be reached with Tab, wear the
/// focus ring only when the keyboard brought it there, take Enter and
/// Space, and say what it is to a screen reader.
#[derive(IntoElement)]
pub struct Tile {
    id: ElementId,
    label: SharedString,
    on_press: Option<PressHandler>,
}

type PressHandler = Box<dyn Fn(&mut Window, &mut App)>;

impl Tile {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            on_press: None,
        }
    }

    pub fn on_press(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_press = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for Tile {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The focus it keeps under its id, and whether to ring it.
        let (focus, ringed) = neo_ui::keyboard_focus(&self.id, window, cx);
        let theme = cx.theme();
        let press = std::rc::Rc::new(self.on_press);
        let by_key = press.clone();
        div()
            .id(self.id)
            .track_focus(&focus)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .p_3()
            .rounded(radius_lg(cx))
            .border_2()
            .border_color(if ringed { theme.ring } else { theme.border })
            .on_click(move |_, window, cx| {
                if let Some(press) = press.as_ref() {
                    press(window, cx);
                }
            })
            .on_key_down(move |event, window, cx| {
                if matches!(event.keystroke.key.as_str(), "enter" | "space")
                    && let Some(press) = by_key.as_ref()
                {
                    press(window, cx);
                }
            })
            .child(self.label)
    }
}
