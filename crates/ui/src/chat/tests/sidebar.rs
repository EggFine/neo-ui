// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The chat in a column 340 pixels wide, as an app's AI sidebar draws it:
//! nothing runs out of the column, a person's bubble leaves room for its
//! toolbar, a code block keeps its whole width for its code, an error's
//! buttons go under its words, the prompt box's tools wrap and its list of
//! suggestions stays inside it.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt};
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext, Bounds, ClickEvent, Context, ElementId, Entity,
    InteractiveElement as _, IntoElement, Modifiers, ParentElement, Pixels, Render, Styled,
    TestAppContext, VisualTestContext, Window, WindowBounds, WindowOptions, div, point, px, size,
};
use neo_look::{Look, Motion};

use super::prompt::{PromptInput, PromptInputState, part as prompt_part};
use super::{ChatAction, ChatAvatar, ChatMessage, ChatRole, PromptSuggestion, PromptTrigger};
use crate::Button;

/// How wide the sidebar's column is.
const SIDEBAR: f32 = 340.;

type Draw = Box<dyn Fn(&Entity<PromptInputState>, &mut Window, &mut Context<Harness>) -> AnyElement>;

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
    draw: impl Fn(&Entity<PromptInputState>, &mut Window, &mut Context<Harness>) -> AnyElement
    + 'static,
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
    let pad = with_window(window, cx, |window, _| gpui_kit::rems(0.75).to_pixels(window.rem_size()));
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
                .markdown("Growth:\n\n```text\n(this quarter - last quarter) / last quarter = 0.12\n```")
                .into_any_element()
        },
    )
    .await;
    let column = column(window, cx);
    let body = bounds(window, part("answer", "body"), cx);
    let copy = with_window(window, cx, |window, _| window.find("copy-code").bounds());
    let code = painted_at(window, "(this quarter", cx);
    assert!(inside(body, column));
    assert!(inside(copy, body), "the copy button {copy:?} is in {body:?}");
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
                .child(
                    ChatMessage::new("answer", ChatRole::Assistant)
                        .markdown("```text\nlet total = rows.iter().map(|row| row.amount).sum::<u64>();\n```"),
                )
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
                .tool(Button::new("model").ghost().small().label("A long model name").caret())
                .tool(Button::new("only-answer").ghost().small().label("Only answer"))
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
        assert!(tool.right() <= send.left() + px(1.), "{tool:?} before {send:?}");
    }
    assert!(inside(send, frame), "send {send:?} in {frame:?}");
    let control = with_window(window, cx, |window, _| {
        neo_look::CONTROL_SM.to_pixels(window.rem_size())
    });
    assert!(tools.size.height > control * 1.5, "the tools wrap: {tools:?}");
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
            state.trigger(PromptTrigger::commands('/').suggestions([
                PromptSuggestion::new("summarise", "summarise").description("Sum up this section"),
                PromptSuggestion::new("shorten", "shorten").description("Make the paragraph shorter"),
            ]))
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
    assert!(shown.is_some() != hidden.is_some(), "{message} is drawn once");
    shown.is_some()
}

fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    with_window(window, cx, |window, cx| window.press(key, cx));
    settle(window, cx);
}

fn focused(window: AnyWindowHandle, id: ElementId, cx: &mut TestAppContext) -> bool {
    with_window(window, cx, |window, _| window.find(id).focused() == Some(true))
}

fn label(window: AnyWindowHandle, id: ElementId, cx: &mut TestAppContext) -> Option<String> {
    with_window(window, cx, |window, _| window.find(id).label().map(str::to_string))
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
    assert!(copy.right() <= retry.left() && retry.right() <= undo.left(), "after its own");
    assert!(
        undo.size.width > copy.size.width * 2.,
        "with its label beside its icon, as asked: {undo:?}"
    );
    assert_eq!(
        label(window, part("answer", "undo"), cx).as_deref(),
        Some("Undo this change")
    );

    with_window(window, cx, |window, cx| window.click(part("answer", "undo"), cx));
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

    with_window(window, cx, |window, cx| window.hover(part("older", "text"), cx));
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
        with_window(window, cx, |window, _| window.find(part("failed", "undo")).disabled()),
        Some(true)
    );
    with_window(window, cx, |window, cx| window.click(part("failed", "undo"), cx));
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
                .context(Button::new("only-answer").ghost().small().label("Only answer, no edits"))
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
    assert!(row.top() >= frame.top() && row.bottom() <= field.top(), "over the words");
    assert!(only.top() >= scope.bottom() - px(1.), "the row wraps in a narrow box");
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
