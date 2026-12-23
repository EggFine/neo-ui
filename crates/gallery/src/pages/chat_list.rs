// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A whole conversation in a chat list: a few hundred messages made up here,
//! older ones that load as the top comes near, a long reply streamed in and
//! a message that comes while the person reads further up.

use std::time::Duration;

use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::*;
use neo_look::radius_lg;
use neo_ui::chat::{ChatAvatar, ChatList, ChatListState, ChatMessage, ChatRole};
use neo_ui::icon::IconName;
use neo_ui::markdown::MarkdownState;
use neo_ui::{Button, EmptyState};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::sample_text::text;
use crate::say;

/// How many messages the conversation starts with, and how many older ones
/// each approach to the top loads, how many times.
const START: usize = 300;
const PAGE: usize = 40;
const PAGES: usize = 3;

/// The made-up conversation, one question and its answer at a time: short
/// and long, plain and Markdown, so that the messages differ in height. By
/// the keys of their words.
const TURNS: [(&str, &str); 6] = [
    (
        "sample_text.chat_list.slow_question",
        "sample_text.chat_list.slow_answer",
    ),
    (
        "sample_text.chat_list.shorter_question",
        "sample_text.chat_list.shorter_answer",
    ),
    (
        "sample_text.chat_list.virtual_question",
        "sample_text.chat_list.virtual_answer",
    ),
    (
        "sample_text.chat_list.hike_question",
        "sample_text.chat_list.hike_answer",
    ),
    (
        "sample_text.chat_list.ownership_question",
        "sample_text.chat_list.ownership_answer",
    ),
    (
        "sample_text.chat_list.thanks_question",
        "sample_text.chat_list.thanks_answer",
    ),
];

/// The long reply "Stream a long reply" writes, a few characters at a time.
const LONG: &str = "sample_text.chat_list.long_reply";

/// How many characters come at a time, and how often.
const PIECE: usize = 4;
const EVERY: Duration = Duration::from_millis(30);

/// One message of the made-up conversation.
pub(crate) struct Line {
    pub(crate) id: u64,
    pub(crate) role: ChatRole,
    pub(crate) text: SharedString,
    pub(crate) time: SharedString,
    /// Drawn from the log's reply, still being written or the last written.
    pub(crate) streamed: bool,
}

/// The made-up conversation the chat list page shows.
pub(crate) struct ChatLog {
    pub(crate) lines: Vec<Line>,
    pub(crate) reply: Entity<MarkdownState>,
    pub(crate) streaming: bool,
    /// How many pages of older messages are left to load.
    older: usize,
    made: u64,
}

impl ChatLog {
    /// The `n`th message of the made-up conversation, counted from its start.
    fn line(&mut self, n: usize) -> Line {
        self.made += 1;
        let asked = n.is_multiple_of(2);
        let turn = n / 2;
        let minutes = 9 * 60 + n / 4;
        Line {
            id: self.made,
            role: if asked {
                ChatRole::User
            } else {
                ChatRole::Assistant
            },
            text: {
                let (question, answer) = TURNS[turn % TURNS.len()];
                text(if asked { question } else { answer }).into()
            },
            time: format!("{}:{:02}", minutes / 60 % 24, minutes % 60).into(),
            streamed: false,
        }
    }
}

/// The made-up conversation and the list that shows it, from its end.
pub(crate) fn new_chat_log(cx: &mut App) -> (Entity<ChatLog>, Entity<ChatListState>) {
    let log = cx.new(|cx| {
        let mut log = ChatLog {
            lines: Vec::with_capacity(START + PAGE * PAGES),
            reply: cx.new(MarkdownState::new),
            streaming: false,
            older: PAGES,
            made: 0,
        };
        // The newest START of a conversation PAGE * PAGES longer.
        let first = PAGE * PAGES;
        for n in first..first + START {
            let line = log.line(n);
            log.lines.push(line);
        }
        log
    });
    let list = cx.new(|cx| ChatListState::new(START, cx));
    (log, list)
}

impl Gallery {
    pub(super) fn chat_list_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![Sample::new(
            "chat_list",
            include_str!("samples/chat_list.rs"),
            include!("samples/chat_list.rs"),
        )]
    }

    /// Loads a page of older messages above the oldest, while there are any.
    pub(crate) fn load_older_chat(&mut self, cx: &mut Context<Self>) {
        let loaded = self.chat_log.update(cx, |log, cx| {
            if log.older == 0 {
                return 0;
            }
            log.older -= 1;
            let first = PAGE * log.older;
            let older: Vec<Line> = (first..first + PAGE).map(|n| log.line(n)).collect();
            log.lines.splice(0..0, older);
            cx.notify();
            PAGE
        });
        if loaded > 0 {
            self.chat_list
                .update(cx, |list, cx| list.prepend(loaded, cx));
        }
    }

    /// Adds a question and a long reply to it at the end, and writes the
    /// reply a few characters at a time, as a model would.
    pub(crate) fn stream_chat_list_reply(&mut self, cx: &mut Context<Self>) {
        if self.chat_log.read(cx).streaming {
            return;
        }
        self.chat_log.update(cx, |log, cx| {
            // The reply written before stays as it was written.
            let written: SharedString = log.reply.read(cx).text().to_string().into();
            for line in log.lines.iter_mut().filter(|line| line.streamed) {
                line.streamed = false;
                line.text = written.clone();
            }
            log.reply.update(cx, |reply, cx| reply.clear(cx));
            let n = log.made as usize;
            let mut asked = log.line(n * 2);
            asked.text = say!("sample_text.chat_list.long_question").into();
            let mut reply = log.line(n * 2 + 1);
            reply.streamed = true;
            reply.text = SharedString::default();
            log.lines.push(asked);
            log.lines.push(reply);
            log.streaming = true;
            cx.notify();
        });
        self.chat_list.update(cx, |list, cx| list.push(2, cx));
        let log = self.chat_log.downgrade();
        cx.spawn(async move |_, cx| {
            let chars: Vec<char> = text(LONG).chars().collect();
            for piece in chars.chunks(PIECE) {
                let piece: String = piece.iter().collect();
                let pushed = log.update(cx, |log, cx| {
                    log.reply.update(cx, |reply, cx| reply.push(&piece, cx));
                });
                if pushed.is_err() {
                    return;
                }
                cx.background_executor().timer(EVERY).await;
            }
            let _ = log.update(cx, |log, cx| {
                log.reply.update(cx, |reply, cx| reply.finish(cx));
                log.streaming = false;
                cx.notify();
            });
        })
        .detach();
        cx.notify();
    }

    /// Adds a short message from the person at the end.
    pub(crate) fn add_chat_line(&mut self, cx: &mut Context<Self>) {
        self.chat_log.update(cx, |log, cx| {
            let n = log.made as usize;
            let mut line = log.line(n * 2);
            line.text = say!(
                "sample_text.chat_list.another",
                number = log.lines.len() + 1
            )
            .into();
            log.lines.push(line);
            cx.notify();
        });
        self.chat_list.update(cx, |list, cx| list.push(1, cx));
    }
}
