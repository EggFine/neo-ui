// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Chat messages: a short conversation, and a reply that comes in a few
//! words at a time.

use std::time::Duration;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::*;
use neo_ui::chat::{
    ApprovalCard, ApprovalChoice, ChatAction, ChatAvatar, ChatMessage, ChatRole, ToolCall,
    ToolCallStatus,
};
use neo_ui::icon::IconName;
use neo_ui::markdown::MarkdownState;
use neo_ui::{Button, Toast};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::say;

/// What the reply says before "Simulate a reply" is pressed.
const WAITING: &str = "点上面的按钮，看一条回复一边生成一边显示。";

/// The reply "Simulate a reply" writes, a few characters at a time.
const REPLY: &str = "可以，把回复交给 `ChatMessage::reply`：

1. 写的时候，消息下面显示**正在回复**，复制和重试先藏起来；
2. 写完了，读屏软件会听到一句“助手已回复完毕”，只说一次。

```rust
ChatMessage::new(\"reply\", ChatRole::Assistant)
    .reply(&self.reply)
    .latest(true)
```
";

/// How long the model thinks before its first words, and how many
/// characters come at a time after that, and how often.
const THINKING: Duration = Duration::from_millis(900);
const PIECE: usize = 3;
/// How long the made-up edit of the tool calls' sample takes.
const TOOL_TAKES: Duration = Duration::from_millis(1600);
const EVERY: Duration = Duration::from_millis(40);

impl Gallery {
    pub(super) fn chat_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![
            Sample::new(
                "chat_conversation",
                include_str!("samples/chat_conversation.rs"),
                include!("samples/chat_conversation.rs"),
            ),
            Sample::new(
                "chat_stream",
                include_str!("samples/chat_stream.rs"),
                include!("samples/chat_stream.rs"),
            ),
            Sample::new(
                "chat_actions",
                include_str!("samples/chat_actions.rs"),
                include!("samples/chat_actions.rs"),
            ),
            Sample::new(
                "chat_tool_calls",
                include_str!("samples/chat_tool_calls.rs"),
                include!("samples/chat_tool_calls.rs"),
            ),
            Sample::new(
                "chat_approval",
                include_str!("samples/chat_approval.rs"),
                include!("samples/chat_approval.rs"),
            ),
        ]
    }

    /// Runs the made-up edit of the tool calls' sample again: under way for
    /// a moment, then done.
    pub(crate) fn run_tool_demo(&mut self, cx: &mut Context<Self>) {
        if self.tool_running {
            return;
        }
        self.tool_running = true;
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(TOOL_TAKES).await;
            let _ = this.update(cx, |this, cx| {
                this.tool_running = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Writes [`REPLY`] into `self.chat_reply` again, after a moment's
    /// thought, a few characters at a time, as a model would.
    pub(crate) fn stream_chat_reply(&mut self, cx: &mut Context<Self>) {
        if self.chat_replying {
            return;
        }
        self.chat_replying = true;
        self.chat_reply.update(cx, |reply, cx| reply.clear(cx));
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(THINKING).await;
            let chars: Vec<char> = REPLY.chars().collect();
            for piece in chars.chunks(PIECE) {
                let piece: String = piece.iter().collect();
                let pushed = this.update(cx, |this, cx| {
                    this.chat_reply
                        .update(cx, |reply, cx| reply.push(&piece, cx));
                });
                if pushed.is_err() {
                    return;
                }
                cx.background_executor().timer(EVERY).await;
            }
            let _ = this.update(cx, |this, cx| {
                this.chat_reply.update(cx, |reply, cx| reply.finish(cx));
                this.chat_replying = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }
}

/// The streamed reply's state, saying what to press until it is pressed.
pub(crate) fn new_reply(cx: &mut App) -> Entity<MarkdownState> {
    cx.new(|cx| {
        let mut reply = MarkdownState::new(cx);
        reply.push(WAITING, cx);
        reply.finish(cx);
        reply
    })
}
