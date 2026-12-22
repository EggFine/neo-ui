// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The prompt box: a short conversation over it, to which what is sent is
//! added and answered with a made-up reply that streams in; and a box whose
//! attachments are in every state an upload goes through.

use std::time::Duration;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_ui::chat::{
    AttachmentStatus, ChatAvatar, ChatMessage, ChatRole, PromptAttachment, PromptInput,
    PromptInputEvent, PromptInputState, RefusalReason,
};
use neo_ui::icon::IconName;
use neo_ui::markdown::MarkdownState;
use neo_ui::{Button, Tag, Toast};

use crate::gallery::Gallery;
use crate::sample::Sample;

/// The reply every prompt gets, a few characters at a time.
const REPLY: &str = "收到。这是一个演示回复，会一点一点地写出来：

- 写的时候，发送按钮变成**停止**，按它或者按 Esc 就停下；
- 写完了，按钮变回发送。

附件先“上传”一会儿，进度走完才能发送。";

/// How long the model thinks before its first words, how many characters
/// come at a time after that, and how often.
const THINKING: Duration = Duration::from_millis(700);
const PIECE: usize = 3;
const EVERY: Duration = Duration::from_millis(40);

/// How long a made-up upload takes, in steps.
const UPLOAD_STEP: Duration = Duration::from_millis(120);
const UPLOAD_STEPS: u32 = 10;

/// One turn of the conversation.
pub(crate) enum Turn {
    /// What the person sent.
    Asked {
        id: u64,
        text: SharedString,
        files: Vec<SharedString>,
    },
    /// The reply to it, as it comes.
    Answered {
        id: u64,
        reply: Entity<MarkdownState>,
    },
}

/// What the page keeps: the two boxes and the conversation over the first.
pub(crate) struct PromptDemo {
    pub(crate) prompt: Entity<PromptInputState>,
    pub(crate) chips: Entity<PromptInputState>,
    pub(crate) turns: Vec<Turn>,
    pub(crate) replying: bool,
    next: u64,
    writing: Option<Task<()>>,
}

impl PromptDemo {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> (Self, Vec<Subscription>) {
        let prompt = cx.new(|cx| {
            PromptInputState::new(window, cx)
                .placeholder("给助手发消息，Enter 发送，Shift+Enter 换行")
                .long_paste_as_attachment(true)
                .max_attachments(5)
                .max_attachment_size(20 * 1024 * 1024)
        });
        let chips = cx.new(|cx| {
            let mut state = PromptInputState::new(window, cx)
                .placeholder("看看附件的几种状态")
                .clear_on_send(false);
            state.add_attachment(
                PromptAttachment::file("设计稿.png")
                    .with_size(2_400_000)
                    .with_status(AttachmentStatus::uploading(Some(0.4))),
                cx,
            );
            state.add_attachment(
                PromptAttachment::file("需求说明.pdf").with_size(860_000),
                cx,
            );
            state.add_attachment(
                PromptAttachment::file("销售数据.csv")
                    .with_size(12_000)
                    .with_status(AttachmentStatus::failed(Some("网络断开了".into()))),
                cx,
            );
            state
        });
        let answer = cx.new(|cx| {
            let mut reply = MarkdownState::new(cx);
            reply.push(
                "写得挺清楚。两点建议：把**本周完成**放在最前面，风险那一节给每条写上负责人。",
                cx,
            );
            reply.finish(cx);
            reply
        });
        let subscriptions = vec![
            cx.subscribe_in(&prompt, window, |this, prompt, event, window, cx| {
                this.prompt_demo.heard(prompt, event, window, cx);
            }),
            cx.subscribe_in(&chips, window, |_, chips, event, window, cx| match event {
                PromptInputEvent::Retry(attachment) => upload(chips, attachment.id(), cx),
                PromptInputEvent::Send(_) => {
                    Toast::info("这个框只演示附件，不发送").show(window, cx)
                }
                _ => {}
            }),
        ];
        let demo = Self {
            prompt,
            chips,
            turns: vec![
                Turn::Asked {
                    id: 0,
                    text: "能帮我看看这份周报写得清楚吗？".into(),
                    files: vec!["周报.docx".into()],
                },
                Turn::Answered {
                    id: 1,
                    reply: answer,
                },
            ],
            replying: false,
            next: 2,
            writing: None,
        };
        (demo, subscriptions)
    }

    /// What the first box said.
    fn heard(
        &mut self,
        prompt: &Entity<PromptInputState>,
        event: &PromptInputEvent,
        window: &mut Window,
        cx: &mut Context<Gallery>,
    ) {
        match event {
            PromptInputEvent::Send(sent) => {
                self.ask(sent.text.clone(), sent.attachments.clone(), cx)
            }
            PromptInputEvent::Stop => self.stop(cx),
            PromptInputEvent::Added(attachment) => upload(prompt, attachment.id(), cx),
            PromptInputEvent::Retry(attachment) => upload(prompt, attachment.id(), cx),
            PromptInputEvent::Refused(refused) => {
                let why = refused
                    .iter()
                    .map(|refused| {
                        let reason = match refused.reason {
                            RefusalReason::TooMany => "最多 5 个",
                            RefusalReason::TooLarge => "超过 20 MB",
                            _ => "不支持这种文件",
                        };
                        format!("{}（{reason}）", refused.attachment.name())
                    })
                    .collect::<Vec<_>>()
                    .join("、");
                Toast::warning(format!("没有添加：{why}")).show(window, cx);
            }
            _ => {}
        }
    }

    /// Adds what was sent to the conversation, and a reply that streams in.
    fn ask(&mut self, text: SharedString, files: Vec<PromptAttachment>, cx: &mut Context<Gallery>) {
        let reply = cx.new(MarkdownState::new);
        let id = self.next;
        self.next += 2;
        self.turns.push(Turn::Asked {
            id,
            text,
            files: files.iter().map(|file| file.name().clone()).collect(),
        });
        self.turns.push(Turn::Answered {
            id: id + 1,
            reply: reply.clone(),
        });
        self.replying = true;
        self.writing = Some(cx.spawn(async move |this, cx| {
            cx.background_executor().timer(THINKING).await;
            let chars: Vec<char> = REPLY.chars().collect();
            for piece in chars.chunks(PIECE) {
                let piece: String = piece.iter().collect();
                let pushed = this.update(cx, |_, cx| {
                    reply.update(cx, |reply, cx| reply.push(&piece, cx));
                });
                if pushed.is_err() {
                    return;
                }
                cx.background_executor().timer(EVERY).await;
            }
            let _ = this.update(cx, |this, cx| {
                reply.update(cx, |reply, cx| reply.finish(cx));
                this.prompt_demo.replying = false;
                this.prompt_demo.writing = None;
                cx.notify();
            });
        }));
        cx.notify();
    }

    /// Stops the reply being written where it is.
    fn stop(&mut self, cx: &mut Context<Gallery>) {
        self.writing = None;
        if let Some(Turn::Answered { reply, .. }) = self.turns.last() {
            reply.update(cx, |reply, cx| {
                reply.push("\n\n*（已停止）*", cx);
                reply.finish(cx);
            });
        }
        self.replying = false;
        cx.notify();
    }
}

/// Makes the attachment `id` of `prompt` go up, in steps, and then be ready.
fn upload(prompt: &Entity<PromptInputState>, id: neo_ui::chat::AttachmentId, cx: &mut App) {
    let prompt = prompt.downgrade();
    cx.spawn(async move |cx| {
        for step in 0..=UPLOAD_STEPS {
            let status = if step == UPLOAD_STEPS {
                AttachmentStatus::Ready
            } else {
                AttachmentStatus::uploading(Some(step as f32 / UPLOAD_STEPS as f32))
            };
            let known = prompt.update(cx, |prompt, cx| {
                prompt.set_attachment_status(id, status, cx)
            });
            if !matches!(known, Ok(true)) {
                return;
            }
            cx.background_executor().timer(UPLOAD_STEP).await;
        }
    })
    .detach();
}

impl Gallery {
    pub(super) fn prompt_samples(&mut self) -> Vec<Sample> {
        vec![
            Sample::new(
                "prompt_conversation",
                include_str!("samples/prompt_conversation.rs"),
                include!("samples/prompt_conversation.rs"),
            ),
            Sample::new(
                "prompt_attachments",
                include_str!("samples/prompt_attachments.rs"),
                include!("samples/prompt_attachments.rs"),
            ),
        ]
    }
}
