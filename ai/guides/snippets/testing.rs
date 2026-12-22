// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

// Name the kit's types: with its test support on, `gpui_kit::*` also
// brings a `test` macro that would stand in for Rust's own.
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AppContext, Bounds, Context, IntoElement, ParentElement, Render, TestAppContext, Window,
    WindowBounds, WindowOptions, div, px, size,
};
use neo_look::{Look, Motion};
use neo_ui::Switch;

struct Panel {
    wifi: bool,
}

impl Render for Panel {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().child(Switch::new("wifi").label("Wi-Fi").checked(self.wifi))
    }
}

#[gpui_kit::test]
async fn the_switch_is_named_by_its_label(cx: &mut TestAppContext) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        // No motion: what a frame draws is where everything ends up.
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
            Default::default(),
            size(px(480.), px(240.)),
        ))),
        ..Default::default()
    };
    let (window, _) = cx
        .update(|cx| gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Panel { wifi: true })))
        .await
        .expect("open test window");
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        // Found by its id, read as a screen reader reads it.
        let wifi = window.find("wifi");
        assert_eq!(wifi.label(), Some("Wi-Fi"));
        assert_eq!(wifi.checked(), Some(true));
    })
    .expect("window is open");
}
