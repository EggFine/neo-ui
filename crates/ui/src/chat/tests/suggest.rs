// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The list of suggestions a prompt box opens under `/` and `@`, as a person
//! uses it: where it opens and where not, how typing filters it, the keys and
//! the pointer, a list the app answers late, what a command and a mention
//! taken do, where it stands, what a screen reader hears, an input method's
//! composition, less motion, and the words in each language.

use std::time::Duration;

use gpui_kit::test::{TestInput, TestQueryExt, TestWindowExt};
use gpui_kit::{
    AnyWindowHandle, App, AppContext, Bounds, Context, ElementId, ElementInputHandler, Entity,
    Focusable, IntoElement, ParentElement, Pixels, Render, Role, SharedString, Styled,
    Subscription, TestAppContext, VisualTestContext, Window, WindowBounds, WindowOptions, div, px,
    size,
};
use neo_look::{Look, Motion};

use super::prompt::{PromptInput, PromptInputEvent, PromptInputState, part};
use super::{PromptCommand, PromptSuggestion, PromptTrigger};

/// How wide the box is drawn.
const WIDTH: f32 = 480.;

/// A view that draws one prompt box, at the top of the window or at its
/// foot, and keeps what it said.
struct Harness {
    prompt: Entity<PromptInputState>,
    events: Vec<PromptInputEvent>,
    running: bool,
    at_foot: bool,
    _events: Subscription,
}

impl Render for Harness {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let prompt = PromptInput::new(&self.prompt).running(self.running);
        let column = div().size_full().flex().flex_col();
        let column = if self.at_foot {
            column.justify_end()
        } else {
            column
        };
        column.child(div().w(px(WIDTH)).p_4().child(prompt))
    }
}

fn commands() -> PromptTrigger {
    PromptTrigger::commands('/').suggestions([
        PromptSuggestion::new("summarise", "summarise")
            .description("Sum up the conversation")
            .search_aliases(["zj"]),
        PromptSuggestion::new("translate", "translate").description("Into another language"),
        PromptSuggestion::new("clear", "clear")
            .description("Start again")
            .runs(true),
    ])
}

fn people() -> Vec<PromptSuggestion> {
    vec![
        PromptSuggestion::new("ada", "Ada Lovelace").description("Engineer"),
        PromptSuggestion::new("zw", "张伟").search_aliases(["zhangwei", "zw"]),
        PromptSuggestion::new("report", "report.pdf").description("Files"),
    ]
}

fn mentions() -> PromptTrigger {
    PromptTrigger::mentions('@').suggestions(people())
}

type Make = Box<dyn FnOnce(PromptInputState) -> PromptInputState>;

async fn open_with(
    motion: Motion,
    at_foot: bool,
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
                        size(px(640.), px(560.)),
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
                            running: false,
                            at_foot,
                            _events: events,
                        }
                    })
                },
            )
        })
        .await
        .expect("open test window");
    settle(window, cx);
    let state = prompt(&harness, cx);
    with_window(window, cx, |window, cx| {
        state.update(cx, |state, cx| state.focus(window, cx));
    });
    settle(window, cx);
    (window, harness)
}

/// A box with commands under `/` and people and files under `@`, focused.
async fn open(cx: &mut TestAppContext) -> (AnyWindowHandle, Entity<Harness>) {
    open_with(
        Motion::Off,
        false,
        cx,
        Box::new(|state| state.trigger(commands()).trigger(mentions())),
    )
    .await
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

fn press(key: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    with_window(window, cx, |window, cx| window.press(key, cx));
    settle(window, cx);
}

fn type_text(text: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
    with_window(window, cx, |window, cx| window.input(text, cx));
    settle(window, cx);
}

fn text(harness: &Entity<Harness>, cx: &mut TestAppContext) -> String {
    let state = prompt(harness, cx);
    cx.update(|cx| state.read(cx).text(cx).to_string())
}

fn cursor(harness: &Entity<Harness>, cx: &mut TestAppContext) -> usize {
    let state = prompt(harness, cx);
    cx.update(|cx| state.read(cx).cursor(cx))
}

/// Empties the box, types `words` in it, and forgets what that said.
fn start_with(
    words: &str,
    window: AnyWindowHandle,
    harness: &Entity<Harness>,
    cx: &mut TestAppContext,
) {
    let state = prompt(harness, cx);
    with_window(window, cx, |window, cx| {
        state.update(cx, |state, cx| state.clear(window, cx));
    });
    settle(window, cx);
    type_text(words, window, cx);
    events(harness, cx);
}

/// The list open now: its trigger and what is typed after it.
fn suggesting(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Option<(char, String)> {
    let state = prompt(harness, cx);
    cx.update(|cx| {
        state
            .read(cx)
            .suggesting()
            .map(|asked| (asked.trigger, asked.query.to_string()))
    })
}

/// The rows a screen reader meets, by their names, with the one the keys
/// are on marked `*`.
fn options(window: AnyWindowHandle, cx: &mut TestAppContext) -> Vec<String> {
    with_window(window, cx, |window, _| {
        window
            .find_all_by_role(Role::ListBoxOption)
            .iter()
            .map(|option| {
                let mark = if option.selected() == Some(true) {
                    "*"
                } else {
                    ""
                };
                format!("{mark}{}", option.label().unwrap_or_default())
            })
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

fn sends(events: &[PromptInputEvent]) -> usize {
    events
        .iter()
        .filter(|event| matches!(event, PromptInputEvent::Send(_)))
        .count()
}

fn list_id(harness: &Entity<Harness>, cx: &mut TestAppContext) -> ElementId {
    let state = prompt(harness, cx);
    part("neo-prompt-suggestions", state.entity_id())
}

fn option_id(row: usize, harness: &Entity<Harness>, cx: &mut TestAppContext) -> ElementId {
    (
        list_id(harness, cx),
        SharedString::from(format!("option-{row}")),
    )
        .into()
}

/// Whether the row that says nothing was found is drawn.
fn says_no_matches(
    window: AnyWindowHandle,
    harness: &Entity<Harness>,
    cx: &mut TestAppContext,
) -> bool {
    let state = prompt(harness, cx);
    let none = part("neo-prompt-no-matches", state.entity_id());
    with_window(window, cx, move |window, _| {
        window.find_all(none).iter().any(|node| node.visible())
    })
}

/// The field of words, as a screen reader meets it: where it is, and
/// whether it says a list it controls is open.
fn field(window: AnyWindowHandle, cx: &mut TestAppContext) -> (Bounds<Pixels>, Option<bool>) {
    with_window(window, cx, |window, _| {
        let fields = window.find_all_by_role(Role::MultilineTextInput);
        assert_eq!(fields.len(), 1, "one field of words");
        (fields[0].bounds(), fields[0].expanded())
    })
}

/// The words of every live region in the tree a screen reader has now.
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

#[gpui_kit::test]
async fn a_slash_opens_the_commands_only_at_the_start_of_the_box(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    type_text("/", window, cx);
    assert_eq!(suggesting(&harness, cx), Some(('/', String::new())));
    assert_eq!(
        options(window, cx),
        [
            "*summarise, Sum up the conversation",
            "translate, Into another language",
            "clear, Start again",
        ]
    );
    start_with("Look at /", window, &harness, cx);
    assert_eq!(suggesting(&harness, cx), None, "not after other words");
    assert!(options(window, cx).is_empty(), "and nothing is drawn");
}

#[gpui_kit::test]
async fn an_at_opens_the_mentions_after_a_space_but_not_after_a_letter(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    type_text("Ask @", window, cx);
    assert_eq!(suggesting(&harness, cx), Some(('@', String::new())));
    assert_eq!(options(window, cx).len(), 3);
    start_with("mail ada@", window, &harness, cx);
    assert_eq!(
        suggesting(&harness, cx),
        None,
        "an e-mail address is no mention"
    );
    start_with("问一下@", window, &harness, cx);
    assert_eq!(
        suggesting(&harness, cx),
        Some(('@', String::new())),
        "Chinese is written without spaces"
    );
}

#[gpui_kit::test]
async fn typing_filters_the_list_by_labels_and_search_aliases(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    type_text("@love", window, cx);
    assert_eq!(suggesting(&harness, cx), Some(('@', "love".to_owned())));
    assert_eq!(options(window, cx), ["*Ada Lovelace, Engineer"]);
    start_with("@zw", window, &harness, cx);
    assert_eq!(options(window, cx), ["*张伟"], "by its pinyin's initials");
    start_with("@ZHANG", window, &harness, cx);
    assert_eq!(options(window, cx), ["*张伟"], "case aside");
    start_with("/zj", window, &harness, cx);
    assert_eq!(options(window, cx), ["*summarise, Sum up the conversation"]);
    start_with("@nobody", window, &harness, cx);
    assert!(options(window, cx).is_empty());
    assert!(
        suggesting(&harness, cx).is_some() && says_no_matches(window, &harness, cx),
        "the list stays open, saying it found nothing"
    );
}

#[gpui_kit::test]
async fn up_and_down_go_round_the_list_and_page_keys_go_further(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    type_text("@", window, cx);
    let lit = |window, cx: &mut TestAppContext| {
        options(window, cx)
            .iter()
            .position(|option| option.starts_with('*'))
    };
    assert_eq!(lit(window, cx), Some(0), "the first is lit as it opens");
    press("down", window, cx);
    assert_eq!(lit(window, cx), Some(1));
    press("down", window, cx);
    press("down", window, cx);
    assert_eq!(
        lit(window, cx),
        Some(0),
        "past the last, round to the first"
    );
    press("up", window, cx);
    assert_eq!(lit(window, cx), Some(2), "and back round to the last");
    press("pageup", window, cx);
    assert_eq!(lit(window, cx), Some(0));
    press("pagedown", window, cx);
    assert_eq!(lit(window, cx), Some(2), "a page stops at the end");
    assert_eq!(text(&harness, cx), "@", "the caret stays where it was");
    assert_eq!(cursor(&harness, cx), 1);
}

#[gpui_kit::test]
async fn enter_and_tab_take_a_suggestion_and_never_send(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    type_text("/tr", window, cx);
    events(&harness, cx);
    press("enter", window, cx);
    assert_eq!(text(&harness, cx), "/translate ");
    assert_eq!(suggesting(&harness, cx), None);
    assert_eq!(
        sends(&events(&harness, cx)),
        0,
        "Enter took it and sent nothing"
    );

    start_with("/", window, &harness, cx);
    press("down", window, cx);
    press("tab", window, cx);
    assert_eq!(text(&harness, cx), "/translate ", "Tab takes the one lit");
    // Ctrl+Enter (Cmd+Enter on macOS) takes it too, rather than sending.
    start_with("/su", window, &harness, cx);
    press("secondary-enter", window, cx);
    assert_eq!(text(&harness, cx), "/summarise ");
    assert_eq!(sends(&events(&harness, cx)), 0);
    // With nothing to take, Enter closes the list, and the next one sends.
    start_with("@nobody", window, &harness, cx);
    press("enter", window, cx);
    assert_eq!(suggesting(&harness, cx), None);
    assert_eq!(sends(&events(&harness, cx)), 0);
    press("enter", window, cx);
    assert_eq!(sends(&events(&harness, cx)), 1);
}

#[gpui_kit::test]
async fn escape_closes_the_list_and_leaves_a_running_reply_alone(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    cx.update(|cx| harness.update(cx, |harness, _| harness.running = true));
    with_window(window, cx, |window, _| window.refresh());
    settle(window, cx);
    type_text("@a", window, cx);
    events(&harness, cx);
    press("escape", window, cx);
    assert_eq!(suggesting(&harness, cx), None);
    assert!(deeds(events(&harness, cx)).is_empty(), "no stop");
    // It stays closed while the same word is typed.
    type_text("d", window, cx);
    assert_eq!(suggesting(&harness, cx), None);
    assert_eq!(text(&harness, cx), "@ad");
    // The next Escape stops the reply.
    press("escape", window, cx);
    assert_eq!(deeds(events(&harness, cx)), [PromptInputEvent::Stop]);
    // A new trigger opens it again.
    type_text(" @", window, cx);
    assert_eq!(suggesting(&harness, cx), Some(('@', String::new())));
}

#[gpui_kit::test]
async fn the_pointer_lights_a_row_and_a_click_takes_it(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    type_text("Ask @", window, cx);
    let report = option_id(2, &harness, cx);
    with_window(window, cx, |window, cx| window.hover(report.clone(), cx));
    settle(window, cx);
    let shown = options(window, cx);
    assert!(shown[2].starts_with('*'), "{shown:?}");
    with_window(window, cx, |window, cx| window.click(report, cx));
    settle(window, cx);
    assert_eq!(text(&harness, cx), "Ask @report.pdf ");
    assert_eq!(suggesting(&harness, cx), None);
    let state = prompt(&harness, cx);
    let focused = with_window(window, cx, |window, cx| {
        state
            .read(cx)
            .field()
            .read(cx)
            .focus_handle(cx)
            .is_focused(window)
    });
    assert!(focused, "the words keep the focus");
}

#[gpui_kit::test]
async fn a_space_moving_the_caret_out_or_deleting_the_trigger_closes_it(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    type_text("Ask @ad", window, cx);
    assert!(suggesting(&harness, cx).is_some());
    type_text(" ", window, cx);
    assert_eq!(suggesting(&harness, cx), None, "a space ends the word");

    start_with("Ask @ad", window, &harness, cx);
    press("left", window, cx);
    assert_eq!(
        suggesting(&harness, cx),
        Some(('@', "a".to_owned())),
        "the query is what is typed up to the caret"
    );
    press("left", window, cx);
    press("left", window, cx);
    assert_eq!(suggesting(&harness, cx), None, "out of the word");
    press("end", window, cx);
    assert_eq!(
        suggesting(&harness, cx),
        Some(('@', "ad".to_owned())),
        "and back in"
    );

    start_with("@", window, &harness, cx);
    press("backspace", window, cx);
    assert_eq!(suggesting(&harness, cx), None);
    assert_eq!(text(&harness, cx), "");
}

#[gpui_kit::test]
async fn a_list_the_app_answers_says_it_is_loading_and_shows_only_the_answer_for_what_is_typed(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open_with(
        Motion::Off,
        false,
        cx,
        Box::new(|state| state.trigger(PromptTrigger::mentions('@').asynchronous(true))),
    )
    .await;
    let state = prompt(&harness, cx);
    let loading = part("neo-prompt-suggestions-loading", state.entity_id());
    let is_loading = |window, cx: &mut TestAppContext| {
        let loading = loading.clone();
        with_window(window, cx, move |window, _| {
            !window.find_all(loading).is_empty()
        })
    };
    type_text("@", window, cx);
    type_text("a", window, cx);
    let asked: Vec<(char, String)> = deeds(events(&harness, cx))
        .into_iter()
        .filter_map(|event| match event {
            PromptInputEvent::Suggest(asked) => Some((asked.trigger, asked.query.to_string())),
            _ => None,
        })
        .collect();
    assert_eq!(asked, [('@', String::new()), ('@', "a".to_owned())]);
    assert!(is_loading(window, cx), "a row says it is loading");
    assert!(options(window, cx).is_empty());
    assert!(
        !says_no_matches(window, &harness, cx),
        "not that nothing was found"
    );

    // The answer for what was typed before comes late: it is not shown.
    let shown =
        cx.update(|cx| state.update(cx, |state, cx| state.set_suggestions('@', "", people(), cx)));
    assert!(!shown);
    settle(window, cx);
    assert!(options(window, cx).is_empty());
    assert!(is_loading(window, cx));

    let shown = cx.update(|cx| {
        state.update(cx, |state, cx| {
            state.set_suggestions('@', "a", people().into_iter().take(1), cx)
        })
    });
    assert!(shown);
    settle(window, cx);
    assert_eq!(options(window, cx), ["*Ada Lovelace, Engineer"]);
    assert!(!is_loading(window, cx));

    // Typing on asks again; what was shown stays until the answer.
    type_text("d", window, cx);
    assert!(is_loading(window, cx));
    assert_eq!(options(window, cx), ["*Ada Lovelace, Engineer"]);
    press("enter", window, cx);
    assert_eq!(text(&harness, cx), "@Ada Lovelace ");
}

#[gpui_kit::test]
async fn a_command_that_runs_clears_what_was_typed_and_tells_the_app(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    type_text("/cl", window, cx);
    events(&harness, cx);
    press("enter", window, cx);
    assert_eq!(text(&harness, cx), "");
    let said = deeds(events(&harness, cx));
    let commands: Vec<&PromptCommand> = said
        .iter()
        .filter_map(|event| match event {
            PromptInputEvent::Command(command) => Some(command),
            _ => None,
        })
        .collect();
    assert_eq!(commands.len(), 1, "{said:?}");
    assert_eq!(
        (
            commands[0].trigger,
            commands[0].value.as_ref(),
            commands[0].label.as_ref()
        ),
        ('/', "clear", "clear")
    );
    assert_eq!(sends(&said), 0);
    // A command with text of its own.
    let state = prompt(&harness, cx);
    cx.update(|cx| {
        state.update(cx, |state, cx| {
            state.set_trigger(
                PromptTrigger::commands('/').suggestions([PromptSuggestion::new(
                    "draft",
                    "Draft a reply",
                )
                .insert_text("Draft a reply to:")]),
                cx,
            )
        })
    });
    start_with("/dr", window, &harness, cx);
    press("enter", window, cx);
    assert_eq!(text(&harness, cx), "Draft a reply to:");
    // A text that ends without a space does not open its own list again.
    cx.update(|cx| {
        state.update(cx, |state, cx| {
            state.set_trigger(
                PromptTrigger::commands('/')
                    .suggestions([PromptSuggestion::new("draft", "draft").insert_text("/draft")]),
                cx,
            )
        })
    });
    start_with("/dr", window, &harness, cx);
    press("enter", window, cx);
    assert_eq!(text(&harness, cx), "/draft");
    assert_eq!(suggesting(&harness, cx), None);
}

#[gpui_kit::test]
async fn a_mention_becomes_a_chip_taken_away_whole_and_sent_with_the_prompt(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let state = prompt(&harness, cx);
    type_text("Ask @ad", window, cx);
    press("enter", window, cx);
    assert_eq!(text(&harness, cx), "Ask @Ada Lovelace ");
    assert_eq!(cursor(&harness, cx), "Ask @Ada Lovelace ".len());
    let mentions = cx.update(|cx| state.read(cx).mentions(cx));
    assert_eq!(mentions.len(), 1);
    assert_eq!(
        (
            mentions[0].trigger,
            mentions[0].value.as_ref(),
            mentions[0].label.as_ref()
        ),
        ('@', "ada", "Ada Lovelace")
    );
    assert_eq!(mentions[0].range, 4..17);
    // The caret passes over the chip whole.
    press("left", window, cx);
    assert_eq!(cursor(&harness, cx), 17);
    press("left", window, cx);
    assert_eq!(cursor(&harness, cx), 4, "over the chip in one step");
    press("end", window, cx);
    // Backspace takes the space, then the whole chip.
    press("backspace", window, cx);
    press("backspace", window, cx);
    assert_eq!(text(&harness, cx), "Ask ");
    assert!(cx.update(|cx| state.read(cx).mentions(cx)).is_empty());

    // Sent, with where each mention is in the words sent.
    start_with("\n\nAsk @zw", window, &harness, cx);
    press("enter", window, cx);
    type_text("and @rep", window, cx);
    press("enter", window, cx);
    type_text("now", window, cx);
    assert_eq!(text(&harness, cx), "\n\nAsk @张伟 and @report.pdf now");
    events(&harness, cx);
    press("enter", window, cx);
    let sent = deeds(events(&harness, cx))
        .into_iter()
        .find_map(|event| match event {
            PromptInputEvent::Send(sent) => Some(sent),
            _ => None,
        })
        .expect("sent");
    assert_eq!(sent.text.as_ref(), "Ask @张伟 and @report.pdf now");
    let found: Vec<(&str, &str)> = sent
        .mentions
        .iter()
        .map(|mention| (mention.value.as_ref(), &sent.text[mention.range.clone()]))
        .collect();
    assert_eq!(found, [("zw", "@张伟"), ("report", "@report.pdf")]);

    // Put back, the mentions are chips again.
    with_window(window, cx, |window, cx| {
        state.update(cx, |state, cx| state.restore(sent.clone(), window, cx));
    });
    settle(window, cx);
    assert_eq!(text(&harness, cx), "Ask @张伟 and @report.pdf now");
    let back = cx.update(|cx| state.read(cx).mentions(cx));
    assert_eq!(back, sent.mentions);
}

#[gpui_kit::test]
async fn the_list_opens_under_the_trigger_or_over_the_box_when_there_is_no_room(
    cx: &mut TestAppContext,
) {
    let _locale = crate::test_locale("en");
    for at_foot in [false, true] {
        let (window, harness) = open_with(
            Motion::Off,
            at_foot,
            cx,
            Box::new(|state| state.trigger(mentions())),
        )
        .await;
        let state = prompt(&harness, cx);
        type_text("Ask @", window, cx);
        let caret = cx
            .update(|cx| state.read(cx).field().read(cx).range_to_bounds(&(4..4)))
            .expect("the trigger is drawn");
        let list = list_id(&harness, cx);
        let (words, _) = field(window, cx);
        let shown = with_window(window, cx, |window, _| window.find(list).bounds());
        if at_foot {
            assert!(
                shown.bottom() <= words.top(),
                "over the box, not over its words: {shown:?} over {words:?}"
            );
        } else {
            assert!(
                shown.top() >= caret.bottom(),
                "under the trigger's line: {shown:?} under {caret:?}"
            );
        }
        assert!(
            (shown.left() - caret.left()).abs() < px(16.),
            "lined up with the trigger: {shown:?} at {caret:?}"
        );
    }
}

#[gpui_kit::test]
async fn a_screen_reader_hears_the_list_and_what_was_taken(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let mut reader = VisualTestContext::from_window(window, cx);
    reader.simulate_accessibility_activation();
    settle(window, cx);
    assert_eq!(field(window, cx).1, None, "no list, nothing expanded");
    type_text("Ask @", window, cx);
    assert_eq!(
        field(window, cx).1,
        Some(true),
        "the field says its list is open"
    );
    with_window(window, cx, |window, _| {
        let lists = window.find_all_by_role(Role::ListBox);
        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].label(), Some("Mentions"));
        let options = window.find_all_by_role(Role::ListBoxOption);
        assert_eq!(options[0].selected(), Some(true), "the one the keys are on");
        assert_eq!(options[1].selected(), Some(false));
    });
    assert_eq!(announcements(window, cx), ["3 suggestions"]);
    type_text("r", window, cx);
    assert_eq!(
        announcements(window, cx),
        ["1 suggestion"],
        "as the count changes"
    );
    press("backspace", window, cx);
    press("down", window, cx);
    assert_eq!(
        announcements(window, cx),
        ["张伟"],
        "the row the keys move to"
    );
    press("up", window, cx);
    press("enter", window, cx);
    assert_eq!(announcements(window, cx), ["Mentioned Ada Lovelace"]);
    assert_eq!(field(window, cx).1, None);
    start_with("/", window, &harness, cx);
    with_window(window, cx, |window, _| {
        assert_eq!(
            window.find_all_by_role(Role::ListBox)[0].label(),
            Some("Commands")
        );
    });
    press("enter", window, cx);
    assert_eq!(announcements(window, cx), ["Inserted summarise"]);
    start_with("/cl", window, &harness, cx);
    press("enter", window, cx);
    assert_eq!(announcements(window, cx), ["Chose clear"]);
    cx.executor()
        .advance_clock(crate::FEEDBACK_DEBOUNCE + Duration::from_millis(50));
    settle(window, cx);
    assert!(announcements(window, cx).is_empty(), "and then it goes");
}

#[gpui_kit::test]
async fn an_input_method_opens_the_list_once_it_has_written_the_trigger(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    let (window, harness) = open(cx).await;
    let state = prompt(&harness, cx);
    let words = cx.update(|cx| state.read(cx).field().clone());
    let (bounds, _) = field(window, cx);
    let ime = |window: AnyWindowHandle,
               cx: &mut TestAppContext,
               act: &dyn Fn(&mut TestInput<'_>, &mut App)| {
        let words = words.clone();
        with_window(window, cx, move |window, cx| {
            let mut input = TestInput::new(ElementInputHandler::new(bounds, words), window);
            act(&mut input, cx);
        });
        settle(window, cx);
    };
    ime(window, cx, &|input, cx| {
        input.compose_text(None, "／", Some(1..1), cx)
    });
    assert_eq!(suggesting(&harness, cx), None, "not while it composes");
    ime(window, cx, &|input, cx| input.unmark_text(cx));
    assert_eq!(
        suggesting(&harness, cx),
        Some(('/', String::new())),
        "the full-width slash is a slash"
    );
    // A query composed in pinyin counts once it is written.
    ime(window, cx, &|input, cx| {
        input.compose_text(None, "zj", Some(2..2), cx)
    });
    assert_eq!(
        suggesting(&harness, cx),
        Some(('/', String::new())),
        "as it was"
    );
    ime(window, cx, &|input, cx| input.commit_text("zj", cx));
    assert_eq!(suggesting(&harness, cx), Some(('/', "zj".to_owned())));
    assert_eq!(options(window, cx), ["*summarise, Sum up the conversation"]);
    // A Chinese input method writes `、` for the `/` key.
    start_with("、", window, &harness, cx);
    assert_eq!(suggesting(&harness, cx), Some(('/', String::new())));
    press("enter", window, cx);
    assert_eq!(text(&harness, cx), "/summarise ", "written with a slash");
    start_with("好、", window, &harness, cx);
    assert_eq!(suggesting(&harness, cx), None, "only at the start");
}

#[gpui_kit::test]
async fn with_less_motion_the_list_comes_in_without_sliding(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("en");
    // Full first: in a test nothing reads the system's own choice, so the
    // look going back to it after less motion would keep the less.
    for (motion, slides) in [
        (Motion::Full, true),
        (Motion::Off, false),
        (Motion::Reduced, false),
    ] {
        let (window, harness) = open_with(
            motion,
            false,
            cx,
            Box::new(|state| state.trigger(mentions())),
        )
        .await;
        let list = list_id(&harness, cx);
        let top = |window, cx: &mut TestAppContext| {
            let list = list.clone();
            with_window(window, cx, move |window, _| {
                window.find(list).bounds().top()
            })
        };
        type_text("@", window, cx);
        let coming = top(window, cx);
        cx.executor().advance_clock(Duration::from_millis(400));
        settle(window, cx);
        let rests = top(window, cx);
        assert_eq!(
            coming > rests,
            slides,
            "{motion:?}: at {coming:?} as it comes, {rests:?} once in"
        );
    }
    // With less motion nothing keeps asking for frames: not the list, nor the
    // row that says it is loading.
    let (window, harness) = open_with(
        Motion::Off,
        false,
        cx,
        Box::new(|state| state.trigger(PromptTrigger::mentions('@').asynchronous(true))),
    )
    .await;
    type_text("@", window, cx);
    assert!(suggesting(&harness, cx).is_some());
    // The frame the change itself asked for, then none.
    with_window(window, cx, |window, cx| window.simulate_next_frame(cx));
    let frames = with_window(window, cx, |window, cx| window.simulate_next_frame(cx));
    assert_eq!(frames, 0, "{frames} frames asked for");
}

#[::core::prelude::v1::test]
fn every_new_word_is_written_in_both_languages() {
    let _locale = crate::test_locale("en");
    let keys = [
        "prompt.commands",
        "prompt.mentions",
        "prompt.suggestions",
        "prompt.one_suggestion",
        "prompt.no_matches",
        "prompt.loading_suggestions",
        "prompt.inserted",
        "prompt.mentioned",
        "prompt.chose",
    ];
    for key in keys {
        let en = rust_i18n::t!(key, locale = "en");
        let zh = rust_i18n::t!(key, locale = "zh-CN");
        assert_ne!(en, key, "{key} has English words");
        assert_ne!(zh, key, "{key} has Chinese words");
        assert_ne!(en, zh, "{key} is written in each language");
    }
    for key in ["prompt.inserted", "prompt.mentioned", "prompt.chose"] {
        for locale in ["en", "zh-CN"] {
            let said = rust_i18n::t!(key, locale = locale, name = "N");
            assert!(
                said.contains('N') && !said.contains("name"),
                "{locale} {key}: {said}"
            );
        }
    }
    for locale in ["en", "zh-CN"] {
        let said = rust_i18n::t!("prompt.suggestions", locale = locale, count = "7");
        assert!(said.contains('7'), "{locale}: {said}");
    }
}

#[gpui_kit::test]
async fn the_list_speaks_chinese_in_chinese(cx: &mut TestAppContext) {
    let _locale = crate::test_locale("zh-CN");
    let (window, harness) = open(cx).await;
    let mut reader = VisualTestContext::from_window(window, cx);
    reader.simulate_accessibility_activation();
    settle(window, cx);
    type_text("@", window, cx);
    with_window(window, cx, |window, _| {
        assert_eq!(
            window.find_all_by_role(Role::ListBox)[0].label(),
            Some("可提及的对象")
        );
        // A row's label and what it is, with Chinese punctuation between.
        assert_eq!(
            window.find_all_by_role(Role::ListBoxOption)[0].label(),
            Some("Ada Lovelace，Engineer")
        );
    });
    assert_eq!(announcements(window, cx), ["3 个建议"]);
    start_with("@nobody", window, &harness, cx);
    assert!(says_no_matches(window, &harness, cx));
}
