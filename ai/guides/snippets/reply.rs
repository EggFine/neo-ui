// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::markdown::{Markdown, MarkdownState};
use neo_ui::prelude::*;

/// An AI's reply, drawn as it comes in.
pub struct Reply {
    text: Entity<MarkdownState>,
}

impl Reply {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            text: cx.new(MarkdownState::new),
        }
    }

    /// Each piece the model sends, as it comes: it is drawn once a frame,
    /// however many come in between.
    pub fn heard(&mut self, piece: &str, cx: &mut Context<Self>) {
        self.text.update(cx, |text, cx| text.push(piece, cx));
    }

    /// The model is done.
    pub fn done(&mut self, cx: &mut Context<Self>) {
        self.text.update(cx, |text, cx| text.finish(cx));
    }
}

impl Render for Reply {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Markdown::stream(&self.text).on_link_click(|url, window, cx| {
            // The link is the model's: ask before going where it points.
            let url = url.clone();
            Confirm::new(format!("Open {url}?"), "Open", "Cancel")
                .ask(window, cx, move |_, cx| cx.open_url(&url));
        })
    }
}
