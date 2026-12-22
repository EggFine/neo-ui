// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A conversation with an AI, a message at a time: [`ChatMessage`] draws
//! one, from the person ([`ChatRole::User`]), the AI
//! ([`ChatRole::Assistant`]), the app ([`ChatRole::System`]) or a reply
//! that failed ([`ChatRole::Error`]), with who said it ([`ChatAvatar`], a
//! name, a time) and what can be done with it (copy, retry, edit).
//!
//! A reply is a [`Markdown`](crate::markdown::Markdown), and one still
//! coming in a [`MarkdownState`](crate::markdown::MarkdownState) given to
//! [`ChatMessage::reply`]: it says it is being written while it is, and a
//! screen reader is told once that it is done.
//!
//! The person writes to the AI in a [`PromptInput`], drawn from a
//! [`PromptInputState`] the app keeps: Enter sends ([`PromptInputEvent::Send`]),
//! the send button turns into a stop button while a reply is written, and
//! files pasted, dropped or chosen go with the words as
//! [`PromptAttachment`]s, each drawn as a chip above them.
//!
//! ```ignore
//! use neo_ui::chat::{ChatAvatar, ChatMessage, ChatRole};
//!
//! v_flex()
//!     .child(
//!         ChatMessage::new("q-1", ChatRole::User)
//!             .text("Can you sum up the release notes?")
//!             .time("9:41"),
//!     )
//!     .child(
//!         ChatMessage::new("a-1", ChatRole::Assistant)
//!             .avatar(ChatAvatar::icon(IconName::Bot))
//!             .name("Claude")
//!             .time("9:41")
//!             .reply(&self.reply)
//!             .copy_text(self.reply.read(cx).text().to_string())
//!             .on_retry(cx.listener(|this, _, _, cx| this.ask_again(cx)))
//!             .latest(true),
//!     )
//! ```
//!
//! ```ignore
//! use neo_ui::chat::{PromptInput, PromptInputEvent, PromptInputState};
//!
//! // Made once, with the view.
//! let prompt = cx.new(|cx| PromptInputState::new(window, cx).placeholder("Ask anything"));
//! cx.subscribe_in(&prompt, window, |this, _, event, _, cx| match event {
//!     PromptInputEvent::Send(sent) => this.ask(sent.clone(), cx),
//!     PromptInputEvent::Stop => this.stop_reply(cx),
//!     _ => {}
//! })
//! .detach();
//!
//! // Drawn every frame, under the conversation.
//! PromptInput::new(&self.prompt)
//!     .running(self.replying)
//!     .attach_button(true)
//! ```

mod attachment;
mod message;
mod prompt;
#[cfg(test)]
#[path = "tests/prompt.rs"]
mod prompt_tests;
mod said;
#[cfg(test)]
mod tests;

pub use attachment::{
    AttachmentContent, AttachmentId, AttachmentKind, AttachmentOrigin, AttachmentStatus,
    PromptAttachment, RefusalReason, RefusedAttachment,
};
pub use message::{ChatAvatar, ChatMessage, ChatRole};
pub use prompt::{
    LONG_PASTE_CHARS, PromptInput, PromptInputEvent, PromptInputState, PromptSubmission, StopReply,
};
