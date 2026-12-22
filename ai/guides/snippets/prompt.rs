// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::Toast;
use neo_ui::chat::{PromptInput, PromptInputEvent, PromptInputState, PromptSubmission};
use neo_ui::prelude::*;

/// The box at the foot of a conversation, and whether a reply is coming.
pub struct Composer {
    prompt: Entity<PromptInputState>,
    replying: bool,
    _events: Subscription,
}

impl Composer {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prompt = cx.new(|cx| {
            PromptInputState::new(window, cx)
                .placeholder("Ask anything")
                .accept_extensions(["png", "jpg", "pdf", "txt", "md"])
                .max_attachments(10)
        });
        let events = cx.subscribe_in(&prompt, window, |this, _, event, window, cx| match event {
            PromptInputEvent::Send(sent) => this.ask(sent.clone(), cx),
            PromptInputEvent::Stop => this.stop(cx),
            PromptInputEvent::Refused(refused) => {
                let names: Vec<String> = refused
                    .iter()
                    .map(|refused| refused.attachment.name().to_string())
                    .collect();
                Toast::warning(format!("Not attached: {}", names.join(", "))).show(window, cx);
            }
            _ => {}
        });
        Self {
            prompt,
            replying: false,
            _events: events,
        }
    }

    /// What was sent: the box is empty again by now.
    fn ask(&mut self, sent: PromptSubmission, cx: &mut Context<Self>) {
        // Send `sent.text` and `sent.attachments` to the model here, and set
        // `replying` back to false when its reply is done.
        let _ = sent;
        self.replying = true;
        cx.notify();
    }

    /// The model would not take it: the words and files go back in the box.
    pub fn failed(&mut self, sent: PromptSubmission, window: &mut Window, cx: &mut Context<Self>) {
        self.replying = false;
        self.prompt
            .update(cx, |prompt, cx| prompt.restore(sent, window, cx));
        cx.notify();
    }

    /// The stop button or Escape: stop the model's reply here.
    fn stop(&mut self, cx: &mut Context<Self>) {
        self.replying = false;
        cx.notify();
    }
}

impl Render for Composer {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        PromptInput::new(&self.prompt)
            .accessibility_label("Message the assistant")
            // The send button is a stop button while a reply comes.
            .running(self.replying)
            .attach_button(true)
            .tool(Button::new("model").ghost().small().label("Fast model").caret())
    }
}
