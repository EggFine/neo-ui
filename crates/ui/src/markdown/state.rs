// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A Markdown text that is still being written, such as a reply that comes
//! in a few words at a time: [`MarkdownState`].

use std::time::Duration;

use gpui_kit::base::Easing;
use gpui_kit::component::text::{TextViewMotion, TextViewState};
use gpui_kit::{AppContext as _, Context, Entity, Task};
use neo_look::{FAST, Motion, SLOW};

/// How long the words a reply adds take to come in.
const FADE: Duration = SLOW;

/// How long after [`MarkdownState::finish`] the fade is put away: the time
/// the last words take to come in, and a moment more.
pub(super) const SETTLE: Duration = SLOW.saturating_add(FAST);

/// A Markdown text that grows as it is written, such as a reply that comes
/// in a few words at a time.
///
/// [`Markdown::stream`](super::Markdown::stream) draws it, and
/// [`push`](Self::push) adds to it as each piece comes, as often as they
/// come. What is pushed waits until the window next draws, and goes to the
/// page in one piece then, so a reply that comes at hundreds of pieces a
/// second is read once a frame, not once a piece. A code block, a list or a
/// table that is not finished yet shows as one all the same. The words come
/// in with a short fade, unless the look asks for less motion.
///
/// ```ignore
/// let reply = cx.new(MarkdownState::new);
/// reply.update(cx, |reply, cx| reply.push("Here is ", cx));
/// reply.update(cx, |reply, cx| reply.push("the **plan**.", cx));
/// reply.update(cx, |reply, cx| reply.finish(cx));
/// // In the view's render:
/// Markdown::stream(&self.reply)
/// ```
pub struct MarkdownState {
    /// The kit's state, which parses and draws what it has been handed.
    view: Entity<TextViewState>,
    /// Everything pushed since it was made or cleared.
    text: String,
    /// How much of `text` the kit has been handed.
    handed: usize,
    streaming: bool,
    /// Whether a frame has drawn the kit's state, so it has neo-ui's parser
    /// options (no raw HTML) before it is handed any text.
    drawn: bool,
    /// Whether the kit is fading in what it is handed.
    fading: bool,
    /// Puts the fade away once the last words are in, after `finish`.
    settle: Option<Task<()>>,
    /// How many times the kit was handed text, for the tests.
    #[cfg(test)]
    appends: usize,
}

impl MarkdownState {
    /// An empty text, not being written yet.
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            view: cx.new(|cx| TextViewState::markdown("", cx)),
            text: String::new(),
            handed: 0,
            streaming: false,
            drawn: false,
            fading: false,
            settle: None,
            #[cfg(test)]
            appends: 0,
        }
    }

    /// Adds `piece` to the end, as it came: it may stop in the middle of a
    /// word, a line or a code block. A text that was finished is being
    /// written again.
    pub fn push(&mut self, piece: &str, cx: &mut Context<Self>) {
        if piece.is_empty() {
            return;
        }
        self.text.push_str(piece);
        self.streaming = true;
        self.settle = None;
        cx.notify();
    }

    /// Says that the text is complete. What is still waiting goes to the
    /// page when the window next draws, and nothing comes in with a fade
    /// after that.
    pub fn finish(&mut self, cx: &mut Context<Self>) {
        if !self.streaming {
            return;
        }
        self.streaming = false;
        if self.fading {
            // The last words still come in as the others did.
            self.settle = Some(cx.spawn(async move |this, cx| {
                cx.background_executor().timer(SETTLE).await;
                let _ = this.update(cx, |this, cx| {
                    this.settle = None;
                    this.fade(false, cx);
                });
            }));
        }
        cx.notify();
    }

    /// Empties it, for a text that starts again: a reply asked for again.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        self.text.clear();
        self.handed = 0;
        self.streaming = false;
        self.settle = None;
        self.fade(false, cx);
        self.view.update(cx, |view, cx| view.set_text("", cx));
        cx.notify();
    }

    /// Everything pushed so far, the part not drawn yet too.
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether it is being written: pushed to and not finished.
    pub fn is_streaming(&self) -> bool {
        self.streaming
    }

    /// The kit's state, for the element that draws it.
    pub(super) fn view(&self) -> &Entity<TextViewState> {
        &self.view
    }

    /// Hands the kit what was pushed since the last frame, in one piece; a
    /// frame calls it once as it draws. Says whether text is still waiting
    /// for another frame: the first frame only gives the kit its options.
    pub(super) fn flush(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.drawn {
            self.drawn = true;
            return self.handed < self.text.len();
        }
        if self.handed == self.text.len() {
            return false;
        }
        // A text being written fades in, and so does the last of it after
        // `finish`, until the fade is put away.
        let wanted =
            (self.streaming || self.settle.is_some()) && neo_look::motion(cx) == Motion::Full;
        self.fade(wanted, cx);
        let from = std::mem::replace(&mut self.handed, self.text.len());
        let piece = &self.text[from..];
        self.view.update(cx, |view, cx| view.push_str(piece, cx));
        #[cfg(test)]
        {
            self.appends += 1;
        }
        false
    }

    /// Turns the fade the kit plays on what it is handed on or off.
    fn fade(&mut self, on: bool, cx: &mut Context<Self>) {
        if self.fading == on {
            return;
        }
        self.fading = on;
        let motion = if on {
            TextViewMotion::default()
                .with_stream_fade(FADE)
                .with_stream_fade_easing(Easing::EaseOut)
        } else {
            TextViewMotion::default()
        };
        self.view.update(cx, |view, _| view.set_motion(motion));
    }

    /// How many times the kit was handed text.
    #[cfg(test)]
    pub(super) fn appends(&self) -> usize {
        self.appends
    }

    /// Whether the kit fades in what it is handed now.
    #[cfg(test)]
    pub(super) fn fades(&self) -> bool {
        self.fading
    }
}
