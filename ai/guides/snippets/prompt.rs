// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::Toast;
use neo_ui::chat::{
    PromptInput, PromptInputEvent, PromptInputState, PromptSubmission, PromptSuggestion,
    PromptTrigger, SuggestionQuery,
};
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
                // `/` at the start: the app's commands, filtered as typed.
                .trigger(PromptTrigger::commands('/').suggestions([
                    PromptSuggestion::new("summarise", "summarise")
                        .description("Sum up the conversation"),
                    PromptSuggestion::new("clear", "clear")
                        .description("Start again")
                        .runs(true),
                ]))
                // `@`: people, which the app looks up as the query changes.
                .trigger(PromptTrigger::mentions('@').asynchronous(true))
        });
        let heard = cx.subscribe_in(&prompt, window, Self::heard);
        Self {
            prompt,
            replying: false,
            _events: heard,
        }
    }

    /// What the box said.
    fn heard(
        &mut self,
        prompt: &Entity<PromptInputState>,
        event: &PromptInputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            PromptInputEvent::Send(sent) => self.ask(sent.clone(), cx),
            PromptInputEvent::Stop => self.stop(cx),
            PromptInputEvent::Command(command) if command.value == "clear" => self.clear(cx),
            PromptInputEvent::Suggest(asked) => Self::find_people(prompt, asked, cx),
            PromptInputEvent::Refused(refused) => {
                let names: Vec<String> = refused
                    .iter()
                    .map(|refused| refused.attachment.name().to_string())
                    .collect();
                Toast::warning(format!("Not attached: {}", names.join(", "))).show(window, cx);
            }
            _ => {}
        }
    }

    /// The people whose name or alias holds what was typed after `@`: from
    /// the app's directory, which may answer later; an answer for a query no
    /// longer typed is not shown.
    fn find_people(prompt: &Entity<PromptInputState>, asked: &SuggestionQuery, cx: &mut App) {
        let people = [
            PromptSuggestion::new("u-1", "张伟").search_aliases(["zhangwei", "zw"]),
            PromptSuggestion::new("u-2", "Ada Lovelace").description("Engineer"),
        ];
        let found: Vec<PromptSuggestion> = people
            .into_iter()
            .filter(|person| person.matches(&asked.query))
            .collect();
        prompt.update(cx, |prompt, cx| {
            prompt.set_suggestions(asked.trigger, &asked.query, found, cx);
        });
    }

    /// `/clear`: the conversation starts again.
    fn clear(&mut self, cx: &mut Context<Self>) {
        self.replying = false;
        cx.notify();
    }

    /// What was sent: the box is empty again by now.
    fn ask(&mut self, sent: PromptSubmission, cx: &mut Context<Self>) {
        // Send `sent.text`, `sent.attachments` and who `sent.mentions` names
        // to the model here, and set `replying` back to false when its reply
        // is done.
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
            // What goes with the prompt, at the top of the box.
            .context(
                Button::new("scope")
                    .ghost()
                    .small()
                    .icon(IconName::FileText)
                    .label("Whole document")
                    .caret()
                    .accessibility_label("Send: whole document"),
            )
            .attach_button(true)
            .tool(Button::new("model").ghost().small().label("Fast model").caret())
    }
}
