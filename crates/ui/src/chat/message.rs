// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! One message of a conversation: [`ChatMessage`], who it is from
//! ([`ChatRole`], [`ChatAvatar`]), and how each role is drawn.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::avatar::Avatar as KitAvatar;
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::{ActiveTheme as _, Icon, Sizable as _, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{
    BODY, CONTROL_2XS, CONTROL_SM, CONTROL_XS, TypeScale as _, radius_lg, radius_md, radius_xl,
};

use super::action::ChatAction;
use super::said::{Heard, Urgency};
use super::tool_call::ToolCall;
use crate::markdown::{Markdown, MarkdownState};
use crate::{Button, CopyButton, FEEDBACK_DEBOUNCE, Spinner, Tooltip, keyboard_focus, ui_text};

/// How much of the column a user's bubble may take, at most.
pub(super) const BUBBLE_MAX: f32 = 0.8;

/// How tall one line of an error's words is. Its mark sits on the first
/// line, and that line sits on the middle of Retry beside it.
const ERROR_LINE: Rems = Rems(1.375);

/// How wide an error's words are at least before its buttons go under
/// them.
const ERROR_WORDS: Rems = Rems(10.);

/// The space over a message: one from another sender (or a note) has
/// [`TURN_GAP`] over it, one that continues a run [`RUN_GAP`].
pub(super) const TURN_GAP: Rems = Rems(1.25);
pub(super) const RUN_GAP: Rems = Rems(0.25);

/// How tall a line of a message's words is (the body size on the kit's
/// lines), and the name over it: the toolbar of an older message's actions
/// sits on the middle of its first.
const LINE: Rems = Rems(BODY.0 * 1.618);
/// The toolbar of an older message's actions: how big each button is, the
/// space round them inside its edge and between them, and between the
/// toolbar and the words it stands beside.
const TOOL: Rems = CONTROL_2XS;
const TOOLBAR_PAD: Rems = Rems(0.125);
const TOOLBAR_GAP: Rems = Rems(0.125);
const TOOLBAR_SPACE: Rems = Rems(0.5);

/// How long a screen reader's announcement stays in the tree after it is
/// made: long enough for any reader to have taken it, and then gone, so
/// that a reader moving through the conversation later does not meet it.
pub(super) const SAID_FOR: std::time::Duration = FEEDBACK_DEBOUNCE;

/// Who a message is from, which decides how it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChatRole {
    /// The person using the app: their words, in a bubble on the right.
    User,
    /// The AI: its reply across the whole column, with no bubble.
    Assistant,
    /// A note about the conversation itself, such as a change of model:
    /// small, quiet and centred.
    System,
    /// A reply that did not come: what went wrong, in a red panel, with a
    /// way to try again.
    Error,
}

impl ChatRole {
    /// Who said it, when the app gives no name.
    fn who(self) -> SharedString {
        match self {
            ChatRole::User => ui_text!("chat.you"),
            ChatRole::Assistant => ui_text!("chat.assistant"),
            ChatRole::System => ui_text!("chat.system"),
            ChatRole::Error => ui_text!("chat.error"),
        }
    }
}

/// The picture beside a message: initials, a picture, or an icon, in a
/// circle.
///
/// ```ignore
/// ChatAvatar::initials("Ada Lovelace")       // "AL", in a colour of its own
/// ChatAvatar::image("avatars/ada.png", "Ada") // the initials if it can't be had
/// ChatAvatar::icon(IconName::Bot)             // on the accent colour
/// ```
///
/// It is drawn for the eye only: a screen reader hears who said a message
/// from the message itself.
#[derive(Clone)]
pub struct ChatAvatar {
    kind: AvatarKind,
}

#[derive(Clone)]
enum AvatarKind {
    Initials(SharedString),
    Image {
        source: ImageSource,
        name: SharedString,
    },
    // An icon carries a whole style: boxed, so the others stay small.
    Icon(Box<Icon>),
}

impl ChatAvatar {
    /// The first letters of `name`, in a colour that is always the same for
    /// the same name.
    pub fn initials(name: impl Into<SharedString>) -> Self {
        Self {
            kind: AvatarKind::Initials(name.into()),
        }
    }

    /// A picture, cropped to the circle; `name`'s initials while it loads
    /// and if it cannot be had.
    pub fn image(source: impl Into<ImageSource>, name: impl Into<SharedString>) -> Self {
        Self {
            kind: AvatarKind::Image {
                source: source.into(),
                name: name.into(),
            },
        }
    }

    /// An icon on the accent colour, such as an assistant's mark.
    pub fn icon(icon: impl Into<Icon>) -> Self {
        Self {
            kind: AvatarKind::Icon(Box::new(icon.into())),
        }
    }

    fn render(self, window: &Window, cx: &App) -> AnyElement {
        let size = CONTROL_XS.to_pixels(window.rem_size());
        match self.kind {
            AvatarKind::Initials(name) => KitAvatar::new()
                .name(name)
                .with_size(size)
                .into_any_element(),
            AvatarKind::Image { source, name } => KitAvatar::new()
                .name(name)
                .src(source)
                .with_size(size)
                .into_any_element(),
            AvatarKind::Icon(icon) => div()
                .size(size)
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(cx.theme().primary)
                .text_color(cx.theme().primary_foreground)
                .child((*icon).size_4())
                .into_any_element(),
        }
    }
}

/// The surface a user's bubble sits on: the accent, a little of it over
/// the page.
pub(super) fn tint(cx: &App) -> Hsla {
    let theme = cx.theme();
    let amount = if theme.is_dark() { 0.2 } else { 0.1 };
    crate::mixed(theme.primary, amount, theme.background)
}

/// The surface of an error's panel and its edge: the danger colour, a
/// little of it over the page.
pub(super) fn danger_tint(cx: &App) -> (Hsla, Hsla) {
    let theme = cx.theme();
    let (fill, edge) = if theme.is_dark() {
        (0.14, 0.4)
    } else {
        (0.07, 0.3)
    };
    (
        crate::mixed(theme.danger, fill, theme.background),
        crate::mixed(theme.danger, edge, theme.background),
    )
}

type Handler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type CopiedHandler = Rc<dyn Fn(&SharedString, &mut Window, &mut App)>;

/// What a message shows.
enum Body {
    Text(SharedString),
    Reply(Entity<MarkdownState>),
}

/// One message of a conversation with an AI: a person's words, a reply, a
/// note about the conversation, or an error.
///
/// Each [`ChatRole`] is drawn as desktop AI apps draw it: the person's
/// words in a bubble on the right, tinted with the accent; the AI's reply
/// across the column with no bubble; a note small and centred; an error in
/// a red panel with Retry.
///
/// ```ignore
/// ChatMessage::new("q-1", ChatRole::User)
///     .text("How do I stream a reply?")
///     .time("9:41")
///     .copy_text("How do I stream a reply?")
///     .on_edit(cx.listener(|this, _, _, cx| this.edit("q-1", cx)))
///
/// ChatMessage::new("a-1", ChatRole::Assistant)
///     .avatar(ChatAvatar::icon(IconName::Bot))
///     .name("Claude")
///     .time("9:41")
///     .reply(&self.reply) // Markdown, streaming while the reply is
///     .copy_text(self.reply.read(cx).text().to_string())
///     .on_retry(cx.listener(|this, _, _, cx| this.ask_again(cx)))
///     .latest(true)
/// ```
///
/// What it shows is any element ([`ParentElement`]), such as a
/// [`Markdown`], or one of [`Self::text`], [`Self::markdown`] and
/// [`Self::reply`]; a long word breaks rather than runs out of the column.
///
/// Its actions (copy, retry, edit, and the app's own, [`Self::action`])
/// come only when the app gives them. The newest reply ([`Self::latest`])
/// shows them in a row under it, always, which wraps in a narrow column.
/// The others show them in a small toolbar at their top right (left of a
/// person's bubble), over the space beside the name or the words, while
/// the pointer is over the message or the focus is inside it, so Tab
/// reaches them: the toolbar takes no room, so nothing moves when it shows,
/// and it covers none of the words. While it is
/// [streaming](Self::streaming) a reply says it is being written instead,
/// and has no actions.
///
/// A screen reader meets each message as one group named by who said it
/// and when ("Claude, 9:41"), and hears a reply once, as it finishes, and
/// an error at once, as it comes: never a piece of a reply as it streams
/// in.
#[derive(IntoElement)]
pub struct ChatMessage {
    id: ElementId,
    role: ChatRole,
    body: Option<Body>,
    children: Vec<AnyElement>,
    avatar: Option<ChatAvatar>,
    name: Option<SharedString>,
    time: Option<SharedString>,
    full_time: Option<SharedString>,
    continued: bool,
    streaming: bool,
    latest: bool,
    copy_text: Option<SharedString>,
    on_copied: Option<CopiedHandler>,
    on_retry: Option<Handler>,
    on_edit: Option<Handler>,
    actions: Vec<ChatAction>,
    tool_calls: Vec<ToolCall>,
    style: StyleRefinement,
}

impl ChatMessage {
    /// A message from `role`. `id` stays the same from frame to frame, and
    /// differs from every other message's: make it from the message's own
    /// key, not its place.
    pub fn new(id: impl Into<ElementId>, role: ChatRole) -> Self {
        Self {
            id: id.into(),
            role,
            body: None,
            children: Vec::new(),
            avatar: None,
            name: None,
            time: None,
            full_time: None,
            continued: false,
            streaming: false,
            latest: false,
            copy_text: None,
            on_copied: None,
            on_retry: None,
            on_edit: None,
            actions: Vec::new(),
            tool_calls: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// Plain text, as it is written: what a person typed, a note, an error.
    /// Its lines break where it has line breaks, and a screen reader reads
    /// it as a paragraph.
    pub fn text(mut self, text: impl Into<SharedString>) -> Self {
        self.body = Some(Body::Text(text.into()));
        self
    }

    /// A Markdown text that is complete, such as a reply in the history:
    /// `.child(Markdown::new(..))` with an id of its own.
    pub fn markdown(self, text: impl Into<SharedString>) -> Self {
        let id = ElementId::from((self.id.clone(), "markdown"));
        self.child(Markdown::new(id, text))
    }

    /// The reply in `reply`, drawn as Markdown as it grows, and
    /// [streaming](Self::streaming) while it is.
    pub fn reply(mut self, reply: &Entity<MarkdownState>) -> Self {
        self.body = Some(Body::Reply(reply.clone()));
        self
    }

    /// The picture beside it. A [continued](Self::continued) message keeps
    /// the place and draws none, so give it the same avatar for its text to
    /// line up with the one before it.
    pub fn avatar(mut self, avatar: ChatAvatar) -> Self {
        self.avatar = Some(avatar);
        self
    }

    /// Who said it, over it. A screen reader hears it even where it is not
    /// shown; without it, "You", "Assistant", "Note" or "Error".
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(name.into());
        self
    }

    /// When it was said, as the app writes it ("9:41", "Yesterday"), beside
    /// the name.
    pub fn time(mut self, time: impl Into<SharedString>) -> Self {
        self.time = Some(time.into());
        self
    }

    /// The whole date and time, shown while the pointer rests on the time
    /// and said by a screen reader after the message's name.
    pub fn full_time(mut self, full_time: impl Into<SharedString>) -> Self {
        self.full_time = Some(full_time.into());
        self
    }

    /// Whether it follows a message from the same sender: it then draws no
    /// avatar, name or time, and sits closer to the one before it, as one
    /// group. With actions and no name over it, its words keep room on
    /// their right for the toolbar the actions show in.
    pub fn continued(mut self, continued: bool) -> Self {
        self.continued = continued;
        self
    }

    /// Whether it is still being written. A reply then says so under it,
    /// with a small spinner that stands still when the look asks for less
    /// motion, and has no actions until it is done; a screen reader is told
    /// once that it is done. [`Self::reply`] sets it from its state.
    pub fn streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    /// Whether it is the newest reply, whose actions show all the time, in a
    /// row under it, not only in a toolbar under the pointer or the focus.
    pub fn latest(mut self, latest: bool) -> Self {
        self.latest = latest;
        self
    }

    /// The text its copy button puts on the clipboard, such as the reply's
    /// Markdown. Without it there is no copy button.
    pub fn copy_text(mut self, text: impl Into<SharedString>) -> Self {
        self.copy_text = Some(text.into());
        self
    }

    /// Runs after each copy, with what was copied.
    pub fn on_copied(
        mut self,
        on_copied: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_copied = Some(Rc::new(on_copied));
        self
    }

    /// What Retry does: ask for the reply again. Without it there is no
    /// Retry; an error shows it in its panel, a reply among its actions.
    pub fn on_retry(
        mut self,
        on_retry: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_retry = Some(Rc::new(on_retry));
        self
    }

    /// What Edit does, on a person's own message only: the app shows its
    /// editor in the message's place. Without it there is no Edit.
    pub fn on_edit(
        mut self,
        on_edit: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_edit = Some(Rc::new(on_edit));
        self
    }

    /// One of the app's own actions, after the message's copy, retry and
    /// edit and shown with them: in the row under the newest reply, in the
    /// toolbar of an older message, in an error's panel. A note shows none.
    pub fn action(mut self, action: ChatAction) -> Self {
        self.actions.push(action);
        self
    }

    /// One thing the AI did with a tool while it wrote this reply, in a
    /// column over its words, in the order given, as the reply comes in.
    /// To put calls between parts of a reply instead, give each part and
    /// each call as a child, in order.
    pub fn tool_call(mut self, call: ToolCall) -> Self {
        self.tool_calls.push(call);
        self
    }

    /// Several of the tool calls [`Self::tool_call`] adds one of.
    pub fn tool_calls(mut self, calls: impl IntoIterator<Item = ToolCall>) -> Self {
        self.tool_calls.extend(calls);
        self
    }

    /// Several of the app's own actions, as [`Self::action`] adds one.
    pub fn actions(mut self, actions: impl IntoIterator<Item = ChatAction>) -> Self {
        self.actions.extend(actions);
        self
    }

    fn part(&self, name: &'static str) -> ElementId {
        (self.id.clone(), name).into()
    }

    /// Who said it, as a screen reader hears it.
    fn who(&self) -> SharedString {
        self.name.clone().unwrap_or_else(|| self.role.who())
    }
}

impl ParentElement for ChatMessage {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl Styled for ChatMessage {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a message remembers from frame to frame.
#[derive(Default)]
struct Remembered {
    hovered: bool,
    heard: Heard,
}

impl RenderOnce for ChatMessage {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state((self.id.clone(), "neo-chat-message"), cx, |_, _| {
            Remembered::default()
        });
        let focus = keyboard_focus(&self.part("neo-chat-focus"), window, cx)
            .0
            .tab_stop(false);

        let streaming = self.streaming
            || matches!(&self.body, Some(Body::Reply(reply)) if reply.read(cx).is_streaming());
        let who = self.who();
        let role = self.role;
        // An error says what went wrong in its own words, when it has some.
        let failed = match &self.body {
            Some(Body::Text(text)) if !text.is_empty() => Some(text.clone()),
            _ => None,
        };
        let finished_who = who.clone();
        let history = super::said::is_history();
        let started = state.update(cx, |state, _| {
            if history {
                state.heard.known(role, streaming);
            }
            state.heard.see(
                role,
                streaming,
                || ui_text!("chat.finished", who = finished_who),
                || failed.unwrap_or_else(|| ui_text!("chat.failed")),
            )
        });
        if let Some(generation) = started {
            end_later(&state, generation, window, cx);
        }
        let (hovered, said) = {
            let state = state.read(cx);
            (state.hovered, state.heard.said().cloned())
        };
        let focus_within = focus.contains_focused(window, cx);

        // Who said it and when, as a screen reader hears it.
        let label = match &self.time {
            Some(time) => ui_text!("chat.said_at", who = who, time = time),
            None => who.clone(),
        };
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

        // An error with no words of its own says that the reply did not come.
        let wordless = self.body.is_none() && self.children.is_empty();
        let content = self.content();
        let shown = self.latest || hovered || focus_within;
        let body = match role {
            ChatRole::System => self.system(content, cx),
            ChatRole::Error => self.error(content, wordless, window, cx),
            ChatRole::User | ChatRole::Assistant => {
                self.conversation(content, streaming, shown, window, cx)
            }
        };

        let hover = state.downgrade();
        // Which of the two a test finds: whether the actions are in sight.
        let selector = self.id.clone();
        let mut root = div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(label)
            .when_some(self.full_time.clone(), |root, full| {
                root.aria_description(full)
            })
            .debug_selector(move || {
                let actions = if shown { "shown" } else { "hidden" };
                format!("{selector}-actions-{actions}")
            })
            .track_focus(&focus)
            .relative()
            .w_full()
            .min_w_0()
            // One space between turns, notes among them; less within a
            // sender's run.
            .map(|root| {
                if self.continued && role != ChatRole::System {
                    root.pt(RUN_GAP)
                } else {
                    root.pt(TURN_GAP)
                }
            })
            .on_hover(move |hovered, _, cx| {
                if let Some(state) = hover.upgrade() {
                    state.update(cx, |state, cx| {
                        if state.hovered != *hovered {
                            state.hovered = *hovered;
                            cx.notify();
                        }
                    });
                }
            })
            .child(body)
            .children(said);
        root.style().refine(&self.style);
        root
    }
}

/// How tall the toolbar of an older message's actions is.
fn toolbar_height(rem: Pixels) -> Pixels {
    TOOL.to_pixels(rem) + TOOLBAR_PAD.to_pixels(rem) * 2. + px(2.)
}

/// Ends the announcement of `generation` once [`SAID_FOR`] has gone by.
fn end_later(state: &Entity<Remembered>, generation: u64, window: &mut Window, cx: &mut App) {
    let state = state.downgrade();
    window
        .spawn(cx, async move |cx| {
            cx.background_executor().timer(SAID_FOR).await;
            let _ = cx.update(|window, cx| {
                let ended = state
                    .update(cx, |state, _| state.heard.end(generation))
                    .unwrap_or(false);
                if ended {
                    window.refresh();
                }
            });
        })
        .detach();
}

impl ChatMessage {
    /// What it shows: its tool calls, its text or reply, then its children.
    fn content(&mut self) -> Vec<AnyElement> {
        let mut content = Vec::with_capacity(self.children.len() + 2);
        if !self.tool_calls.is_empty() {
            let calls = std::mem::take(&mut self.tool_calls);
            content.push(
                v_flex()
                    .id(self.part("tools"))
                    .test_support()
                    .w_full()
                    .min_w_0()
                    .pb_1()
                    .children(calls)
                    .into_any_element(),
            );
        }
        match self.body.take() {
            Some(Body::Text(text)) => content.push(
                div()
                    .id(self.part("text"))
                    .test_support()
                    .role(Role::Paragraph)
                    .aria_label(text.clone())
                    .w_full()
                    .min_w_0()
                    .child(text)
                    .into_any_element(),
            ),
            Some(Body::Reply(reply)) => {
                content.push(Markdown::stream(&reply).w_full().into_any_element())
            }
            None => {}
        }
        content.append(&mut self.children);
        content
    }

    /// The avatar beside it, or its place in a continued message: none
    /// when it has no avatar.
    fn avatar_column(&mut self, window: &Window, cx: &App) -> Option<AnyElement> {
        let avatar = self.avatar.take()?;
        let size = CONTROL_XS.to_pixels(window.rem_size());
        let column = div()
            .id(self.part("avatar"))
            .test_support()
            .flex_none()
            .w(size);
        Some(
            if self.continued {
                column
            } else {
                column.child(avatar.render(window, cx))
            }
            .into_any_element(),
        )
    }

    /// The name and the time over it, unless it is continued. The caller
    /// marks it for tests once it has put in what goes beside it.
    fn header(&self, cx: &App) -> Option<Stateful<Div>> {
        if self.continued || (self.name.is_none() && self.time.is_none()) {
            return None;
        }
        let theme = cx.theme();
        let time = self.time.clone().map(|time| {
            div()
                .id(self.part("time"))
                .test_support()
                .text_caption()
                .text_color(theme.muted_foreground)
                .whitespace_nowrap()
                .child(time)
                .when_some(self.full_time.clone(), |time, full| {
                    time.tooltip(move |window, cx| Tooltip::new(full.clone()).build(window, cx))
                })
        });
        Some(
            h_flex()
                .id(self.part("header"))
                .min_w_0()
                .items_baseline()
                .gap_2()
                .when(self.role == ChatRole::User, |header| header.justify_end())
                .when_some(self.name.clone(), |header, name| {
                    header.child(
                        div()
                            .id(self.part("name"))
                            .test_support()
                            .min_w_0()
                            .truncate()
                            .text_size(BODY)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.foreground)
                            .child(name),
                    )
                })
                .children(time),
        )
    }

    /// A person's words or a reply: the avatar's column, then the header,
    /// the words and what is under them.
    fn conversation(
        &mut self,
        content: Vec<AnyElement>,
        streaming: bool,
        shown: bool,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let theme = cx.theme();
        let user = self.role == ChatRole::User;
        let mut header = self.header(cx);
        let avatar = self.avatar_column(window, cx);
        let mut words = if user {
            div()
                .id(self.part("bubble"))
                .test_support()
                .max_w(relative(BUBBLE_MAX))
                .min_w_0()
                .px_3()
                .py_2()
                .rounded(radius_xl(cx))
                .bg(tint(cx))
                .text_color(theme.foreground)
                .text_size(BODY)
                .children(content)
        } else {
            div()
                .id(self.part("body"))
                .test_support()
                .w_full()
                .min_w_0()
                .text_color(theme.foreground)
                .text_size(BODY)
                .children(content)
        };
        let mut under = None;
        // Room on the left of a person's bubble for its toolbar, which the
        // bubble does not grow into, even in a narrow column.
        let mut keep_left = None;
        if streaming {
            under = (!user).then(|| {
                Spinner::new(self.part("working"))
                    .xsmall()
                    .color(theme.muted_foreground)
                    .label(ui_text!("chat.replying"))
                    .into_any_element()
            });
        } else if self.latest {
            under = self.actions_row();
        } else if let Some((toolbar, wide)) = self.toolbar(shown, window, cx) {
            let rem = window.rem_size();
            let tall = toolbar_height(rem);
            let room = wide + TOOLBAR_SPACE.to_pixels(rem);
            // On the middle of the first line beside it.
            let top = (LINE.to_pixels(rem) - tall) / 2.;
            if user {
                // Left of the bubble, on the middle of its first line, in
                // the room a bubble leaves on its left.
                let top = rems(0.5).to_pixels(rem) + top;
                keep_left = Some(room);
                words = words.relative().child(
                    div()
                        .absolute()
                        .top(top)
                        .right(relative(1.))
                        .pr(TOOLBAR_SPACE)
                        .child(toolbar),
                );
            } else if let Some(over) = header.take() {
                // Beside the name and the time, which stop short of it.
                header = Some(
                    over.relative()
                        .pr(room)
                        .child(div().absolute().top(top).right_0().child(toolbar)),
                );
            } else {
                // Beside the first line, which keeps room for it.
                words = words
                    .relative()
                    .pr(room)
                    .child(div().absolute().top(top).right_0().child(toolbar));
            }
        }
        let column = v_flex()
            .flex_1()
            .min_w_0()
            .gap_1()
            .when(user, |column| column.items_end())
            .when_some(keep_left, |column, room| column.pl(room))
            .children(header.map(|header| header.test_support()))
            .child(words)
            .children(under);
        h_flex()
            .w_full()
            .min_w_0()
            .items_start()
            .gap_3()
            .when(user, |row| row.flex_row_reverse())
            .children(avatar)
            .child(column)
            .into_any_element()
    }

    /// Copy, Retry and Edit, those the app gave, each `size` big.
    fn buttons(&mut self, size: Rems) -> Vec<AnyElement> {
        let user = self.role == ChatRole::User;
        let compact = size == TOOL;
        let copy = self.copy_text.take().map(|text| {
            let label = ui_text!("chat.copy");
            let on_copied = self.on_copied.take();
            CopyButton::new(self.part("copy"), text)
                .tooltip(label.clone())
                .accessibility_label(label)
                .size(size)
                .when_some(on_copied, |button, on_copied| {
                    button.on_copied(move |text, window, cx| on_copied(text, window, cx))
                })
                .into_any_element()
        });
        let button = |id: ElementId, icon: IconName, label: SharedString| {
            let button = Button::new(id).ghost();
            let button = if compact {
                button.compact()
            } else {
                button.xsmall()
            };
            button
                .icon(icon)
                .tooltip(label.clone())
                .accessibility_label(label)
        };
        let retry = (!user)
            .then(|| self.on_retry.take())
            .flatten()
            .map(|on_retry| {
                button(
                    self.part("retry"),
                    IconName::RefreshCw,
                    ui_text!("common.actions.retry"),
                )
                .on_click(move |event, window, cx| on_retry(event, window, cx))
                .into_any_element()
            });
        let edit = user.then(|| self.on_edit.take()).flatten().map(|on_edit| {
            button(self.part("edit"), IconName::Pencil, ui_text!("chat.edit"))
                .on_click(move |event, window, cx| on_edit(event, window, cx))
                .into_any_element()
        });
        let mut buttons: Vec<AnyElement> = [copy, retry, edit].into_iter().flatten().collect();
        let theirs = std::mem::take(&mut self.actions);
        buttons.extend(theirs.into_iter().map(|action| {
            let id = ElementId::from((self.id.clone(), action.name.clone()));
            let button = Button::new(id).ghost();
            let button = if compact {
                button.compact()
            } else {
                button.xsmall()
            };
            // Its label beside its icon only in the row that is always in
            // sight, and only when the app asks for it.
            let labelled = !compact && action.show_label;
            their_button(button, action, labelled)
        }));
        buttons
    }

    /// The newest reply's actions: a row under it, always in sight.
    fn actions_row(&mut self) -> Option<AnyElement> {
        let buttons = self.buttons(CONTROL_XS);
        (!buttons.is_empty()).then(|| {
            h_flex()
                .id(self.part("actions"))
                .test_support()
                .max_w_full()
                .flex_wrap()
                .gap_0p5()
                .children(buttons)
                .into_any_element()
        })
    }

    /// An older message's actions: a small toolbar on a surface of its own,
    /// drawn always, so that Tab reaches it, and seen when `shown`; with how
    /// wide it is.
    fn toolbar(&mut self, shown: bool, window: &Window, cx: &App) -> Option<(AnyElement, Pixels)> {
        let buttons = self.buttons(TOOL);
        if buttons.is_empty() {
            return None;
        }
        let rem = window.rem_size();
        let count = buttons.len() as f32;
        let wide = TOOL.to_pixels(rem) * count
            + TOOLBAR_GAP.to_pixels(rem) * (count - 1.)
            + TOOLBAR_PAD.to_pixels(rem) * 2.
            + px(2.);
        let theme = cx.theme();
        let toolbar = h_flex()
            .id(self.part("actions"))
            .test_support()
            .flex_none()
            .gap(TOOLBAR_GAP)
            .p(TOOLBAR_PAD)
            .rounded(radius_md(cx))
            .border_1()
            .border_color(theme.border)
            .bg(theme.popover)
            .shadow_xs()
            // Out of sight, not out of reach: Tab still stops here, and
            // the focus arriving shows it.
            .when(!shown, |toolbar| toolbar.opacity(0.))
            .children(buttons)
            .into_any_element();
        Some((toolbar, wide))
    }

    /// A note about the conversation: small, quiet and centred, with its
    /// time after it.
    fn system(&mut self, content: Vec<AnyElement>, cx: &App) -> AnyElement {
        let muted = cx.theme().muted_foreground;
        h_flex()
            .id(self.part("note"))
            .test_support()
            .w_full()
            .min_w_0()
            .justify_center()
            .child(
                h_flex()
                    .max_w(relative(BUBBLE_MAX))
                    .min_w_0()
                    .flex_wrap()
                    .justify_center()
                    .items_baseline()
                    .gap_x_2()
                    .text_caption()
                    .text_color(muted)
                    .child(div().min_w_0().text_center().children(content))
                    .when(!self.continued, |note| {
                        note.children(
                            self.time
                                .clone()
                                .map(|time| div().whitespace_nowrap().child(time)),
                        )
                    }),
            )
            .into_any_element()
    }

    /// What went wrong, in a red panel, with Retry (and Copy) beside it;
    /// "The reply didn't come through" when the app says nothing more.
    fn error(
        &mut self,
        mut content: Vec<AnyElement>,
        wordless: bool,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        if wordless {
            self.body = Some(Body::Text(ui_text!("chat.failed")));
            content.extend(self.content());
        }
        let theme = cx.theme();
        let (fill, edge) = danger_tint(cx);
        let header = self.header(cx).map(|header| header.test_support());
        let avatar = self.avatar_column(window, cx);
        let retry = self.on_retry.take().map(|on_retry| {
            Button::new(self.part("retry"))
                .outline()
                .small()
                .icon(IconName::RefreshCw)
                .label(ui_text!("common.actions.retry"))
                .on_click(move |event, window, cx| on_retry(event, window, cx))
        });
        let copy = self.copy_text.take().map(|text| {
            let label = ui_text!("chat.copy");
            let on_copied = self.on_copied.take();
            CopyButton::new(self.part("copy"), text)
                .tooltip(label.clone())
                .accessibility_label(label)
                .when_some(on_copied, |button, on_copied| {
                    button.on_copied(move |text, window, cx| on_copied(text, window, cx))
                })
        });
        let theirs: Vec<AnyElement> = std::mem::take(&mut self.actions)
            .into_iter()
            .map(|action| {
                let id = ElementId::from((self.id.clone(), action.name.clone()));
                let labelled = action.show_label;
                their_button(Button::new(id).outline().small(), action, labelled)
            })
            .collect();
        // The first line of the words, and the mark on it, sit on the middle
        // of the buttons beside them; more lines run on under it.
        let buttons = retry.is_some() || copy.is_some() || !theirs.is_empty();
        let drop = if buttons {
            Rems((CONTROL_SM.0 - ERROR_LINE.0) / 2.)
        } else {
            Rems(0.)
        };
        // In a narrow column the buttons go under the words, at the right,
        // rather than leave the words a sliver beside them.
        let panel = h_flex()
            .id(self.part("panel"))
            .test_support()
            .w_full()
            .min_w_0()
            .flex_wrap()
            .items_start()
            .gap_2p5()
            .px_3()
            .py_2p5()
            .rounded(radius_lg(cx))
            .border_1()
            .border_color(edge)
            .bg(fill)
            .child(
                div()
                    .id(self.part("mark"))
                    .test_support()
                    .flex_none()
                    .mt(drop)
                    .h(ERROR_LINE)
                    .flex()
                    .items_center()
                    .child(
                        Icon::new(IconName::CircleAlert)
                            .size_4()
                            .text_color(theme.danger),
                    ),
            )
            .child(
                div()
                    .id(self.part("words"))
                    .test_support()
                    .flex_1()
                    .min_w(ERROR_WORDS)
                    .mt(drop)
                    .text_size(BODY)
                    .line_height(ERROR_LINE)
                    .text_color(theme.foreground)
                    .children(content),
            )
            .when(buttons, |panel| {
                panel.child(
                    h_flex()
                        .flex_none()
                        .ml_auto()
                        .items_center()
                        .gap_1()
                        .children(copy)
                        .children(theirs)
                        .children(retry),
                )
            });
        h_flex()
            .w_full()
            .min_w_0()
            .items_start()
            .gap_3()
            .children(avatar)
            .child(
                v_flex()
                    .flex_1()
                    .min_w_0()
                    .gap_1()
                    .children(header)
                    .child(panel),
            )
            .into_any_element()
    }
}

/// The button of one of the app's own actions, from `button`, which has its
/// id, look and size: its icon, its label beside it when `labelled`, what it
/// does, and its name for a screen reader.
fn their_button(button: Button, action: ChatAction, labelled: bool) -> AnyElement {
    let ChatAction {
        icon,
        label,
        tooltip,
        disabled,
        on_click,
        ..
    } = action;
    button
        .icon(icon)
        .when(labelled, |button| button.label(label.clone()))
        .tooltip(tooltip.unwrap_or_else(|| label.clone()))
        .accessibility_label(label)
        .disabled(disabled)
        .when_some(on_click, |button, on_click| {
            button.on_click(move |event, window, cx| on_click(event, window, cx))
        })
        .into_any_element()
}
