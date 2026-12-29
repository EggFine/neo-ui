// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Markdown: a text written already, and a reply that comes in a few words
//! at a time.

use std::time::Duration;

use gpui_kit::component::v_flex;
use gpui_kit::*;
use neo_ui::markdown::{Markdown, MarkdownState};
use neo_ui::{Button, Toast};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::sample_text::text;
use crate::say;

/// The reply "Simulate a reply" writes, a few characters at a time.
const REPLY: &str = "sample_text.markdown_stream.reply";

/// How many characters come at a time, and how often: about as fast as a
/// model writes.
const PIECE: usize = 3;
const EVERY: Duration = Duration::from_millis(40);

impl Gallery {
    pub(super) fn markdown_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "markdown_static",
                include_str!("samples/markdown_static.rs"),
                include!("samples/markdown_static.rs"),
            ),
            Sample::new(
                "markdown_stream",
                include_str!("samples/markdown_stream.rs"),
                include!("samples/markdown_stream.rs"),
            ),
        ]
    }

    /// Writes the words of [`REPLY`] into `self.reply` again, a few characters at a time,
    /// as a model would.
    pub(crate) fn simulate_reply(&mut self, cx: &mut Context<Self>) {
        if self.replying {
            return;
        }
        self.replying = true;
        self.reply.update(cx, |reply, cx| reply.clear(cx));
        cx.spawn(async move |this, cx| {
            let chars: Vec<char> = text(REPLY).chars().collect();
            for piece in chars.chunks(PIECE) {
                cx.background_executor().timer(EVERY).await;
                let piece: String = piece.iter().collect();
                let pushed = this.update(cx, |this, cx| {
                    this.reply.update(cx, |reply, cx| reply.push(&piece, cx));
                });
                if pushed.is_err() {
                    return;
                }
            }
            let _ = this.update(cx, |this, cx| {
                this.reply.update(cx, |reply, cx| reply.finish(cx));
                this.replying = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

/// The reply's state, empty until "Simulate a reply" writes it.
pub(crate) fn new_reply(cx: &mut App) -> Entity<MarkdownState> {
    cx.new(MarkdownState::new)
}
