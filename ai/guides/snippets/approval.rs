// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::chat::{ApprovalCard, ApprovalChoice};

/// A tool call that waits for the person's say before it runs.
pub struct Ask {
    id: u64,
    what: SharedString,
    answer: Option<ApprovalChoice>,
    /// Allowed for the rest of the conversation: not asked again.
    allowed_here: bool,
}

impl Ask {
    pub fn new(id: u64, what: SharedString) -> Self {
        Self {
            id,
            what,
            answer: None,
            allowed_here: false,
        }
    }

    fn answered(&mut self, choice: ApprovalChoice, cx: &mut Context<Self>) {
        self.answer = Some(choice);
        self.allowed_here = choice == ApprovalChoice::Conversation;
        // Run the tool, or tell the model it was not allowed.
        cx.notify();
    }
}

impl Render for Ask {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ApprovalCard::new(("ask", self.id), self.what.clone())
            .description("The text goes to the tool's own server, and is kept there.")
            // The app's record, so that the card stays answered when drawn again.
            .decided(self.answer)
            // The conversation waits for this: the keyboard goes to it.
            .focus_on_appear(true)
            .on_decide(cx.listener(|this, choice: &ApprovalChoice, _, cx| this.answered(*choice, cx)))
    }
}
