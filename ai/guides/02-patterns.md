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

<!-- snippet: settings_view.rs -->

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

<!-- snippet: disclosure.rs -->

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

<!-- snippet: rows.rs -->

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

<!-- snippet: menus.rs -->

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

<!-- snippet: feedback.rs -->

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

<!-- snippet: reply.rs -->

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

<!-- snippet: chat.rs -->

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

<!-- snippet: tool_call.rs -->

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

<!-- snippet: approval.rs -->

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

<!-- snippet: chat_list.rs -->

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

<!-- snippet: prompt.rs -->

## A password or key field

A field whose text is a secret, such as a password or an AI service's key,
is an `Input` on an `InputState` made `.masked(true)`: it draws dots, a
screen reader meets it as a password field and reads none of it.
`.mask_toggle(true)` puts an eye at its end that shows what is typed and
hides it again ("Show password", "Hide password"); off by default, so turn
it on where the person may need to check what they pasted. Tab reaches it,
a press with the pointer leaves the focus and the selection in the text,
and the value never changes, only how it is drawn.

<!-- snippet: password.rs -->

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

<!-- snippet: split.rs -->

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

<!-- snippet: tokens.rs -->

## Shortcuts

A shortcut that is Cmd on macOS and Ctrl elsewhere is
`neo_ui::primary_shortcut("cmd-k", "ctrl-k", action, Some(context), cx)`;
`KeyBinding::new("secondary-k", ..)` panics. `neo_ui::with_shortcut(label,
"ctrl-k")` writes a label with its keys, in the platform's own words, for a
tooltip.
