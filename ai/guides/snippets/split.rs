// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::split::{Split, SplitAxis, SplitEvent, SplitPane, SplitState};

/// A presentation's window: the slides beside the slide, which takes what
/// the window gains. How wide the slides are, and whether they are shut, is
/// kept with the document.
pub struct SlidesWindow {
    panes: Entity<SplitState>,
    saved_width: Option<Pixels>,
    saved_shut: bool,
    _resized: Subscription,
}

impl SlidesWindow {
    pub fn new(saved_width: Option<Pixels>, saved_shut: bool, cx: &mut Context<Self>) -> Self {
        let panes = cx.new(|_| {
            SplitState::new(SplitAxis::Horizontal)
                .pane(
                    SplitPane::new()
                        .size(saved_width.unwrap_or(px(200.)))
                        .min(px(120.))
                        .max(px(400.))
                        .collapsed(saved_shut)
                        .collapsible(true),
                )
                // The slide grows with the window; the slides keep their width.
                .pane(SplitPane::new().min(px(320.)).grows())
        });
        // Once the user is done moving the divider, the document keeps it.
        let resized = cx.subscribe(&panes, |this, panes, event: &SplitEvent, cx| {
            if let SplitEvent::Resized { .. } = event {
                let panes = panes.read(cx);
                this.saved_width = panes.open_size(0);
                this.saved_shut = panes.is_collapsed(0);
                cx.notify();
            }
        });
        Self {
            panes,
            saved_width,
            saved_shut,
            _resized: resized,
        }
    }

    /// Another document opened: its layout, set as it was saved.
    pub fn restore(&mut self, width: Pixels, shut: bool, cx: &mut Context<Self>) {
        self.panes.update(cx, |panes, cx| {
            panes.set_size(0, width, cx);
            panes.set_collapsed(0, shut, cx);
        });
    }
}

impl Render for SlidesWindow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            // A name for each pane: the divider is called after the slides.
            Split::new("slides-split", &self.panes)
                .named_pane("Slides", div().size_full())
                .named_pane("Slide", div().size_full()),
        )
    }
}
