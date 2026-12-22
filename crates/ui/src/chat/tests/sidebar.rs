// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The chat in a column 340 pixels wide, as an app's AI sidebar draws it:
//! nothing runs out of the column, a person's bubble leaves room for its
//! toolbar, a code block keeps its whole width for its code, an error's
//! buttons go under its words, the prompt box's tools wrap and its list of
//! suggestions stays inside it.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt};
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext, Bounds, ClickEvent, Context, ElementId, Entity,
    InteractiveElement as _, IntoElement, Modifiers, ParentElement, Pixels, Render, Styled,
    TestAppContext, VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size,
};
use neo_look::{Look, Motion};

use super::message::SAID_FOR;
use super::prompt::{PromptInput, PromptInputState, part as prompt_part};
use super::{
    ApprovalCard, ApprovalChoice, ChatAction, ChatAvatar, ChatMessage, ChatRole, PromptSuggestion,
    PromptTrigger, ToolCall, ToolCallStatus,
};
use crate::Button;

/// How wide the sidebar's column is.
const SIDEBAR: f32 = 340.;

type Draw =
    Box<dyn Fn(&Entity<PromptInputState>, &mut Window, &mut Context<Harness>) -> AnyElement>;

/// A view that draws whatever the test hands it in a sidebar's column, with
/// a prompt box's state to draw a box from.
struct Harness {
    prompt: Entity<PromptInputState>,
    draw: Draw,
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let prompt = self.prompt.clone();
        div()
            .id("sidebar")
            .test_support()
            .w(px(SIDEBAR))
            .px_3()
            .flex()
            .flex_col()
            .child((self.draw)(&prompt, window, cx))
    }
}

async fn open(
    cx: &mut TestAppContext,
    make: impl FnOnce(PromptInputState) -> PromptInputState + 'static,
    draw: impl Fn(&Entity<PromptInputState>, &mut Window, &mut Context<Harness>) -> AnyElement + 'static,
) -> (AnyWindowHandle, Entity<Harness>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(Motion::Off), cx);
    });
    let draw: Draw = Box::new(draw);
    let (window, harness) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(640.), px(720.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |window, cx| {
                    cx.new(|cx| Harness {
                        prompt: cx.new(|cx| make(PromptInputState::new(window, cx))),
                        draw,
                    })
                },
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    (window, harness)
}

/// Draws a few frames, letting what was started between them run, and
/// what a frame asked to draw again draw.
fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..3 {
        cx.update_window(window, |_, window, cx| {
            gpui_kit::base::test_support::begin_frame(window);
            window.render_frame(cx);
            window.simulate_next_frame(cx);
        })
        .expect("window is open");
        cx.run_until_parked();
    }
}

fn with_window<R>(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut Window, &mut App) -> R,
) -> R {
    cx.update_window(window, |_, window, cx| f(window, cx))
        .expect("window is open")
}

fn part(message: &'static str, name: &'static str) -> ElementId {
    (ElementId::from(message), name).into()
}

fn bounds(window: AnyWindowHandle, id: ElementId, cx: &mut TestAppContext) -> Bounds<Pixels> {
    with_window(window, cx, |window, _| window.find(id).bounds())
}

/// Where the text run holding `wanted` was painted.
fn painted_at(window: AnyWindowHandle, wanted: &str, cx: &mut TestAppContext) -> Bounds<Pixels> {
    with_window(window, cx, |window, _| {
        gpui_kit::base::test_support::texts(window)
            .into_iter()
            .find(|text| text.text().contains(wanted))
            .map(|text| text.bounds())
            .unwrap_or_else(|| panic!("{wanted:?} is not painted"))
    })
}

fn noop(_: &ClickEvent, _: &mut Window, _: &mut App) {}

/// The sidebar's column, inside its padding.
fn column(window: AnyWindowHandle, cx: &mut TestAppContext) -> Bounds<Pixels> {
    let sidebar = bounds(window, "sidebar".into(), cx);
    let pad = with_window(window, cx, |window, _| {
        gpui_kit::rems(0.75).to_pixels(window.rem_size())
    });
    Bounds::from_corners(
        gpui_kit::point(sidebar.left() + pad, sidebar.top()),
        gpui_kit::point(sidebar.right() - pad, sidebar.bottom()),
    )
}

fn inside(inner: Bounds<Pixels>, outer: Bounds<Pixels>) -> bool {
    inner.left() >= outer.left() - px(1.) && inner.right() <= outer.right() + px(1.)
}

#[gpui_kit::test]
async fn a_persons_bubble_leaves_room_for_its_toolbar(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, _) = open(
        cx,
        |state| state,
        |_, _, _| {
            ChatMessage::new("asked", ChatRole::User)
                .text("Could the second paragraph be shorter? It is long, and one or two sentences would say it.")
                .copy_text("asked")
                .on_edit(noop)
                .into_any_element()
        },
    )
    .await;
    let column = column(window, cx);
    let bubble = bounds(window, part("asked", "bubble"), cx);
    let toolbar = bounds(window, part("asked", "actions"), cx);
    assert!(inside(bubble, column), "{bubble:?} in {column:?}");
    assert!(
        toolbar.left() >= column.left() - px(1.),
        "the toolbar {toolbar:?} stays in the column {column:?}"
    );
    assert!(
        toolbar.right() <= bubble.left() + px(1.),
        "the toolbar {toolbar:?} is left of the bubble {bubble:?}"
    );
}

#[gpui_kit::test]
async fn a_code_block_puts_its_copy_button_over_its_code(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, _) = open(
        cx,
        |state| state,
        |_, _, _| {
            ChatMessage::new("answer", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(gpui_kit::assets::IconName::Bot))
                .name("Assistant")
                .markdown(
                    "Growth:\n\n```text\n(this quarter - last quarter) / last quarter = 0.12\n```",
                )
                .into_any_element()
        },
    )
    .await;
    let column = column(window, cx);
    let body = bounds(window, part("answer", "body"), cx);
    let copy = with_window(window, cx, |window, _| window.find("copy-code").bounds());
    let code = painted_at(window, "(this quarter", cx);
    assert!(inside(body, column));
    assert!(
        inside(copy, body),
        "the copy button {copy:?} is in {body:?}"
    );
    assert!(
        code.top() >= copy.bottom() - px(1.),
        "the code {code:?} starts under the copy button {copy:?}"
    );
    assert!(
        code.right() > copy.left(),
        "the code {code:?} runs under the copy button {copy:?}, as wide as the block"
    );
}

#[gpui_kit::test]
async fn a_code_block_in_a_wide_column_keeps_its_copy_button_beside_the_code(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    let (window, _) = open(
        cx,
        |state| state,
        |_, _, _| {
            div()
                .w(px(600.))
                .child(ChatMessage::new("answer", ChatRole::Assistant).markdown(
                    "```text\nlet total = rows.iter().map(|row| row.amount).sum::<u64>();\n```",
                ))
                .into_any_element()
        },
    )
    .await;
    let copy = with_window(window, cx, |window, _| window.find("copy-code").bounds());
    let code = painted_at(window, "let total", cx);
    assert!(
        code.top() < copy.bottom() && code.right() <= copy.left() + px(1.),
        "beside the first line: {code:?}, {copy:?}"
    );
}

#[gpui_kit::test]
async fn an_errors_buttons_go_under_its_words(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, _) = open(
        cx,
        |state| state,
        |_, _, _| {
            ChatMessage::new("failed", ChatRole::Error)
                .avatar(ChatAvatar::icon(gpui_kit::assets::IconName::Bot))
                .name("Assistant")
                .text("The connection dropped, so this reply did not finish.")
                .copy_text("failed")
                .on_retry(noop)
                .into_any_element()
        },
    )
    .await;
    let column = column(window, cx);
    let panel = bounds(window, part("failed", "panel"), cx);
    let words = bounds(window, part("failed", "words"), cx);
    let retry = bounds(window, part("failed", "retry"), cx);
    assert!(inside(panel, column));
    assert!(inside(retry, panel), "{retry:?} in {panel:?}");
    assert!(
        retry.top() >= words.bottom() - px(1.),
        "Retry {retry:?} is under the words {words:?}"
    );
    assert!(
        words.size.width > panel.size.width * 0.6,
        "the words take the panel's width: {words:?} in {panel:?}"
    );
}

#[gpui_kit::test]
async fn the_prompts_tools_wrap_and_send_stays_at_the_end(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(
        cx,
        |state| state.placeholder("Ask about this document"),
        |prompt, _, _| {
            PromptInput::new(prompt)
                .attach_button(true)
                .tool(
                    Button::new("model")
                        .ghost()
                        .small()
                        .label("A long model name")
                        .caret(),
                )
                .tool(
                    Button::new("only-answer")
                        .ghost()
                        .small()
                        .label("Only answer"),
                )
                .tool(Button::new("web").ghost().small().label("Search the web"))
                .into_any_element()
        },
    )
    .await;
    let entity = cx.update(|cx| harness.read(cx).prompt.entity_id());
    let column = column(window, cx);
    let frame = bounds(window, prompt_part("neo-prompt", entity), cx);
    let tools = bounds(window, prompt_part("neo-prompt-tools", entity), cx);
    let send = bounds(window, prompt_part("neo-prompt-send", entity), cx);
    assert!(inside(frame, column), "{frame:?} in {column:?}");
    for tool in ["model", "only-answer", "web"] {
        let tool = bounds(window, tool.into(), cx);
        assert!(inside(tool, frame), "{tool:?} in {frame:?}");
        assert!(
            tool.right() <= send.left() + px(1.),
            "{tool:?} before {send:?}"
        );
    }
    assert!(inside(send, frame), "send {send:?} in {frame:?}");
    let control = with_window(window, cx, |window, _| {
        neo_look::CONTROL_SM.to_pixels(window.rem_size())
    });
    assert!(
        tools.size.height > control * 1.5,
        "the tools wrap: {tools:?}"
    );
    assert!(
        (send.bottom() - tools.bottom()).abs() <= px(1.),
        "send {send:?} sits on the last line of tools {tools:?}"
    );
}

#[gpui_kit::test]
async fn the_list_of_suggestions_stays_inside_the_box(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(
        cx,
        |state| {
            state.trigger(
                PromptTrigger::commands('/').suggestions([
                    PromptSuggestion::new("summarise", "summarise")
                        .description("Sum up this section"),
                    PromptSuggestion::new("shorten", "shorten")
                        .description("Make the paragraph shorter"),
                ]),
            )
        },
        |prompt, _, _| {
            div()
                .pt(px(40.))
                .child(PromptInput::new(prompt))
                .into_any_element()
        },
    )
    .await;
    let state = cx.update(|cx| harness.read(cx).prompt.clone());
    with_window(window, cx, |window, cx| {
        state.update(cx, |state, cx| state.focus(window, cx));
    });
    settle(window, cx);
    with_window(window, cx, |window, cx| window.input("/", cx));
    settle(window, cx);
    let entity = state.entity_id();
    let frame = bounds(window, prompt_part("neo-prompt", entity), cx);
    let list = bounds(window, prompt_part("neo-prompt-suggestions", entity), cx);
    assert!(
        list.right() <= frame.right() + px(1.) && list.left() >= frame.left() - px(1.),
        "the list {list:?} stays inside the box {frame:?}"
    );
}

/// Whether `message`'s actions are in sight in the last frame.
fn actions_shown(window: AnyWindowHandle, message: &'static str, cx: &mut TestAppContext) -> bool {
    let selector = |state: &str| -> &'static str {
        Box::leak(format!("{message}-actions-{state}").into_boxed_str())
    };
    let mut visual = VisualTestContext::from_window(window, cx);
    let shown = visual.debug_bounds(selector("shown"));
    let hidden = visual.debug_bounds(selector("hidden"));
    assert!(
        shown.is_some() != hidden.is_some(),
        "{message} is drawn once"
    );
    shown.is_some()
}

fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    with_window(window, cx, |window, cx| window.press(key, cx));
    settle(window, cx);
}

fn focused(window: AnyWindowHandle, id: ElementId, cx: &mut TestAppContext) -> bool {
    with_window(window, cx, |window, _| {
        window.find(id).focused() == Some(true)
    })
}

fn label(window: AnyWindowHandle, id: ElementId, cx: &mut TestAppContext) -> Option<String> {
    with_window(window, cx, |window, _| {
        window.find(id).label().map(str::to_string)
    })
}

/// An "undo" action that counts its presses in `pressed`.
fn undo(pressed: &Rc<Cell<usize>>) -> ChatAction {
    let pressed = pressed.clone();
    ChatAction::new("undo", IconName::Undo2, "Undo this change")
        .show_label(true)
        .on_click(move |_, _, _| pressed.set(pressed.get() + 1))
}

#[gpui_kit::test]
async fn the_apps_action_is_in_the_newest_replys_row_after_its_own(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let pressed = Rc::new(Cell::new(0));
    let action = undo(&pressed);
    let (window, _) = open(
        cx,
        |state| state,
        move |_, _, _| {
            ChatMessage::new("answer", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name("Assistant")
                .text("I shortened the second paragraph.")
                .copy_text("I shortened the second paragraph.")
                .on_retry(noop)
                .action(action.clone())
                .latest(true)
                .into_any_element()
        },
    )
    .await;
    assert!(actions_shown(window, "answer", cx), "always in sight");
    let row = bounds(window, part("answer", "actions"), cx);
    let (copy, retry, undo) = (
        bounds(window, part("answer", "copy"), cx),
        bounds(window, part("answer", "retry"), cx),
        bounds(window, part("answer", "undo"), cx),
    );
    assert!(inside(undo, row) && inside(row, column(window, cx)));
    assert!(
        copy.right() <= retry.left() && retry.right() <= undo.left(),
        "after its own"
    );
    assert!(
        undo.size.width > copy.size.width * 2.,
        "with its label beside its icon, as asked: {undo:?}"
    );
    assert_eq!(
        label(window, part("answer", "undo"), cx).as_deref(),
        Some("Undo this change")
    );

    with_window(window, cx, |window, cx| {
        window.click(part("answer", "undo"), cx)
    });
    settle(window, cx);
    assert_eq!(pressed.get(), 1);
    // Tab reaches it after the message's own.
    press("tab", window, cx);
    assert!(focused(window, part("answer", "copy"), cx));
    press("tab", window, cx);
    press("tab", window, cx);
    assert!(focused(window, part("answer", "undo"), cx));
    press("enter", window, cx);
    assert_eq!(pressed.get(), 2, "Enter presses it");
}

#[gpui_kit::test]
async fn on_an_older_message_the_action_is_an_icon_in_its_toolbar(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let pressed = Rc::new(Cell::new(0));
    let action = undo(&pressed);
    let (window, _) = open(
        cx,
        |state| state,
        move |_, _, _| {
            div()
                .child(
                    ChatMessage::new("older", ChatRole::Assistant)
                        .name("Assistant")
                        .text("I shortened the second paragraph.")
                        .copy_text("I shortened the second paragraph.")
                        .action(action.clone()),
                )
                .child(
                    ChatMessage::new("newest", ChatRole::Assistant)
                        .text("Anything else?")
                        .copy_text("Anything else?")
                        .latest(true),
                )
                .into_any_element()
        },
    )
    .await;
    VisualTestContext::from_window(window, cx).simulate_mouse_move(
        point(px(600.), px(700.)),
        None,
        Modifiers::none(),
    );
    settle(window, cx);
    assert!(!actions_shown(window, "older", cx));
    let (copy, undo) = (
        bounds(window, part("older", "copy"), cx),
        bounds(window, part("older", "undo"), cx),
    );
    assert_eq!(undo.size, copy.size, "the icon alone, as the message's own");
    assert_eq!(
        label(window, part("older", "undo"), cx).as_deref(),
        Some("Undo this change"),
        "named by its label"
    );
    let toolbar = bounds(window, part("older", "actions"), cx);
    let header = bounds(window, part("older", "header"), cx);
    assert!(inside(toolbar, column(window, cx)));
    assert!(
        toolbar.top() < header.bottom(),
        "beside the name, as the message's own: {toolbar:?}, {header:?}"
    );

    press("tab", window, cx);
    assert!(focused(window, part("older", "copy"), cx));
    press("tab", window, cx);
    assert!(focused(window, part("older", "undo"), cx), "Tab reaches it");
    assert!(actions_shown(window, "older", cx), "with the focus inside");
    press("space", window, cx);
    assert_eq!(pressed.get(), 1);

    with_window(window, cx, |window, cx| {
        window.hover(part("older", "text"), cx)
    });
    settle(window, cx);
    assert!(actions_shown(window, "older", cx), "under the pointer");
}

#[gpui_kit::test]
async fn an_action_shows_with_the_messages_own_and_not_while_it_is_written(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    let pressed = Rc::new(Cell::new(0));
    let action = undo(&pressed);
    let (window, _) = open(
        cx,
        |state| state,
        move |_, _, _| {
            div()
                .child(
                    ChatMessage::new("writing", ChatRole::Assistant)
                        .text("I am shortening")
                        .streaming(true)
                        .action(action.clone())
                        .latest(true),
                )
                .child(
                    ChatMessage::new("note", ChatRole::System)
                        .text("Model changed")
                        .action(action.clone()),
                )
                .child(
                    ChatMessage::new("failed", ChatRole::Error)
                        .text("The reply did not finish.")
                        .action(action.clone().disabled(true).tooltip("Nothing to undo"))
                        .on_retry(noop),
                )
                .into_any_element()
        },
    )
    .await;
    let found = |message: &'static str, cx: &mut TestAppContext| {
        with_window(window, cx, |window, _| {
            window.try_find(part(message, "undo")).is_some()
        })
    };
    assert!(!found("writing", cx), "none while it is written");
    assert!(!found("note", cx), "a note shows none");
    assert!(found("failed", cx), "an error shows it in its panel");
    let panel = bounds(window, part("failed", "panel"), cx);
    assert!(inside(bounds(window, part("failed", "undo"), cx), panel));
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(part("failed", "undo"))
            .disabled()),
        Some(true)
    );
    with_window(window, cx, |window, cx| {
        window.click(part("failed", "undo"), cx)
    });
    settle(window, cx);
    assert_eq!(pressed.get(), 0, "a disabled one does nothing");
}

#[gpui_kit::test]
async fn what_goes_with_the_prompt_is_chosen_at_the_top_of_the_box(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let pressed = Rc::new(Cell::new(0));
    let counter = pressed.clone();
    let (window, harness) = open(
        cx,
        |state| state.placeholder("Ask about this document"),
        move |prompt, _, _| {
            let counter = counter.clone();
            PromptInput::new(prompt)
                .context(
                    Button::new("scope")
                        .ghost()
                        .small()
                        .icon(IconName::FileText)
                        .label("The selected paragraphs")
                        .caret()
                        .accessibility_label("Send: the selected paragraphs")
                        .on_click(move |_, _, _| counter.set(counter.get() + 1)),
                )
                .context(
                    Button::new("only-answer")
                        .ghost()
                        .small()
                        .label("Only answer, no edits"),
                )
                .attach_button(true)
                .into_any_element()
        },
    )
    .await;
    let state = cx.update(|cx| harness.read(cx).prompt.clone());
    let entity = state.entity_id();
    let frame = bounds(window, prompt_part("neo-prompt", entity), cx);
    let row = bounds(window, prompt_part("neo-prompt-context", entity), cx);
    let scope = bounds(window, "scope".into(), cx);
    let only = bounds(window, "only-answer".into(), cx);
    let field = with_window(window, cx, |window, _| {
        window.find_all_by_role(gpui_kit::Role::MultilineTextInput)[0].bounds()
    });
    assert!(inside(frame, column(window, cx)));
    assert!(inside(row, frame) && inside(scope, row) && inside(only, row));
    assert!(
        row.top() >= frame.top() && row.bottom() <= field.top(),
        "over the words"
    );
    assert!(
        only.top() >= scope.bottom() - px(1.),
        "the row wraps in a narrow box"
    );
    assert_eq!(
        label(window, "scope".into(), cx).as_deref(),
        Some("Send: the selected paragraphs")
    );

    // Tab meets it before the words, and it does not send.
    with_window(window, cx, |window, cx| {
        state.update(cx, |state, cx| state.focus(window, cx));
    });
    settle(window, cx);
    press("shift-tab", window, cx);
    assert!(focused(window, "only-answer".into(), cx));
    press("shift-tab", window, cx);
    assert!(focused(window, "scope".into(), cx));
    press("enter", window, cx);
    assert_eq!(pressed.get(), 1);
    with_window(window, cx, |window, cx| window.click("scope", cx));
    settle(window, cx);
    assert_eq!(pressed.get(), 2);
}

/// What a screen reader is being told: each live region's words.
fn announcements(window: AnyWindowHandle, cx: &mut TestAppContext) -> Vec<String> {
    let mut reader = VisualTestContext::from_window(window, cx);
    let tree = reader
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("a tree was captured");
    tree.split("\"aria\"")
        .filter(|node| node.contains("\"role\": \"Status\""))
        .filter_map(|node| {
            let (_, rest) = node.split_once("\"label\": \"")?;
            let (label, _) = rest.split_once('"')?;
            Some(label.to_string())
        })
        .collect()
}

fn redraw(window: AnyWindowHandle, cx: &mut TestAppContext) {
    with_window(window, cx, |window, _| window.refresh());
    settle(window, cx);
}

#[gpui_kit::test]
async fn a_tool_calls_line_says_what_it_did_and_how_it_went(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, _) = open(
        cx,
        |state| state,
        |_, _, _| {
            ChatMessage::new("answer", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name("Assistant")
                .child(
                    ToolCall::new("read", "Read section 2")
                        .icon(IconName::FileSearch)
                        .status(ToolCallStatus::Done),
                )
                .child(ToolCall::new(
                    "edit",
                    "Made 3 edits to the second paragraph of the report",
                ))
                .child(
                    ToolCall::new("web", "Opened the report on example.com")
                        .icon(IconName::Globe)
                        .status(ToolCallStatus::failed("There is no network here")),
                )
                .text("Done.")
                .into_any_element()
        },
    )
    .await;
    let column = column(window, cx);
    let body = bounds(window, part("answer", "body"), cx);
    for call in ["read", "edit", "web"] {
        let line = bounds(window, part(call, "line"), cx);
        // Its ground reaches a little past the text, into the column's
        // padding, and no further.
        let padding = Bounds::from_corners(
            point(column.left() - px(7.), column.top()),
            point(column.right() + px(7.), column.bottom()),
        );
        assert!(inside(line, padding), "{call}: {line:?} in {column:?}");
        let title = bounds(window, part(call, "title"), cx);
        let mark = bounds(window, part(call, "status"), cx);
        assert!(inside(title, line) && inside(mark, line), "{call}");
        assert!(
            mark.left() >= title.right() - px(1.),
            "{call}: its status after its words"
        );
        let control = with_window(window, cx, |window, _| {
            neo_look::CONTROL_XS.to_pixels(window.rem_size())
        });
        assert!(
            line.size.height <= control + px(1.),
            "{call} is one compact line"
        );
        assert!(
            (line.left() - body.left()).abs() <= px(7.),
            "{call}'s icon lines up with the text: {line:?}, {body:?}"
        );
    }
    let label = |id: &'static str, cx: &mut TestAppContext| label(window, part(id, "line"), cx);
    assert_eq!(label("read", cx).as_deref(), Some("Read section 2, done"));
    assert_eq!(
        label("edit", cx).as_deref(),
        Some("Made 3 edits to the second paragraph of the report, running")
    );
    assert_eq!(
        label("web", cx).as_deref(),
        Some("Opened the report on example.com, failed: There is no network here")
    );
    let reason = bounds(window, part("web", "reason"), cx);
    assert!(reason.top() >= bounds(window, part("web", "line"), cx).bottom() - px(1.));
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(part("edit", "status"))
            .role()),
        Some(gpui_kit::Role::ProgressIndicator),
        "a spinner while it runs"
    );
    // With nothing to open, it is no button and has no chevron.
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(part("read", "line"))
            .role()),
        Some(gpui_kit::Role::Group)
    );
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(part("read", "line"))
            .expanded()),
        None
    );
}

#[gpui_kit::test]
async fn a_call_with_details_opens_by_the_pointer_enter_and_space(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let heard: Rc<RefCell<Vec<bool>>> = Rc::default();
    let kept = Rc::new(Cell::new(false));
    let (said, open_now) = (heard.clone(), kept.clone());
    let (window, _) = open(
        cx,
        |state| state,
        move |_, _, _| {
            let said = said.clone();
            div()
                .child(
                    ToolCall::new("read", "Read section 2")
                        .status(ToolCallStatus::Done)
                        .details("read_section({\"section\": 2})\n-> 3 paragraphs"),
                )
                .child(
                    // Kept open or shut by the app.
                    ToolCall::new("kept", "Made 3 edits")
                        .status(ToolCallStatus::Done)
                        .expanded(open_now.get())
                        .on_toggle(move |open, _, _| said.borrow_mut().push(*open))
                        .child(div().child("3 edits in paragraph 2")),
                )
                .into_any_element()
        },
    )
    .await;
    let shown = |id: &'static str, cx: &mut TestAppContext| {
        with_window(window, cx, |window, _| {
            window.try_find(part(id, "details")).is_some()
        })
    };
    let expanded = |id: &'static str, cx: &mut TestAppContext| {
        with_window(window, cx, |window, _| {
            window.find(part(id, "line")).expanded()
        })
    };
    assert_eq!(expanded("read", cx), Some(false));
    assert!(!shown("read", cx), "shut at first");
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(part("read", "line"))
            .role()),
        Some(gpui_kit::Role::Button)
    );

    with_window(window, cx, |window, cx| {
        window.click(part("read", "line"), cx)
    });
    settle(window, cx);
    assert!(shown("read", cx), "the pointer opens it");
    assert!(focused(window, part("read", "line"), cx));
    assert_eq!(expanded("read", cx), Some(true));
    let details = bounds(window, part("read", "details"), cx);
    let title = bounds(window, part("read", "title"), cx);
    assert!(details.top() >= title.bottom() - px(1.) && inside(details, column(window, cx)));
    assert!(
        (details.left() - title.left()).abs() <= px(1.),
        "under its words: {details:?}, {title:?}"
    );

    press("enter", window, cx);
    assert!(!shown("read", cx), "Enter shuts it");
    press("space", window, cx);
    assert!(shown("read", cx), "Space opens it");

    // The app's own: a press asks, and the app decides.
    press("tab", window, cx);
    assert!(focused(window, part("kept", "line"), cx));
    press("enter", window, cx);
    assert_eq!(*heard.borrow(), [true]);
    assert!(!shown("kept", cx), "shut until the app opens it");
    kept.set(true);
    redraw(window, cx);
    assert!(shown("kept", cx));
    assert_eq!(expanded("kept", cx), Some(true));
    press("space", window, cx);
    assert_eq!(*heard.borrow(), [true, false]);
}

#[gpui_kit::test]
async fn a_call_is_announced_once_when_it_ends(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let status = Rc::new(RefCell::new(ToolCallStatus::Running));
    let drawn = status.clone();
    let (window, _) = open(
        cx,
        |state| state,
        move |_, _, _| {
            div()
                .child(ToolCall::new("edit", "Made 3 edits").status(drawn.borrow().clone()))
                .child(ToolCall::new("old", "Read section 1").status(ToolCallStatus::Done))
                .into_any_element()
        },
    )
    .await;
    VisualTestContext::from_window(window, cx).simulate_accessibility_activation();
    settle(window, cx);
    assert!(
        announcements(window, cx).is_empty(),
        "nothing while it runs, nor of an old one"
    );

    *status.borrow_mut() = ToolCallStatus::Done;
    redraw(window, cx);
    assert_eq!(announcements(window, cx), ["Made 3 edits, done"]);
    for _ in 0..3 {
        redraw(window, cx);
        assert_eq!(announcements(window, cx).len(), 1, "said once");
    }
    cx.executor()
        .advance_clock(SAID_FOR + Duration::from_millis(50));
    settle(window, cx);
    assert!(announcements(window, cx).is_empty(), "and then gone");
    redraw(window, cx);
    assert!(announcements(window, cx).is_empty(), "not said again");

    // Run again, and failed: said at once.
    *status.borrow_mut() = ToolCallStatus::Running;
    redraw(window, cx);
    assert!(announcements(window, cx).is_empty());
    *status.borrow_mut() = ToolCallStatus::failed("The document was closed");
    redraw(window, cx);
    // Said at once rather than politely: see `tool_call::tests`.
    assert_eq!(
        announcements(window, cx),
        ["Made 3 edits, failed: The document was closed"]
    );
}

#[gpui_kit::test]
fn a_calls_marks_and_reason_are_readable_in_every_look(cx: &mut TestAppContext) {
    use crate::contrast::{MARK_CONTRAST, TEXT_CONTRAST, contrast};
    use gpui_kit::component::ActiveTheme as _;
    use neo_look::{Accent, Mode, Tone};
    cx.update(|cx| {
        gpui_kit::init(cx);
        for &mode in Mode::ALL {
            for &accent in Accent::ALL {
                for &tone in Tone::ALL {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    neo_look::choose(look, cx);
                    let inks = super::tool_call::Inks::new(cx);
                    let paper = cx.theme().background;
                    let what = format!("{mode:?} {accent:?} {tone:?}");
                    for (name, ink, least) in [
                        ("quiet words", inks.quiet, TEXT_CONTRAST),
                        ("done", inks.done, MARK_CONTRAST),
                        ("failed", inks.failed, MARK_CONTRAST),
                        ("reason", inks.reason, TEXT_CONTRAST),
                    ] {
                        let seen = contrast(ink, paper);
                        assert!(seen >= least, "{name} {seen:.2}:1 in {what}");
                    }
                }
            }
        }
    });
}

#[gpui_kit::test]
async fn a_calls_words_are_in_each_language(cx: &mut TestAppContext) {
    let _ = cx;
    for (locale, done, failed) in [
        ("en", "Read, done", "Read, failed: no file"),
        ("zh-CN", "Read，完成", "Read，没成功：no file"),
    ] {
        let _locale = crate::test_locale(locale);
        let said = |status: &ToolCallStatus| {
            crate::ui_text!(
                "tool_call.said",
                what = "Read",
                status = match status {
                    ToolCallStatus::Done => crate::ui_text!("tool_call.done"),
                    _ => crate::ui_text!("tool_call.failed_because", reason = "no file"),
                }
            )
            .to_string()
        };
        assert_eq!(said(&ToolCallStatus::Done), done);
        assert_eq!(said(&ToolCallStatus::failed("no file")), failed);
        assert!(!crate::ui_text!("tool_call.running").is_empty());
        assert!(!crate::ui_text!("tool_call.failed").is_empty());
    }
}

#[gpui_kit::test]
async fn a_replys_tool_calls_stand_over_its_words(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, _) = open(
        cx,
        |state| state,
        |_, _, _| {
            div()
                .child(
                    ChatMessage::new("answer", ChatRole::Assistant)
                        .text("I shortened it.")
                        .tool_call(
                            ToolCall::new("read", "Read section 2").status(ToolCallStatus::Done),
                        )
                        .tool_calls([ToolCall::new("edit", "Made 1 edit")]),
                )
                .child(
                    // An error with calls and no words of its own still says
                    // that the reply did not come.
                    ChatMessage::new("failed", ChatRole::Error)
                        .tool_call(ToolCall::new("web", "Opened a page")),
                )
                .into_any_element()
        },
    )
    .await;
    let (read, edit, words) = (
        bounds(window, part("read", "line"), cx),
        bounds(window, part("edit", "line"), cx),
        bounds(window, part("answer", "text"), cx),
    );
    assert!(read.bottom() <= edit.top() + px(1.), "in the order given");
    assert!(edit.bottom() <= words.top() + px(1.), "over the words");
    assert!(inside(
        bounds(window, part("answer", "tools"), cx),
        bounds(window, part("answer", "body"), cx)
    ));
    assert_eq!(
        label(window, part("failed", "text"), cx).as_deref(),
        Some("The reply didn't come through")
    );
}

const ASKED: &str = "Send the 3 selected paragraphs to the tool at example.com";

fn choice(name: &'static str) -> ElementId {
    part("ask", name)
}

#[gpui_kit::test]
async fn an_approval_card_asks_and_is_answered_once(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let heard: Rc<RefCell<Vec<ApprovalChoice>>> = Rc::default();
    let said = heard.clone();
    let (window, _) = open(
        cx,
        |state| state,
        move |_, _, _| {
            let said = said.clone();
            ApprovalCard::new("ask", ASKED)
                .description("search_web: the text goes to example.com and is kept there")
                .on_decide(move |choice, _, _| said.borrow_mut().push(*choice))
                .into_any_element()
        },
    )
    .await;
    let column = column(window, cx);
    let card = bounds(window, "ask".into(), cx);
    assert!(inside(card, column), "{card:?} in {column:?}");
    for (name, words) in [
        ("once", "Allow once"),
        ("conversation", "Allow for this conversation"),
        ("deny", "Don't allow"),
    ] {
        let button = bounds(window, choice(name), cx);
        assert!(inside(button, card), "{name}: {button:?} in {card:?}");
        assert_eq!(label(window, choice(name), cx).as_deref(), Some(words));
        assert_ne!(
            with_window(window, cx, |window, _| window.find(choice(name)).disabled()),
            Some(true)
        );
    }
    assert_eq!(label(window, "ask".into(), cx).as_deref(), Some(ASKED));
    assert!(!with_window(window, cx, |window, _| window
        .try_find(part("ask", "decided"))
        .is_some()));

    with_window(window, cx, |window, cx| {
        window.click(choice("conversation"), cx)
    });
    settle(window, cx);
    assert_eq!(*heard.borrow(), [ApprovalChoice::Conversation]);
    for name in ["once", "conversation", "deny"] {
        assert_eq!(
            with_window(window, cx, |window, _| window.find(choice(name)).disabled()),
            Some(true),
            "{name} is disabled once it is answered"
        );
    }
    assert!(with_window(window, cx, |window, _| {
        window.find(part("ask", "decided")).bounds().size.width > px(0.)
    }));
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find("ask")
            .description()
            .map(str::to_string)),
        Some("Allowed for this conversation".to_string())
    );
    with_window(window, cx, |window, cx| window.click(choice("deny"), cx));
    settle(window, cx);
    assert_eq!(
        *heard.borrow(),
        [ApprovalChoice::Conversation],
        "answered once"
    );
}

#[gpui_kit::test]
async fn an_answered_card_shows_the_apps_record(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, _) = open(
        cx,
        |state| state,
        |_, _, _| {
            ApprovalCard::new("ask", ASKED)
                .decided(Some(ApprovalChoice::Deny))
                .deny_label("No")
                .allow_once_label("Yes, once")
                .allow_conversation_label("Yes, always here")
                .into_any_element()
        },
    )
    .await;
    VisualTestContext::from_window(window, cx).simulate_accessibility_activation();
    redraw(window, cx);
    assert_eq!(label(window, choice("deny"), cx).as_deref(), Some("No"));
    assert_eq!(
        label(window, choice("once"), cx).as_deref(),
        Some("Yes, once")
    );
    assert_eq!(
        label(window, choice("conversation"), cx).as_deref(),
        Some("Yes, always here")
    );
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(choice("once"))
            .disabled()),
        Some(true)
    );
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find("ask")
            .description()
            .map(str::to_string)),
        Some("Not allowed".to_string())
    );
    assert!(
        announcements(window, cx).is_empty(),
        "an answered card says nothing"
    );
}

#[gpui_kit::test]
async fn a_new_card_is_said_at_once_and_can_take_the_focus(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let shown = Rc::new(Cell::new(false));
    let drawn = shown.clone();
    let (window, _) = open(
        cx,
        |state| state,
        move |_, _, _| {
            div()
                .child(Button::new("before").label("Before"))
                .when(drawn.get(), |column| {
                    column.child(ApprovalCard::new("ask", ASKED).focus_on_appear(true))
                })
                .child(Button::new("after").label("After"))
                .into_any_element()
        },
    )
    .await;
    VisualTestContext::from_window(window, cx).simulate_accessibility_activation();
    settle(window, cx);
    assert!(announcements(window, cx).is_empty());

    shown.set(true);
    redraw(window, cx);
    assert_eq!(
        announcements(window, cx),
        [format!("Needs your approval: {ASKED}")]
    );
    assert!(
        focused(window, choice("once"), cx),
        "the focus moved to its first button"
    );
    for _ in 0..3 {
        redraw(window, cx);
        assert_eq!(announcements(window, cx).len(), 1, "said once");
    }
    cx.executor()
        .advance_clock(SAID_FOR + Duration::from_millis(50));
    settle(window, cx);
    assert!(announcements(window, cx).is_empty());
    redraw(window, cx);
    assert!(announcements(window, cx).is_empty(), "not said again");

    // Answered from the keyboard, the focus stays on the card, and Tab goes
    // on from there.
    press("enter", window, cx);
    assert!(!focused(window, choice("once"), cx));
    press("tab", window, cx);
    assert!(
        focused(window, "after".into(), cx),
        "Tab goes on after the card"
    );
}

#[gpui_kit::test]
async fn a_card_takes_no_focus_unless_asked(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, _) = open(
        cx,
        |state| state,
        |_, _, _| ApprovalCard::new("ask", ASKED).into_any_element(),
    )
    .await;
    assert!(!focused(window, choice("once"), cx));
    press("tab", window, cx);
    assert!(
        focused(window, choice("once"), cx),
        "Tab reaches its buttons"
    );
    press("tab", window, cx);
    assert!(focused(window, choice("conversation"), cx));
}

#[gpui_kit::test]
fn an_approval_cards_mark_and_words_are_readable_in_every_look(cx: &mut TestAppContext) {
    use crate::contrast::{MARK_CONTRAST, TEXT_CONTRAST, contrast};
    use gpui_kit::component::ActiveTheme as _;
    use neo_look::{Accent, Mode, Tone};
    cx.update(|cx| {
        gpui_kit::init(cx);
        for &mode in Mode::ALL {
            for &accent in Accent::ALL {
                for &tone in Tone::ALL {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    neo_look::choose(look, cx);
                    let inks = super::approval::Inks::new(cx);
                    let what = format!("{mode:?} {accent:?} {tone:?}");
                    let mark = contrast(inks.mark, inks.paper);
                    assert!(mark >= MARK_CONTRAST, "mark {mark:.2}:1 in {what}");
                    let quiet = contrast(inks.quiet, inks.paper);
                    assert!(quiet >= TEXT_CONTRAST, "quiet words {quiet:.2}:1 in {what}");
                    let words = contrast(cx.theme().foreground, inks.paper);
                    assert!(words >= TEXT_CONTRAST, "words {words:.2}:1 in {what}");
                }
            }
        }
    });
}

#[gpui_kit::test]
async fn an_approval_cards_words_are_in_each_language(cx: &mut TestAppContext) {
    let _ = cx;
    let keys = [
        "approval.allow_once",
        "approval.allow_conversation",
        "approval.deny",
        "approval.allowed_once",
        "approval.allowed_conversation",
        "approval.denied",
    ];
    let _locale = crate::test_locale("zh-CN");
    let chinese: Vec<String> = keys
        .iter()
        .map(|key| crate::ui_text!(*key).to_string())
        .collect();
    assert_eq!(chinese[0], "允许一次");
    assert_eq!(chinese[1], "这个对话里都允许");
    assert_eq!(chinese[2], "不允许");
    assert_eq!(
        crate::ui_text!("approval.asking", what = "发给工具").as_ref(),
        "需要你允许：发给工具"
    );
    drop(_locale);
    let _locale = crate::test_locale("en");
    for (key, chinese) in keys.iter().zip(chinese) {
        let english = crate::ui_text!(*key).to_string();
        assert!(!english.is_empty() && english != chinese, "{key}");
    }
}
