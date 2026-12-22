# Patterns

How neo-ui code is written: views that keep state, element builders made
afresh every frame, ids, state kept under an id, callbacks, the look's
tokens, menus and dialogs, which control picks one of several, and panes
the user resizes.

## Views and element builders

A **view** is an entity: a struct that implements `Render`, made once with
`cx.new(..)` and kept (by a window, or as an `Entity<_>` field of another
view). It holds the state. An **element builder** (`Button`, `Switch`,
`Select`, `Field`…) is a plain value made in `render` and handed to
`.child(..)`; it is built again on every frame from the view's state, so it
never owns that state. A few controls are entities themselves
(`ColourPicker`, `ThumbnailList`): make them with `cx.new`, keep the
`Entity`, draw them with `.child(entity.clone())` and hear them with
`cx.subscribe`.

```rust
use std::rc::Rc;

use gpui_kit::*;
use neo_ui::prelude::*;
use neo_ui::{Select, SelectOption};

/// A view: an entity that keeps its state and draws it. The controls in it
/// are element builders, made afresh on every frame from that state.
pub struct Settings {
    wifi: bool,
    sizes: Rc<[SelectOption<u32>]>,
    size: u32,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            wifi: true,
            sizes: vec![
                SelectOption::new(12, "Small"),
                SelectOption::new(14, "Medium"),
                SelectOption::new(18, "Large"),
            ]
            .into(),
            size: 14,
        }
    }
}

impl Render for Settings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap_3()
            .child(
                // A stable id: what the control keeps between frames (its
                // focus, its hover) is kept under it.
                Switch::new("wifi")
                    .label("Wi-Fi")
                    .checked(self.wifi)
                    // cx.listener hands the view to the handler.
                    .on_click(cx.listener(|this, on: &bool, _, cx| {
                        this.wifi = *on;
                        cx.notify();
                    })),
            )
            .child(
                Select::new("text-size", self.sizes.clone())
                    .selected(Some(self.size))
                    .accessibility_label("Text size")
                    .on_change(cx.listener(|this, size: &u32, _, cx| {
                        this.size = *size;
                        cx.notify();
                    }))
                    .w(rems(12.)),
            )
    }
}

/// Opening it in a window: the window holds the entity.
pub fn open(cx: &mut App) {
    gpui_kit::open_window(WindowOptions::default(), cx, |_, cx| {
        cx.new(|_| Settings::default())
    })
    .detach();
}
```

- `cx.listener(|this, event, window, cx| ..)` turns a closure over the view
  into the `Fn(&E, &mut Window, &mut App)` a control's callback takes, and
  hands it the view (`this`) to change. Call `cx.notify()` after a change
  so that the view is drawn again.
- A control is told its value on every frame (`.checked(self.wifi)`,
  `.selected(Some(self.size))`) and says what the user did through its
  callback (`on_click`, `on_change`); the view decides what to keep.
- In a callback that is not built with `cx.listener` (a menu item, a
  dialog), take `cx.weak_entity()` first and `view.update(cx, |this, cx| ..)`
  inside it.

## Ids and keyed state

Every control that can be pressed, focused or hovered takes an id
(`Button::new("save")`, `Switch::new("wifi")`). Keep ids stable from frame
to frame and unique among their siblings: what a control remembers between
frames (its focus, its hover, an animation) is kept under its id, and a
screen reader and a test find it by it. In a list, build the id from the
row's own key (`("row", item.id)`), never from its place.

An element builder of your own keeps what it must remember the same way,
with `window.use_keyed_state(id, cx, init)`: the first frame makes the
state, the following ones find it again under the same id, and a change to
it (`cx.notify()` on the state) draws the view again.

```rust
use gpui_kit::*;
use neo_ui::prelude::*;

/// An element builder of your own: a heading that shows and hides the text
/// under it. It is made afresh every frame, so whether it is open is kept
/// under its id, in the window, with `use_keyed_state`.
#[derive(IntoElement)]
pub struct Disclosure {
    id: ElementId,
    title: SharedString,
    body: SharedString,
}

impl Disclosure {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        body: impl Into<SharedString>,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            body: body.into(),
        }
    }
}

impl RenderOnce for Disclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The same id finds the same state next frame; the view that drew
        // it is drawn again when it changes.
        let open = window.use_keyed_state((self.id.clone(), "open"), cx, |_, _| false);
        let is_open = *open.read(cx);
        let muted = cx.theme().muted_foreground;
        v_flex()
            .gap_1()
            .child(
                Button::new(self.id.clone())
                    .ghost()
                    .label(self.title)
                    // A screen reader hears that it shows and hides something.
                    .accessibility_expanded(is_open)
                    .on_click(move |_, _, cx| {
                        open.update(cx, |open, cx| {
                            *open = !*open;
                            cx.notify();
                        });
                    }),
            )
            .when(is_open, |column| {
                column.child(div().px_3().text_color(muted).child(self.body))
            })
    }
}
```

`#[derive(IntoElement)]` and `impl RenderOnce` are what make a struct an
element builder; give it builder methods that take and give back `self`.

## Rows of your own

A list the app draws itself (a sidebar or rail, a tree, a list of files, a
command palette, a column of cards) is made of `HoverRow`s: a flexible row
whose fill eases in under the pointer, keeps the selected fill, and wears
the one focus ring while the keyboard has it, Enter and Space pressing it.
Give it its height, padding and children, and a `RowSurface`: `Sidebar`
(the default, the settings sidebar's colors) or `Page`. While it is built,
`row.hover_state()` says whether the pointer is over it and how far its
fill has come, for a button or a line that shows only then. One with
`on_click` is a button to a screen reader unless `role` says otherwise:
`Role::Tab` for the sections of a sidebar, `Role::TreeItem` in a tree.

```rust
use gpui_kit::*;
use neo_ui::prelude::*;

/// A list of the app's own: each row's fill eases in under the pointer, the
/// file that is open keeps it, Tab reaches every row and Enter opens one.
pub struct RecentFiles {
    files: Vec<SharedString>,
    open: usize,
}

impl Render for RecentFiles {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let quiet = cx.theme().muted_foreground;
        let rows: Vec<_> = self
            .files
            .iter()
            .enumerate()
            .map(|(ix, name)| {
                // Its hover is kept under its id, so build the id from the
                // row's own key.
                let id = (ElementId::from("recent"), name.clone());
                let row = HoverRow::new(id, window, cx)
                    .surface(RowSurface::Page)
                    .selected(ix == self.open)
                    .focusable()
                    .aria_label(name.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open = ix;
                        cx.notify();
                    }));
                // What the row shows only under the pointer.
                let hover = row.hover_state();
                row.h(neo_look::CONTROL)
                    .px_3()
                    .gap_2()
                    .child(div().flex_1().min_w_0().truncate().child(name.clone()))
                    .when(hover.hovered, |row| {
                        row.child(
                            div()
                                .text_color(quiet)
                                .opacity(hover.progress)
                                .child("Open"),
                        )
                    })
            })
            .collect();
        v_flex().w_full().gap_px().children(rows)
    }
}
```

## Menus and popovers

`Button` (and anything `Styled + Selectable + InteractiveElement`) gets
`.dropdown_menu(..)` from the `DropdownMenu` trait; a right-click menu is
`.context_menu(..)` from `ContextMenuExt`. Both are filled with neo-ui's
`Menu` and `MenuItem`, which the prelude leaves out because GPUI's own app
menu types have the same names: import them from `neo_ui::menu`. A menu
said from the app's state keeps one chain: `.items(list)` adds each of a
list, `.when(condition, |menu| ..)` and `.when_some(option, |menu, value|
..)` add what only some menus have (`FluentBuilder`'s do not reach a
`Menu`, which is not an element).

```rust
use gpui_kit::*;
// `Menu` and `MenuItem` are named here: `gpui_kit::*` has an app menu of the same names.
use neo_ui::menu::{Menu, MenuItem};
// The prelude brings the `DropdownMenu` trait, whose `.dropdown_menu` this calls.
use neo_ui::prelude::*;

pub fn file_button() -> impl IntoElement {
    Button::new("file")
        .label("File")
        // The arrow that says it opens a menu.
        .caret()
        .dropdown_menu(|menu: Menu, _: &mut Window, _: &mut App| {
            menu.item(MenuItem::new("Open").icon(IconName::FolderOpen).hint("Ctrl+O"))
                .item(MenuItem::new("Export").icon(IconName::Download))
                .separator()
                .item(MenuItem::new("Delete").icon(IconName::Trash).danger())
        })
}

/// A menu said from the app's state: its recent files, a line when there are
/// none, and a command only a shared document has.
pub fn recent_button(recent: Vec<SharedString>, link: Option<SharedString>) -> impl IntoElement {
    Button::new("recent").label("Recent").caret().dropdown_menu(
        move |menu: Menu, _: &mut Window, _: &mut App| {
            menu.items(recent.iter().cloned().map(MenuItem::new))
                .when(recent.is_empty(), |menu| {
                    menu.item(MenuItem::new("No recent files").disabled(true))
                })
                .when_some(link.clone(), |menu, link| {
                    menu.separator().item(MenuItem::new("Copy link").hint(link))
                })
        },
    )
}

/// An icon alone says nothing to a screen reader: give it a name.
pub fn settings_button() -> Button {
    Button::new("settings")
        .ghost()
        .icon(IconName::Settings)
        .tooltip("Settings")
        .accessibility_label("Settings")
}
```

## Picking one of several

Three looks pick one of several, and each has one use, so that the same
kind of choice looks the same on every page:

- `Segmented::new(id).joined()`: one short value out of two to five short
  options that fit on one row, such as light or dark, or a size. A
  setting's value is this.
- `Segmented::new(id).trough()`: only for switching what is shown under it,
  such as views or panes, as tabs do; never for a setting.
- Separate buttons that wrap, `Segmented::new(id)` (its default look) or a
  `Choice` each: many options, or options that may not fit one row, such
  as colors or a long list of names. A choice with a handler or a popover
  of its own (a "Custom" after preset colors) is a `Choice` given to the
  `Segmented` with `.after(..)`.

A long list that is not seen at once (fonts, files) is a `Select`, not any
of these. `.description(text)` on a choice gives it a note in a tooltip,
read after its name by a screen reader.

## Feedback

A `Toast` is shown on the window (`.show(window, cx)`); a `Confirm` asks
before something that cannot be undone and runs its closure on yes; a
`Dialog` is opened with `Dialog::open(window, cx, |dialog, window, cx| ..)`
and closed with `Dialog::close(window, cx)` or the `DialogHandle` it returns.

```rust
use gpui_kit::*;
use neo_ui::prelude::*;

/// A toast after a save, and a question before what cannot be undone.
pub fn actions() -> impl IntoElement {
    h_flex()
        .gap_2()
        .child(
            Button::new("save")
                .primary()
                .label("Save")
                .on_click(|_, window, cx| {
                    Toast::success("Saved").show(window, cx);
                }),
        )
        .child(
            Button::new("delete")
                .danger()
                .label("Delete…")
                .on_click(|_, window, cx| {
                    Confirm::new("Delete this file?", "Delete", "Cancel")
                        .detail("It cannot be brought back.")
                        .dangerous()
                        .ask(window, cx, |window, cx| {
                            Toast::info("Deleted").show(window, cx);
                        });
                }),
        )
}
```

## Showing an AI's reply

`neo_ui::markdown::Markdown` draws Markdown: headings, lists, tables, quotes,
inline code, code blocks (each with its language and a copy button) and
links. `Markdown::new(id, text)` takes a text that is complete; a reply that
comes in a few words at a time is a `MarkdownState`, made with
`cx.new(MarkdownState::new)` and kept, that the view `push`es each piece into
as it comes and `finish`es at the end, drawn with `Markdown::stream(&state)`.
What is pushed between two frames goes to the page in one piece, so push
every piece as it comes rather than gathering them; an unfinished code
block or list already shows as one.

A model's text is not to be trusted, so by itself it does nothing: a link
does only what `.on_link_click(|url, window, cx| ..)` says (ask first, as
below), an image is never loaded and shows as its alternative text, and raw
HTML shows as the text it is written as. `.max_lines(n)` shows a reply short,
in a list of earlier ones. Code is colored by its language when neo-ui's
`syntax-highlight` feature is on (`neo-ui = { .., features =
["syntax-highlight"] }`); it is off by default, as it makes a binary a few
MB larger.

```rust
use gpui_kit::*;
use neo_ui::markdown::{Markdown, MarkdownState};
use neo_ui::prelude::*;

/// An AI's reply, drawn as it comes in.
pub struct Reply {
    text: Entity<MarkdownState>,
}

impl Reply {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            text: cx.new(MarkdownState::new),
        }
    }

    /// Each piece the model sends, as it comes: it is drawn once a frame,
    /// however many come in between.
    pub fn heard(&mut self, piece: &str, cx: &mut Context<Self>) {
        self.text.update(cx, |text, cx| text.push(piece, cx));
    }

    /// The model is done.
    pub fn done(&mut self, cx: &mut Context<Self>) {
        self.text.update(cx, |text, cx| text.finish(cx));
    }
}

impl Render for Reply {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Markdown::stream(&self.text).on_link_click(|url, window, cx| {
            // The link is the model's: ask before going where it points.
            let url = url.clone();
            Confirm::new(format!("Open {url}?"), "Open", "Cancel")
                .ask(window, cx, move |_, cx| cx.open_url(&url));
        })
    }
}
```

## A conversation

`neo_ui::chat::ChatMessage` draws one message of a conversation with an AI,
by its `ChatRole`: the person's words (`User`) in a bubble on the right,
tinted with the accent; the AI's reply (`Assistant`) across the column, with
no bubble; a note about the conversation (`System`) small and centered; a
reply that did not come (`Error`) in a red panel with Retry. It shows
`.text(..)` for plain words, `.markdown(..)` for a finished reply,
`.reply(&state)` for a `MarkdownState` still coming in, or any child. A reply
being written says so under it and holds back its actions until it is done.
`.avatar(ChatAvatar::icon(..))`, `.name(..)` and `.time(..)` say who and when
(`.full_time(..)` for the pointer and a screen reader), and
`.continued(true)` leaves them out of a message that follows one from the
same sender.

Its actions come only when given: `.copy_text(..)`, the text Copy puts on
the clipboard; `.on_retry(..)`; and, on the person's own words only,
`.on_edit(..)`, where the app swaps in its own editor. They sit under the
message: under the newest reply all the time (`.latest(true)`), under the
others while the pointer is over it or the focus is inside it, so Tab
reaches them. They keep their room either way, so in a run of continued
messages give them to the last one. A screen reader meets each message as
one group named by who said it and when ("Assistant, 9:41"), is told once
that a reply is done and at once that one failed, and never hears a reply
piece by piece.

The app's own actions go with these: `.action(ChatAction::new(name, icon,
label))`, such as "Undo this change" under a reply that edited the
document, with `.on_click(..)`, `.disabled(..)` and `.tooltip(..)` (what it
would undo, or why it cannot). Under the newest reply each is a button after
the message's own, with its label beside the icon when `.show_label(true)`;
on older messages it is the icon alone in the toolbar, named by its label.
Its element id is the message's id with `name`.

```rust
use gpui_kit::*;
use neo_ui::chat::{ChatAction, ChatAvatar, ChatMessage, ChatRole};
use neo_ui::markdown::MarkdownState;
use neo_ui::prelude::*;

/// A question and the AI's answer to it, as the answer comes in.
pub struct Conversation {
    question: SharedString,
    answer: Entity<MarkdownState>,
    /// What went wrong, when the answer did not come.
    failed: Option<SharedString>,
    /// Whether the answer's edits to the document can still be undone.
    can_undo: bool,
}

impl Conversation {
    pub fn new(question: SharedString, cx: &mut Context<Self>) -> Self {
        Self {
            question,
            answer: cx.new(MarkdownState::new),
            failed: None,
            can_undo: false,
        }
    }

    /// Asks again: the old answer goes, and the new one comes in its place.
    fn ask_again(&mut self, cx: &mut Context<Self>) {
        self.failed = None;
        self.answer.update(cx, |answer, cx| answer.clear(cx));
        // Send `self.question` to the model here, and `push` each piece of
        // its answer into `self.answer` as it comes, then `finish` it.
        cx.notify();
    }

    /// Undoes, in one step, what the answer changed in the document.
    fn undo_answer(&mut self, cx: &mut Context<Self>) {
        // Undo the answer's edits here.
        self.can_undo = false;
        cx.notify();
    }
}

impl Render for Conversation {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let answer = match &self.failed {
            // The answer did not come: what went wrong, with Retry.
            Some(error) => ChatMessage::new("answer", ChatRole::Error)
                .text(error.clone())
                .on_retry(cx.listener(|this, _, _, cx| this.ask_again(cx))),
            // The answer, as Markdown, being written while it comes in.
            None => ChatMessage::new("answer", ChatRole::Assistant)
                .avatar(ChatAvatar::icon(IconName::Bot))
                .name("Assistant")
                .reply(&self.answer)
                .copy_text(self.answer.read(cx).text().to_string())
                .on_retry(cx.listener(|this, _, _, cx| this.ask_again(cx)))
                // The app's own action, after Copy and Retry.
                .action(
                    ChatAction::new("undo", IconName::Undo2, "Undo this change")
                        .show_label(true)
                        .disabled(!self.can_undo)
                        .on_click(cx.listener(|this, _, _, cx| this.undo_answer(cx))),
                )
                .latest(true),
        };
        v_flex()
            .w_full()
            .child(
                ChatMessage::new("question", ChatRole::User)
                    .text(self.question.clone())
                    .copy_text(self.question.clone()),
            )
            .child(answer)
    }
}
```

## What the AI did with its tools

`neo_ui::chat::ToolCall` is one thing the model did with a tool while it
answered ("Read section 2", "Made 3 edits"), on one compact line: an icon
(`.icon(..)`, a wrench without it), those words, and how it went
(`.status(ToolCallStatus::Running)`, `Done`, or
`ToolCallStatus::failed(reason)`, whose reason shows under the line). Give
them to the reply with `ChatMessage::tool_call(..)` or `.tool_calls(..)`,
which puts them over its words in the order given, and say the reply is
`.streaming(true)` while the model works before its first words. One with
`.details(text)`, or any element as a child, opens under its words to show
them: its line is then a button with a chevron (the pointer, Enter and
Space), open or shut by itself, or as the app keeps it with
`.expanded(..)` and `.on_toggle(..)`. A screen reader hears its line by its
words and status ("Read section 2, done") and is told once when a call it
saw running ends. A running call's spinner stands still at reduced motion.

```rust
use gpui_kit::*;
use neo_ui::chat::{ChatAvatar, ChatMessage, ChatRole, ToolCall, ToolCallStatus};
use neo_ui::markdown::MarkdownState;
use neo_ui::prelude::*;

/// One call the model made while it answered, as the app hears of it.
pub struct Call {
    pub id: u64,
    pub said: SharedString,
    pub arguments: SharedString,
    /// None while it runs; then whether it worked, and why not.
    pub ended: Option<Result<(), SharedString>>,
}

/// A reply, with what the model did with its tools on the way.
pub struct Answer {
    reply: Entity<MarkdownState>,
    calls: Vec<Call>,
    replying: bool,
}

impl Answer {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            reply: cx.new(MarkdownState::new),
            calls: Vec::new(),
            replying: true,
        }
    }

    /// The model asked for a tool: it shows as running.
    pub fn called(&mut self, call: Call, cx: &mut Context<Self>) {
        self.calls.push(call);
        cx.notify();
    }

    /// The tool came back: the call shows how it went.
    pub fn ended(&mut self, id: u64, result: Result<(), SharedString>, cx: &mut Context<Self>) {
        if let Some(call) = self.calls.iter_mut().find(|call| call.id == id) {
            call.ended = Some(result);
            cx.notify();
        }
    }
}

impl Render for Answer {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let calls = self.calls.iter().map(|call| {
            let status = match &call.ended {
                None => ToolCallStatus::Running,
                Some(Ok(())) => ToolCallStatus::Done,
                Some(Err(why)) => ToolCallStatus::failed(why.clone()),
            };
            ToolCall::new(("call", call.id), call.said.clone())
                .icon(IconName::FileSearch)
                .status(status)
                // Opens, under its words, to show what it was given.
                .details(call.arguments.clone())
        });
        ChatMessage::new("answer", ChatRole::Assistant)
            .avatar(ChatAvatar::icon(IconName::Bot))
            .name("Assistant")
            // Over the reply's words, in the order they were made.
            .tool_calls(calls)
            .reply(&self.reply)
            // Using its tools before its first words: being written all the same.
            .streaming(self.replying)
            .latest(true)
    }
}
```

Before the model does something that needs the person's say, such as
sending part of a document to another service's tool, put an
`ApprovalCard::new(id, what)` in the conversation: `what` says what will be
done and sent where ("Send the 3 selected paragraphs to the tool at
example.com"), `.description(..)` more about it. Its three buttons, Allow
once, Allow for this conversation and Don't allow (`.allow_once_label(..)`,
`.allow_conversation_label(..)`, `.deny_label(..)` for the app's own words),
run `.on_decide(..)` once with an `ApprovalChoice`; the card then says what
was chosen and disables them. Keep the answer and give it back with
`.decided(..)`, so a card drawn again from history stays answered. A screen
reader is told of a new card at once, once; `.focus_on_appear(true)` moves
the keyboard's focus to its first button as it appears, for a question the
conversation waits on.

```rust
use gpui_kit::*;
use neo_ui::chat::{ApprovalCard, ApprovalChoice};

/// A tool call that waits for the person's say before it runs.
pub struct Ask {
    id: u64,
    what: SharedString,
    answer: Option<ApprovalChoice>,
    /// Allowed for the rest of the conversation: not asked again.
    allowed_here: bool,
}

impl Ask {
    pub fn new(id: u64, what: SharedString) -> Self {
        Self {
            id,
            what,
            answer: None,
            allowed_here: false,
        }
    }

    fn answered(&mut self, choice: ApprovalChoice, cx: &mut Context<Self>) {
        self.answer = Some(choice);
        self.allowed_here = choice == ApprovalChoice::Conversation;
        // Run the tool, or tell the model it was not allowed.
        cx.notify();
    }
}

impl Render for Ask {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ApprovalCard::new(("ask", self.id), self.what.clone())
            .description("The text goes to the tool's own server, and is kept there.")
            // The app's record, so that the card stays answered when drawn again.
            .decided(self.answer)
            // The conversation waits for this: the keyboard goes to it.
            .focus_on_appear(true)
            .on_decide(cx.listener(|this, choice: &ApprovalChoice, _, cx| this.answered(*choice, cx)))
    }
}
```

## A whole conversation

`neo_ui::chat::ChatList` scrolls a whole conversation, however long: it
builds only the messages in view (and a few just out of it, to measure
them), so thousands cost what a screenful does. The app keeps its messages
and a `ChatListState` beside them, made with
`cx.new(|cx| ChatListState::new(count, cx))`, and tells the state what
changed: `push(n)` for messages added at the end, `prepend(n)` for older
ones put above (the message being read stays where it is on the screen),
`splice(range, n)` for anything else, `reset(n)` for another conversation.
`ChatList::new(id, &state, |ix, window, cx| ..)` draws message `ix`, from 0
(the oldest) to `state.len() - 1`, usually a `ChatMessage` whose id comes
from the message's own key, never its place. A reply growing as it streams
needs no call: the list measures every message it draws, each time.
`remeasure(ix)` is only for a message that changed height out of view.

It starts at the newest message and follows the conversation: a new message
or a growing reply keeps the end in sight. Scrolled up (wheel, scrollbar,
keys), it stays where the person is, and a round button at the bottom, with
a count of what came, takes them back (`scroll_to_end()` does it from code,
`scroll_to(ix)` goes to a message). `.empty(..)` shows while there are no
messages; `.on_reach_top(|window, cx| ..)` runs once each time the top comes
near, to load older ones. It fills the height it is given. From the
keyboard it is one stop: Page Up and Down, the arrows, Home and End (End
follows again); Tab goes on into the messages' buttons. A screen reader
meets a list named "Conversation", each message an item with its place in
it; the list says nothing of itself, and a message that was there before,
or scrolls back into view, does not announce itself again.

```rust
use gpui_kit::*;
use neo_ui::chat::{ChatList, ChatListState, ChatMessage, ChatRole};
use neo_ui::prelude::*;

/// One message: a key of its own, who said it and what.
#[derive(Clone)]
pub struct Message {
    pub key: u64,
    pub role: ChatRole,
    pub text: SharedString,
}

/// The messages, in an entity of their own, which each row reads.
pub struct Messages(pub Vec<Message>);

/// A whole conversation, scrolled, however long it gets.
pub struct Conversation {
    messages: Entity<Messages>,
    list: Entity<ChatListState>,
}

impl Conversation {
    pub fn new(history: Vec<Message>, cx: &mut Context<Self>) -> Self {
        let count = history.len();
        Self {
            messages: cx.new(|_| Messages(history)),
            list: cx.new(|cx| ChatListState::new(count, cx)),
        }
    }

    /// A message comes at the end, the person's words or a reply: the list
    /// is told how many.
    pub fn add(&mut self, message: Message, cx: &mut Context<Self>) {
        self.messages.update(cx, |messages, cx| {
            messages.0.push(message);
            cx.notify();
        });
        self.list.update(cx, |list, cx| list.push(1, cx));
    }

    /// Older messages, from the app's own store, go above the oldest: the
    /// message being read stays where it is.
    fn load_older(&mut self, cx: &mut Context<Self>) {
        let older: Vec<Message> = Vec::new();
        let count = older.len();
        self.messages.update(cx, |messages, cx| {
            messages.0.splice(0..0, older);
            cx.notify();
        });
        self.list.update(cx, |list, cx| list.prepend(count, cx));
    }
}

impl Render for Conversation {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let messages = self.messages.clone();
        let this = cx.weak_entity();
        div().size_full().child(
            ChatList::new("conversation", &self.list, move |ix, _, cx| {
                let message = &messages.read(cx).0[ix];
                // The message's id comes from its key, never its place.
                ChatMessage::new(("message", message.key), message.role).text(message.text.clone())
            })
            .empty(EmptyState::new("Ask anything"))
            .on_reach_top(move |_, cx| {
                let _ = this.update(cx, |this, cx| this.load_older(cx));
            }),
        )
    }
}
```

## The prompt box

`neo_ui::chat::PromptInput` is the box the person writes to the AI in, drawn
from a `PromptInputState` the view makes once (`cx.new(|cx|
PromptInputState::new(window, cx))`), keeps and subscribes to. Enter sends
and Shift+Enter starts a new line; Ctrl+Enter (Cmd+Enter on macOS) sends too,
and an Enter that ends an input method's composition only ends it. A send is
`PromptInputEvent::Send` with the words and the attachments, and the box is
emptied: put a prompt the model would not take back with `restore`, or make
the box keep its words with `.clear_on_send(false)` and `clear` it once the
prompt went through. The text grows to `neo_look::PROMPT_LINES` lines
(`.max_lines(n)`) and then scrolls inside.

While a reply comes, say so (`.running(true)` on the element, or
`set_running` on the state): the send button is then a stop button, Escape
stops too, and each is `PromptInputEvent::Stop`; nothing is sent until the
view says the reply is done.

Files pasted or dropped on the box, or chosen with `.attach_button(true)`'s
paperclip (the platform's file dialog, `pick_files`), are attached as
`PromptAttachment`s, drawn as chips above the words, each a
`PromptInputEvent::Added`; a picture pasted alone is attached too, and a long
pasted text with `.long_paste_as_attachment(true)`. `.accept_extensions(..)`,
`.max_attachments(n)` and `.max_attachment_size(bytes)` turn the rest away in
one `PromptInputEvent::Refused`, for the view to say why. The view says how an
upload is going with `set_attachment_status(id, AttachmentStatus::..)`;
nothing is sent while one is uploading or has failed, and a failed one's chip
asks for `PromptInputEvent::Retry`. `.tool(..)` puts the view's own controls
(a model picker) in the row under the words, which wraps in a narrow box
with the send button at the end. `.context(..)` puts a control in a row at
the top of the box, over the attachments and the words, for what goes with
the prompt (the selection, the whole document, nothing): a small ghost
button with a caret that opens a menu (`.dropdown_menu(..)`), named by what
it chooses and what is chosen. Tab meets it before the words.

Commands and mentions are triggers on the state: `.trigger(PromptTrigger::commands('/'))`
opens a list as `/` is typed at the very start of the box (and as a Chinese
input method's `／` or `、`), `.trigger(PromptTrigger::mentions('@'))` as `@` is
typed after a space or Chinese text, not after a letter as in an e-mail
address. What follows up to the caret is the query. Give a trigger its
`PromptSuggestion`s (`new(value, label)`, `.description`, `.icon`,
`.search_aliases` for pinyin and other names) with `.suggestions(..)`, and the
box filters them by label and alias; or make it `.asynchronous(true)` and
answer each `PromptInputEvent::Suggest` with `set_suggestions(trigger, &query,
found, cx)`: a row says it is loading until then, and an answer for a query no
longer typed is dropped (`PromptSuggestion::matches` filters as the box does).
The words keep the focus: Up and Down go round the list, Enter or Tab takes
one and Enter never sends while it is open, Escape closes it without stopping
a reply. A command taken writes its text (`/summarise `, or `.insert_text`), or,
with `.runs(true)`, clears what was typed and is `PromptInputEvent::Command` for
the view to run. A mention becomes a chip the caret passes and Backspace takes
whole, and goes with the prompt as `PromptSubmission::mentions` (value, label
and byte range in `text`); `restore` puts them back as chips. A screen reader
hears how many suggestions there are, the row the keys move to and what was
taken.

```rust
use gpui_kit::*;
use neo_ui::Toast;
use neo_ui::chat::{
    PromptInput, PromptInputEvent, PromptInputState, PromptSubmission, PromptSuggestion,
    PromptTrigger, SuggestionQuery,
};
use neo_ui::prelude::*;

/// The box at the foot of a conversation, and whether a reply is coming.
pub struct Composer {
    prompt: Entity<PromptInputState>,
    replying: bool,
    _events: Subscription,
}

impl Composer {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let prompt = cx.new(|cx| {
            PromptInputState::new(window, cx)
                .placeholder("Ask anything")
                .accept_extensions(["png", "jpg", "pdf", "txt", "md"])
                .max_attachments(10)
                // `/` at the start: the app's commands, filtered as typed.
                .trigger(PromptTrigger::commands('/').suggestions([
                    PromptSuggestion::new("summarise", "summarise")
                        .description("Sum up the conversation"),
                    PromptSuggestion::new("clear", "clear")
                        .description("Start again")
                        .runs(true),
                ]))
                // `@`: people, which the app looks up as the query changes.
                .trigger(PromptTrigger::mentions('@').asynchronous(true))
        });
        let heard = cx.subscribe_in(&prompt, window, Self::heard);
        Self {
            prompt,
            replying: false,
            _events: heard,
        }
    }

    /// What the box said.
    fn heard(
        &mut self,
        prompt: &Entity<PromptInputState>,
        event: &PromptInputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match event {
            PromptInputEvent::Send(sent) => self.ask(sent.clone(), cx),
            PromptInputEvent::Stop => self.stop(cx),
            PromptInputEvent::Command(command) if command.value == "clear" => self.clear(cx),
            PromptInputEvent::Suggest(asked) => Self::find_people(prompt, asked, cx),
            PromptInputEvent::Refused(refused) => {
                let names: Vec<String> = refused
                    .iter()
                    .map(|refused| refused.attachment.name().to_string())
                    .collect();
                Toast::warning(format!("Not attached: {}", names.join(", "))).show(window, cx);
            }
            _ => {}
        }
    }

    /// The people whose name or alias holds what was typed after `@`: from
    /// the app's directory, which may answer later; an answer for a query no
    /// longer typed is not shown.
    fn find_people(prompt: &Entity<PromptInputState>, asked: &SuggestionQuery, cx: &mut App) {
        let people = [
            PromptSuggestion::new("u-1", "张伟").search_aliases(["zhangwei", "zw"]),
            PromptSuggestion::new("u-2", "Ada Lovelace").description("Engineer"),
        ];
        let found: Vec<PromptSuggestion> = people
            .into_iter()
            .filter(|person| person.matches(&asked.query))
            .collect();
        prompt.update(cx, |prompt, cx| {
            prompt.set_suggestions(asked.trigger, &asked.query, found, cx);
        });
    }

    /// `/clear`: the conversation starts again.
    fn clear(&mut self, cx: &mut Context<Self>) {
        self.replying = false;
        cx.notify();
    }

    /// What was sent: the box is empty again by now.
    fn ask(&mut self, sent: PromptSubmission, cx: &mut Context<Self>) {
        // Send `sent.text`, `sent.attachments` and who `sent.mentions` names
        // to the model here, and set `replying` back to false when its reply
        // is done.
        let _ = sent;
        self.replying = true;
        cx.notify();
    }

    /// The model would not take it: the words and files go back in the box.
    pub fn failed(&mut self, sent: PromptSubmission, window: &mut Window, cx: &mut Context<Self>) {
        self.replying = false;
        self.prompt
            .update(cx, |prompt, cx| prompt.restore(sent, window, cx));
        cx.notify();
    }

    /// The stop button or Escape: stop the model's reply here.
    fn stop(&mut self, cx: &mut Context<Self>) {
        self.replying = false;
        cx.notify();
    }
}

impl Render for Composer {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        PromptInput::new(&self.prompt)
            .accessibility_label("Message the assistant")
            // The send button is a stop button while a reply comes.
            .running(self.replying)
            // What goes with the prompt, at the top of the box.
            .context(
                Button::new("scope")
                    .ghost()
                    .small()
                    .icon(IconName::FileText)
                    .label("Whole document")
                    .caret()
                    .accessibility_label("Send: whole document"),
            )
            .attach_button(true)
            .tool(Button::new("model").ghost().small().label("Fast model").caret())
    }
}
```

## A password or key field

A field whose text is a secret, such as a password or an AI service's key,
is an `Input` on an `InputState` made `.masked(true)`: it draws dots, a
screen reader meets it as a password field and reads none of it.
`.mask_toggle(true)` puts an eye at its end that shows what is typed and
hides it again ("Show password", "Hide password"); off by default, so turn
it on where the person may need to check what they pasted. Tab reaches it,
a press with the pointer leaves the focus and the selection in the text,
and the value never changes, only how it is drawn.

```rust
use gpui_kit::*;
use neo_ui::Input;
use neo_ui::input::InputState;

/// Where the person pastes the key of an AI service, hidden as it is typed.
pub struct KeyForm {
    key: Entity<InputState>,
}

impl KeyForm {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            // Masked: the field draws dots, and is a password field to a
            // screen reader.
            key: cx.new(|cx| InputState::new(window, cx).masked(true)),
        }
    }

    /// The key as typed, whether it is shown or hidden.
    pub fn key(&self, cx: &App) -> SharedString {
        self.key.read(cx).value()
    }
}

impl Render for KeyForm {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Input::new(&self.key)
            .accessibility_label("API key")
            // An eye at the end shows what is typed, and hides it again.
            .mask_toggle(true)
    }
}
```

## Panes the user resizes

`neo_ui::split::Split` lays panes side by side (`SplitAxis::Horizontal`) or
one over another (`SplitAxis::Vertical`), with a divider between each two
that the pointer drags and the keyboard moves (Tab reaches it; the arrow keys,
Home, End and Enter). Its sizes live in a `SplitState`, made once with
`cx.new(..)` and kept, with a `SplitPane` for each pane: its starting
`size`, its `min` and `max`, whether it is `collapsible` (dragged past half
its least size it snaps shut; a double click on its divider or Enter opens
it again) and whether it `grows` when the window is resized. Panes keep
their size by default: mark the main pane to grow, and the side panes keep
their widths; mark none, and the split keeps its proportions. Draw it with
`Split::new(id, &state)` and one `.pane(..)` or `.named_pane(name, ..)` for
each pane, in a parent that has a size.

The state's sizes are the app's to keep: hear `SplitEvent::Resized` (sent
once a drag is let go, a key moved the divider or a pane collapsed or
opened), read `open_size(pane)` and `is_collapsed(pane)`, and give them back
with `set_size`, `set_sizes` and `set_collapsed`, which tell nobody.
`SplitEvent::Resizing` comes as the pointer moves.

```rust
use gpui_kit::*;
use neo_ui::split::{Split, SplitAxis, SplitEvent, SplitPane, SplitState};

/// A presentation's window: the slides beside the slide, which takes what
/// the window gains. How wide the slides are, and whether they are shut, is
/// kept with the document.
pub struct SlidesWindow {
    panes: Entity<SplitState>,
    saved_width: Option<Pixels>,
    saved_shut: bool,
    _resized: Subscription,
}

impl SlidesWindow {
    pub fn new(saved_width: Option<Pixels>, saved_shut: bool, cx: &mut Context<Self>) -> Self {
        let panes = cx.new(|_| {
            SplitState::new(SplitAxis::Horizontal)
                .pane(
                    SplitPane::new()
                        .size(saved_width.unwrap_or(px(200.)))
                        .min(px(120.))
                        .max(px(400.))
                        .collapsed(saved_shut)
                        .collapsible(true),
                )
                // The slide grows with the window; the slides keep their width.
                .pane(SplitPane::new().min(px(320.)).grows())
        });
        // Once the user is done moving the divider, the document keeps it.
        let resized = cx.subscribe(&panes, |this, panes, event: &SplitEvent, cx| {
            if let SplitEvent::Resized { .. } = event {
                let panes = panes.read(cx);
                this.saved_width = panes.open_size(0);
                this.saved_shut = panes.is_collapsed(0);
                cx.notify();
            }
        });
        Self {
            panes,
            saved_width,
            saved_shut,
            _resized: resized,
        }
    }

    /// Another document opened: its layout, set as it was saved.
    pub fn restore(&mut self, width: Pixels, shut: bool, cx: &mut Context<Self>) {
        self.panes.update(cx, |panes, cx| {
            panes.set_size(0, width, cx);
            panes.set_collapsed(0, shut, cx);
        });
    }
}

impl Render for SlidesWindow {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(
            // A name for each pane: the divider is called after the slides.
            Split::new("slides-split", &self.panes)
                .named_pane("Slides", div().size_full())
                .named_pane("Slide", div().size_full()),
        )
    }
}
```

## The look and its tokens

Controls take their heights, corners, type sizes and durations from
`neo_look` (`CONTROL`, `CONTROL_SM`, `radius_lg(cx)`, `BODY`, `FAST`…) and
their colors from the theme (`cx.theme().border`, `.foreground`,
`.muted_foreground`, `.primary`) or neo-look's color functions
(`neo_look::card(cx)`): nothing is written out as a number, so everything
follows the chosen look. `neo_look::choose` changes the look of the whole
interface; a window draws it the next time it draws, so call `cx.notify()`
in the callback that chose it (or `cx.refresh_windows()` for every open
window), as after `neo_i18n::set_locale`. A light and dark switch is
`neo_look::choose(neo_look::chosen(cx).with_mode(mode), cx)`.

The type sizes are `CAPTION` (second lines, counts), `BODY` (what controls
and labels are written in) and `HEADING` (a heading over a group). A page's
or a section's heading, with a quiet line under it and actions on the
right, is `neo_ui::chrome::SectionHeader::new(title).subtitle(..).action(..)`.

```rust
use gpui_kit::*;
use neo_look::{Accent, BODY, CONTROL, Mode, radius_lg};
use neo_ui::prelude::*;

/// A chip as tall as a control, with the look's corner, colours and type:
/// no length or colour is written out, so it follows the look.
pub fn chip(label: &'static str, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .h(CONTROL)
        .px_3()
        .flex()
        .items_center()
        .rounded(radius_lg(cx))
        .border_1()
        .border_color(theme.border)
        .bg(neo_look::card(cx))
        .text_size(BODY)
        .text_color(theme.foreground)
        .child(label)
}

/// Another look for the whole interface; every control follows.
pub fn go_dark(cx: &mut App) {
    let look = neo_look::chosen(cx)
        .with_mode(Mode::Dark)
        .with_accent(Accent::Sky);
    neo_look::choose(look, cx);
}
```

## Shortcuts

A shortcut that is Cmd on macOS and Ctrl elsewhere is
`neo_ui::primary_shortcut("cmd-k", "ctrl-k", action, Some(context), cx)`;
`KeyBinding::new("secondary-k", ..)` panics. `neo_ui::with_shortcut(label,
"ctrl-k")` writes a label with its keys, in the platform's own words, for a
tooltip.
