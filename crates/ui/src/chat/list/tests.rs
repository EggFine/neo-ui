// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A conversation's list as a reader meets it: only the messages in view are
//! built; it starts at the newest and follows it, a new message and a reply
//! growing as it streams alike; scrolled up, it stays put whatever comes;
//! the jump button, End and the other keys; older messages coming in above;
//! what a screen reader meets and hears.

use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::time::Duration;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::test::{TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    AnyWindowHandle, App, AppContext as _, Bounds, Context, ElementId, Entity,
    InteractiveElement as _, IntoElement, ParentElement as _, Pixels, Render, Role, ScrollDelta,
    Styled as _, TestAppContext, VisualTestContext, Window, WindowBounds, WindowOptions, div,
    point, px, size,
};
use neo_look::{CONTROL, Look, Motion, SLOW};

use super::element::step_for;
use super::state::Step;
use super::{ChatList, ChatListState};
use crate::chat::{ChatMessage, ChatRole};
use crate::markdown::MarkdownState;

/// How wide and how tall the list is.
const WIDE: f32 = 600.;
const TALL: f32 = 400.;
/// How tall each plain message is.
const ROW: f32 = 40.;

/// One message of a conversation the tests draw: its own key, and how tall
/// it is, or what it says.
#[derive(Clone)]
struct Said {
    key: usize,
    tall: f32,
    /// Drawn as an error message when set, with these words.
    error: Option<&'static str>,
    /// Drawn as a person's words with a copy button when set.
    words: Option<&'static str>,
}

impl Said {
    fn plain(key: usize) -> Self {
        Self {
            key,
            tall: ROW,
            error: None,
            words: None,
        }
    }
}

/// A view with one conversation in it, which counts the messages it builds
/// and the times the top was reached.
struct Talk {
    list: Entity<ChatListState>,
    said: Rc<RefCell<Vec<Said>>>,
    built: Rc<RefCell<Vec<usize>>>,
    reached: Rc<Cell<usize>>,
    /// The streamed reply, drawn as the newest message when set.
    reply: Option<Entity<MarkdownState>>,
}

impl Render for Talk {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let said = self.said.clone();
        let built = self.built.clone();
        let reached = self.reached.clone();
        let reply = self.reply.clone();
        div().w(px(WIDE)).h(px(TALL)).child(
            ChatList::new("talk", &self.list, move |ix, _, _| {
                built.borrow_mut().push(ix);
                let said = said.borrow();
                let count = said.len();
                let message = said[ix].clone();
                if let (Some(reply), true) = (&reply, ix + 1 == count) {
                    return ChatMessage::new(("message", message.key), ChatRole::Assistant)
                        .name("Claude")
                        .reply(reply)
                        .into_any_element();
                }
                if let Some(words) = message.error {
                    return ChatMessage::new(("message", message.key), ChatRole::Error)
                        .text(words)
                        .into_any_element();
                }
                if let Some(words) = message.words {
                    return ChatMessage::new(("message", message.key), ChatRole::User)
                        .text(words)
                        .copy_text(words)
                        .into_any_element();
                }
                div()
                    .id(("message", message.key))
                    .test_support()
                    .w_full()
                    .h(px(message.tall))
                    .into_any_element()
            })
            .empty(div().id("nothing").test_support().child("Nothing yet"))
            .on_reach_top(move |_, _| reached.set(reached.get() + 1)),
        )
    }
}

/// What a test holds of an open conversation.
struct Open {
    window: AnyWindowHandle,
    list: Entity<ChatListState>,
    said: Rc<RefCell<Vec<Said>>>,
    built: Rc<RefCell<Vec<usize>>>,
    reached: Rc<Cell<usize>>,
    reply: Option<Entity<MarkdownState>>,
}

impl Open {
    /// Adds `count` plain messages at the end, and tells the list.
    fn push(&self, count: usize, cx: &mut TestAppContext) {
        self.add(count, None, cx);
    }

    fn add(&self, count: usize, error: Option<&'static str>, cx: &mut TestAppContext) {
        {
            let mut said = self.said.borrow_mut();
            let next = said
                .iter()
                .map(|said| said.key)
                .max()
                .map_or(0, |key| key + 1);
            for key in next..next + count {
                said.push(Said {
                    error,
                    ..Said::plain(key)
                });
            }
        }
        self.list.update(cx, |list, cx| list.push(count, cx));
        settle(self.window, cx);
    }

    /// Adds `count` plain messages at the start, older than any, and tells
    /// the list.
    fn prepend(&self, count: usize, cx: &mut TestAppContext) {
        {
            let mut said = self.said.borrow_mut();
            let first = said.iter().map(|said| said.key).min().unwrap_or(0);
            let older: Vec<Said> = (0..count)
                .map(|n| Said::plain(first + 100_000 + n))
                .collect();
            said.splice(0..0, older);
        }
        self.list.update(cx, |list, cx| list.prepend(count, cx));
        settle(self.window, cx);
    }

    /// The first message wholly in view and where it is, of a conversation
    /// whose keys are their places.
    fn in_view(&self, cx: &mut TestAppContext) -> (usize, Bounds<Pixels>) {
        let view = self.view(cx);
        let count = self.said.borrow().len();
        let keys: Vec<usize> = self.said.borrow().iter().map(|said| said.key).collect();
        (0..count)
            .find_map(|ix| {
                let found = self.message(keys[ix], cx)?;
                (found.top() >= view.top()).then_some((keys[ix], found))
            })
            .expect("a message in view")
    }

    /// How far down the conversation the view is, from where its plain
    /// messages are drawn: the same whichever is looked at.
    fn scrolled(&self, cx: &mut TestAppContext) -> Pixels {
        let (key, found) = self.in_view(cx);
        px(ROW) * key as f32 - (found.top() - self.view(cx).top())
    }

    fn last_key(&self) -> usize {
        self.said.borrow().last().map_or(0, |said| said.key)
    }

    /// Where the list's messages are drawn.
    fn view(&self, cx: &mut TestAppContext) -> Bounds<Pixels> {
        bounds(self.window, part("messages"), cx)
    }

    /// Where the message with `key` is drawn, if it is.
    fn message(&self, key: usize, cx: &mut TestAppContext) -> Option<Bounds<Pixels>> {
        with_window(self.window, cx, |window, _| {
            window
                .try_find(("message", key))
                .map(|found| found.bounds())
        })
    }

    /// Whether the newest message ends at the foot of the view.
    fn at_end(&self, cx: &mut TestAppContext) -> bool {
        let view = self.view(cx);
        let foot = self.foot(cx);
        self.message(self.last_key(), cx)
            .is_some_and(|last| (last.bottom() + foot - view.bottom()).abs() < px(1.))
    }

    /// The room under the newest message, inside the list: a rem.
    fn foot(&self, cx: &mut TestAppContext) -> Pixels {
        self.rem(cx)
    }

    fn rem(&self, cx: &mut TestAppContext) -> Pixels {
        with_window(self.window, cx, |window, _| window.rem_size())
    }

    /// How far an arrow key scrolls the list.
    fn line(&self, cx: &mut TestAppContext) -> Pixels {
        CONTROL.to_pixels(self.rem(cx))
    }

    /// Scrolls the view up by `by` (down, less than nothing), as a wheel or
    /// a touchpad does.
    fn wheel_up(&self, by: f32, cx: &mut TestAppContext) {
        with_window(self.window, cx, |window, cx| {
            window.scroll(
                part("messages"),
                ScrollDelta::Pixels(point(px(0.), px(by))),
                cx,
            )
        });
        settle(self.window, cx);
    }

    fn jump_shown(&self, cx: &mut TestAppContext) -> bool {
        has(self.window, part("jump"), cx)
    }

    fn jump_label(&self, cx: &mut TestAppContext) -> Option<String> {
        with_window(self.window, cx, |window, _| {
            window.find(part("jump")).label().map(str::to_string)
        })
    }

    fn following(&self, cx: &mut TestAppContext) -> bool {
        self.list.read_with(cx, |list, _| list.is_following())
    }
}

async fn open(motion: Motion, said: Vec<Said>, cx: &mut TestAppContext) -> Open {
    open_with(motion, said, None, cx).await
}

async fn open_with(
    motion: Motion,
    said: Vec<Said>,
    reply: Option<&str>,
    cx: &mut TestAppContext,
) -> Open {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(motion), cx);
    });
    let count = said.len();
    let list = cx.new(|cx| ChatListState::new(count, cx));
    let said = Rc::new(RefCell::new(said));
    let built = Rc::new(RefCell::new(Vec::new()));
    let reached = Rc::new(Cell::new(0));
    let reply = reply.map(|text| {
        cx.new(|cx| {
            let mut reply = MarkdownState::new(cx);
            reply.push(text, cx);
            reply
        })
    });
    let talk = Talk {
        list: list.clone(),
        said: said.clone(),
        built: built.clone(),
        reached: reached.clone(),
        reply: reply.clone(),
    };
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
                move |_, cx| cx.new(|_| talk),
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    Open {
        window,
        list,
        said,
        built,
        reached,
        reply,
    }
}

fn plain(count: usize) -> Vec<Said> {
    (0..count).map(Said::plain).collect()
}

/// Draws a frame, letting what was started run.
fn frame(window: AnyWindowHandle, cx: &mut TestAppContext) {
    cx.update_window(window, |_, window, cx| {
        gpui_kit::base::test_support::begin_frame(window);
        window.render_frame(cx);
    })
    .expect("window is open");
    cx.run_until_parked();
}

/// Draws a few frames, letting what was started between them run.
fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
    for _ in 0..4 {
        frame(window, cx);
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

fn part(name: &'static str) -> ElementId {
    (ElementId::from("talk"), name).into()
}

fn bounds(window: AnyWindowHandle, id: ElementId, cx: &mut TestAppContext) -> Bounds<Pixels> {
    with_window(window, cx, |window, _| window.find(id).bounds())
}

fn has(window: AnyWindowHandle, id: ElementId, cx: &mut TestAppContext) -> bool {
    with_window(window, cx, |window, _| window.try_find(id).is_some())
}

fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    with_window(window, cx, |window, cx| window.press(key, cx));
    settle(window, cx);
}

fn focused(window: AnyWindowHandle, id: ElementId, cx: &mut TestAppContext) -> bool {
    with_window(window, cx, |window, _| {
        window.try_find(id).and_then(|found| found.focused()) == Some(true)
    })
}

/// Moves the focus to the list, its first stop.
fn focus_list(open: &Open, cx: &mut TestAppContext) {
    press("tab", open.window, cx);
    assert!(
        focused(open.window, part("messages"), cx),
        "Tab reaches the list"
    );
}

/// The messages built since the count was last cleared, each once.
fn built(open: &Open) -> Vec<usize> {
    let mut built = open.built.borrow().clone();
    built.sort_unstable();
    built.dedup();
    built
}

#[gpui_kit::test]
async fn only_the_messages_in_view_are_built(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(10_000), cx).await;
    let distinct = built(&open);
    // A view of ten, and as much again above it, measured ahead.
    assert!(
        distinct.len() <= 30,
        "{} of 10,000 messages built: {distinct:?}",
        distinct.len()
    );
    assert!(
        distinct.iter().all(|ix| *ix >= 9_950),
        "only the newest are built: {distinct:?}"
    );
    let calls = open.built.borrow().len();
    assert!(calls < 400, "built {calls} times in all");

    // Scrolling builds the ones it brings into view, not the rest.
    open.built.borrow_mut().clear();
    open.wheel_up(TALL, cx);
    let distinct = built(&open);
    assert!(distinct.len() <= 40, "{distinct:?}");
    assert!(distinct.iter().all(|ix| *ix >= 9_900), "{distinct:?}");
}

#[gpui_kit::test]
async fn it_starts_at_the_newest_message(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(200), cx).await;
    assert!(open.at_end(cx), "the newest message is at the foot");
    assert!(open.message(0, cx).is_none(), "the oldest is far above");
    assert!(open.following(cx));
    assert!(!open.jump_shown(cx), "no jump button at the end");
}

#[gpui_kit::test]
async fn a_new_message_at_the_end_keeps_the_end_in_view(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(200), cx).await;
    for _ in 0..3 {
        open.push(1, cx);
        assert!(open.at_end(cx), "the new message is at the foot");
    }
    open.push(30, cx);
    assert!(open.at_end(cx), "many at once too");
    assert_eq!(open.list.read_with(cx, |list, _| list.unseen()), 0);
    assert!(!open.jump_shown(cx));
}

#[gpui_kit::test]
async fn a_reply_growing_at_the_end_stays_in_view_with_no_call(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let said = plain(101);
    let open = open_with(Motion::Off, said, Some("Here is the plan.\n\n"), cx).await;
    let reply = open.reply.clone().expect("a reply");
    let view = open.view(cx);
    let foot = open.foot(cx);
    let first = open.message(100, cx).expect("the reply is in view");
    for line in 0..20 {
        reply.update(cx, |reply, cx| {
            reply.push(&format!("{line}. A step of the plan, written out.\n\n"), cx)
        });
        settle(open.window, cx);
        let now = open.message(100, cx).expect("still in view");
        assert!(
            (now.bottom() + foot - view.bottom()).abs() < px(1.),
            "after line {line} the reply still ends at the foot: {now:?} in {view:?}"
        );
    }
    let last = open.message(100, cx).expect("in view");
    assert!(
        last.size.height > first.size.height + px(200.),
        "it grew: {first:?} to {last:?}"
    );
    assert!(open.following(cx));
}

#[gpui_kit::test]
async fn scrolled_up_it_stays_put_whatever_comes(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(200), cx).await;
    open.wheel_up(600., cx);
    assert!(!open.following(cx));
    let read = 180;
    let before = open.message(read, cx).expect("a message in view");
    open.push(1, cx);
    open.push(5, cx);
    let after = open.message(read, cx).expect("still in view");
    assert_eq!(before, after, "the message being read did not move");
    assert!(!open.at_end(cx));
    assert_eq!(open.list.read_with(cx, |list, _| list.unseen()), 6);
}

#[gpui_kit::test]
async fn the_jump_button_shows_away_from_the_end_and_brings_it_back(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(200), cx).await;
    assert!(!open.jump_shown(cx));
    open.wheel_up(600., cx);
    assert!(open.jump_shown(cx), "shown once away from the end");
    let jump = bounds(open.window, part("jump"), cx);
    let view = open.view(cx);
    assert!(
        (jump.center().x - view.center().x).abs() < px(1.) && jump.bottom() < view.bottom(),
        "at the bottom, in the middle: {jump:?} in {view:?}"
    );
    assert_eq!(open.jump_label(cx).as_deref(), Some("Jump to latest"));
    open.push(1, cx);
    assert_eq!(
        open.jump_label(cx).as_deref(),
        Some("Jump to latest, 1 new message")
    );
    open.push(2, cx);
    assert!(has(open.window, part("unseen"), cx), "the count shows");
    assert_eq!(
        open.jump_label(cx).as_deref(),
        Some("Jump to latest, 3 new messages")
    );

    with_window(open.window, cx, |window, cx| window.click(part("jump"), cx));
    settle(open.window, cx);
    assert!(open.at_end(cx), "pressed, it goes to the newest");
    assert!(!open.jump_shown(cx), "and goes");
    assert_eq!(open.list.read_with(cx, |list, _| list.unseen()), 0);
    open.push(1, cx);
    assert!(open.at_end(cx), "and follows again");
}

#[gpui_kit::test]
async fn the_jump_button_is_reached_from_the_keyboard(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(200), cx).await;
    focus_list(&open, cx);
    press("pageup", open.window, cx);
    assert!(open.jump_shown(cx));
    press("tab", open.window, cx);
    assert!(focused(open.window, part("jump"), cx), "Tab goes on to it");
    press("enter", open.window, cx);
    assert!(open.at_end(cx));
    assert!(!open.jump_shown(cx));
    assert!(
        focused(open.window, part("messages"), cx),
        "the focus goes back to the list, not out of the window"
    );
}

#[gpui_kit::test]
async fn keys_scroll_the_list_and_end_follows_again(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(200), cx).await;
    focus_list(&open, cx);
    let line = open.line(cx);
    let at = open.scrolled(cx);

    press("pageup", open.window, cx);
    let up = open.scrolled(cx);
    assert!(
        (at - up - (px(TALL) - line)).abs() < px(1.),
        "Page Up moves a view less a line: {at:?} to {up:?}"
    );
    assert!(!open.following(cx));

    press("up", open.window, cx);
    let lined = open.scrolled(cx);
    assert!(
        (up - lined - line).abs() < px(1.),
        "Up moves a line: {up:?} to {lined:?}"
    );
    press("down", open.window, cx);
    press("pagedown", open.window, cx);
    let back = open.scrolled(cx);
    assert!((back - at).abs() < px(1.), "Page Down comes back: {back:?}");

    press("home", open.window, cx);
    assert_eq!(open.in_view(cx).0, 0, "Home shows the first");
    press("end", open.window, cx);
    assert!(open.at_end(cx), "End shows the newest");
    assert!(open.following(cx));
    open.push(2, cx);
    assert!(open.at_end(cx), "and follows the conversation again");
}

#[::core::prelude::v1::test]
fn keys_with_a_modifier_are_left_alone() {
    use gpui_kit::Keystroke;
    let rem = px(16.);
    let key = |text: &'static str| Keystroke::parse(text).expect("a key");
    assert_eq!(step_for(&key("end"), rem), Some(Step::End));
    assert_eq!(step_for(&key("home"), rem), Some(Step::Top));
    assert_eq!(step_for(&key("ctrl-end"), rem), None);
    assert_eq!(step_for(&key("shift-pagedown"), rem), None);
    assert_eq!(step_for(&key("a"), rem), None);
}

#[gpui_kit::test]
async fn older_messages_come_in_above_without_moving_the_one_read(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(200), cx).await;
    open.wheel_up(1_000., cx);
    let (read, before) = open.in_view(cx);
    open.prepend(50, cx);
    assert_eq!(open.list.read_with(cx, |list, _| list.len()), 250);
    let after = open.message(read, cx).expect("still in view");
    assert_eq!(before, after, "the message read stays where it was");

    // At the end, the end stays in view.
    scroll_to_end(&open, cx);
    open.prepend(20, cx);
    assert!(open.at_end(cx));
}

fn scroll_to_end(open: &Open, cx: &mut TestAppContext) {
    open.list.update(cx, |list, cx| list.scroll_to_end(cx));
    settle(open.window, cx);
}

#[gpui_kit::test]
async fn the_focus_in_a_message_stays_as_older_ones_come_in(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let said = (0..60)
        .map(|key| Said {
            words: Some("A question"),
            ..Said::plain(key)
        })
        .collect();
    let open = open(Motion::Off, said, cx).await;
    focus_list(&open, cx);
    press("tab", open.window, cx);
    let copy_of = |key: usize| -> ElementId { (ElementId::from(("message", key)), "copy").into() };
    let holder = (0..60)
        .find(|key| focused(open.window, copy_of(*key), cx))
        .expect("Tab goes on into a message's buttons");
    open.prepend(10, cx);
    assert!(
        focused(open.window, copy_of(holder), cx),
        "the same button still has the focus"
    );
}

#[gpui_kit::test]
async fn a_reply_finished_in_the_list_is_said_once(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open_with(Motion::Off, plain(20), Some("Working on it"), cx).await;
    let reply = open.reply.clone().expect("a reply");
    let mut reader = VisualTestContext::from_window(open.window, cx);
    reader.simulate_accessibility_activation();
    settle(open.window, cx);
    reply.update(cx, |reply, cx| reply.push(", nearly there.", cx));
    settle(open.window, cx);
    assert!(
        announcements(&mut reader).is_empty(),
        "nothing while it streams"
    );
    reply.update(cx, |reply, cx| reply.finish(cx));
    settle(open.window, cx);
    assert_eq!(announcements(&mut reader), ["Claude finished replying"]);
    open.push(1, cx);
    let heard = announcements(&mut reader);
    assert!(
        heard.len() <= 1,
        "the list adds nothing of its own: {heard:?}"
    );
}

#[gpui_kit::test]
async fn reaching_the_top_is_told_once_each_time(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(200), cx).await;
    assert_eq!(open.reached.get(), 0, "not at the end");
    open.list.update(cx, |list, cx| list.scroll_to(0, cx));
    settle(open.window, cx);
    assert_eq!(open.reached.get(), 1, "told at the top");
    open.wheel_up(-100., cx);
    open.wheel_up(50., cx);
    settle(open.window, cx);
    assert_eq!(open.reached.get(), 1, "once, however it moves near the top");

    // Older messages come: near the top still, it is told again.
    open.prepend(3, cx);
    assert_eq!(open.reached.get(), 2, "the top is near again");
    // Far down and back up: told again.
    scroll_to_end(&open, cx);
    open.list.update(cx, |list, cx| list.scroll_to(0, cx));
    settle(open.window, cx);
    assert_eq!(open.reached.get(), 3);
}

#[gpui_kit::test]
async fn a_short_conversation_is_told_its_top_at_once(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(3), cx).await;
    assert_eq!(open.reached.get(), 1, "its top is in view from the start");
    settle(open.window, cx);
    assert_eq!(open.reached.get(), 1);
    assert!(!open.jump_shown(cx), "nothing to jump to");
}

#[gpui_kit::test]
async fn with_no_messages_it_shows_what_the_app_gave(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, Vec::new(), cx).await;
    let view = open.view(cx);
    let nothing = bounds(open.window, "nothing".into(), cx);
    assert!(
        (nothing.center().x - view.center().x).abs() < px(1.)
            && (nothing.center().y - view.center().y).abs() < px(1.),
        "centred: {nothing:?} in {view:?}"
    );
    assert_eq!(open.reached.get(), 0, "nothing to load above nothing");
    open.push(1, cx);
    assert!(!has(open.window, "nothing".into(), cx));
    assert!(open.message(0, cx).is_some());
}

#[gpui_kit::test]
async fn a_screen_reader_meets_a_list_of_messages_with_their_places(cx: &mut TestAppContext) {
    let locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(200), cx).await;
    let mut reader = VisualTestContext::from_window(open.window, cx);
    reader.simulate_accessibility_activation();
    settle(open.window, cx);
    with_window(open.window, cx, |window, _| {
        let list = window.find(part("messages"));
        assert_eq!(list.role(), Some(Role::List));
        assert_eq!(list.label(), Some("Conversation"));
        let items = window.find_all_by_role(Role::ListItem);
        assert!(
            !items.is_empty() && items.len() < 30,
            "{} items",
            items.len()
        );
    });
    let tree = reader
        .update(|window, _| window.debug_a11y_tree_json())
        .expect("a tree was captured");
    assert!(
        tree.contains("\"role\": \"List\""),
        "the list is in the tree: {tree}"
    );
    // Each item says where it is of how many: the newest, the 200th of 200.
    assert!(
        tree.contains("\"position_in_set\": 200,\n        \"size_of_set\": 200"),
        "{tree}"
    );
    assert!(!tree.contains("\"role\": \"Log\""), "not a live log");

    locale.set("zh-CN");
    open.list.update(cx, |_, cx| cx.notify());
    settle(open.window, cx);
    with_window(open.window, cx, |window, _| {
        assert_eq!(window.find(part("messages")).label(), Some("对话"));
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

#[gpui_kit::test]
async fn an_error_is_said_as_it_comes_not_when_it_was_there_or_scrolls_back(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    // An old error, in view from the start: history, not news.
    let mut said = plain(100);
    said.push(Said {
        error: Some("The model was busy"),
        ..Said::plain(100)
    });
    let open = open(Motion::Off, said, cx).await;
    let mut reader = VisualTestContext::from_window(open.window, cx);
    reader.simulate_accessibility_activation();
    settle(open.window, cx);
    assert!(
        announcements(&mut reader).is_empty(),
        "the old error says nothing"
    );

    // A new one is said as it comes.
    open.add(1, Some("The model is busy"), cx);
    assert_eq!(announcements(&mut reader), ["The model is busy"]);
    cx.executor()
        .advance_clock(crate::FEEDBACK_DEBOUNCE + Duration::from_millis(50));
    settle(open.window, cx);
    assert!(announcements(&mut reader).is_empty());

    // Out of view and back: not said again.
    open.wheel_up(2_000., cx);
    assert!(open.message(open.last_key(), cx).is_none());
    scroll_to_end(&open, cx);
    assert!(open.message(open.last_key(), cx).is_some());
    assert!(
        announcements(&mut reader).is_empty(),
        "scrolled back into view, it says nothing"
    );
}

#[gpui_kit::test]
async fn with_no_motion_the_jump_is_at_once_and_with_motion_it_glides(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    // Full first: in a test nothing reads the system's own choice, so the
    // look going back to it after less motion would keep the less.
    for (motion, glides) in [
        (Motion::Full, true),
        (Motion::Off, false),
        (Motion::Reduced, false),
    ] {
        let open = open(motion, plain(200), cx).await;
        open.wheel_up(300., cx);
        // The button fades in at full motion: let it.
        cx.executor().advance_clock(SLOW);
        settle(open.window, cx);
        assert!(open.jump_shown(cx), "{motion:?}");
        with_window(open.window, cx, |window, cx| window.click(part("jump"), cx));
        frame(open.window, cx);
        assert_eq!(
            open.list.read_with(cx, |list, _| list.is_gliding()),
            glides,
            "{motion:?}"
        );
        if glides {
            assert!(!open.at_end(cx), "on its way");
            for _ in 0..10 {
                cx.executor().advance_clock(SLOW / 8);
                settle(open.window, cx);
            }
        } else {
            settle(open.window, cx);
        }
        assert!(open.at_end(cx), "{motion:?}: there in the end");
        assert!(open.following(cx), "{motion:?}");
    }
}

#[gpui_kit::test]
async fn a_reset_shows_another_conversation_from_its_end(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(200), cx).await;
    open.wheel_up(800., cx);
    *open.said.borrow_mut() = (500..550).map(Said::plain).collect();
    open.list.update(cx, |list, cx| list.reset(50, cx));
    settle(open.window, cx);
    assert!(open.at_end(cx));
    assert!(!open.jump_shown(cx));
    assert_eq!(open.list.read_with(cx, |list, _| list.len()), 50);
}

#[gpui_kit::test]
async fn a_splice_past_the_end_is_cut_back(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let open = open(Motion::Off, plain(30), cx).await;
    open.said.borrow_mut().truncate(28);
    open.list.update(cx, |list, cx| list.splice(28..40, 0, cx));
    settle(open.window, cx);
    assert_eq!(open.list.read_with(cx, |list, _| list.len()), 28);
    assert!(open.at_end(cx));
}

#[::core::prelude::v1::test]
fn every_word_is_written_in_both_languages() {
    let _locale = crate::test_locale("en");
    for locale in ["en", "zh-CN"] {
        for key in ["chat.conversation", "chat.jump", "chat.jump_new_one"] {
            let words = rust_i18n::t!(key, locale = locale);
            assert_ne!(words, key, "{key} has no {locale} words");
            assert!(!words.is_empty());
        }
        let many = rust_i18n::t!("chat.jump_new", locale = locale, count = 7);
        assert!(many.contains('7'), "{locale}: {many}");
    }
    assert_ne!(
        rust_i18n::t!("chat.jump", locale = "en"),
        rust_i18n::t!("chat.jump", locale = "zh-CN")
    );
}
