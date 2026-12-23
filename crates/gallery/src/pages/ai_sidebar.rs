// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! An AI sidebar beside a document, as an office app draws one: a column a
//! few hundred pixels wide with the conversation over the prompt box. What
//! is sent is answered with a made-up reply that streams in.

use std::time::Duration;

use gpui_kit::component::{ActiveTheme as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, HEADING, card, radius_lg};
use neo_ui::chat::{
    ApprovalCard, ApprovalChoice, ChatAction, ChatAvatar, ChatList, ChatListState, ChatMessage,
    ChatRole, PromptInput, PromptInputEvent, PromptInputState, PromptSuggestion, PromptTrigger,
    ToolCall, ToolCallStatus,
};
use neo_ui::icon::IconName;
use neo_ui::markdown::MarkdownState;
use neo_ui::{Button, DropdownMenu as _, MenuItem, Toast};

use crate::gallery::Gallery;
use crate::sample::Sample;
use crate::sample_text::text;
use crate::say;

/// How wide the sidebar is.
pub(crate) const SIDEBAR: f32 = 340.;

/// The reply every prompt gets, a few characters at a time.
const REPLY: &str = "sample_text.ai_sidebar.reply";

/// The id of the first entry the person sends here: what came before is the
/// made-up history.
const FIRST_SENT: u64 = 7;

/// How long the model thinks before its first words, how many characters
/// come at a time after that, and how often.
const THINKING: Duration = Duration::from_millis(600);
const PIECE: usize = 3;
const EVERY: Duration = Duration::from_millis(40);

/// One entry of the sidebar's conversation.
pub(crate) enum Entry {
    /// What the person sent.
    Asked { id: u64, text: SharedString },
    /// A reply, written already or still coming in, with what the AI did
    /// with its tools on the way.
    Answered {
        id: u64,
        reply: Entity<MarkdownState>,
        tools: Vec<Tool>,
    },
    /// A reply that did not come.
    Failed { id: u64, text: SharedString },
    /// A question before the AI sends something out, and its answer.
    Approval {
        id: u64,
        what: SharedString,
        decided: Option<ApprovalChoice>,
    },
}

/// One thing the AI did with a tool while it answered.
pub(crate) struct Tool {
    pub(crate) title: &'static str,
    pub(crate) icon: IconName,
    pub(crate) status: ToolCallStatus,
    pub(crate) details: &'static str,
}

impl Tool {
    fn read(status: ToolCallStatus) -> Self {
        Self {
            title: say!("sample_text.ai_sidebar.read"),
            icon: IconName::FileSearch,
            status,
            details: say!("sample_text.ai_sidebar.read_details"),
        }
    }

    fn edit(status: ToolCallStatus) -> Self {
        Self {
            title: say!("sample_text.ai_sidebar.rewrote"),
            icon: IconName::FilePenLine,
            status,
            details: say!("sample_text.ai_sidebar.rewrote_details"),
        }
    }
}

/// The conversation the sidebar shows.
pub(crate) struct SidebarLog {
    pub(crate) entries: Vec<Entry>,
    pub(crate) replying: bool,
    /// Whether the AI only answers, and changes nothing in the document.
    pub(crate) answer_only: bool,
    /// How much of the document goes with a prompt: one of [`SCOPES`].
    pub(crate) scope: usize,
    next: u64,
    writing: Option<Task<()>>,
}

/// What the sidebar keeps: the conversation, its list and the box.
pub(crate) struct SidebarDemo {
    pub(crate) log: Entity<SidebarLog>,
    pub(crate) list: Entity<ChatListState>,
    pub(crate) prompt: Entity<PromptInputState>,
}

/// A reply that is complete, as Markdown.
fn written(text: &str, cx: &mut App) -> Entity<MarkdownState> {
    let text = text.to_string();
    cx.new(move |cx| {
        let mut reply = MarkdownState::new(cx);
        reply.push(&text, cx);
        reply.finish(cx);
        reply
    })
}

impl SidebarDemo {
    pub(crate) fn new(window: &mut Window, cx: &mut Context<Gallery>) -> (Self, Vec<Subscription>) {
        let first = written(say!("sample_text.ai_sidebar.summary"), cx);
        let second = written(say!("sample_text.ai_sidebar.shorter"), cx);
        let entries = vec![
            Entry::Asked {
                id: 0,
                text: say!("sample_text.ai_sidebar.ask_summary").into(),
            },
            Entry::Answered {
                id: 1,
                reply: first,
                tools: vec![Tool::read(ToolCallStatus::Done)],
            },
            Entry::Asked {
                id: 2,
                text: say!("sample_text.ai_sidebar.ask_translate").into(),
            },
            Entry::Failed {
                id: 3,
                text: say!("sample_text.ai_sidebar.failed").into(),
            },
            Entry::Asked {
                id: 4,
                text: say!("sample_text.ai_sidebar.ask_shorter").into(),
            },
            Entry::Answered {
                id: 5,
                reply: second,
                tools: Vec::new(),
            },
            Entry::Approval {
                id: 6,
                what: say!("sample_text.ai_sidebar.ask_link").into(),
                decided: None,
            },
        ];
        let count = entries.len();
        let log = cx.new(|_| SidebarLog {
            entries,
            replying: false,
            answer_only: false,
            scope: 0,
            next: count as u64,
            writing: None,
        });
        let list = cx.new(|cx| ChatListState::new(count, cx));
        let prompt = cx.new(|cx| {
            PromptInputState::new(window, cx)
                .placeholder(say!("sample_text.ai_sidebar.placeholder"))
                .trigger(
                    PromptTrigger::commands('/').suggestions([
                        PromptSuggestion::new(
                            "summarise",
                            say!("sample_text.ai_sidebar.summarize"),
                        )
                        .description(say!("sample_text.ai_sidebar.summarize_note"))
                        .icon(IconName::Sparkles),
                        PromptSuggestion::new("shorten", say!("sample_text.ai_sidebar.shorten"))
                            .description(say!("sample_text.ai_sidebar.shorten_note"))
                            .icon(IconName::Scissors),
                        PromptSuggestion::new(
                            "proofread",
                            say!("sample_text.ai_sidebar.proofread"),
                        )
                        .description(say!("sample_text.ai_sidebar.proofread_note"))
                        .icon(IconName::SpellCheck),
                    ]),
                )
        });
        let subscriptions = vec![cx.subscribe_in(
            &prompt,
            window,
            |this, _, event: &PromptInputEvent, _, cx| {
                let demo = (this.ai_sidebar.log.clone(), this.ai_sidebar.list.clone());
                match event {
                    PromptInputEvent::Send(sent) => ask(&demo.0, &demo.1, sent.text.clone(), cx),
                    PromptInputEvent::Stop => stop(&demo.0, cx),
                    _ => {}
                }
            },
        )];
        (Self { log, list, prompt }, subscriptions)
    }
}

/// Adds what was sent to the conversation, and a reply that streams in.
fn ask(log: &Entity<SidebarLog>, list: &Entity<ChatListState>, text: SharedString, cx: &mut App) {
    let reply = cx.new(MarkdownState::new);
    let writer = log.downgrade();
    let streamed = reply.clone();
    log.update(cx, |log, cx| {
        let id = log.next;
        log.next += 2;
        log.entries.push(Entry::Asked { id, text });
        log.entries.push(Entry::Answered {
            id: id + 1,
            reply: reply.clone(),
            tools: vec![Tool::read(ToolCallStatus::Running)],
        });
        log.replying = true;
        log.writing = Some(cx.spawn(async move |_, cx| {
            // It reads the section, then rewrites the paragraph, then says
            // what it did.
            cx.background_executor().timer(THINKING).await;
            let _ = writer.update(cx, |log, cx| {
                log.set_tools(|tools| {
                    tools[0].status = ToolCallStatus::Done;
                    tools.push(Tool::edit(ToolCallStatus::Running));
                });
                cx.notify();
            });
            cx.background_executor().timer(THINKING).await;
            let _ = writer.update(cx, |log, cx| {
                log.set_tools(|tools| tools[1].status = ToolCallStatus::Done);
                cx.notify();
            });
            let chars: Vec<char> = crate::sample_text::text(REPLY).chars().collect();
            for piece in chars.chunks(PIECE) {
                let piece: String = piece.iter().collect();
                let pushed = writer.update(cx, |_, cx| {
                    streamed.update(cx, |reply, cx| reply.push(&piece, cx));
                });
                if pushed.is_err() {
                    return;
                }
                cx.background_executor().timer(EVERY).await;
            }
            let _ = writer.update(cx, |log, cx| {
                streamed.update(cx, |reply, cx| reply.finish(cx));
                log.replying = false;
                log.writing = None;
                cx.notify();
            });
        }));
        cx.notify();
    });
    list.update(cx, |list, cx| list.push(2, cx));
}

impl SidebarLog {
    /// Changes the tool calls of the newest reply.
    fn set_tools(&mut self, change: impl FnOnce(&mut Vec<Tool>)) {
        if let Some(Entry::Answered { tools, .. }) = self.entries.last_mut() {
            change(tools);
        }
    }
}

/// Stops the reply being written where it is.
fn stop(log: &Entity<SidebarLog>, cx: &mut App) {
    log.update(cx, |log, cx| {
        log.writing = None;
        if let Some(Entry::Answered { reply, .. }) = log.entries.last() {
            reply.update(cx, |reply, cx| {
                reply.push(say!("sample_text.ai_sidebar.stopped"), cx);
                reply.finish(cx);
            });
        }
        log.replying = false;
        cx.notify();
    });
}

/// The document beside the sidebar: a few paragraphs on paper.
pub(crate) fn document(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let paragraph = |text: &'static str| div().text_size(BODY).child(text);
    v_flex()
        .flex_1()
        .min_w_0()
        .h_full()
        .p_6()
        .gap_3()
        .bg(card(cx))
        .text_color(theme.foreground)
        .child(
            div()
                .text_size(HEADING)
                .child(say!("sample_text.ai_sidebar.document_title")),
        )
        .child(
            div()
                .text_size(CAPTION)
                .text_color(theme.muted_foreground)
                .child(say!("sample_text.ai_sidebar.document_where")),
        )
        .child(paragraph(say!("sample_text.ai_sidebar.paragraph_1")))
        .child(paragraph(say!("sample_text.ai_sidebar.paragraph_2")))
        .child(paragraph(say!("sample_text.ai_sidebar.paragraph_3")))
}

impl Gallery {
    pub(super) fn ai_sidebar_samples(&mut self, cx: &mut Context<Self>) -> Vec<Sample> {
        vec![Sample::new(
            "ai_sidebar",
            include_str!("samples/ai_sidebar.rs"),
            include!("samples/ai_sidebar.rs"),
        )]
    }
}

/// Says what a button of the sidebar's header would do.
pub(crate) fn said(what: &'static str) -> impl Fn(&ClickEvent, &mut Window, &mut App) + 'static {
    move |_, window, cx| Toast::info(what).show(window, cx)
}

/// The sidebar's header: its title, and its buttons on the right.
pub(crate) fn header(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    h_flex()
        .w_full()
        .flex_none()
        .items_center()
        .gap_1()
        .px_3()
        .py_2()
        .border_b_1()
        .border_color(theme.border)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(BODY)
                .font_weight(FontWeight::SEMIBOLD)
                .child(say!("sample_text.ai_sidebar.title")),
        )
        .child(
            Button::new("ai-sidebar-new")
                .ghost()
                .small()
                .icon(IconName::SquarePen)
                .tooltip(say!("sample_text.ai_sidebar.new"))
                .accessibility_label(say!("sample_text.ai_sidebar.new"))
                .on_click(said(say!("sample_text.ai_sidebar.new_said"))),
        )
        .child(
            Button::new("ai-sidebar-close")
                .ghost()
                .small()
                .icon(IconName::PanelRightClose)
                .tooltip(say!("sample_text.ai_sidebar.close"))
                .accessibility_label(say!("sample_text.ai_sidebar.close"))
                .on_click(said(say!("sample_text.ai_sidebar.close_said"))),
        )
}

/// The sidebar's frame: the line between it and the document.
pub(crate) fn rounded(cx: &App) -> Div {
    div()
        .w_full()
        .h(rems(31.))
        .flex()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(cx.theme().border)
        .overflow_hidden()
}

/// One entry of `log` drawn as a message.
pub(crate) fn entry(handle: &Entity<SidebarLog>, ix: usize, cx: &App) -> AnyElement {
    let log = handle.read(cx);
    // The newest reply's actions are always in sight.
    let latest = log
        .entries
        .iter()
        .rposition(|entry| matches!(entry, Entry::Answered { .. }))
        == Some(ix);
    match &log.entries[ix] {
        Entry::Asked { id, text } => ChatMessage::new(("ai-sidebar", *id), ChatRole::User)
            .text(text.clone())
            .copy_text(text.clone())
            .into_any_element(),
        Entry::Answered { id, reply, tools } => {
            ChatMessage::new(("ai-sidebar", *id), ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name(say!("sample_text.ai_sidebar.assistant"))
            .time("14:02")
            // What it did with its tools, over what it says.
            .tool_calls(tools.iter().enumerate().map(|(at, tool)| {
                ToolCall::new(("ai-sidebar-tool", *id * 10 + at as u64), tool.title)
                    .icon(tool.icon)
                    .status(tool.status.clone())
                    .details(tool.details)
            }))
            .reply(reply)
            // Thinking and using its tools, before its first words: being
            // written all the same.
            .streaming(latest && log.replying)
            .copy_text(reply.read(cx).text().to_string())
            .on_retry(said(say!("sample_text.ai_sidebar.retry")))
            // A reply to what was sent here can replace the paragraph.
            .when(*id >= FIRST_SENT, |message| {
                message.action(
                    ChatAction::new("replace", IconName::Replace, say!("sample_text.ai_sidebar.replace"))
                        .show_label(true)
                        .on_click(said(say!("sample_text.ai_sidebar.replace_said"))),
                )
            })
            .latest(latest)
            .into_any_element()
        }
        Entry::Approval { id, what, decided } => {
            let log = handle.downgrade();
            let asked = *id;
            // Across the column, under the reply that asked.
            div()
                .pt_3()
                .child(
                    ApprovalCard::new(("ai-sidebar-ask", *id), what.clone())
                        .description(say!("sample_text.ai_sidebar.link_details"))
                        .decided(*decided)
                        .on_decide(move |choice, window, cx| {
                            let choice = *choice;
                            log.update(cx, |log, cx| {
                                for entry in &mut log.entries {
                                    if let Entry::Approval { id, decided, .. } = entry
                                        && *id == asked
                                    {
                                        *decided = Some(choice);
                                    }
                                }
                                cx.notify();
                            })
                            .ok();
                            let said = match choice {
                                ApprovalChoice::Deny => say!("sample_text.ai_sidebar.denied"),
                                _ => say!("sample_text.ai_sidebar.allowed"),
                            };
                            Toast::info(said).show(window, cx);
                        }),
                )
                .into_any_element()
        }
        Entry::Failed { id, text } => ChatMessage::new(("ai-sidebar", *id), ChatRole::Error)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name(say!("sample_text.ai_sidebar.assistant"))
            .time("14:01")
            .text(text.clone())
            .on_retry(said(say!("sample_text.ai_sidebar.retry")))
            .into_any_element(),
    }
}

/// What can go with a prompt, by the keys of its words.
pub(crate) const SCOPES: [&str; 3] = [
    "sample_text.ai_sidebar.selection",
    "sample_text.ai_sidebar.document",
    "sample_text.ai_sidebar.no_document",
];

/// The choice of what goes with a prompt, at the top of the box: a small
/// button that says what is chosen and opens a menu of the choices.
pub(crate) fn scope_picker(log: &Entity<SidebarLog>, cx: &App) -> impl IntoElement {
    let scope = log.read(cx).scope;
    let log = log.downgrade();
    Button::new("ai-sidebar-scope")
        .ghost()
        .small()
        .icon(if scope == 2 {
            IconName::FileX
        } else {
            IconName::FileText
        })
        .label(text(SCOPES[scope]))
        .caret()
        .tooltip(say!("sample_text.ai_sidebar.scope_tooltip"))
        .accessibility_label(say!(
            "sample_text.ai_sidebar.scope_label",
            scope = text(SCOPES[scope])
        ))
        .dropdown_menu(move |menu, _, _| {
            SCOPES
                .into_iter()
                .enumerate()
                .fold(menu, |menu, (place, label)| {
                    let log = log.clone();
                    menu.item(MenuItem::new(text(label)).checked(place == scope).on_click(
                        move |_, _, cx| {
                            log.update(cx, |log, cx| {
                                log.scope = place;
                                cx.notify();
                            })
                            .ok();
                        },
                    ))
                })
        })
}

/// Turns "only answer" on or off.
pub(crate) fn toggle_answer_only(log: &Entity<SidebarLog>, cx: &mut App) {
    log.update(cx, |log, cx| {
        log.answer_only = !log.answer_only;
        cx.notify();
    });
}

/// The list of the sidebar's conversation.
pub(crate) fn conversation(demo: &SidebarDemo) -> ChatList {
    let log = demo.log.clone();
    ChatList::new("ai-sidebar-list", &demo.list, move |ix, _, cx| {
        div().px_3().child(entry(&log, ix, cx))
    })
}
