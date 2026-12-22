// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Messages as a reader meets them: where each role sits, what a continued
//! message leaves out, when the actions show and what they do, what a
//! screen reader hears and when, and the colours each role is drawn in.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::test::TestWindowExt;
use gpui_kit::{
    AnyElement, AnyWindowHandle, App, AppContext, Bounds, ClickEvent, Context, ElementId, Entity,
    Hsla, InteractiveElement as _, IntoElement, Modifiers, ParentElement, Pixels, Render, Rgba,
    Role, SharedString, Styled, TestAppContext, VisualTestContext, Window, WindowBounds,
    WindowOptions, div, point, px, size,
};
use neo_look::{Accent, Look, Mode, Motion, Tone};

use super::message::{BUBBLE_MAX, SAID_FOR, danger_tint, tint};
use super::{ChatAvatar, ChatMessage, ChatRole};
use crate::markdown::MarkdownState;

type Draw = Box<dyn Fn(&mut Window, &mut Context<Harness>) -> AnyElement>;

/// How wide the conversation's column is.
const COLUMN: f32 = 600.;

/// A view that draws whatever the test hands it, in a column of messages.
struct Harness {
    draw: Draw,
}

impl Render for Harness {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("column")
            .test_support()
            .w(px(COLUMN))
            .flex()
            .flex_col()
            .child((self.draw)(window, cx))
    }
}

async fn open(
    motion: Motion,
    cx: &mut TestAppContext,
    draw: impl Fn(&mut Window, &mut Context<Harness>) -> AnyElement + 'static,
) -> AnyWindowHandle {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(motion), cx);
    });
    let draw: Draw = Box::new(draw);
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(720.), px(720.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, cx| cx.new(|_| Harness { draw }),
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    window
}

/// Draws a few frames, letting what was started between them run.
fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..3 {
        cx.update_window(window, |_, window, cx| {
            gpui_kit::base::test_support::begin_frame(window);
            window.render_frame(cx);
        })
        .expect("window is open");
        cx.run_until_parked();
    }
}

/// Draws the window again from the start, as after a change it was not
/// told of.
fn redraw(window: AnyWindowHandle, cx: &mut TestAppContext) {
    with_window(window, cx, |window, _| window.refresh());
    settle(window, cx);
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

fn has(window: AnyWindowHandle, id: ElementId, cx: &mut TestAppContext) -> bool {
    with_window(window, cx, |window, _| window.try_find(id).is_some())
}

/// The text the kit painted in the last frame, run by run.
fn painted(window: AnyWindowHandle, cx: &mut TestAppContext) -> Vec<String> {
    with_window(window, cx, |window, _| {
        gpui_kit::base::test_support::texts(window)
            .into_iter()
            .map(|text| text.text().to_string())
            .collect()
    })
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
        "{message} is drawn once: shown {shown:?}, hidden {hidden:?}"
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

fn noop(_: &ClickEvent, _: &mut Window, _: &mut App) {}

#[gpui_kit::test]
async fn a_persons_words_sit_in_a_bubble_on_the_right_and_a_reply_spans_the_column(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        div()
            .child(ChatMessage::new("question", ChatRole::User).text("What changed?"))
            .child(
                ChatMessage::new("answer", ChatRole::Assistant)
                    .avatar(ChatAvatar::initials("Neo Assistant"))
                    .text("Tables sort by column now."),
            )
            .child(ChatMessage::new("note", ChatRole::System).text("Model changed"))
            .child(ChatMessage::new("failure", ChatRole::Error).text("The model is busy"))
            .into_any_element()
    })
    .await;

    let column = bounds(window, "column".into(), cx);
    let bubble = bounds(window, part("question", "bubble"), cx);
    assert!(
        (bubble.right() - column.right()).abs() < px(1.),
        "the bubble ends at the column's right: {bubble:?} in {column:?}"
    );
    assert!(
        bubble.size.width < column.size.width * 0.5,
        "a short question makes a short bubble: {bubble:?}"
    );

    let reply = bounds(window, part("answer", "body"), cx);
    let avatar = bounds(window, part("answer", "avatar"), cx);
    assert!(
        avatar.left() <= column.left() + px(1.),
        "the avatar leads: {avatar:?}"
    );
    assert!(
        reply.left() > avatar.right(),
        "the reply follows the avatar"
    );
    assert!(
        (reply.right() - column.right()).abs() < px(1.),
        "the reply runs to the column's end: {reply:?}"
    );

    // A note is centred; an error is a panel across the column.
    let note = bounds(window, part("note", "note"), cx);
    assert!((note.size.width - column.size.width).abs() < px(1.));
    with_window(window, cx, |window, _| {
        assert_eq!(
            window.find(part("note", "text")).label(),
            Some("Model changed")
        );
    });
    let panel = bounds(window, part("failure", "panel"), cx);
    assert!((panel.size.width - column.size.width).abs() < px(1.));
}

#[gpui_kit::test]
async fn a_long_word_breaks_inside_its_bubble(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let word: SharedString = "a".repeat(400).into();
    let window = open(Motion::Off, cx, move |_, _| {
        ChatMessage::new("long", ChatRole::User)
            .text(word.clone())
            .into_any_element()
    })
    .await;

    let column = bounds(window, "column".into(), cx);
    let bubble = bounds(window, part("long", "bubble"), cx);
    assert!(
        bubble.size.width <= column.size.width * BUBBLE_MAX + px(1.),
        "the bubble keeps to its share of the column: {bubble:?}"
    );
    assert!(bubble.right() <= column.right() + px(1.));
    let text = bounds(window, part("long", "text"), cx);
    let line = with_window(window, cx, |window, _| window.line_height());
    assert!(
        text.size.height > line * 2.,
        "the word goes on over several lines: {text:?}"
    );
    assert!(text.right() <= bubble.right());
}

#[gpui_kit::test]
async fn a_continued_message_leaves_out_its_avatar_and_name_and_sits_closer(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        let message = |id: &'static str, continued: bool| {
            ChatMessage::new(id, ChatRole::Assistant)
                .avatar(ChatAvatar::initials("Neo Assistant"))
                .name("Neo")
                .time("9:41")
                .text("Some words.")
                .continued(continued)
        };
        div()
            .child(message("first", false))
            .child(message("second", true))
            .into_any_element()
    })
    .await;

    assert!(has(window, part("first", "name"), cx));
    assert!(has(window, part("first", "time"), cx));
    assert!(!has(window, part("second", "name"), cx));
    assert!(!has(window, part("second", "time"), cx));
    // Only the first draws the initials; the second keeps their place.
    let initials = painted(window, cx)
        .iter()
        .filter(|text| text.as_str() == "NA")
        .count();
    assert_eq!(initials, 1, "{:?}", painted(window, cx));
    assert_eq!(
        bounds(window, part("first", "body"), cx).left(),
        bounds(window, part("second", "body"), cx).left(),
        "their words line up"
    );
    let gap = |id: &'static str, cx: &mut TestAppContext| {
        let root = bounds(window, id.into(), cx);
        let avatar = bounds(window, part(id, "avatar"), cx);
        avatar.top() - root.top()
    };
    assert!(gap("second", cx) < gap("first", cx), "it sits closer");
}

#[gpui_kit::test]
async fn the_time_shows_the_whole_date_under_the_pointer(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        ChatMessage::new("reply", ChatRole::Assistant)
            .name("Neo")
            .time("9:41")
            .full_time("Tuesday 22 December 2026, 9:41")
            .text("Some words.")
            .into_any_element()
    })
    .await;
    with_window(window, cx, |window, cx| {
        window.hover(part("reply", "time"), cx)
    });
    cx.executor().advance_clock(Duration::from_millis(600));
    settle(window, cx);
    with_window(window, cx, |window, _| {
        let tip = window.find("neo-tooltip");
        assert_eq!(tip.role(), Some(Role::Tooltip));
        assert_eq!(tip.label(), Some("Tuesday 22 December 2026, 9:41"));
    });
}

#[gpui_kit::test]
async fn actions_come_only_when_the_app_gives_them(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        div()
            .child(ChatMessage::new("bare", ChatRole::Assistant).text("Hi."))
            .child(
                ChatMessage::new("copied", ChatRole::Assistant)
                    .text("Hi.")
                    .copy_text("Hi."),
            )
            .child(
                // A reply cannot be edited; a person's words cannot be retried.
                ChatMessage::new("reply", ChatRole::Assistant)
                    .text("Hi.")
                    .on_retry(noop)
                    .on_edit(noop),
            )
            .child(
                ChatMessage::new("asked", ChatRole::User)
                    .text("Hello?")
                    .on_retry(noop)
                    .on_edit(noop),
            )
            .child(
                ChatMessage::new("aside", ChatRole::System)
                    .text("Model changed")
                    .copy_text("Model changed")
                    .on_retry(noop),
            )
            .into_any_element()
    })
    .await;

    assert!(!has(window, part("bare", "actions"), cx));
    assert!(has(window, part("copied", "copy"), cx));
    assert!(!has(window, part("copied", "retry"), cx));
    assert!(!has(window, part("copied", "edit"), cx));
    assert!(has(window, part("reply", "retry"), cx));
    assert!(!has(window, part("reply", "edit"), cx));
    assert!(has(window, part("asked", "edit"), cx));
    assert!(!has(window, part("asked", "retry"), cx));
    assert!(
        !has(window, part("aside", "copy"), cx),
        "a note has no actions"
    );
    assert!(!has(window, part("aside", "retry"), cx));

    // Each is named for a screen reader.
    with_window(window, cx, |window, _| {
        assert_eq!(
            window.find(part("copied", "copy")).label(),
            Some("Copy message")
        );
        assert_eq!(window.find(part("reply", "retry")).label(), Some("Retry"));
        assert_eq!(
            window.find(part("asked", "edit")).label(),
            Some("Edit message")
        );
    });
}

/// An error's mark and its first line sit on the middle of Retry beside
/// them; more lines run on under the first.
#[gpui_kit::test]
async fn an_errors_words_sit_on_the_middle_of_retry(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        div()
            .child(
                ChatMessage::new("short", ChatRole::Error)
                    .text("The model is busy")
                    .on_retry(noop),
            )
            .child(
                ChatMessage::new("long", ChatRole::Error)
                    .text("The model is busy. ".repeat(12))
                    .on_retry(noop),
            )
            .into_any_element()
    })
    .await;

    let middle = |bounds: Bounds<Pixels>| bounds.top() + bounds.size.height / 2.;
    let retry = middle(bounds(window, part("short", "retry"), cx));
    let words = bounds(window, part("short", "text"), cx);
    let mark = middle(bounds(window, part("short", "mark"), cx));
    assert!(
        (middle(words) - retry).abs() <= px(1.),
        "the words {words:?} sit on the middle of Retry, {retry:?}"
    );
    assert!((mark - retry).abs() <= px(1.), "and so does the mark");

    let line = words.size.height;
    let long = bounds(window, part("long", "text"), cx);
    assert!(long.size.height > line * 1.5, "it runs to more lines");
    let retry = middle(bounds(window, part("long", "retry"), cx));
    assert!(
        (long.top() + line / 2. - retry).abs() <= px(1.),
        "its first line sits on the middle of Retry"
    );
    assert!((middle(bounds(window, part("long", "mark"), cx)) - retry).abs() <= px(1.));
}

#[gpui_kit::test]
async fn a_reply_being_written_says_so_and_holds_back_its_actions(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let streaming = Rc::new(Cell::new(true));
    let flag = streaming.clone();
    let window = open(Motion::Off, cx, move |_, _| {
        ChatMessage::new("reply", ChatRole::Assistant)
            .text("Half a")
            .copy_text("Half a")
            .on_retry(noop)
            .streaming(flag.get())
            .latest(true)
            .into_any_element()
    })
    .await;

    assert!(!has(window, part("reply", "actions"), cx));
    assert!(!has(window, part("reply", "copy"), cx));
    with_window(window, cx, |window, _| {
        let working = window.find(part("reply", "working"));
        assert_eq!(working.role(), Some(Role::ProgressIndicator));
        assert_eq!(working.label(), Some("Replying…"));
    });

    streaming.set(false);
    redraw(window, cx);
    assert!(!has(window, part("reply", "working"), cx));
    assert!(has(window, part("reply", "copy"), cx));
    assert!(
        actions_shown(window, "reply", cx),
        "the newest reply shows them"
    );
}

#[gpui_kit::test]
async fn other_messages_show_their_actions_under_the_pointer_or_the_focus(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        let reply = |id: &'static str, latest: bool| {
            ChatMessage::new(id, ChatRole::Assistant)
                .text("An answer.")
                .copy_text("An answer.")
                .on_retry(noop)
                .latest(latest)
        };
        div()
            .child(reply("older", false))
            .child(reply("newer", false))
            .child(reply("newest", true))
            .into_any_element()
    })
    .await;
    // The pointer starts in the window's corner, over the first message:
    // away from them all first.
    VisualTestContext::from_window(window, cx).simulate_mouse_move(
        point(px(COLUMN + 60.), px(700.)),
        None,
        Modifiers::none(),
    );
    settle(window, cx);

    assert!(!actions_shown(window, "older", cx));
    assert!(!actions_shown(window, "newer", cx));
    assert!(actions_shown(window, "newest", cx));

    with_window(window, cx, |window, cx| {
        window.hover(part("older", "body"), cx)
    });
    settle(window, cx);
    assert!(actions_shown(window, "older", cx), "under the pointer");
    assert!(!actions_shown(window, "newer", cx));

    with_window(window, cx, |window, cx| {
        window.hover(part("newest", "body"), cx)
    });
    settle(window, cx);
    assert!(!actions_shown(window, "older", cx), "the pointer left it");

    // Tab reaches the hidden ones, and they show with the focus in them.
    press("tab", window, cx);
    assert!(focused(window, part("older", "copy"), cx));
    assert!(actions_shown(window, "older", cx), "with the focus inside");
    press("tab", window, cx);
    assert!(focused(window, part("older", "retry"), cx));
    press("tab", window, cx);
    assert!(focused(window, part("newer", "copy"), cx));
    assert!(!actions_shown(window, "older", cx), "the focus moved on");
    assert!(actions_shown(window, "newer", cx));
}

/// Whether two boxes share any of the window.
fn overlap(one: Bounds<Pixels>, other: Bounds<Pixels>) -> bool {
    one.left() < other.right()
        && other.left() < one.right()
        && one.top() < other.bottom()
        && other.top() < one.bottom()
}

/// An older message's actions are a toolbar over its top right: it takes no
/// room, so a message with actions is as tall as one without and nothing
/// moves when it shows, and it covers none of the words, beside a name, a
/// long first line or a person's bubble. The newest reply keeps its row of
/// actions under its words.
#[gpui_kit::test]
async fn an_older_messages_actions_are_a_toolbar_that_takes_no_room(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let long = "A first line long enough to run under a toolbar on its right. ".repeat(4);
    let window = open(Motion::Off, cx, move |_, _| {
        let reply = |id: &'static str, actions: bool| {
            ChatMessage::new(id, ChatRole::Assistant)
                .avatar(ChatAvatar::initials("Neo"))
                .name("Neo")
                .time("9:41")
                .text("An answer.")
                .when(actions, |reply| {
                    reply.copy_text("An answer.").on_retry(noop)
                })
        };
        div()
            .child(reply("named", true))
            .child(reply("bare", false))
            .child(
                ChatMessage::new("more", ChatRole::Assistant)
                    .avatar(ChatAvatar::initials("Neo"))
                    .continued(true)
                    .text(long.clone())
                    .copy_text("More.")
                    .on_retry(noop),
            )
            .child(
                ChatMessage::new("asked", ChatRole::User)
                    .text(long.clone())
                    .copy_text("Asked.")
                    .on_edit(noop),
            )
            .child(reply("newest", true).latest(true))
            .into_any_element()
    })
    .await;
    VisualTestContext::from_window(window, cx).simulate_mouse_move(
        point(px(COLUMN + 60.), px(700.)),
        None,
        Modifiers::none(),
    );
    settle(window, cx);

    assert_eq!(
        bounds(window, "named".into(), cx).size.height,
        bounds(window, "bare".into(), cx).size.height,
        "the actions take no room"
    );
    let before: Vec<_> = ["named", "more", "asked", "newest"]
        .into_iter()
        .map(|id| bounds(window, id.into(), cx))
        .collect();
    for (id, words) in [("named", "header"), ("more", "text"), ("asked", "bubble")] {
        with_window(window, cx, |window, cx| window.hover(part(id, "text"), cx));
        settle(window, cx);
        assert!(
            actions_shown(window, id, cx),
            "{id} shows them under the pointer"
        );
        let toolbar = bounds(window, part(id, "actions"), cx);
        let root = bounds(window, id.into(), cx);
        assert!(
            toolbar.top() >= root.top() && toolbar.right() <= root.right(),
            "{id}'s toolbar {toolbar:?} stays inside it, {root:?}"
        );
        for covered in [words, "text"] {
            let covered_bounds = bounds(window, part(id, covered), cx);
            if covered == "header" {
                // Beside the name, which stops short of it.
                let name = bounds(window, part(id, "name"), cx);
                assert!(!overlap(toolbar, name), "{id}'s toolbar covers its name");
                assert!(!overlap(toolbar, bounds(window, part(id, "time"), cx)));
            } else {
                assert!(
                    !overlap(toolbar, covered_bounds),
                    "{id}'s toolbar {toolbar:?} covers its {covered} {covered_bounds:?}"
                );
            }
        }
    }
    let after: Vec<_> = ["named", "more", "asked", "newest"]
        .into_iter()
        .map(|id| bounds(window, id.into(), cx))
        .collect();
    assert_eq!(before, after, "nothing moves as a toolbar shows");

    // The newest reply's row sits under its words, in sight.
    assert!(actions_shown(window, "newest", cx));
    assert!(
        bounds(window, part("newest", "actions"), cx).top()
            >= bounds(window, part("newest", "body"), cx).bottom()
    );
}

/// The space between two senders' messages is the same whether the one
/// before has actions or not, and a note gets that space too; a message
/// that continues a run sits closer.
#[gpui_kit::test]
async fn messages_are_spaced_alike(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        div()
            .child(
                ChatMessage::new("asked", ChatRole::User)
                    .text("Hello?")
                    .copy_text("Hello?"),
            )
            .child(ChatMessage::new("answer", ChatRole::Assistant).text("Hi."))
            .child(ChatMessage::new("asked-again", ChatRole::User).text("And?"))
            .child(ChatMessage::new("answer-again", ChatRole::Assistant).text("Yes."))
            .child(
                ChatMessage::new("more", ChatRole::Assistant)
                    .text("More.")
                    .continued(true),
            )
            .child(ChatMessage::new("note", ChatRole::System).text("Model changed"))
            .into_any_element()
    })
    .await;

    // From the bottom of one message's words to the top of the next's.
    let gap = |above: (&'static str, &'static str),
               below: (&'static str, &'static str),
               cx: &mut TestAppContext| {
        let top = bounds(window, part(below.0, below.1), cx).top();
        top - bounds(window, part(above.0, above.1), cx).bottom()
    };
    let with_actions = gap(("asked", "bubble"), ("answer", "body"), cx);
    let without = gap(("asked-again", "bubble"), ("answer-again", "body"), cx);
    assert_eq!(
        with_actions, without,
        "the actions take no room between them"
    );
    let run = gap(("answer-again", "body"), ("more", "body"), cx);
    assert!(
        run < without,
        "a run sits closer: {run:?} against {without:?}"
    );
    let note = gap(("more", "body"), ("note", "note"), cx);
    assert_eq!(note, without, "a note is spaced as another sender is");
}

#[gpui_kit::test]
async fn copy_puts_the_given_text_on_the_clipboard(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let copied = Rc::new(RefCell::new(Vec::<SharedString>::new()));
    let seen = copied.clone();
    let window = open(Motion::Off, cx, move |_, _| {
        let seen = seen.clone();
        ChatMessage::new("reply", ChatRole::Assistant)
            .markdown("**Bold** words")
            .copy_text("**Bold** words")
            .on_copied(move |text, _, _| seen.borrow_mut().push(text.clone()))
            .latest(true)
            .into_any_element()
    })
    .await;

    with_window(window, cx, |window, cx| {
        window.click(part("reply", "copy"), cx)
    });
    settle(window, cx);
    let clipboard = cx
        .update(|cx| cx.read_from_clipboard())
        .and_then(|item| item.text());
    assert_eq!(clipboard.as_deref(), Some("**Bold** words"));
    assert_eq!(copied.borrow().as_slice(), ["**Bold** words"]);
}

#[gpui_kit::test]
async fn retry_and_edit_run_what_the_app_gave(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let pressed = Rc::new(RefCell::new(Vec::<&'static str>::new()));
    let log = pressed.clone();
    let window = open(Motion::Off, cx, move |_, _| {
        let on = |what: &'static str| {
            let log = log.clone();
            move |_: &ClickEvent, _: &mut Window, _: &mut App| log.borrow_mut().push(what)
        };
        div()
            .child(
                ChatMessage::new("asked", ChatRole::User)
                    .text("Hello?")
                    .on_edit(on("edit"))
                    .latest(true),
            )
            .child(
                ChatMessage::new("reply", ChatRole::Assistant)
                    .text("Hi.")
                    .on_retry(on("retry"))
                    .latest(true),
            )
            .child(
                ChatMessage::new("failure", ChatRole::Error)
                    .text("The model is busy")
                    .on_retry(on("retry the error")),
            )
            .into_any_element()
    })
    .await;

    for id in [
        part("asked", "edit"),
        part("reply", "retry"),
        part("failure", "retry"),
    ] {
        with_window(window, cx, |window, cx| window.click(id, cx));
        settle(window, cx);
    }
    assert_eq!(
        pressed.borrow().as_slice(),
        ["edit", "retry", "retry the error"]
    );
    // An error's Retry says what it does in words, always in sight.
    with_window(window, cx, |window, _| {
        assert_eq!(window.find(part("failure", "retry")).label(), Some("Retry"));
    });
}

#[gpui_kit::test]
async fn a_screen_reader_meets_each_message_as_a_group_named_by_who_and_when(
    cx: &mut TestAppContext,
) {
    let locale = crate::test_locale("en");
    let window = open(Motion::Off, cx, |_, _| {
        div()
            .child(
                ChatMessage::new("asked", ChatRole::User)
                    .text("What changed?")
                    .time("9:41"),
            )
            .child(
                ChatMessage::new("reply", ChatRole::Assistant)
                    .name("Claude")
                    .time("9:41")
                    .full_time("Tuesday 22 December 2026, 9:41")
                    .text("Tables sort by column now.")
                    // Hidden from the eye, not from the ear.
                    .continued(true),
            )
            .child(ChatMessage::new("aside", ChatRole::System).text("Model changed"))
            .child(ChatMessage::new("failure", ChatRole::Error).text("The model is busy"))
            // An error that says nothing more is still said in words.
            .child(ChatMessage::new("silent", ChatRole::Error))
            .into_any_element()
    })
    .await;
    let mut reader = VisualTestContext::from_window(window, cx);
    reader.simulate_accessibility_activation();
    settle(window, cx);

    with_window(window, cx, |window, _| {
        for (id, label) in [
            ("asked", "You, 9:41"),
            ("reply", "Claude, 9:41"),
            ("aside", "Note"),
            ("failure", "Error"),
        ] {
            let message = window.find(id);
            assert_eq!(message.role(), Some(Role::Group), "{id}");
            assert_eq!(message.label(), Some(label), "{id}");
        }
        assert_eq!(
            window.find("reply").description(),
            Some("Tuesday 22 December 2026, 9:41")
        );
        let words = window.find(part("asked", "text"));
        assert_eq!(words.role(), Some(Role::Paragraph));
        assert_eq!(words.label(), Some("What changed?"));
        assert_eq!(
            window.find(part("silent", "text")).label(),
            Some("The reply didn't come through")
        );
    });
    let tree = reader
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("a tree was captured");
    for wanted in [
        "Claude, 9:41",
        "Tables sort by column now.",
        "The model is busy",
    ] {
        assert!(
            tree.contains(wanted),
            "a screen reader hears {wanted:?}: {tree}"
        );
    }

    locale.set("zh-CN");
    redraw(window, cx);
    with_window(window, cx, |window, _| {
        assert_eq!(window.find("asked").label(), Some("你，9:41"));
        assert_eq!(window.find("reply").label(), Some("Claude，9:41"));
        assert_eq!(window.find("aside").label(), Some("提示"));
    });
}

/// The words of every live region in the tree a screen reader has now.
fn announcements(reader: &mut VisualTestContext) -> Vec<String> {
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

/// A conversation whose reply is written into a state.
struct Conversation {
    reply: Entity<MarkdownState>,
}

impl Render for Conversation {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().w(px(COLUMN)).child(
            ChatMessage::new("reply", ChatRole::Assistant)
                .name("Claude")
                .reply(&self.reply)
                .latest(true),
        )
    }
}

async fn open_conversation(
    motion: Motion,
    cx: &mut TestAppContext,
) -> (AnyWindowHandle, Entity<MarkdownState>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(motion), cx);
    });
    let reply = cx.new(MarkdownState::new);
    let drawn = reply.clone();
    let (window, _) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(720.), px(480.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |_, cx| cx.new(|_| Conversation { reply: drawn }),
            )
        })
        .await
        .expect("open test window");
    (window, reply)
}

#[gpui_kit::test]
async fn a_reply_is_announced_once_when_it_is_done_and_never_piece_by_piece(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    let (window, reply) = open_conversation(Motion::Off, cx).await;
    let mut reader = VisualTestContext::from_window(window, cx);
    reader.simulate_accessibility_activation();
    settle(window, cx);
    assert!(announcements(&mut reader).is_empty());

    let mut heard = Vec::new();
    for piece in [
        "Here ",
        "is ",
        "the ",
        "**plan**",
        ".\n\n",
        "```rust\nfn main() {}\n```\n",
    ] {
        reply.update(cx, |reply, cx| reply.push(piece, cx));
        settle(window, cx);
        heard.extend(announcements(&mut reader));
    }
    assert!(heard.is_empty(), "nothing is said as it streams: {heard:?}");
    assert!(has(window, part("reply", "working"), cx));

    reply.update(cx, |reply, cx| reply.finish(cx));
    settle(window, cx);
    assert_eq!(announcements(&mut reader), ["Claude finished replying"]);
    assert!(!has(window, part("reply", "working"), cx));
    // Drawn again and again, it is the same words: said once.
    for _ in 0..3 {
        redraw(window, cx);
        assert_eq!(announcements(&mut reader), ["Claude finished replying"]);
    }
    // And then it goes, so that a reader going through the conversation
    // later does not meet it.
    cx.executor()
        .advance_clock(SAID_FOR + Duration::from_millis(50));
    settle(window, cx);
    assert!(announcements(&mut reader).is_empty());

    // Asked again, it is news again when it is done.
    reply.update(cx, |reply, cx| {
        reply.clear(cx);
        reply.push("Again.", cx);
    });
    settle(window, cx);
    assert!(announcements(&mut reader).is_empty());
    reply.update(cx, |reply, cx| reply.finish(cx));
    settle(window, cx);
    assert_eq!(announcements(&mut reader), ["Claude finished replying"]);
}

#[gpui_kit::test]
async fn an_error_is_announced_at_once_and_only_once(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let failed = Rc::new(Cell::new(false));
    let flag = failed.clone();
    let window = open(Motion::Off, cx, move |_, _| {
        let column = div().child(ChatMessage::new("asked", ChatRole::User).text("Hello?"));
        if flag.get() {
            column.child(ChatMessage::new("failure", ChatRole::Error).text("The model is busy"))
        } else {
            column
        }
        .into_any_element()
    })
    .await;
    let mut reader = VisualTestContext::from_window(window, cx);
    reader.simulate_accessibility_activation();
    settle(window, cx);
    assert!(announcements(&mut reader).is_empty());

    failed.set(true);
    redraw(window, cx);
    assert_eq!(announcements(&mut reader), ["The model is busy"]);
    for _ in 0..3 {
        redraw(window, cx);
        assert_eq!(announcements(&mut reader), ["The model is busy"]);
    }
    cx.executor()
        .advance_clock(SAID_FOR + Duration::from_millis(50));
    settle(window, cx);
    assert!(announcements(&mut reader).is_empty());
    redraw(window, cx);
    assert!(announcements(&mut reader).is_empty(), "not said again");
}

#[gpui_kit::test]
async fn with_less_motion_nothing_moves(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    // Full first: in a test nothing reads the system's own choice, so the
    // look going back to it after less motion would keep the less.
    for (motion, moves) in [
        (Motion::Full, true),
        (Motion::Off, false),
        (Motion::Reduced, false),
    ] {
        let window = open(motion, cx, |_, _| {
            ChatMessage::new("reply", ChatRole::Assistant)
                .text("Thinking")
                .streaming(true)
                .into_any_element()
        })
        .await;
        assert!(has(window, part("reply", "working"), cx));
        let frames = with_window(window, cx, |window, cx| window.simulate_next_frame(cx));
        assert_eq!(frames > 0, moves, "{motion:?}: {frames} frames asked for");
    }
}

#[::core::prelude::v1::test]
fn every_word_is_written_in_both_languages() {
    let _locale = crate::test_locale("en");
    let keys = [
        "chat.you",
        "chat.assistant",
        "chat.system",
        "chat.error",
        "chat.replying",
        "chat.failed",
        "chat.copy",
        "chat.edit",
    ];
    for locale in ["en", "zh-CN"] {
        for key in keys {
            let words = rust_i18n::t!(key, locale = locale);
            assert_ne!(words, key, "{key} has no {locale} words");
            assert!(!words.is_empty());
        }
        let said = rust_i18n::t!("chat.said_at", locale = locale, who = "A", time = "B");
        assert!(said.contains('A') && said.contains('B'), "{locale}: {said}");
        let finished = rust_i18n::t!("chat.finished", locale = locale, who = "A");
        assert!(finished.contains('A'), "{locale}: {finished}");
    }
    // The two languages differ, so neither falls back to the other.
    assert_ne!(
        rust_i18n::t!("chat.copy", locale = "en"),
        rust_i18n::t!("chat.copy", locale = "zh-CN")
    );
}

/// WCAG's contrast between two colours, from 1 to 21.
fn contrast(one: Hsla, other: Hsla) -> f32 {
    let luminance = |colour: Hsla| {
        let rgb = Rgba::from(colour);
        let lit = |part: f32| {
            if part <= 0.040_45 {
                part / 12.92
            } else {
                ((part + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lit(rgb.r) + 0.7152 * lit(rgb.g) + 0.0722 * lit(rgb.b)
    };
    let (a, b) = (luminance(one), luminance(other));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

#[gpui_kit::test]
async fn each_role_is_readable_in_every_look(cx: &mut TestAppContext) {
    cx.update(gpui_kit::init);
    for &mode in Mode::ALL {
        for &accent in Accent::ALL {
            for &tone in Tone::ALL {
                cx.update(|cx| {
                    let look = Look::default()
                        .with_mode(mode)
                        .with_accent(accent)
                        .with_tone(tone);
                    neo_look::choose(look, cx);
                    let theme = gpui_kit::component::ActiveTheme::theme(cx);
                    let bubble = tint(cx);
                    let (panel, _) = danger_tint(cx);
                    let at = format!("{mode:?}, {accent:?}, {tone:?}");
                    for (what, ink, under, least) in [
                        // Words, at AA.
                        ("a person's words", theme.foreground, bubble, 4.5),
                        ("an error's words", theme.foreground, panel, 4.5),
                        ("a note", theme.muted_foreground, theme.background, 4.5),
                        (
                            "an icon avatar",
                            theme.primary_foreground,
                            theme.primary,
                            4.5,
                        ),
                        // Marks, at the 3:1 a picture needs.
                        ("an error's icon", theme.danger, panel, 3.),
                    ] {
                        let ratio = contrast(ink, under);
                        assert!(ratio >= least, "{what} at {ratio:.2}:1 ({at})");
                    }
                });
            }
        }
    }
}
