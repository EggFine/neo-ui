// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::prelude::*;

/// An element builder of your own: a heading that shows and hides the text
/// under it. It is made afresh every frame, so whether it is open is kept
/// under its id, in the window, with `use_keyed_state`.
#[derive(IntoElement)]
pub struct Disclosure {
    id: ElementId,
    title: SharedString,
    body: SharedString,
}

impl Disclosure {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            body: body.into(),
        }
    }
}

impl RenderOnce for Disclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The same id finds the same state next frame; the view that drew
        // it is drawn again when it changes.
        let open = window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| false);
        let is_open = *open.read(cx);
        let muted = cx.theme().muted_foreground;
        v_flex()
            .gap_1()
            .child(
                Button::new(self.id.clone())
                    .ghost()
                    .label(self.title)
                    // A screen reader hears that it shows and hides something.
                    .accessibility_expanded(is_open)
                    .on_click(move |_, _, cx| {
                        open.update(cx, |open, cx| {
                            *open = !*open;
                            cx.notify();
                        });
                    }),
            )
            .when(is_open, |column| {
                column.child(div().px_3().text_color(muted).child(self.body))
            })
    }
}
