// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A question in the conversation before the AI does something that needs
//! the person's say: [`ApprovalCard`], with what will be done and sent
//! where, and a choice of allowing it once, for the conversation, or not.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::{ActiveTheme as _, Icon, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, card, radius_lg};

use super::message::SAID_FOR;
use crate::contrast::{TEXT_CONTRAST, readable, readable_on};
use crate::{Button, keyboard_focus, ui_text};

type Decided = Rc<dyn Fn(&ApprovalChoice, &mut Window, &mut App)>;

/// What the person chose on an [`ApprovalCard`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ApprovalChoice {
    /// Do it this time; ask again next time.
    Once,
    /// Do it, and the same again without asking, for the rest of this
    /// conversation.
    Conversation,
    /// Do not do it.
    Deny,
}

impl ApprovalChoice {
    /// How a decided card says what was chosen.
    fn said(self) -> SharedString {
        match self {
            Self::Once => ui_text!("approval.allowed_once"),
            Self::Conversation => ui_text!("approval.allowed_conversation"),
            Self::Deny => ui_text!("approval.denied"),
        }
    }

    fn icon(self) -> IconName {
        match self {
            Self::Once | Self::Conversation => IconName::Check,
            Self::Deny => IconName::Ban,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Once => "once",
            Self::Conversation => "conversation",
            Self::Deny => "deny",
        }
    }
}

/// A question in the conversation before the AI does something that needs
/// the person's say, such as sending part of a document to another
/// service's tool: what will be done and sent where, in its own words
/// ("Send the 3 selected paragraphs to the tool at example.com"), and three
/// buttons, Allow once, Allow for this conversation and Don't allow.
///
/// ```ignore
/// ApprovalCard::new(("ask", ask.id), "Send the 3 selected paragraphs to the tool at example.com")
///     .description("search_web: the text goes to example.com and is kept there")
///     .decided(ask.choice)
///     .focus_on_appear(true)
///     .on_decide(cx.listener(move |this, choice, _, cx| this.answer(ask_id, *choice, cx)))
/// ```
///
/// A press runs [`Self::on_decide`] once with what was chosen, and the card
/// is decided: it says what was chosen, the chosen button stays marked and
/// all three are disabled, so nothing is chosen twice. It keeps that by
/// itself while it is drawn; give the app's own record with
/// [`Self::decided`], as when it is drawn again from history. The buttons
/// wrap in a narrow column; their words can be the app's own
/// ([`Self::allow_once_label`] and the others).
///
/// A screen reader meets it as a group named by what will be done, and is
/// told it at once, once, as an undecided card first appears (not one met
/// again in a conversation's history). With [`Self::focus_on_appear`] the
/// keyboard's focus moves to its first button as it appears, and after a
/// choice it stays on the card, so Tab goes on from there.
#[derive(IntoElement)]
pub struct ApprovalCard {
    id: ElementId,
    what: SharedString,
    description: Option<SharedString>,
    icon: Icon,
    labels: [Option<SharedString>; 3],
    decided: Option<ApprovalChoice>,
    focus_on_appear: bool,
    on_decide: Option<Decided>,
    children: Vec<AnyElement>,
    style: StyleRefinement,
}

impl ApprovalCard {
    /// A card that asks whether to do `what`, in words that say what will
    /// be done and sent where. `id` stays the same from frame to frame.
    pub fn new(id: impl Into<ElementId>, what: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            what: what.into(),
            description: None,
            icon: Icon::new(IconName::ShieldAlert),
            labels: [None, None, None],
            decided: None,
            focus_on_appear: false,
            on_decide: None,
            children: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// More about it under the question, in quieter words: the tool's
    /// name, what it can reach, what is kept.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// The icon beside the question: a shield without it.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = icon.into();
        self
    }

    /// The words of the button that allows it this time ("Allow once").
    pub fn allow_once_label(mut self, label: impl Into<SharedString>) -> Self {
        self.labels[0] = Some(label.into());
        self
    }

    /// The words of the button that allows it for the rest of the
    /// conversation ("Allow for this conversation").
    pub fn allow_conversation_label(mut self, label: impl Into<SharedString>) -> Self {
        self.labels[1] = Some(label.into());
        self
    }

    /// The words of the button that does not allow it ("Don't allow").
    pub fn deny_label(mut self, label: impl Into<SharedString>) -> Self {
        self.labels[2] = Some(label.into());
        self
    }

    /// What was chosen, as the app keeps it: none while it asks.
    pub fn decided(mut self, decided: Option<ApprovalChoice>) -> Self {
        self.decided = decided;
        self
    }

    /// Whether the keyboard's focus moves to its first button as it first
    /// appears undecided, for a question that stops the conversation until
    /// it is answered. Default false: the focus stays where the person is.
    pub fn focus_on_appear(mut self, focus: bool) -> Self {
        self.focus_on_appear = focus;
        self
    }

    /// Runs once, with what the person chose.
    pub fn on_decide(
        mut self,
        on_decide: impl Fn(&ApprovalChoice, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_decide = Some(Rc::new(on_decide));
        self
    }

    fn part(&self, name: &'static str) -> ElementId {
        (self.id.clone(), name).into()
    }
}

impl ParentElement for ApprovalCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ApprovalCard {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a card remembers from frame to frame.
#[derive(Default)]
struct Remembered {
    /// Whether it has been drawn before.
    seen: bool,
    /// What was pressed, before the app's record says it.
    chosen: Option<ApprovalChoice>,
    /// Whether it is telling a screen reader of itself now.
    saying: bool,
}

/// The colours of a card: its mark and the words of a decided card, each as
/// readable on the card as it must be.
pub(super) struct Inks {
    pub(super) paper: Hsla,
    pub(super) mark: Hsla,
    pub(super) quiet: Hsla,
}

impl Inks {
    pub(super) fn new(cx: &App) -> Self {
        let theme = cx.theme();
        let paper = card(cx);
        Self {
            paper,
            mark: readable_on(theme.warning, paper, theme.foreground),
            quiet: readable(
                theme.muted_foreground,
                paper,
                theme.foreground,
                TEXT_CONTRAST,
            ),
        }
    }
}

impl RenderOnce for ApprovalCard {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id.clone(), "neo-approval"), cx, |_, _| {
            Remembered::default()
        });
        let (focus, _) = keyboard_focus(&self.part("neo-approval-focus"), window, cx);
        let focus = focus.tab_stop(false);
        let history = super::said::is_history();
        let decided = self.decided.or(state.read(cx).chosen);
        // Told at once, once, as it first appears asking.
        let appeared = state.update(cx, |state, _| {
            let first = !state.seen;
            state.seen = true;
            let say = first && !history && decided.is_none();
            if say {
                state.saying = true;
            }
            say
        });
        if appeared {
            end_later(&state, window, cx);
        }
        let saying = state.read(cx).saying;

        let inks = Inks::new(cx);
        let theme = cx.theme();
        let labels = [
            self.labels[0]
                .take()
                .unwrap_or_else(|| ui_text!("approval.allow_once")),
            self.labels[1]
                .take()
                .unwrap_or_else(|| ui_text!("approval.allow_conversation")),
            self.labels[2]
                .take()
                .unwrap_or_else(|| ui_text!("approval.deny")),
        ];
        let choices = [
            ApprovalChoice::Once,
            ApprovalChoice::Conversation,
            ApprovalChoice::Deny,
        ];
        let autofocus = self.focus_on_appear && decided.is_none() && !history;
        let buttons = choices
            .into_iter()
            .zip(labels)
            .enumerate()
            .map(|(at, (choice, label))| {
                let (keeper, on_decide, focus) =
                    (state.downgrade(), self.on_decide.clone(), focus.clone());
                let button = Button::new((self.id.clone(), choice.name())).small();
                // Allow once stands out while it asks; once decided, none does.
                let button = if choice == ApprovalChoice::Once && decided.is_none() {
                    button.primary()
                } else {
                    button.outline()
                };
                button
                    .label(label)
                    .selected(decided == Some(choice))
                    .disabled(decided.is_some())
                    .autofocus(autofocus && at == 0)
                    .on_click(move |_, window, cx| {
                        let first = keeper
                            .upgrade()
                            .map(|state| {
                                state.update(cx, |state, cx| {
                                    let first = state.chosen.is_none();
                                    state.chosen.get_or_insert(choice);
                                    cx.notify();
                                    first
                                })
                            })
                            .unwrap_or(false);
                        if !first {
                            return;
                        }
                        // The pressed button is disabled now: the focus stays on
                        // the card, for Tab to go on from.
                        focus.focus(window, cx);
                        if let Some(on_decide) = &on_decide {
                            on_decide(&choice, window, cx);
                        }
                    })
            });

        let outcome = decided.map(|choice| {
            h_flex()
                .id(self.part("decided"))
                .test_support()
                .gap_1p5()
                .items_center()
                .text_size(CAPTION)
                .text_color(inks.quiet)
                .child(Icon::new(choice.icon()).size(rems(0.875)))
                .child(choice.said())
        });

        let said = saying.then(|| {
            LiveRegion::new(
                self.part("said"),
                ui_text!("approval.asking", what = self.what),
            )
            .assertive()
            .absolute()
            .size_0()
            .overflow_hidden()
        });

        let mut root = v_flex()
            .id(self.id.clone())
            .test_support()
            .track_focus(&focus)
            .role(Role::Group)
            .aria_label(self.what.clone())
            .when_some(decided, |root, choice| root.aria_description(choice.said()))
            .relative()
            .w_full()
            .min_w_0()
            .gap_2p5()
            .p_3()
            .rounded(radius_lg(cx))
            .border_1()
            .border_color(theme.border)
            .bg(inks.paper)
            .child(
                h_flex()
                    .w_full()
                    .min_w_0()
                    .items_start()
                    .gap_2()
                    .child(
                        div()
                            .flex_none()
                            .h(rems(1.375))
                            .flex()
                            .items_center()
                            .child(self.icon.clone().size(rems(1.)).text_color(inks.mark)),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .gap_1()
                            .child(
                                div()
                                    .id(self.part("what"))
                                    .test_support()
                                    .text_size(BODY)
                                    .line_height(rems(1.375))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.foreground)
                                    .child(self.what.clone()),
                            )
                            .when_some(self.description.take(), |column, description| {
                                column.child(
                                    div()
                                        .id(self.part("description"))
                                        .test_support()
                                        .text_size(CAPTION)
                                        .text_color(inks.quiet)
                                        .child(description),
                                )
                            })
                            .children(std::mem::take(&mut self.children)),
                    ),
            )
            .child(
                h_flex()
                    .id(self.part("choices"))
                    .test_support()
                    .w_full()
                    .flex_wrap()
                    .gap_2()
                    .children(buttons),
            )
            .children(outcome)
            .children(said);
        root.style().refine(&self.style);
        root
    }
}

/// Ends a card's telling of itself once [`SAID_FOR`] has gone by.
fn end_later(state: &Entity<Remembered>, window: &mut Window, cx: &mut App) {
    let state = state.downgrade();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(SAID_FOR).await;
            let _ = cx.update(|window, cx| {
                let ended = state
                    .update(cx, |state, _| std::mem::replace(&mut state.saying, false))
                    .unwrap_or(false);
                if ended {
                    window.refresh();
                }
            });
        })
        .detach();
}
