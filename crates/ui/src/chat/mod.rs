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
//! A whole conversation is a [`ChatList`]: it scrolls, builds only the
//! messages in view of the many a [`ChatListState`] counts, follows the
//! newest as it comes, and has a button back to it when the person reads
//! further up.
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

mod list;
mod message;
mod said;
#[cfg(test)]
mod tests;

pub use list::{ChatList, ChatListState};
pub use message::{ChatAvatar, ChatMessage, ChatRole};
