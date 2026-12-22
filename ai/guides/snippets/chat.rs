// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::chat::{ChatAction, ChatAvatar, ChatMessage, ChatRole};
use neo_ui::markdown::MarkdownState;
use neo_ui::prelude::*;

/// A question and the AI's answer to it, as the answer comes in.
pub struct Conversation {
    question: SharedString,
    answer: Entity<MarkdownState>,
    /// What went wrong, when the answer did not come.
    failed: Option<SharedString>,
    /// Whether the answer's edits to the document can still be undone.
    can_undo: bool,
}

impl Conversation {
    pub fn new(question: SharedString, cx: &mut Context<Self>) -> Self {
        Self {
            question,
            answer: cx.new(MarkdownState::new),
            failed: None,
            can_undo: false,
        }
    }

    /// Asks again: the old answer goes, and the new one comes in its place.
    fn ask_again(&mut self, cx: &mut Context<Self>) {
        self.failed = None;
        self.answer.update(cx, |answer, cx| answer.clear(cx));
        // Send `self.question` to the model here, and `push` each piece of
        // its answer into `self.answer` as it comes, then `finish` it.
        cx.notify();
    }

    /// Undoes, in one step, what the answer changed in the document.
    fn undo_answer(&mut self, cx: &mut Context<Self>) {
        // Undo the answer's edits here.
        self.can_undo = false;
        cx.notify();
    }
}

impl Render for Conversation {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let answer = match &self.failed {
            // The answer did not come: what went wrong, with Retry.
            Some(error) => ChatMessage::new("answer", ChatRole::Error)
                .text(error.clone())
                .on_retry(cx.listener(|this, _, _, cx| this.ask_again(cx))),
            // The answer, as Markdown, being written while it comes in.
            None => ChatMessage::new("answer", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name("Assistant")
                .reply(&self.answer)
                .copy_text(self.answer.read(cx).text().to_string())
                .on_retry(cx.listener(|this, _, _, cx| this.ask_again(cx)))
                // The app's own action, after Copy and Retry.
                .action(
                    ChatAction::new("undo", IconName::Undo2, "Undo this change")
                        .show_label(true)
                        .disabled(!self.can_undo)
                        .on_click(cx.listener(|this, _, _, cx| this.undo_answer(cx))),
                )
                .latest(true),
        };
        v_flex()
            .w_full()
            .child(
                ChatMessage::new("question", ChatRole::User)
                    .text(self.question.clone())
                    .copy_text(self.question.clone()),
            )
            .child(answer)
    }
}
