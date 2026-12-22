// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What an AI did with a tool while it answered: [`ToolCall`], one compact
//! line that says what was done and how it went, and opens to show the
//! details.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::{ActiveTheme as _, Icon, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, CONTROL_XS, radius_md};

use super::message::SAID_FOR;
use super::said::{Said, Urgency};
use crate::contrast::{TEXT_CONTRAST, readable, readable_on};
use crate::{Button, Spinner, ui_text};

/// How far in a call's icon is from the edge of its line's ground, which
/// reaches out as far past the text it stands among, so that the icon lines
/// up with that text and the keyboard's ring stays clear of its edge; and
/// the space between its icon and its words, an extra-small button's.
const PAD: Rems = Rems(0.375);
const GAP: Rems = Rems(0.25);
/// How big the icons of a call are.
const ICON: Rems = Rems(0.875);
/// How far in what is under a call's line starts: under its words.
const INDENT: Rems = Rems(PAD.0 + ICON.0 + GAP.0);

type Toggled = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// How a [`ToolCall`] is going.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ToolCallStatus {
    /// Under way: a small spinner, which stands still when the look asks
    /// for less motion.
    Running,
    /// Done: a check.
    Done,
    /// It did not work, and why, when the app knows: a cross, and the
    /// reason under the line.
    Failed(Option<SharedString>),
}

impl ToolCallStatus {
    /// A call that did not work, for `reason`.
    pub fn failed(reason: impl Into<SharedString>) -> Self {
        Self::Failed(Some(reason.into()))
    }

    fn kind(&self) -> Kind {
        match self {
            Self::Running => Kind::Running,
            Self::Done => Kind::Done,
            Self::Failed(_) => Kind::Failed,
        }
    }

    /// The status as a screen reader hears it after the call's words.
    fn said(&self) -> SharedString {
        match self {
            Self::Running => ui_text!("tool_call.running"),
            Self::Done => ui_text!("tool_call.done"),
            Self::Failed(Some(reason)) => ui_text!("tool_call.failed_because", reason = reason),
            Self::Failed(None) => ui_text!("tool_call.failed"),
        }
    }
}

/// How a call was last drawn, without its reason.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Running,
    Done,
    Failed,
}

/// One thing an AI did with a tool while it answered, such as "Read
/// section 2" or "Made 3 edits": its icon, those words and how it went,
/// on one compact line that fits a narrow sidebar, the words cut short with
/// an ellipsis when they must be.
///
/// ```ignore
/// ChatMessage::new("a-7", ChatRole::Assistant)
///     .child(
///         ToolCall::new("read-2", "Read section 2")
///             .icon(IconName::FileSearch)
///             .status(ToolCallStatus::Done)
///             .details("{\"section\": 2}"),
///     )
///     .child(
///         ToolCall::new("edit-3", "Made 3 edits")
///             .icon(IconName::FilePenLine)
///             .status(ToolCallStatus::failed("The document was closed")),
///     )
///     .reply(&self.reply)
/// ```
///
/// While it runs it has a small spinner, which stands still when the look
/// asks for less motion; once done a check; if it failed a cross, and the
/// reason under the line in the danger colour. One with details
/// ([`Self::details`], or any element as a child, such as a
/// [`Markdown`](crate::markdown::Markdown) of its arguments and result)
/// opens to show them under its words: its line is then a button with a
/// chevron, which the pointer, Enter and Space open and close. It keeps
/// whether it is open by itself, or as the app says ([`Self::expanded`],
/// [`Self::on_toggle`]). Several in a column read as a list.
///
/// A screen reader meets its line as a button (or, with nothing to open,
/// a group) named by its words and its status ("Read section 2, done"),
/// with whether it is expanded; and is told once when a call it saw
/// running ends: politely when it is done, at once when it failed. A call
/// drawn for the first time already done says nothing.
#[derive(IntoElement)]
pub struct ToolCall {
    id: ElementId,
    title: SharedString,
    icon: Icon,
    status: ToolCallStatus,
    details: Option<SharedString>,
    children: Vec<AnyElement>,
    expanded: Option<bool>,
    on_toggle: Option<Toggled>,
    style: StyleRefinement,
}

impl ToolCall {
    /// A call that says `title` of what it did ("Read section 2"), running
    /// until told otherwise. `id` stays the same from frame to frame.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            icon: Icon::new(IconName::Wrench),
            status: ToolCallStatus::Running,
            details: None,
            children: Vec::new(),
            expanded: None,
            on_toggle: None,
            style: StyleRefinement::default(),
        }
    }

    /// The icon before its words: what kind of thing it did. A wrench
    /// without it.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = icon.into();
        self
    }

    /// How it is going.
    pub fn status(mut self, status: ToolCallStatus) -> Self {
        self.status = status;
        self
    }

    /// What it was given and what it gave back, as plain text, shown when
    /// it is opened, in the code font, its lines broken where they break.
    pub fn details(mut self, details: impl Into<SharedString>) -> Self {
        self.details = Some(details.into());
        self
    }

    /// Whether it is open, as the app keeps it: then a press asks
    /// [`Self::on_toggle`] to change it. Without it the call keeps it by
    /// itself, shut at first.
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Runs when it is opened or shut, with whether it is open now.
    pub fn on_toggle(mut self, on_toggle: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_toggle = Some(Rc::new(on_toggle));
        self
    }

    fn part(&self, name: &'static str) -> ElementId {
        (self.id.clone(), name).into()
    }
}

impl ParentElement for ToolCall {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ToolCall {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a call remembers from frame to frame.
#[derive(Default)]
struct Remembered {
    expanded: bool,
    /// How it was last drawn: none before its first frame.
    last: Option<Kind>,
    said: Option<Said>,
    generation: u64,
}

/// The colours of a call on `background`: its marks and its reason, each
/// as readable there as it must be.
pub(super) struct Inks {
    pub(super) quiet: Hsla,
    pub(super) done: Hsla,
    pub(super) failed: Hsla,
    pub(super) reason: Hsla,
}

impl Inks {
    pub(super) fn new(cx: &App) -> Self {
        let theme = cx.theme();
        let (paper, ink) = (theme.background, theme.foreground);
        Self {
            quiet: theme.muted_foreground,
            done: readable_on(theme.success, paper, ink),
            failed: readable_on(theme.danger, paper, ink),
            reason: readable(theme.danger, paper, ink, TEXT_CONTRAST),
        }
    }
}

impl RenderOnce for ToolCall {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id.clone(), "neo-tool-call"), cx, |_, _| {
            Remembered::default()
        });
        let kind = self.status.kind();
        let said_status = self.status.said();
        let name = ui_text!("tool_call.said", what = self.title, status = said_status);
        // Told once, when a call seen running ends.
        let started = state.update(cx, |state, _| {
            let urgency = ended(state.last.replace(kind), kind)?;
            state.generation = state.generation.wrapping_add(1);
            state.said = Some(Said {
                text: name.clone(),
                urgency,
            });
            Some(state.generation)
        });
        if let Some(generation) = started {
            end_later(&state, generation, window, cx);
        }
        let (kept_open, said) = {
            let state = state.read(cx);
            (state.expanded, state.said.clone())
        };

        let inks = Inks::new(cx);
        let details = self.details.take();
        let children = std::mem::take(&mut self.children);
        let openable = details.is_some() || !children.is_empty();
        let expanded = openable && self.expanded.unwrap_or(kept_open);

        let mark = match &self.status {
            ToolCallStatus::Running => Spinner::new(self.part("status"))
                .xsmall()
                .color(inks.quiet)
                .accessibility_label(said_status.clone())
                .into_any_element(),
            ToolCallStatus::Done => status_icon(self.part("status"), IconName::Check, inks.done),
            ToolCallStatus::Failed(_) => {
                status_icon(self.part("status"), IconName::CircleX, inks.failed)
            }
        };
        // The words, then how it went right after them, then room to the
        // end of the line: cut short only when the line is full.
        let words = div()
            .id(self.part("title"))
            .test_support()
            .flex_shrink(1.)
            .min_w_0()
            .truncate()
            .text_left()
            .child(self.title.clone());
        let rest = || div().flex_1();
        let icon = self.icon.clone().size(ICON).flex_shrink_0();

        let line = if openable {
            let chevron = Icon::new(if expanded {
                IconName::ChevronDown
            } else {
                IconName::ChevronRight
            })
            .size(ICON)
            .flex_shrink_0();
            let (keeper, on_toggle, controlled) = (
                state.downgrade(),
                self.on_toggle.clone(),
                self.expanded.is_some(),
            );
            Button::new(self.part("line"))
                .ghost()
                .xsmall()
                .w_full()
                .px(PAD)
                .justify_start()
                .font_weight(FontWeight::NORMAL)
                .text_color(inks.quiet)
                .accessibility_label(name.clone())
                .accessibility_expanded(expanded)
                .on_click(move |_, window, cx| {
                    let now = !expanded;
                    if !controlled && let Some(state) = keeper.upgrade() {
                        state.update(cx, |state, cx| {
                            state.expanded = now;
                            cx.notify();
                        });
                    }
                    if let Some(on_toggle) = &on_toggle {
                        on_toggle(&now, window, cx);
                    }
                })
                .child(icon)
                .child(words)
                .child(mark)
                .child(chevron)
                .child(rest())
                .into_any_element()
        } else {
            h_flex()
                .id(self.part("line"))
                .test_support()
                .role(Role::Group)
                .aria_label(name.clone())
                .w_full()
                .min_w_0()
                .h(CONTROL_XS)
                .px(PAD)
                .gap(GAP)
                .items_center()
                .text_size(CAPTION)
                .text_color(inks.quiet)
                .child(icon)
                .child(words)
                .child(mark)
                .child(rest())
                .into_any_element()
        };

        let reason = match &self.status {
            ToolCallStatus::Failed(Some(reason)) => Some(
                div()
                    .id(self.part("reason"))
                    .test_support()
                    .pl(INDENT)
                    .pr(PAD)
                    .pb_0p5()
                    .text_size(CAPTION)
                    .text_color(inks.reason)
                    .child(reason.clone()),
            ),
            _ => None,
        };

        let theme = cx.theme();
        let shown = expanded.then(|| {
            v_flex()
                .id(self.part("details"))
                .test_support()
                .ml(INDENT)
                .mr(PAD)
                .mt_0p5()
                .mb_1()
                .px_2()
                .py_1p5()
                .gap_1()
                .min_w_0()
                .rounded(radius_md(cx))
                .border_1()
                .border_color(theme.border)
                .bg(theme.muted.opacity(0.5))
                .text_size(CAPTION)
                .text_color(theme.foreground)
                .when_some(details, |shown, details| {
                    shown.child(
                        div()
                            .id(self.part("details-text"))
                            .test_support()
                            .w_full()
                            .min_w_0()
                            .font_family(theme.mono_font_family.clone())
                            .child(details),
                    )
                })
                .children(children)
        });

        let said = said.map(|said| {
            let region = LiveRegion::new(self.part("said"), said.text)
                .absolute()
                .size_0()
                .overflow_hidden();
            match said.urgency {
                Urgency::Polite => region,
                Urgency::Assertive => region.assertive(),
            }
        });

        // Its icon and words line up with the text it stands among; its
        // line's ground, under the pointer, reaches out past them.
        let mut root = v_flex()
            .id(self.id.clone())
            .test_support()
            .relative()
            .mx(Rems(-PAD.0))
            .min_w_0()
            .child(line)
            .children(reason)
            .children(shown)
            .children(said);
        root.style().refine(&self.style);
        root
    }
}

/// How a screen reader is told of a call drawn `now` after `was`: once, as
/// one it saw running ends, politely when it is done and at once when it
/// failed. A call met for the first time says nothing, whatever it is.
fn ended(was: Option<Kind>, now: Kind) -> Option<Urgency> {
    match (was, now) {
        (Some(Kind::Running), Kind::Done) => Some(Urgency::Polite),
        (Some(Kind::Running), Kind::Failed) => Some(Urgency::Assertive),
        _ => None,
    }
}

/// A status's mark: `icon` in `colour`, for the eye only, as the line's name
/// says the status.
fn status_icon(id: ElementId, icon: IconName, colour: Hsla) -> AnyElement {
    div()
        .id(id)
        .test_support()
        .flex_none()
        .flex()
        .items_center()
        .child(Icon::new(icon).size(ICON).text_color(colour))
        .into_any_element()
}

/// Ends the announcement of `generation` once [`SAID_FOR`] has gone by.
fn end_later(state: &Entity<Remembered>, generation: u64, window: &mut Window, cx: &mut App) {
    let state = state.downgrade();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(SAID_FOR).await;
            let _ = cx.update(|window, cx| {
                let ended = state
                    .update(cx, |state, _| {
                        let ours = state.generation == generation && state.said.is_some();
                        if ours {
                            state.said = None;
                        }
                        ours
                    })
                    .unwrap_or(false);
                if ended {
                    window.refresh();
                }
            });
        })
        .detach();
}

#[cfg(test)]
mod tests {
    use super::{Kind, Urgency, ended};

    #[::core::prelude::v1::test]
    fn a_call_is_told_once_as_it_ends_politely_or_at_once() {
        assert_eq!(
            ended(Some(Kind::Running), Kind::Done),
            Some(Urgency::Polite)
        );
        assert_eq!(
            ended(Some(Kind::Running), Kind::Failed),
            Some(Urgency::Assertive)
        );
        for kind in [Kind::Running, Kind::Done, Kind::Failed] {
            assert_eq!(
                ended(None, kind),
                None,
                "met for the first time as {kind:?}"
            );
            assert_eq!(ended(Some(kind), kind), None, "drawn again as {kind:?}");
        }
        assert_eq!(ended(Some(Kind::Done), Kind::Failed), None);
        assert_eq!(ended(Some(Kind::Done), Kind::Running), None);
    }
}
