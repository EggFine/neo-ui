// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

use gpui_kit::*;
use neo_ui::chat::{ChatAvatar, ChatMessage, ChatRole, ToolCall, ToolCallStatus};
use neo_ui::markdown::MarkdownState;
use neo_ui::prelude::*;

/// One call the model made while it answered, as the app hears of it.
pub struct Call {
    pub id: u64,
    pub said: SharedString,
    pub arguments: SharedString,
    /// None while it runs; then whether it worked, and why not.
    pub ended: Option<Result<(), SharedString>>,
}

/// A reply, with what the model did with its tools on the way.
pub struct Answer {
    reply: Entity<MarkdownState>,
    calls: Vec<Call>,
    replying: bool,
}

impl Answer {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            reply: cx.new(MarkdownState::new),
            calls: Vec::new(),
            replying: true,
        }
    }

    /// The model asked for a tool: it shows as running.
    pub fn called(&mut self, call: Call, cx: &mut Context<Self>) {
        self.calls.push(call);
        cx.notify();
    }

    /// The tool came back: the call shows how it went.
    pub fn ended(&mut self, id: u64, result: Result<(), SharedString>, cx: &mut Context<Self>) {
        if let Some(call) = self.calls.iter_mut().find(|call| call.id == id) {
            call.ended = Some(result);
            cx.notify();
        }
    }
}

impl Render for Answer {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let calls = self.calls.iter().map(|call| {
            let status = match &call.ended {
                None => ToolCallStatus::Running,
                Some(Ok(())) => ToolCallStatus::Done,
                Some(Err(why)) => ToolCallStatus::failed(why.clone()),
            };
            ToolCall::new(("call", call.id), call.said.clone())
                .icon(IconName::FileSearch)
                .status(status)
                // Opens, under its words, to show what it was given.
                .details(call.arguments.clone())
        });
        ChatMessage::new("answer", ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name("Assistant")
            // Over the reply's words, in the order they were made.
            .tool_calls(calls)
            .reply(&self.reply)
            // Using its tools before its first words: being written all the same.
            .streaming(self.replying)
            .latest(true)
    }
}
