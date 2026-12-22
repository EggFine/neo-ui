// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::chat::{ChatList, ChatListState, ChatMessage, ChatRole};
use neo_ui::prelude::*;

/// One message: a key of its own, who said it and what.
#[derive(Clone)]
pub struct Message {
    pub key: u64,
    pub role: ChatRole,
    pub text: SharedString,
}

/// The messages, in an entity of their own, which each row reads.
pub struct Messages(pub Vec<Message>);

/// A whole conversation, scrolled, however long it gets.
pub struct Conversation {
    messages: Entity<Messages>,
    list: Entity<ChatListState>,
}

impl Conversation {
    pub fn new(history: Vec<Message>, cx: &mut Context<Self>) -> Self {
        let count = history.len();
        Self {
            messages: cx.new(|_| Messages(history)),
            list: cx.new(|cx| ChatListState::new(count, cx)),
        }
    }

    /// A message comes at the end, the person's words or a reply: the list
    /// is told how many.
    pub fn add(&mut self, message: Message, cx: &mut Context<Self>) {
        self.messages.update(cx, |messages, cx| {
            messages.0.push(message);
            cx.notify();
        });
        self.list.update(cx, |list, cx| list.push(1, cx));
    }

    /// Older messages, from the app's own store, go above the oldest: the
    /// message being read stays where it is.
    fn load_older(&mut self, cx: &mut Context<Self>) {
        let older: Vec<Message> = Vec::new();
        let count = older.len();
        self.messages.update(cx, |messages, cx| {
            messages.0.splice(0..0, older);
            cx.notify();
        });
        self.list.update(cx, |list, cx| list.prepend(count, cx));
    }
}

impl Render for Conversation {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let messages = self.messages.clone();
        let this = cx.weak_entity();
        div().size_full().child(
            ChatList::new("conversation", &self.list, move |ix, _, cx| {
                let message = &messages.read(cx).0[ix];
                // The message's id comes from its key, never its place.
                ChatMessage::new(("message", message.key), message.role).text(message.text.clone())
            })
            .empty(EmptyState::new("Ask anything"))
            .on_reach_top(move |_, cx| {
                let _ = this.update(cx, |this, cx| this.load_older(cx));
            }),
        )
    }
}
