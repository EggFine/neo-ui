// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The prompt box: a short conversation over it, to which what is sent is
//! added and answered with a made-up reply that streams in, with commands
//! under `/` and people and files to mention under `@` (found a moment
//! later, as a server would); and a box whose attachments are in every state
//! an upload goes through.

use std::time::Duration;

use gpui_kit::component::{h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_ui::chat::{
    AttachmentStatus, ChatAvatar, ChatMessage, ChatRole, PromptAttachment, PromptInput,
    PromptInputEvent, PromptInputState, PromptSuggestion, PromptTrigger, RefusalReason,
    SuggestionQuery,
};
use neo_ui::icon::IconName;
use neo_ui::markdown::MarkdownState;
use neo_ui::{Button, DropdownMenu as _, MenuItem, Tag, Toast};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::say;

/// The reply every prompt gets, a few characters at a time.
const REPLY: &str = "sample_text.prompt_conversation.reply";

/// How long the model thinks before its first words, how many characters
/// come at a time after that, and how often.
const THINKING: Duration = Duration::from_millis(700);
const PIECE: usize = 3;
const EVERY: Duration = Duration::from_millis(40);

/// How long the made-up server takes to find who and what can be mentioned.
const FINDING: Duration = Duration::from_millis(450);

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
    /// The box with a choice of what goes with the prompt, and the choice.
    pub(crate) scoped: Entity<PromptInputState>,
    pub(crate) scope: usize,
    pub(crate) turns: Vec<Turn>,
    pub(crate) replying: bool,
    next: u64,
    writing: Option<Task<()>>,
}

impl PromptDemo {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> (Self, Vec<Subscription>) {
        let prompt = cx.new(|cx| {
            PromptInputState::new(window, cx)
                .placeholder(say!("sample_text.prompt_conversation.placeholder"))
                .trigger(PromptTrigger::commands('/').suggestions(commands()))
                .trigger(
                    PromptTrigger::mentions('@')
                        .asynchronous(true)
                        .accessibility_label(say!("sample_text.prompt_conversation.mentions")),
                )
                .long_paste_as_attachment(true)
                .max_attachments(5)
                .max_attachment_size(20 * 1024 * 1024)
        });
        let chips = cx.new(|cx| {
            let mut state = PromptInputState::new(window, cx)
                .placeholder(say!("sample_text.prompt_attachments.placeholder"))
                .clear_on_send(false);
            state.add_attachment(
                PromptAttachment::file(say!("sample_text.prompt_attachments.mockup"))
                    .with_size(2_400_000)
                    .with_status(AttachmentStatus::uploading(Some(0.4))),
                cx,
            );
            state.add_attachment(
                PromptAttachment::file(say!("sample_text.prompt_attachments.requirements"))
                    .with_size(860_000),
                cx,
            );
            state.add_attachment(
                PromptAttachment::file(say!("sample_text.prompt_attachments.sales"))
                    .with_size(12_000)
                    .with_status(AttachmentStatus::failed(Some(
                        say!("sample_text.prompt_attachments.offline").into(),
                    ))),
                cx,
            );
            state
        });
        let scoped = cx.new(|cx| {
            PromptInputState::new(window, cx)
                .placeholder(say!("sample_text.prompt_context.placeholder"))
                .clear_on_send(false)
        });
        let answer = cx.new(|cx| {
            let mut reply = MarkdownState::new(cx);
            reply.push(say!("sample_text.prompt_conversation.answer"), cx);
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
                    Toast::info(say!("sample_text.prompt_attachments.no_send")).show(window, cx)
                }
                _ => {}
            }),
        ];
        let demo = Self {
            prompt,
            chips,
            scoped,
            scope: 0,
            turns: vec![
                Turn::Asked {
                    id: 0,
                    text: say!("sample_text.prompt_conversation.question").into(),
                    files: vec![say!("sample_text.prompt_conversation.weekly").into()],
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
            PromptInputEvent::Command(command) if command.value == "clear" => {
                self.stop(cx);
                self.turns.clear();
                Toast::info(say!("sample_text.prompt_conversation.cleared")).show(window, cx);
                cx.notify();
            }
            PromptInputEvent::Suggest(asked) => find(prompt, asked.clone(), cx),
            PromptInputEvent::Added(attachment) => upload(prompt, attachment.id(), cx),
            PromptInputEvent::Retry(attachment) => upload(prompt, attachment.id(), cx),
            PromptInputEvent::Refused(refused) => {
                let why = refused
                    .iter()
                    .map(|refused| {
                        let reason = match refused.reason {
                            RefusalReason::TooMany => {
                                say!("sample_text.prompt_conversation.too_many")
                            }
                            RefusalReason::TooLarge => {
                                say!("sample_text.prompt_conversation.too_large")
                            }
                            _ => say!("sample_text.prompt_conversation.unsupported"),
                        };
                        say!(
                            "sample_text.prompt_conversation.refused",
                            file = refused.attachment.name(),
                            reason = reason
                        )
                    })
                    .collect::<Vec<_>>()
                    .join(&neo_i18n::common::list_separator());
                Toast::warning(say!("sample_text.prompt_conversation.not_added", why = why))
                    .show(window, cx);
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
            let chars: Vec<char> = crate::sample_text::text(REPLY).chars().collect();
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
                reply.push(say!("sample_text.prompt_conversation.stopped"), cx);
                reply.finish(cx);
            });
        }
        self.replying = false;
        cx.notify();
    }
}

/// The commands under `/`: two that write their text, one that runs.
fn commands() -> Vec<PromptSuggestion> {
    vec![
        PromptSuggestion::new(
            "summarise",
            say!("sample_text.prompt_conversation.summarize"),
        )
        .description(say!("sample_text.prompt_conversation.summarize_note"))
        .icon(IconName::Sparkles)
        .search_aliases(["zongjie", "zj", "summarise"]),
        PromptSuggestion::new(
            "translate",
            say!("sample_text.prompt_conversation.translate"),
        )
        .description(say!("sample_text.prompt_conversation.translate_note"))
        .icon(IconName::Languages)
        .search_aliases(["fanyi", "fy", "translate"])
        .insert_text(say!("sample_text.prompt_conversation.translate_text")),
        PromptSuggestion::new("clear", say!("sample_text.prompt_conversation.clear"))
            .description(say!("sample_text.prompt_conversation.clear_note"))
            .icon(IconName::Eraser)
            .search_aliases(["qingkong", "qk", "clear"])
            .runs(true),
    ]
}

/// Who and what can be mentioned, as the made-up server keeps them.
fn mentionable() -> Vec<PromptSuggestion> {
    vec![
        PromptSuggestion::new(
            "user:zhangwei",
            say!("sample_text.prompt_conversation.person_zhang_wei"),
        )
        .description(say!("sample_text.prompt_conversation.product_manager"))
        .icon(IconName::User)
        .search_aliases(["zhangwei", "zw"]),
        PromptSuggestion::new(
            "user:lina",
            say!("sample_text.prompt_conversation.person_li_na"),
        )
        .description(say!("sample_text.prompt_conversation.design"))
        .icon(IconName::User)
        .search_aliases(["lina", "ln"]),
        PromptSuggestion::new(
            "user:wangfang",
            say!("sample_text.prompt_conversation.person_wang_fang"),
        )
        .description(say!("sample_text.prompt_conversation.back_end"))
        .icon(IconName::User)
        .search_aliases(["wangfang", "wf"]),
        PromptSuggestion::new("user:ada", "Ada Lovelace")
            .description(say!("sample_text.prompt_conversation.consultant"))
            .icon(IconName::User),
        PromptSuggestion::new(
            "file:weekly",
            say!("sample_text.prompt_conversation.weekly"),
        )
        .description(say!("sample_text.prompt_conversation.document"))
        .icon(IconName::FileText)
        .search_aliases(["zhoubao", "zb", "weekly"]),
        PromptSuggestion::new("file:sales", say!("sample_text.prompt_conversation.sales"))
            .description(say!("sample_text.prompt_conversation.spreadsheet"))
            .icon(IconName::FileSpreadsheet)
            .search_aliases(["xiaoshoushuju", "xssj", "sales"]),
    ]
}

/// Answers what `prompt` asked a moment later, as a server would: those of
/// [`mentionable`] that the query finds.
fn find(prompt: &Entity<PromptInputState>, asked: SuggestionQuery, cx: &mut App) {
    let prompt = prompt.downgrade();
    cx.spawn(async move |cx| {
        cx.background_executor().timer(FINDING).await;
        let found: Vec<PromptSuggestion> = mentionable()
            .into_iter()
            .filter(|item| item.matches(&asked.query))
            .collect();
        // Not shown if something else is typed by now.
        prompt
            .update(cx, |prompt, cx| {
                prompt.set_suggestions(asked.trigger, &asked.query, found, cx)
            })
            .ok();
    })
    .detach();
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
    pub(super) fn prompt_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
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
            Sample::new(
                "prompt_context",
                include_str!("samples/prompt_context.rs"),
                include!("samples/prompt_context.rs"),
            ),
        ]
    }
}
