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
use crate::say;

/// How many messages the conversation starts with, and how many older ones
/// each approach to the top loads, how many times.
const START: usize = 300;
const PAGE: usize = 40;
const PAGES: usize = 3;

/// The made-up conversation, one question and its answer at a time: short
/// and long, plain and Markdown, so that the messages differ in height.
const TURNS: [(&str, &str); 6] = [
    (
        "这个函数为什么会越跑越慢？",
        "因为每次调用都把整份数据复制了一遍。改成传引用，或者只复制要改的那部分，就不会越来越慢了。",
    ),
    (
        "能帮我把这段话改得简短一点吗？",
        "可以，把那段话发过来就行。",
    ),
    (
        "列表虚拟化是什么意思？",
        "虚拟化就是只画看得见的那几行：\n\n1. 列表知道一共有多少行；\n2. 滚动时只为视野里的行建元素；\n3. 看不见的行只记一个高度。\n\n所以几千条消息也和几十条一样流畅。",
    ),
    (
        "周末去爬山，带什么好？",
        "**带上这些：**\n\n- 水和一点吃的\n- 一件外套，山顶风大\n- 充好电的手机\n\n出发前看一眼天气。",
    ),
    (
        "给我讲讲 Rust 的所有权。",
        "所有权说的是：每个值有且只有一个主人，主人离开作用域，值就被释放。\n\n```rust\nlet a = String::from(\"你好\");\nlet b = a; // a 把值交给了 b\n```\n\n借用（`&a`）可以让别人用，但不拿走。",
    ),
    ("好的，谢谢！", "不客气，有问题随时再问。"),
];

/// The long reply "Stream a long reply" writes, a few characters at a time.
const LONG: &str = "好，下面一步一步来。\n\n## 第一步：量一量\n\n先别急着改代码，用计时器量出最慢的那一段，免得改错地方。\n\n## 第二步：找重复\n\n看看循环里有没有每次都重新算一遍、其实结果不变的东西，把它挪到循环外面。\n\n## 第三步：少复制\n\n大块数据传引用，不要每次都复制一份：\n\n```rust\nfn total(rows: &[Row]) -> u64 {\n    rows.iter().map(|row| row.amount).sum()\n}\n```\n\n## 第四步：再量一次\n\n改完再计时，和第一步的数字比一比。快了，就收工；没快，回到第一步换个地方找。\n\n这样一般能找到问题出在哪儿。往上翻一翻再点上面的按钮，可以看到列表不会跟着跳。";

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
                if asked { question } else { answer }.into()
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
            asked.text = "能一步一步讲讲怎么找出程序慢在哪儿吗？".into();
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
            let chars: Vec<char> = LONG.chars().collect();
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
            line.text = format!("又来了一条消息（第 {} 条）", log.lines.len() + 1).into();
            log.lines.push(line);
            cx.notify();
        });
        self.chat_list.update(cx, |list, cx| list.push(1, cx));
    }
}
