// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The prompt box as a person uses it: how it grows, what Enter, Shift+Enter
//! and Ctrl+Enter do (and Enter in an input method's composition), the send
//! and stop button, pasting, dropping and choosing files, the chips and
//! their states, what a screen reader hears, and the words in each language.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use gpui_kit::InputEvent as _;
use gpui_kit::test::{TestInput, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, ClipboardEntry, ClipboardItem, Context, ElementId,
    ElementInputHandler, Entity, ExternalPaths, FileDropEvent, Focusable, Image, ImageFormat,
    IntoElement, ParentElement, Pixels, Render, Role, SharedString, Styled, Subscription,
    TestAppContext, VisualTestContext, Window, WindowBounds, WindowOptions, div, px, size,
};
use neo_look::{Look, Motion};

use super::prompt::{PromptInput, PromptInputEvent, PromptInputState, part};
use super::{AttachmentKind, AttachmentOrigin, AttachmentStatus, PromptAttachment, RefusalReason};

/// How wide the box is drawn.
const WIDTH: f32 = 480.;

/// A view that draws one prompt box and keeps what it said.
struct Harness {
    prompt: Entity<PromptInputState>,
    events: Vec<PromptInputEvent>,
    running: Option<bool>,
    attach: bool,
    label: Option<SharedString>,
    _events: Subscription,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let mut prompt = PromptInput::new(&self.prompt).attach_button(self.attach);
        if let Some(running) = self.running {
            prompt = prompt.running(running);
        }
        if let Some(label) = self.label.clone() {
            prompt = prompt.accessibility_label(label);
        }
        div().w(px(WIDTH)).p_4().child(prompt)
    }
}

type Make = Box<dyn FnOnce(PromptInputState) -> PromptInputState>;

async fn open_with(
    motion: Motion,
    attach: bool,
    cx: &mut TestAppContext,
    make: Make,
) -> (AnyWindowHandle, Entity<Harness>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        neo_look::choose(Look::default().with_motion(motion), cx);
    });
    let (window, harness) = cx
        .update(|cx| {
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                        Default::default(),
                        size(px(640.), px(640.)),
                    ))),
                    ..Default::default()
                },
                cx,
                move |window, cx| {
                    cx.new(|cx| {
                        let prompt = cx.new(|cx| make(PromptInputState::new(window, cx)));
                        let events = cx.subscribe(&prompt, |harness: &mut Harness, _, event, _| {
                            harness.events.push(event.clone());
                        });
                        Harness {
                            prompt,
                            events: Vec::new(),
                            running: None,
                            attach,
                            label: None,
                            _events: events,
                        }
                    })
                },
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    (window, harness)
}

async fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    open_with(Motion::Off, false, cx, Box::new(|state| state)).await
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

fn with_window<R>(
    window: AnyWindowHandle,
    cx: &mut TestAppContext,
    f: impl FnOnce(&mut Window, &mut App) -> R,
) -> R {
    cx.update_window(window, |_, window, cx| f(window, cx))
        .expect("window is open")
}

fn prompt(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Entity<PromptInputState> {
    cx.update(|cx| harness.read(cx).prompt.clone())
}

fn id(name: &'static str, harness: &Entity<Harness>, cx: &mut TestAppContext) -> ElementId {
    let state = prompt(harness, cx);
    part(name, state.entity_id())
}

/// Puts the caret in the words.
fn focus(window: AnyWindowHandle, harness: &Entity<Harness>, cx: &mut TestAppContext) {
    let state = prompt(harness, cx);
    with_window(window, cx, |window, cx| {
        state.update(cx, |state, cx| state.focus(window, cx));
    });
    settle(window, cx);
}

fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    with_window(window, cx, |window, cx| window.press(key, cx));
    settle(window, cx);
}

fn type_text(text: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    with_window(window, cx, |window, cx| window.input(text, cx));
    settle(window, cx);
}

fn click(target: ElementId, window: AnyWindowHandle, cx: &mut TestAppContext) {
    with_window(window, cx, |window, cx| window.click(target, cx));
    settle(window, cx);
}

fn text(harness: &Entity<Harness>, cx: &mut TestAppContext) -> String {
    let state = prompt(harness, cx);
    cx.update(|cx| state.read(cx).text(cx).to_string())
}

fn names(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<String> {
    let state = prompt(harness, cx);
    cx.update(|cx| {
        state
            .read(cx)
            .attachments()
            .iter()
            .map(|attachment| attachment.name().to_string())
            .collect()
    })
}

/// What the box said since the last time this was asked, and forgets it.
fn events(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<PromptInputEvent> {
    cx.update(|cx| harness.update(cx, |harness, _| std::mem::take(&mut harness.events)))
}

/// The events of `events` other than changes to the words.
fn deeds(events: Vec<PromptInputEvent>) -> Vec<PromptInputEvent> {
    events
        .into_iter()
        .filter(|event| *event != PromptInputEvent::Changed)
        .collect()
}

fn sent(events: &[PromptInputEvent]) -> Vec<(String, Vec<String>)> {
    events
        .iter()
        .filter_map(|event| match event {
            PromptInputEvent::Send(sent) => Some((
                sent.text.to_string(),
                sent.attachments
                    .iter()
                    .map(|attachment| attachment.name().to_string())
                    .collect(),
            )),
            _ => None,
        })
        .collect()
}

/// The words' field, as a screen reader meets it.
fn field_bounds(window: AnyWindowHandle, cx: &mut TestAppContext) -> Bounds<Pixels> {
    with_window(window, cx, |window, _| {
        let fields = window.find_all_by_role(Role::MultilineTextInput);
        assert_eq!(fields.len(), 1, "one field of words");
        fields[0].bounds()
    })
}

/// A file of `bytes` bytes named `name`, in a folder of this test's own.
fn file(folder: &Path, name: &str, bytes: usize) -> PathBuf {
    let path = folder.join(name);
    std::fs::write(&path, vec![b'x'; bytes]).expect("write a test file");
    path
}

/// A folder of the test's own, empty.
fn folder(test: &str) -> PathBuf {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let path = std::env::temp_dir().join(format!(
        "neo-prompt-{test}-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("make a test folder");
    path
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

fn picture() -> Image {
    Image::from_bytes(ImageFormat::Png, vec![0x89, b'P', b'N', b'G', 0, 1, 2, 3])
}

#[gpui_kit::test]
async fn the_box_grows_with_its_words_then_scrolls_inside(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) =
        open_with(Motion::Off, false, cx, Box::new(|state| state.max_lines(4))).await;
    let state = prompt(&harness, cx);
    let one = field_bounds(window, cx).size.height;
    let mut heights = Vec::new();
    for lines in [2, 3, 4, 12] {
        let words = vec!["line"; lines].join("\n");
        with_window(window, cx, |window, cx| {
            state.update(cx, |state, cx| state.set_text(words, window, cx));
        });
        settle(window, cx);
        heights.push(field_bounds(window, cx).size.height);
    }
    assert!(one > px(0.), "one line is drawn: {one:?}");
    assert!(
        heights[0] > one,
        "two lines are taller than one: {heights:?}"
    );
    assert!(
        heights[1] > heights[0],
        "three are taller still: {heights:?}"
    );
    assert!(heights[2] > heights[1], "four, the most: {heights:?}");
    assert!(
        (heights[3] - heights[2]).abs() < px(1.),
        "past four lines the box stops growing and scrolls: {heights:?}"
    );
    let line = heights[1] - heights[0];
    assert!(
        (one * 4. - heights[2]).abs() < px(2.) && (line - one).abs() < px(1.),
        "each line is one line high: {one:?} {heights:?}"
    );
}

#[gpui_kit::test]
async fn enter_sends_the_words_and_what_is_attached_and_empties_the_box(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let state = prompt(&harness, cx);
    let folder = folder("send");
    let report = file(&folder, "report.pdf", 1200);
    cx.update(|cx| {
        state.update(cx, |state, cx| {
            state.add_attachment(PromptAttachment::file(&report), cx);
        })
    });
    with_window(window, cx, |window, cx| {
        state.update(cx, |state, cx| {
            state.set_text("\n  \nWhat is in this report?  \n", window, cx)
        });
    });
    focus(window, &harness, cx);
    events(&harness, cx);
    press("enter", window, cx);
    let said = events(&harness, cx);
    assert_eq!(
        sent(&said),
        [(
            "What is in this report?".to_owned(),
            vec!["report.pdf".to_owned()]
        )],
        "the words without the blank lines before them or the space after"
    );
    assert_eq!(text(&harness, cx), "");
    assert!(names(&harness, cx).is_empty(), "the box is emptied");
    // Nothing more to send: Enter in the empty box does nothing at all.
    press("enter", window, cx);
    assert!(sent(&events(&harness, cx)).is_empty());
    assert_eq!(text(&harness, cx), "", "not even a new line");
}

#[gpui_kit::test]
async fn shift_enter_starts_a_new_line_and_sends_nothing(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    focus(window, &harness, cx);
    type_text("first", window, cx);
    press("shift-enter", window, cx);
    type_text("second", window, cx);
    assert_eq!(text(&harness, cx), "first\nsecond");
    assert!(sent(&events(&harness, cx)).is_empty());
}

#[gpui_kit::test]
async fn ctrl_or_cmd_enter_sends_too(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    focus(window, &harness, cx);
    type_text("Summarise this", window, cx);
    // Cmd on macOS, Ctrl elsewhere.
    press("secondary-enter", window, cx);
    assert_eq!(
        sent(&events(&harness, cx)),
        [("Summarise this".to_owned(), Vec::new())]
    );
    assert_eq!(text(&harness, cx), "");
}

#[gpui_kit::test]
async fn enter_while_an_input_method_composes_takes_the_composition_and_sends_nothing(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let state = prompt(&harness, cx);
    focus(window, &harness, cx);
    let field = cx.update(|cx| state.read(cx).field().clone());
    let bounds = field_bounds(window, cx);
    with_window(window, cx, |window, cx| {
        let mut ime = TestInput::new(ElementInputHandler::new(bounds, field.clone()), window);
        ime.compose_text(None, "nihao", Some(5..5), cx);
        assert_eq!(ime.marked_text_range(cx), Some(0..5), "composing");
    });
    settle(window, cx);
    press("enter", window, cx);
    assert!(
        sent(&events(&harness, cx)).is_empty(),
        "the Enter that ends a composition does not send"
    );
    assert_eq!(text(&harness, cx), "nihao", "what was composed stays");
    with_window(window, cx, |window, cx| {
        let mut ime = TestInput::new(ElementInputHandler::new(bounds, field.clone()), window);
        assert_eq!(ime.marked_text_range(cx), None, "and is composed no more");
    });
    // The next Enter sends it.
    press("enter", window, cx);
    assert_eq!(
        sent(&events(&harness, cx)),
        [("nihao".to_owned(), Vec::new())]
    );
}

#[gpui_kit::test]
async fn blank_words_do_not_send_and_the_send_button_says_it_cannot(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let send = id("neo-prompt-send", &harness, cx);
    let disabled = |window, cx: &mut TestAppContext| {
        let send = send.clone();
        with_window(window, cx, move |window, _| window.find(send).disabled())
    };
    assert_eq!(disabled(window, cx), Some(true), "nothing to send");
    focus(window, &harness, cx);
    type_text("   ", window, cx);
    press("shift-enter", window, cx);
    type_text("  ", window, cx);
    assert_eq!(disabled(window, cx), Some(true), "blank words are nothing");
    press("enter", window, cx);
    click(send.clone(), window, cx);
    assert!(sent(&events(&harness, cx)).is_empty());

    type_text("hi", window, cx);
    assert_ne!(disabled(window, cx), Some(true), "words can be sent");
    click(send.clone(), window, cx);
    // The blank line before the words goes; the indent of the first line of
    // words stays, as it may be code.
    assert_eq!(
        sent(&events(&harness, cx)),
        [("  hi".to_owned(), Vec::new())]
    );

    // An attachment alone can be sent too.
    let state = prompt(&harness, cx);
    cx.update(|cx| {
        state.update(cx, |state, cx| {
            state.add_attachment(PromptAttachment::text("notes"), cx);
        })
    });
    settle(window, cx);
    assert_ne!(disabled(window, cx), Some(true));
    click(send, window, cx);
    assert_eq!(
        sent(&events(&harness, cx)),
        [(String::new(), vec!["Pasted text".to_owned()])]
    );
}

#[gpui_kit::test]
async fn while_a_reply_is_written_the_send_button_stops_it_and_so_does_escape(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let state = prompt(&harness, cx);
    let send = id("neo-prompt-send", &harness, cx);
    focus(window, &harness, cx);
    type_text("Next question", window, cx);
    cx.update(|cx| state.update(cx, |state, cx| state.set_running(true, cx)));
    settle(window, cx);
    with_window(window, cx, |window, _| {
        let button = window.find(send.clone());
        assert_eq!(button.label(), Some("Stop"));
        assert_ne!(button.disabled(), Some(true));
    });
    events(&harness, cx);
    // Nothing is sent while it runs, and Enter breaks no line either.
    press("enter", window, cx);
    assert!(events(&harness, cx).is_empty());
    assert_eq!(text(&harness, cx), "Next question");

    click(send.clone(), window, cx);
    assert_eq!(events(&harness, cx), [PromptInputEvent::Stop]);
    focus(window, &harness, cx);
    press("escape", window, cx);
    assert_eq!(events(&harness, cx), [PromptInputEvent::Stop]);
    // From the button too, once Tab has taken the focus there.
    press("tab", window, cx);
    assert_eq!(
        with_window(window, cx, |window, _| window.find(send.clone()).focused()),
        Some(true),
        "Tab moves on from the words, rather than typing a tab"
    );
    assert_eq!(text(&harness, cx), "Next question");
    press("escape", window, cx);
    assert_eq!(events(&harness, cx), [PromptInputEvent::Stop]);

    // Done: the button sends again, and Escape stops nothing.
    cx.update(|cx| state.update(cx, |state, cx| state.set_running(false, cx)));
    settle(window, cx);
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(send.clone())
            .label()
            .map(str::to_owned)),
        Some("Send".to_owned())
    );
    focus(window, &harness, cx);
    press("escape", window, cx);
    assert!(events(&harness, cx).is_empty());

    // The view's own flag says the same.
    cx.update(|cx| harness.update(cx, |harness, _| harness.running = Some(true)));
    with_window(window, cx, |window, _| window.refresh());
    settle(window, cx);
    assert!(cx.update(|cx| state.read(cx).is_running()));
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(send.clone())
            .label()
            .map(str::to_owned)),
        Some("Stop".to_owned())
    );
}

#[gpui_kit::test]
async fn pasted_text_goes_into_the_words(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    focus(window, &harness, cx);
    type_text("Look: ", window, cx);
    cx.write_to_clipboard(ClipboardItem::new_string("a pasted line".to_owned()));
    press("secondary-v", window, cx);
    assert_eq!(text(&harness, cx), "Look: a pasted line");
    assert!(names(&harness, cx).is_empty());
    // A long one too, unless the box is asked to attach it.
    let long = "word ".repeat(600);
    cx.write_to_clipboard(ClipboardItem::new_string(long.clone()));
    press("secondary-v", window, cx);
    assert_eq!(text(&harness, cx), format!("Look: a pasted line{long}"));
    assert!(names(&harness, cx).is_empty());
}

#[gpui_kit::test]
async fn a_pasted_picture_or_files_are_attached_not_written(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let folder = folder("paste");
    let notes = file(&folder, "notes.txt", 40);
    let chart = file(&folder, "chart.png", 2048);
    focus(window, &harness, cx);

    cx.write_to_clipboard(ClipboardItem {
        entries: vec![ClipboardEntry::Image(picture())],
    });
    press("secondary-v", window, cx);
    assert_eq!(text(&harness, cx), "", "no text for a picture");
    assert_eq!(names(&harness, cx), ["Pasted image"]);
    let added = deeds(events(&harness, cx));
    match added.as_slice() {
        [PromptInputEvent::Added(attachment)] => {
            assert_eq!(attachment.kind(), AttachmentKind::Image);
            assert_eq!(attachment.origin(), AttachmentOrigin::Pasted);
            assert_eq!(attachment.extension().as_deref(), Some("png"));
        }
        other => panic!("one picture added: {other:?}"),
    }

    cx.write_to_clipboard(ClipboardItem {
        entries: vec![ClipboardEntry::ExternalPaths(ExternalPaths(
            [notes.clone(), chart.clone()].into_iter().collect(),
        ))],
    });
    press("secondary-v", window, cx);
    assert_eq!(text(&harness, cx), "", "not the files' paths either");
    assert_eq!(
        names(&harness, cx),
        ["Pasted image", "notes.txt", "chart.png"]
    );
    let state = prompt(&harness, cx);
    let (sizes, kinds) = cx.update(|cx| {
        let attachments = state.read(cx).attachments();
        (
            attachments
                .iter()
                .map(PromptAttachment::size)
                .collect::<Vec<_>>(),
            attachments
                .iter()
                .map(PromptAttachment::kind)
                .collect::<Vec<_>>(),
        )
    });
    assert_eq!(sizes, [Some(8), Some(40), Some(2048)]);
    assert_eq!(
        kinds,
        [
            AttachmentKind::Image,
            AttachmentKind::File,
            AttachmentKind::Image
        ]
    );

    // A text that came with a picture of itself, as from a document, is text.
    cx.write_to_clipboard(ClipboardItem {
        entries: vec![
            ClipboardEntry::String(gpui_kit::ClipboardString::new("Quarterly plan".to_owned())),
            ClipboardEntry::Image(picture()),
        ],
    });
    press("secondary-v", window, cx);
    assert_eq!(text(&harness, cx), "Quarterly plan");
    assert_eq!(names(&harness, cx).len(), 3);
}

#[gpui_kit::test]
async fn a_long_paste_becomes_a_chip_only_when_the_box_is_asked_to(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open_with(
        Motion::Off,
        false,
        cx,
        Box::new(|state| state.long_paste_as_attachment(true)),
    )
    .await;
    focus(window, &harness, cx);
    let short = "x".repeat(super::LONG_PASTE_CHARS);
    cx.write_to_clipboard(ClipboardItem::new_string(short.clone()));
    press("secondary-v", window, cx);
    assert_eq!(text(&harness, cx), short, "up to the limit, it is words");

    let long = "长".repeat(3214);
    cx.write_to_clipboard(ClipboardItem::new_string(long.clone()));
    press("secondary-v", window, cx);
    assert_eq!(
        text(&harness, cx),
        short,
        "past it, the words are left alone"
    );
    assert_eq!(names(&harness, cx), ["Pasted text"]);
    let chip = with_window(window, cx, |window, _| {
        window.find_all_by_role(Role::ListItem)[0]
            .label()
            .map(str::to_owned)
    });
    assert_eq!(chip.as_deref(), Some("Pasted text, 3,214 characters"));
    let state = prompt(&harness, cx);
    let content = cx.update(|cx| state.read(cx).attachments()[0].content().clone());
    assert_eq!(content, super::AttachmentContent::Text(long.into()));

    // A limit of the app's own.
    let (window, harness) = open_with(
        Motion::Off,
        false,
        cx,
        Box::new(|state| state.long_paste_chars(10).long_paste_as_attachment(true)),
    )
    .await;
    focus(window, &harness, cx);
    cx.write_to_clipboard(ClipboardItem::new_string("eleven char".to_owned()));
    press("secondary-v", window, cx);
    assert_eq!(names(&harness, cx), ["Pasted text"]);
}

#[gpui_kit::test]
async fn dropped_files_are_attached_as_far_as_the_box_takes_them(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open_with(
        Motion::Off,
        false,
        cx,
        Box::new(|state| {
            state
                .accept_extensions([".PNG", "txt"])
                .max_attachments(2)
                .max_attachment_size(1000)
        }),
    )
    .await;
    let state = prompt(&harness, cx);
    let folder = folder("drop");
    let photo = file(&folder, "photo.png", 100);
    let paper = file(&folder, "paper.pdf", 100);
    let big = file(&folder, "big.txt", 5000);
    let notes = file(&folder, "notes.TXT", 10);
    let more = file(&folder, "more.png", 10);
    let inside = folder.join("inside");
    std::fs::create_dir_all(&inside).expect("make a folder");
    let frame = with_window(window, cx, |window, _| {
        window.find(part("neo-prompt", state.entity_id())).bounds()
    });
    let over = frame.center();

    let drag = |paths: Vec<PathBuf>, window: AnyWindowHandle, cx: &mut TestAppContext| {
        with_window(window, cx, |window, cx| {
            window.dispatch_event(
                FileDropEvent::Entered {
                    position: over,
                    paths: ExternalPaths(paths.into_iter().collect()),
                }
                .to_platform_input(),
                cx,
            );
        });
        settle(window, cx);
    };
    let highlight = |cx: &mut TestAppContext| cx.update(|cx| state.read(cx).drop_highlight());

    // Only files it does not take: the box shows it would not take them.
    drag(vec![paper.clone()], window, cx);
    assert_eq!(highlight(cx), Some(false));
    with_window(window, cx, |window, cx| {
        window.dispatch_event(FileDropEvent::Exited.to_platform_input(), cx);
    });
    settle(window, cx);
    assert_eq!(highlight(cx), None, "no highlight once the drag has left");

    drag(
        vec![
            photo.clone(),
            paper.clone(),
            big.clone(),
            inside.clone(),
            notes.clone(),
            more.clone(),
        ],
        window,
        cx,
    );
    assert_eq!(highlight(cx), Some(true), "some of them it takes");
    with_window(window, cx, |window, cx| {
        window.dispatch_event(
            FileDropEvent::Submit { position: over }.to_platform_input(),
            cx,
        );
    });
    settle(window, cx);
    assert_eq!(names(&harness, cx), ["photo.png", "notes.TXT"]);
    let said = deeds(events(&harness, cx));
    let added: Vec<_> = said
        .iter()
        .filter_map(|event| match event {
            PromptInputEvent::Added(attachment) => {
                assert_eq!(attachment.origin(), AttachmentOrigin::Dropped);
                Some(attachment.name().to_string())
            }
            _ => None,
        })
        .collect();
    assert_eq!(added, ["photo.png", "notes.TXT"], "one event each");
    let refused: Vec<_> = said
        .iter()
        .filter_map(|event| match event {
            PromptInputEvent::Refused(refused) => Some(
                refused
                    .iter()
                    .map(|refused| (refused.attachment.name().to_string(), refused.reason))
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        })
        .collect();
    assert_eq!(
        refused,
        [vec![
            ("paper.pdf".to_owned(), RefusalReason::Kind),
            ("big.txt".to_owned(), RefusalReason::TooLarge),
            ("inside".to_owned(), RefusalReason::Kind),
            ("more.png".to_owned(), RefusalReason::TooMany),
        ]],
        "the rest, in one event, each with why"
    );
    assert!(
        with_window(window, cx, |window, cx| {
            state
                .read(cx)
                .field()
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        }),
        "the words have the focus after a drop"
    );
}

#[gpui_kit::test]
async fn a_chip_goes_with_its_button_or_with_backspace_in_an_empty_box(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let state = prompt(&harness, cx);
    let (first, _) = cx.update(|cx| {
        state.update(cx, |state, cx| {
            (
                state.add_attachment(PromptAttachment::text("one").with_name("one.txt"), cx),
                state.add_attachment(PromptAttachment::text("two").with_name("two.txt"), cx),
            )
        })
    });
    settle(window, cx);
    let remove = ElementId::NamedInteger("neo-prompt-remove".into(), first.as_u64());
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(remove.clone())
            .label()
            .map(str::to_owned)),
        Some("Remove one.txt".to_owned())
    );
    click(remove, window, cx);
    assert_eq!(names(&harness, cx), ["two.txt"]);
    match deeds(events(&harness, cx)).as_slice() {
        [PromptInputEvent::Removed(gone)] => assert_eq!(gone.id(), first),
        other => panic!("one removed: {other:?}"),
    }
    assert!(
        with_window(window, cx, |window, cx| {
            state
                .read(cx)
                .field()
                .read(cx)
                .focus_handle(cx)
                .is_focused(window)
        }),
        "its button gone, the focus goes to the words"
    );

    // Backspace takes the words first, then, in the empty box, the chip.
    type_text("a", window, cx);
    press("backspace", window, cx);
    assert_eq!(text(&harness, cx), "");
    assert_eq!(names(&harness, cx), ["two.txt"]);
    press("backspace", window, cx);
    assert!(names(&harness, cx).is_empty());
    assert!(matches!(
        deeds(events(&harness, cx)).as_slice(),
        [PromptInputEvent::Removed(_)]
    ));
    // With nothing left, Backspace does nothing.
    press("backspace", window, cx);
    assert!(deeds(events(&harness, cx)).is_empty());
}

#[gpui_kit::test]
async fn each_chip_shows_how_its_upload_is_getting_on(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let state = prompt(&harness, cx);
    let send = id("neo-prompt-send", &harness, cx);
    let [rising, waiting, failed, ready] = cx.update(|cx| {
        state.update(cx, |state, cx| {
            let made = |name: &str, status: AttachmentStatus| {
                PromptAttachment::file(format!("/nowhere/{name}"))
                    .with_size(1024)
                    .with_status(status)
            };
            [
                state.add_attachment(
                    made("rising.txt", AttachmentStatus::uploading(Some(0.4))),
                    cx,
                ),
                state.add_attachment(made("waiting.txt", AttachmentStatus::uploading(None)), cx),
                state.add_attachment(made("failed.txt", AttachmentStatus::failed(None)), cx),
                state.add_attachment(
                    PromptAttachment::file("/nowhere/ready.pdf").with_size(1024),
                    cx,
                ),
            ]
        })
    });
    settle(window, cx);
    let chip = |attachment: super::AttachmentId| {
        ElementId::NamedInteger("neo-prompt-chip".into(), attachment.as_u64())
    };
    with_window(window, cx, |window, _| {
        let list = window.find_all_by_role(Role::List);
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].label(), Some("Attachments"));
        assert_eq!(window.find_all_by_role(Role::ListItem).len(), 4);
        assert_eq!(
            window.find(chip(rising)).label(),
            Some("rising.txt, 1 KB, Uploading, 40%")
        );
        assert_eq!(
            window.find(chip(waiting)).label(),
            Some("waiting.txt, 1 KB, Uploading…")
        );
        assert_eq!(
            window.find(chip(failed)).label(),
            Some("failed.txt, 1 KB, Didn't upload")
        );
        assert_eq!(window.find(chip(ready)).label(), Some("ready.pdf, 1 KB"));
        // How far it has got, as a bar; a turning wheel when that is not known.
        let progress = window.find(ElementId::NamedInteger(
            "neo-prompt-progress".into(),
            rising.as_u64(),
        ));
        assert_eq!(progress.numeric_value(), Some(40.));
        assert_eq!(progress.label(), Some("Uploading rising.txt"));
        assert!(
            window
                .try_find(ElementId::NamedInteger(
                    "neo-prompt-working".into(),
                    waiting.as_u64()
                ))
                .is_some()
        );
        assert_eq!(
            window.find(send.clone()).disabled(),
            Some(true),
            "nothing goes up half done"
        );
    });
    // Only a failed one offers to try again.
    let retry = |attachment: super::AttachmentId| {
        ElementId::NamedInteger("neo-prompt-retry".into(), attachment.as_u64())
    };
    assert!(with_window(window, cx, |window, _| window
        .try_find(retry(ready))
        .is_none()));
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(retry(failed))
            .label()
            .map(str::to_owned)),
        Some("Upload failed.txt again".to_owned())
    );
    click(retry(failed), window, cx);
    match deeds(events(&harness, cx)).as_slice() {
        [PromptInputEvent::Retry(attachment)] => assert_eq!(attachment.id(), failed),
        other => panic!("one retry: {other:?}"),
    }

    // The app says how each is getting on.
    cx.update(|cx| {
        state.update(cx, |state, cx| {
            for id in [rising, waiting, failed] {
                assert!(state.set_attachment_status(id, AttachmentStatus::Ready, cx));
            }
        })
    });
    settle(window, cx);
    with_window(window, cx, |window, _| {
        assert_eq!(window.find(chip(rising)).label(), Some("rising.txt, 1 KB"));
        assert_ne!(
            window.find(send.clone()).disabled(),
            Some(true),
            "all ready, it can go"
        );
    });
}

#[gpui_kit::test]
async fn what_the_app_attaches_is_shown_and_tells_it_nothing(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open_with(
        Motion::Off,
        false,
        cx,
        Box::new(|state| state.accept_extensions(["png"]).max_attachments(1)),
    )
    .await;
    let state = prompt(&harness, cx);
    let (one, two) = cx.update(|cx| {
        state.update(cx, |state, cx| {
            (
                state.add_attachment(PromptAttachment::file("/nowhere/brief.pdf"), cx),
                state.add_attachment(PromptAttachment::image(Arc::new(picture()), "shot.png"), cx),
            )
        })
    });
    settle(window, cx);
    assert_eq!(
        names(&harness, cx),
        ["brief.pdf", "shot.png"],
        "the app's own, whatever the box takes from the person"
    );
    assert!(with_window(window, cx, |window, _| window
        .try_find(ElementId::NamedInteger(
            "neo-prompt-chip".into(),
            one.as_u64()
        ))
        .is_some()));
    let gone = cx.update(|cx| state.update(cx, |state, cx| state.remove_attachment(two, cx)));
    assert_eq!(
        gone.map(|gone| gone.name().to_string()).as_deref(),
        Some("shot.png")
    );
    settle(window, cx);
    assert_eq!(names(&harness, cx), ["brief.pdf"]);
    assert!(
        deeds(events(&harness, cx)).is_empty(),
        "no event for the app's own changes"
    );
    let unknown = PromptAttachment::text("x").id();
    assert!(!cx.update(|cx| {
        state.update(cx, |state, cx| {
            state.set_attachment_status(unknown, AttachmentStatus::Ready, cx)
        })
    }));
}

#[gpui_kit::test]
async fn the_attach_button_opens_the_file_dialog(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open_with(Motion::Off, true, cx, Box::new(|state| state)).await;
    let folder = folder("pick");
    let one = file(&folder, "one.md", 12);
    let two = file(&folder, "two.csv", 34);
    let attach = id("neo-prompt-attach", &harness, cx);
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(attach.clone())
            .label()
            .map(str::to_owned)),
        Some("Attach files".to_owned())
    );
    click(attach, window, cx);
    assert!(cx.did_prompt_for_paths());
    let chosen = vec![one, two];
    cx.simulate_path_prompt_response(move |options| {
        assert!(options.files && options.multiple && !options.directories);
        Some(chosen)
    });
    settle(window, cx);
    assert_eq!(names(&harness, cx), ["one.md", "two.csv"]);
    let origins: Vec<_> = deeds(events(&harness, cx))
        .into_iter()
        .filter_map(|event| match event {
            PromptInputEvent::Added(attachment) => Some(attachment.origin()),
            _ => None,
        })
        .collect();
    assert_eq!(
        origins,
        [AttachmentOrigin::Picked, AttachmentOrigin::Picked]
    );
}

#[gpui_kit::test]
async fn a_box_that_keeps_its_words_and_one_put_back(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open_with(
        Motion::Off,
        false,
        cx,
        Box::new(|state| state.clear_on_send(false)),
    )
    .await;
    let state = prompt(&harness, cx);
    focus(window, &harness, cx);
    type_text("Keep me", window, cx);
    press("enter", window, cx);
    assert_eq!(sent(&events(&harness, cx)).len(), 1);
    assert_eq!(
        text(&harness, cx),
        "Keep me",
        "kept until the app clears it"
    );
    with_window(window, cx, |window, cx| {
        state.update(cx, |state, cx| state.clear(window, cx));
    });
    settle(window, cx);
    assert_eq!(text(&harness, cx), "");

    // A box that empties itself, and a prompt that failed put back.
    let (window, harness) = open(cx).await;
    let state = prompt(&harness, cx);
    cx.update(|cx| {
        state.update(cx, |state, cx| {
            state.add_attachment(PromptAttachment::text("context"), cx);
        })
    });
    focus(window, &harness, cx);
    type_text("Try this", window, cx);
    press("enter", window, cx);
    let submission = deeds(events(&harness, cx))
        .into_iter()
        .find_map(|event| match event {
            PromptInputEvent::Send(sent) => Some(sent),
            _ => None,
        })
        .expect("sent");
    assert_eq!(text(&harness, cx), "");
    with_window(window, cx, |window, cx| {
        state.update(cx, |state, cx| state.restore(submission, window, cx));
    });
    settle(window, cx);
    assert_eq!(text(&harness, cx), "Try this");
    assert_eq!(names(&harness, cx), ["Pasted text"]);
}

#[gpui_kit::test]
async fn the_caret_can_be_found_and_words_replaced_for_suggestions(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let state = prompt(&harness, cx);
    focus(window, &harness, cx);
    type_text("Ask @ad", window, cx);
    let (cursor, caret) = cx.update(|cx| {
        let state = state.read(cx);
        (state.cursor(cx), state.caret_bounds(cx))
    });
    assert_eq!(cursor, "Ask @ad".len());
    let caret = caret.expect("drawn");
    let field = field_bounds(window, cx);
    assert!(
        field.contains(&caret.origin),
        "the caret is in the field: {caret:?} in {field:?}"
    );
    with_window(window, cx, |window, cx| {
        state.update(cx, |state, cx| {
            state.replace_range(4..7, "@Ada ", window, cx)
        });
    });
    settle(window, cx);
    assert_eq!(text(&harness, cx), "Ask @Ada ");
    assert_eq!(cx.update(|cx| state.read(cx).cursor(cx)), "Ask @Ada ".len());
}

#[gpui_kit::test]
async fn a_screen_reader_hears_the_box_its_chips_and_what_was_attached(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open_with(
        Motion::Off,
        false,
        cx,
        Box::new(|state| state.placeholder("Ask anything")),
    )
    .await;
    let send = id("neo-prompt-send", &harness, cx);
    with_window(window, cx, |window, _| {
        let field = window.find_by_label("Ask anything");
        assert_eq!(field.role(), Some(Role::MultilineTextInput));
        assert_eq!(field.placeholder(), Some("Ask anything"));
        assert_eq!(window.find(send.clone()).label(), Some("Send"));
        assert!(
            window.find_all_by_role(Role::List).is_empty(),
            "no list with nothing in it"
        );
    });
    // A name of the app's own.
    cx.update(|cx| {
        harness.update(cx, |harness, _| {
            harness.label = Some("Message Claude".into())
        })
    });
    with_window(window, cx, |window, _| window.refresh());
    settle(window, cx);
    with_window(window, cx, |window, _| {
        let field = window.find_by_label("Message Claude");
        assert_eq!(field.role(), Some(Role::MultilineTextInput));
    });

    let mut reader = VisualTestContext::from_window(window, cx);
    reader.simulate_accessibility_activation();
    settle(window, cx);
    assert!(announcements(&mut reader).is_empty());
    focus(window, &harness, cx);
    cx.write_to_clipboard(ClipboardItem {
        entries: vec![ClipboardEntry::Image(picture())],
    });
    press("secondary-v", window, cx);
    let mut reader = VisualTestContext::from_window(window, cx);
    assert_eq!(
        announcements(&mut reader),
        ["Attachment added: Pasted image"]
    );
    cx.executor()
        .advance_clock(crate::FEEDBACK_DEBOUNCE + Duration::from_millis(50));
    settle(window, cx);
    let mut reader = VisualTestContext::from_window(window, cx);
    assert!(announcements(&mut reader).is_empty(), "and then it goes");

    let folder = folder("reader");
    let state = prompt(&harness, cx);
    cx.update(|cx| {
        state.update(cx, |state, cx| {
            state.attach_paths([file(&folder, "a.txt", 1), file(&folder, "b.txt", 1)], cx);
        })
    });
    settle(window, cx);
    let mut reader = VisualTestContext::from_window(window, cx);
    assert_eq!(announcements(&mut reader), ["2 attachments added"]);
    press("backspace", window, cx);
    let mut reader = VisualTestContext::from_window(window, cx);
    assert_eq!(announcements(&mut reader), ["Attachment removed: b.txt"]);

    // While a reply is written, the button is named for what it does then.
    cx.update(|cx| state.update(cx, |state, cx| state.set_running(true, cx)));
    settle(window, cx);
    assert_eq!(
        with_window(window, cx, |window, _| window
            .find(send.clone())
            .label()
            .map(str::to_owned)),
        Some("Stop".to_owned())
    );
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
        let (window, harness) =
            open_with(motion, true, cx, Box::new(|state| state.placeholder("Ask"))).await;
        let state = prompt(&harness, cx);
        cx.update(|cx| {
            state.update(cx, |state, cx| {
                state.add_attachment(
                    PromptAttachment::text("…").with_status(AttachmentStatus::uploading(None)),
                    cx,
                );
            })
        });
        settle(window, cx);
        let frames = with_window(window, cx, |window, cx| window.simulate_next_frame(cx));
        assert_eq!(frames > 0, moves, "{motion:?}: {frames} frames asked for");
    }
}

#[::core::prelude::v1::test]
fn every_new_word_is_written_in_both_languages() {
    let _locale = crate::test_locale("en");
    let keys = [
        "prompt.placeholder",
        "prompt.send",
        "prompt.stop",
        "prompt.wait_uploads",
        "prompt.fix_failed",
        "prompt.attach",
        "prompt.attachments",
        "prompt.remove_short",
        "prompt.remove",
        "prompt.retry",
        "prompt.uploading",
        "prompt.uploading_part",
        "prompt.uploading_name",
        "prompt.failed",
        "prompt.separator",
        "prompt.pasted_text",
        "prompt.pasted_image",
        "prompt.characters",
        "prompt.one_character",
        "prompt.added",
        "prompt.added_many",
        "prompt.removed",
    ];
    for key in keys {
        let en = rust_i18n::t!(key, locale = "en");
        let zh = rust_i18n::t!(key, locale = "zh-CN");
        assert_ne!(en, key, "{key} has English words");
        assert_ne!(zh, key, "{key} has Chinese words");
        assert_ne!(en, zh, "{key} is written in each language");
    }
    for (key, name) in [
        ("prompt.remove", "name"),
        ("prompt.retry", "name"),
        ("prompt.uploading_name", "name"),
        ("prompt.added", "name"),
        ("prompt.removed", "name"),
    ] {
        for locale in ["en", "zh-CN"] {
            let said = rust_i18n::t!(key, locale = locale, name = "N");
            assert!(
                said.contains('N') && !said.contains(name),
                "{locale} {key}: {said}"
            );
        }
    }
    for locale in ["en", "zh-CN"] {
        let said = rust_i18n::t!("prompt.characters", locale = locale, count = "7");
        assert!(said.contains('7'), "{locale}: {said}");
        let said = rust_i18n::t!("prompt.added_many", locale = locale, count = "7");
        assert!(said.contains('7'), "{locale}: {said}");
        let said = rust_i18n::t!("prompt.uploading_part", locale = locale, percent = "40");
        assert!(said.contains("40%"), "{locale}: {said}");
    }
}

#[gpui_kit::test]
async fn the_box_speaks_chinese_in_chinese(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open_with(Motion::Off, true, cx, Box::new(|state| state)).await;
    let state = prompt(&harness, cx);
    let send = id("neo-prompt-send", &harness, cx);
    let attach = id("neo-prompt-attach", &harness, cx);
    let added = cx.update(|cx| {
        state.update(cx, |state, cx| {
            state.add_attachment(
                PromptAttachment::text("…").with_status(AttachmentStatus::uploading(Some(0.5))),
                cx,
            )
        })
    });
    settle(window, cx);
    with_window(window, cx, |window, _| {
        let field = window.find_by_label("输入消息…");
        assert_eq!(field.role(), Some(Role::MultilineTextInput));
        assert_eq!(window.find(send).label(), Some("发送"));
        assert_eq!(window.find(attach).label(), Some("添加附件"));
        assert_eq!(
            window
                .find(ElementId::NamedInteger(
                    "neo-prompt-chip".into(),
                    added.as_u64()
                ))
                .label(),
            Some("粘贴的文字，1 个字符，正在上传，50%")
        );
    });
}
