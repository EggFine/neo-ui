// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The conversation, drawn: [`ChatList`], the messages that are in view,
//! the scrollbar beside them and the button back to the newest.

use std::rc::Rc;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::base::{
    ReducedMotion, Scrollbar, ScrollbarAxis, TestSupportExt as _, Transition, transition,
};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CONTROL, CONTROL_2XS, FAST, Motion, TypeScale as _, ease_out_quint};

use super::state::{ChatListState, Step};
use crate::chat::said;
use crate::{Button, keyboard_focus, ring_inside, ui_text};

type RowBuilder = Rc<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;
type ReachedTop = Rc<dyn Fn(&mut Window, &mut App)>;

/// The most the jump button's count shows; past it, "99+".
const MOST_COUNTED: usize = 99;

/// A conversation with an AI, scrolled: thousands of messages, of any height
/// and growing as they are written, cost only the few in view.
///
/// The app keeps a [`ChatListState`] beside its messages and hands the list
/// a builder that draws message `ix`, typically a
/// [`ChatMessage`](super::super::ChatMessage); the list calls it only for the
/// messages it shows, and for a few just out of view to measure them.
///
/// ```ignore
/// // `self.messages` is an `Entity<Vec<Message>>`, `self.list` the state.
/// ChatList::new("conversation", &self.list, {
///     let messages = self.messages.clone();
///     move |ix, _, cx| {
///         let message = &messages.read(cx)[ix];
///         ChatMessage::new(("message", message.id), message.role)
///             .text(message.text.clone())
///     }
/// })
/// .empty(EmptyState::new("Ask anything"))
/// .on_reach_top({
///     let this = cx.weak_entity();
///     move |_, cx| {
///         let _ = this.update(cx, |this, cx| this.load_older(cx));
///     }
/// })
/// ```
///
/// It follows the newest message: while the view is at the end, a new
/// message and a reply growing as it streams keep the end in sight. Once the
/// person scrolls up (wheel, scrollbar, keys) it stays where they are,
/// whatever comes below, and a round button with a down arrow floats at the
/// bottom, with a count of the messages that came since; pressing it, End, or
/// scrolling back down to the end follows the conversation again. The button
/// glides there when the look lets things move, and leaps otherwise.
///
/// Give it a height: it fills what it is given (`size_full`), and its
/// messages run across its width, so a column narrower than the window goes
/// in the builder's message (`.max_w(..)` and `.mx_auto()`).
///
/// From the keyboard it is one stop: Page Up and Page Down scroll it by a
/// view, the arrows by a line, Home to the first message and End to the
/// newest; Tab goes on into the messages' own buttons and then to the jump
/// button. A screen reader meets it as a list named "Conversation", each
/// message an item of it with its place ("12 of 340"); the list says nothing
/// of itself as messages come, as each [`ChatMessage`](super::super::ChatMessage)
/// says what it has to (a reply finished, an error), and only once: a message
/// that was there before, or scrolls back into view, says nothing again.
#[derive(IntoElement)]
pub struct ChatList {
    id: ElementId,
    state: Entity<ChatListState>,
    row: RowBuilder,
    empty: Option<AnyElement>,
    on_reach_top: Option<ReachedTop>,
    label: Option<SharedString>,
    style: StyleRefinement,
}

impl ChatList {
    /// The conversation `state` keeps, each message drawn by `row` from its
    /// place in it, from 0 (the oldest) to `state.len() - 1` (the newest).
    /// `row` is called only for messages being shown or measured, as often
    /// as they are drawn: keep it to building the message.
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        state: &Entity<ChatListState>,
        row: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            row: Rc::new(move |ix, window, cx| row(ix, window, cx).into_any_element()),
            empty: None,
            on_reach_top: None,
            label: None,
            style: StyleRefinement::default(),
        }
    }

    /// What shows, centred, while the conversation has no messages, such as
    /// an [`EmptyState`](crate::EmptyState) with suggestions.
    pub fn empty(mut self, empty: impl IntoElement) -> Self {
        self.empty = Some(empty.into_any_element());
        self
    }

    /// Runs when the top of the view comes within a view's height of the
    /// first message, to load older ones and hand them to
    /// [`ChatListState::prepend`]. It runs once each time: again only after
    /// the view has gone further from the top, or older messages came. That
    /// is so too of a conversation too short to scroll, whose top is in view
    /// from the start, so that a short page of history is filled.
    pub fn on_reach_top(mut self, on_reach_top: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_reach_top = Some(Rc::new(on_reach_top));
        self
    }

    /// What a screen reader calls the list; "Conversation" without it.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    fn part(&self, name: &'static str) -> ElementId {
        (self.id.clone(), name).into()
    }
}

impl Styled for ChatList {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ChatList {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = keyboard_focus(&self.part("neo-chat-list-focus"), window, cx)
            .0
            .tab_stop(true);
        let now = cx.background_executor().now();
        let rem = window.rem_size();
        let (list, count, away, unseen, gliding, reached) = self.state.update(cx, |state, _| {
            state.guess(rem);
            // Before the list is laid out, so that it is laid out where the
            // jump has got to.
            let gliding = state.glide(now);
            (
                state.list().clone(),
                state.len(),
                state.is_away(),
                state.unseen(),
                gliding,
                state.take_reached_top(),
            )
        });
        if gliding {
            window.request_animation_frame();
        }
        if reached && let Some(on_reach_top) = self.on_reach_top.clone() {
            window.defer(cx, move |window, cx| on_reach_top(window, cx));
        }
        // Once this frame has laid the list out: where it stands now.
        let looked = self.state.downgrade();
        window.defer(cx, move |_, cx| {
            if let Some(state) = looked.upgrade() {
                state.update(cx, |state, cx| state.look(cx));
            }
        });

        let theme = cx.theme();
        let label = self
            .label
            .clone()
            .unwrap_or_else(|| ui_text!("chat.conversation"));
        let keys = self.state.downgrade();
        let keyed = focus.clone();
        let mut region = div()
            .id(self.part("messages"))
            .test_support()
            .role(Role::List)
            .aria_label(label)
            .track_focus(&focus)
            .focus_visible(ring_inside(theme.ring))
            .size_full()
            .min_h_0()
            .min_w_0()
            .on_key_down(move |event, window, cx| {
                // Only while the list itself has the focus: in a message's
                // editor the keys are the editor's.
                if !keyed.is_focused(window) {
                    return;
                }
                let Some(step) = step_for(&event.keystroke, window.rem_size()) else {
                    return;
                };
                if let Some(state) = keys.upgrade() {
                    state.update(cx, |state, cx| state.step(step, cx));
                    cx.stop_propagation();
                }
            });
        if count == 0 {
            region = region
                .flex()
                .items_center()
                .justify_center()
                .children(self.empty.take());
        } else {
            region = region.child(self.rows(list.clone(), count).size_full());
        }

        let jump = self.jump_button(away, unseen, &focus, window, cx);
        let mut root = div()
            .id(self.id.clone())
            .test_support()
            .relative()
            .size_full()
            .min_h_0()
            .min_w_0()
            .overflow_hidden()
            .child(region)
            .when(count > 0, |root| {
                root.child(
                    div().absolute().inset_0().child(
                        Scrollbar::new(&list)
                            .id(self.part("scrollbar"))
                            .axis(ScrollbarAxis::Vertical)
                            .viewport_from_layout(),
                    ),
                )
            })
            .children(jump);
        root.style().refine(&self.style);
        root
    }
}

impl ChatList {
    /// The messages, laid out by GPUI's list: each one in an item of the
    /// list, with its place in it, and taken as history or news.
    fn rows(&self, list: ListState, count: usize) -> List {
        let row = self.row.clone();
        let state = self.state.downgrade();
        gpui_kit::list(list, move |ix, window, cx| {
            let (id, news) = state
                .upgrade()
                .map(|state| {
                    let state = state.read(cx);
                    (state.row_id(ix), state.is_news(ix))
                })
                .unwrap_or_else(|| (ElementId::from(("neo-chat-row", ix)), false));
            let item = div()
                .id(id)
                .test_support()
                .role(Role::ListItem)
                .aria_position_in_set(ix + 1)
                .aria_size_of_set(count)
                .w_full()
                .min_w_0()
                .px_4()
                .when(ix == 0, |item| item.pt_2())
                .when(ix + 1 == count, |item| item.pb_4())
                .child(row(ix, window, cx));
            Drawn {
                child: item.into_any_element(),
                history: !news,
            }
            .into_any_element()
        })
    }

    /// The round button back to the newest message, at the bottom in the
    /// middle, while the view is away from the end; with how many messages
    /// came since, if any did.
    fn jump_button(
        &self,
        away: bool,
        unseen: usize,
        list: &FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<AnyElement> {
        let still = neo_look::motion(cx) != Motion::Full;
        let shown = transition(
            self.part("jump-shown"),
            if away { 1. } else { 0. },
            Transition::new(if still { Duration::ZERO } else { FAST })
                .ease(ease_out_quint)
                .reduced_motion(ReducedMotion::Finish),
            window,
            cx,
        );
        if shown <= 0. {
            return None;
        }
        let theme = cx.theme();
        let tip = ui_text!("chat.jump");
        let said = match unseen {
            0 => tip.clone(),
            1 => ui_text!("chat.jump_new_one"),
            count => ui_text!("chat.jump_new", count = count),
        };
        let badge = (unseen > 0).then(|| {
            let count: SharedString = if unseen > MOST_COUNTED {
                format!("{MOST_COUNTED}+").into()
            } else {
                unseen.to_string().into()
            };
            div()
                .id(self.part("unseen"))
                .test_support()
                .absolute()
                .top(-rems(0.375))
                .right(-rems(0.5))
                .h(rems(1.125))
                .min_w(rems(1.125))
                .px_1()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(theme.primary)
                .text_color(theme.primary_foreground)
                .text_caption()
                .font_weight(FontWeight::SEMIBOLD)
                .child(count)
        });
        let state = self.state.downgrade();
        let list = list.clone();
        let button = Button::new(self.part("jump"))
            .outline()
            .icon(IconName::ArrowDown)
            .tooltip(tip)
            .accessibility_label(said)
            .disabled(!away)
            .rounded_full()
            .on_click(move |event, window, cx| {
                let now = cx.background_executor().now();
                if let Some(state) = state.upgrade() {
                    state.update(cx, |state, cx| state.jump_to_latest(now, cx));
                }
                // Pressed from the keyboard, the focus goes back to the list
                // as the button goes, not out of the window.
                if matches!(event, ClickEvent::Keyboard(_)) {
                    list.focus(window, cx);
                }
            });
        Some(
            div()
                .absolute()
                .left_0()
                .right_0()
                .bottom(rems(0.5) + CONTROL_2XS * (0.25 * shown))
                .flex()
                .justify_center()
                .opacity(shown)
                .child(
                    // On the page's own colour: an outline button is see-through
                    // in the dark, and the messages run under this one.
                    div()
                        .relative()
                        .rounded_full()
                        .bg(theme.background)
                        .shadow_md()
                        .child(button)
                        .children(badge),
                )
                .into_any_element(),
        )
    }
}

/// What a key does to a focused list, if anything: a step of a line (an
/// arrow, a control's height), a page (less a line, which stays in sight),
/// the first message or the newest.
pub(super) fn step_for(keystroke: &Keystroke, rem: Pixels) -> Option<Step> {
    let modifiers = &keystroke.modifiers;
    if modifiers.control || modifiers.alt || modifiers.platform || modifiers.shift {
        return None;
    }
    let line = CONTROL.to_pixels(rem);
    Some(match keystroke.key.as_str() {
        "up" => Step::By(-line),
        "down" => Step::By(line),
        "pageup" => Step::Page {
            down: false,
            overlap: line,
        },
        "pagedown" => Step::Page {
            down: true,
            overlap: line,
        },
        "home" => Step::Top,
        "end" => Step::End,
        _ => return None,
    })
}

/// A message's row, laid out with its message taken as history or news (see
/// [`said::as_history`]): what it draws is made as it is laid out.
struct Drawn {
    child: AnyElement,
    history: bool,
}

impl Element for Drawn {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let child = &mut self.child;
        let layout = said::as_history(self.history, || child.request_layout(window, cx));
        (layout, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.prepaint(window, cx);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.child.paint(window, cx);
    }
}
