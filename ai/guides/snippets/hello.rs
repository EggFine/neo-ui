// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

// snippet-start: main
use gpui_kit::*;
use neo_look::{Look, Mode};
use neo_ui::prelude::*;

struct Hello {
    clicks: usize,
}

impl Render for Hello {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .p_6()
            .gap_3()
            .child(format!("Pressed {} times", self.clicks))
            .child(
                Button::new("hello")
                    .primary()
                    .label("Press me")
                    .on_click(cx.listener(|this, _: &ClickEvent, _, cx| {
                        this.clicks += 1;
                        cx.notify();
                    })),
            )
    }
}

fn main() {
    gpui_kit::application()
        // The icons the controls draw; without them they are blank.
        .with_assets(gpui_kit::assets::AllAssets)
        .run(|cx| {
            // The kit first, then the language and the look.
            gpui_kit::init(cx);
            neo_i18n::set_locale("en");
            neo_look::choose(Look::default().with_mode(Mode::Light), cx);
            // The window opens asynchronously; dropping the task would cancel it.
            gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
                cx.new(|_| Hello { clicks: 0 })
            })
            .detach();
        });
}
// snippet-end: main
