// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The box a prompt to an AI is written in: [`PromptInput`], drawn from a
//! [`PromptInputState`] the app keeps, which says what the person did
//! through [`PromptInputEvent`]s.
//!
//! The text is the kit's multi-line field. The box takes some of its keys
//! before the field does: Enter (which sends, or ends an input method's
//! composition), Escape (which stops a reply), Backspace in an empty box
//! (which takes the last attachment away) and the paste keys (a file or a
//! picture on the clipboard becomes an attachment, and so may a long text).
//! Tab moves on to the box's buttons, as the kit's field does by itself.
//!
//! A list of suggestions opens over the box as a trigger the app gave is
//! typed (`/` for commands, `@` for mentions; see the `suggest` module): while
//! it is open, Up, Down, Page Up, Page Down, Enter, Tab and Escape are its.

use std::cell::Cell;
use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::base::input::{Enter, InputEvent, TextareaState};
use gpui_kit::*;
use neo_look::PROMPT_LINES;

use super::attachment::{
    AttachmentId, AttachmentKind, AttachmentOrigin, AttachmentStatus, PromptAttachment,
    RefusalReason, RefusedAttachment,
};
use super::suggest::{PromptCommand, PromptMention, SuggestionQuery, Suggestions};
use crate::{FEEDBACK_DEBOUNCE, ui_text};

mod element;

pub use element::PromptInput;

actions!(prompt_input, [StopReply]);

/// The key context of the box, where Escape stops a reply whatever in it
/// has the focus.
const KEY_CONTEXT: &str = "PromptInput";

/// How long a pasted text is, in characters, before it becomes an
/// attachment, when the box is asked to make it one
/// ([`PromptInputState::long_paste_as_attachment`]).
pub const LONG_PASTE_CHARS: usize = 2_000;

/// How long an announcement stays in the tree for a screen reader.
const SAID_FOR: Duration = FEEDBACK_DEBOUNCE;

/// Marks the box's keys as bound, once for the app.
struct PromptKeys;

impl Global for PromptKeys {}

/// Binds Escape in the box, where it stops a reply being written. The
/// field's own Escape goes first while it has the focus; this one is for
/// the box's buttons. Once for the app.
fn bind_keys(cx: &mut App) {
    if cx.has_global::<PromptKeys>() {
        return;
    }
    cx.set_global(PromptKeys);
    cx.bind_keys([KeyBinding::new("escape", StopReply, Some(KEY_CONTEXT))]);
}

/// What the person sent: the words, with what was attached.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct PromptSubmission {
    /// The words, without the blank lines before them or the space after.
    /// Empty when only attachments were sent.
    pub text: SharedString,
    /// What went with them, in the order they were attached.
    pub attachments: Vec<PromptAttachment>,
    /// Who and what the words mention, as chips, in their order, each with
    /// where its text is in [`Self::text`].
    pub mentions: Vec<PromptMention>,
}

/// What the person did in the box.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum PromptInputEvent {
    /// Sent, with Enter, Ctrl+Enter (Cmd+Enter on macOS) or the send
    /// button. The box is cleared, unless it was made not to be
    /// ([`PromptInputState::clear_on_send`]).
    Send(PromptSubmission),
    /// Asked to stop the reply being written, with the stop button or
    /// Escape. The box stays running until the app says it stopped
    /// ([`PromptInputState::set_running`]).
    Stop,
    /// The words changed.
    Changed,
    /// The person attached something: pasted, dropped or chose it.
    Added(PromptAttachment),
    /// The person took an attachment away: with its button, or with
    /// Backspace in an empty box.
    Removed(PromptAttachment),
    /// What the person offered and the box did not take, and why: the app
    /// says so to them.
    Refused(Vec<RefusedAttachment>),
    /// The person asked for an attachment that failed to be tried again.
    Retry(PromptAttachment),
    /// A list of suggestions whose trigger is
    /// [asynchronous](super::PromptTrigger::asynchronous) asks what to show
    /// for what is typed: the app answers with
    /// [`PromptInputState::set_suggestions`].
    Suggest(SuggestionQuery),
    /// The person took a command that runs, such as `/clear`: what was
    /// typed for it is cleared, and the app runs it.
    Command(PromptCommand),
}

/// Why sending waits, when it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Hold {
    /// Nothing to send: no words and nothing attached.
    Empty,
    /// A reply is being written.
    Running,
    /// An attachment is still going up.
    Uploading,
    /// An attachment did not go up.
    Failed,
}

/// The state of a [`PromptInput`]: the words, what is attached, whether a
/// reply is being written, and what the box takes. The app makes it once,
/// keeps it, and hears it through [`PromptInputEvent`]s.
///
/// ```ignore
/// let prompt = cx.new(|cx| {
///     PromptInputState::new(window, cx)
///         .placeholder("Ask anything")
///         .accept_extensions(["png", "jpg", "pdf", "txt"])
///         .max_attachments(10)
/// });
/// cx.subscribe_in(&prompt, window, |this, prompt, event, window, cx| match event {
///     PromptInputEvent::Send(sent) => this.ask(sent.clone(), cx),
///     PromptInputEvent::Stop => this.stop_reply(cx),
///     PromptInputEvent::Refused(refused) => this.say_why(refused, window, cx),
///     _ => {}
/// })
/// .detach();
/// ```
pub struct PromptInputState {
    text: Entity<TextareaState>,
    attachments: Vec<PromptAttachment>,
    running: bool,
    lines: usize,
    /// The lines the field was last told it may grow to.
    shown_lines: usize,
    clear_on_send: bool,
    long_paste: Option<usize>,
    long_paste_chars: usize,
    /// The extensions taken, in lower case: all when empty.
    accept: Vec<String>,
    max_attachments: Option<usize>,
    max_size: Option<u64>,
    placeholder: Option<SharedString>,
    /// The placeholder the field was last given.
    shown_placeholder: Option<SharedString>,
    /// What a screen reader is being told, and which telling it is.
    said: Option<SharedString>,
    said_generation: u64,
    /// Whether files dragged over the box in the last frame would be taken:
    /// none when nothing was dragged over it.
    drop_target: Rc<Cell<Option<bool>>>,
    /// The triggers, and the list of suggestions one of them opened.
    pub(super) suggest: Suggestions,
    /// Where the box was drawn, for the list to open over it.
    frame: Rc<Cell<Bounds<Pixels>>>,
    _text_events: Subscription,
    _text_moves: Subscription,
}

impl EventEmitter<PromptInputEvent> for PromptInputState {}

impl Focusable for PromptInputState {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.text.read(cx).focus_handle(cx)
    }
}

impl PromptInputState {
    /// An empty box that grows to [`PROMPT_LINES`] lines, takes any file,
    /// and is cleared when it sends. The first one binds Escape in the
    /// box's key context (`PromptInput`).
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        bind_keys(cx);
        let text = cx.new(|cx| {
            TextareaState::new(window, cx)
                .auto_grow(1, PROMPT_LINES)
                .submit_on_enter(true)
        });
        let events = cx.subscribe(&text, |this, _, event: &InputEvent, cx| match event {
            InputEvent::Change => {
                this.suggest.changed();
                cx.emit(PromptInputEvent::Changed);
                this.look(cx);
                cx.notify();
            }
            InputEvent::Focus => {
                this.suggest.forget();
                this.look(cx);
            }
            InputEvent::Blur => this.blurred(cx),
            _ => {}
        });
        // The caret moved, without a change to the words: the list follows.
        let moves = cx.observe(&text, |this, _, cx| this.look(cx));
        Self {
            text,
            attachments: Vec::new(),
            running: false,
            lines: PROMPT_LINES,
            shown_lines: PROMPT_LINES,
            clear_on_send: true,
            long_paste: None,
            long_paste_chars: LONG_PASTE_CHARS,
            accept: Vec::new(),
            max_attachments: None,
            max_size: None,
            placeholder: None,
            shown_placeholder: None,
            said: None,
            said_generation: 0,
            drop_target: Rc::new(Cell::new(None)),
            suggest: Suggestions::default(),
            frame: Rc::default(),
            _text_events: events,
            _text_moves: moves,
        }
    }

    /// What the empty box says, such as "Ask anything": "Write a message…"
    /// without it. A screen reader names the box by it too, unless the box
    /// is given a name ([`PromptInput::accessibility_label`]).
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// How many lines the text grows to before it scrolls inside the box:
    /// [`PROMPT_LINES`] without this, and never fewer than one.
    pub fn max_lines(mut self, lines: usize) -> Self {
        self.lines = lines.max(1);
        self
    }

    /// Whether sending empties the box (it does without this). An app that
    /// keeps the words until it knows the prompt went through makes it
    /// `false` and calls [`Self::clear`] once it does; one that lets it be
    /// cleared puts a prompt that failed back with [`Self::restore`].
    pub fn clear_on_send(mut self, clear: bool) -> Self {
        self.clear_on_send = clear;
        self
    }

    /// Whether a pasted text longer than [`Self::long_paste_chars`]
    /// ([`LONG_PASTE_CHARS`] without it) becomes an attachment ("Pasted
    /// text, 3,214 characters") instead of going into the words, as some
    /// chat apps do. It does not without this.
    pub fn long_paste_as_attachment(mut self, attach: bool) -> Self {
        self.long_paste = attach.then_some(self.long_paste_chars);
        self
    }

    /// How long a pasted text is, in characters, before it becomes an
    /// attachment, once [`Self::long_paste_as_attachment`] asks for that.
    pub fn long_paste_chars(mut self, chars: usize) -> Self {
        self.long_paste_chars = chars;
        if self.long_paste.is_some() {
            self.long_paste = Some(chars);
        }
        self
    }

    /// The extensions of the files the box takes, such as `["png", "pdf"]`
    /// (with or without the dot, in any case); a pasted picture is taken by
    /// its format's (`png`). It takes any file without this. What it does
    /// not take is [refused](PromptInputEvent::Refused).
    pub fn accept_extensions(
        mut self,
        extensions: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Self {
        self.accept = extensions
            .into_iter()
            .map(|extension| extension.as_ref().trim_start_matches('.').to_lowercase())
            .filter(|extension| !extension.is_empty())
            .collect();
        self
    }

    /// How many attachments the box holds at most: what the person offers
    /// past that is [refused](PromptInputEvent::Refused).
    pub fn max_attachments(mut self, count: usize) -> Self {
        self.max_attachments = Some(count);
        self
    }

    /// How large, in bytes, an attachment may be: a larger one is
    /// [refused](PromptInputEvent::Refused). One whose size is not known is
    /// taken.
    pub fn max_attachment_size(mut self, bytes: u64) -> Self {
        self.max_size = Some(bytes);
        self
    }

    /// Whether a reply is being written: the send button is then a stop
    /// button, Escape stops, and nothing is sent. The app sets it when it
    /// asks the model and clears it when the reply is done or stopped.
    pub fn set_running(&mut self, running: bool, cx: &mut Context<Self>) {
        if self.running != running {
            self.running = running;
            cx.notify();
        }
    }

    /// Whether a reply is being written.
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// The words, as they are written.
    pub fn text(&self, cx: &App) -> SharedString {
        self.text.read(cx).value()
    }

    /// Puts `text` in the box in place of its words, with the caret at the
    /// start; it cannot be undone.
    pub fn set_text(
        &mut self,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text: SharedString = text.into();
        self.text
            .update(cx, |field, cx| field.set_value(text, window, cx));
        cx.emit(PromptInputEvent::Changed);
        cx.notify();
    }

    /// Empties the box: its words and its attachments, with no events for
    /// them.
    pub fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.text.update(cx, |field, cx| field.clean(window, cx));
        self.attachments.clear();
        cx.notify();
    }

    /// Puts a prompt that was sent back in the box, its words (with its
    /// mentions as chips) and its attachments, as after a send that failed.
    pub fn restore(
        &mut self,
        submission: PromptSubmission,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let content = Self::with_chips(submission.text, &submission.mentions);
        self.text
            .update(cx, |field, cx| field.set_value(content, window, cx));
        cx.emit(PromptInputEvent::Changed);
        self.attachments = submission.attachments;
        cx.notify();
    }

    /// Moves the focus to the words.
    pub fn focus(&self, window: &mut Window, cx: &mut App) {
        self.text.update(cx, |field, cx| field.focus(window, cx));
    }

    /// What is attached, in the order it was attached.
    pub fn attachments(&self) -> &[PromptAttachment] {
        &self.attachments
    }

    /// Attaches `attachment` as the app's own: as it is, whatever the box
    /// takes from the person, and with no event.
    pub fn add_attachment(
        &mut self,
        attachment: PromptAttachment,
        cx: &mut Context<Self>,
    ) -> AttachmentId {
        let attachment = attachment.with_origin(AttachmentOrigin::App);
        let id = attachment.id();
        self.attachments.push(attachment);
        cx.notify();
        id
    }

    /// Takes the attachment `id` away, with no event; what it was, if it
    /// was there.
    pub fn remove_attachment(
        &mut self,
        id: AttachmentId,
        cx: &mut Context<Self>,
    ) -> Option<PromptAttachment> {
        let at = self
            .attachments
            .iter()
            .position(|attachment| attachment.id() == id)?;
        cx.notify();
        Some(self.attachments.remove(at))
    }

    /// Says where the attachment `id` is on its way: going up, failed, or
    /// ready. False when there is no such attachment.
    pub fn set_attachment_status(
        &mut self,
        id: AttachmentId,
        status: AttachmentStatus,
        cx: &mut Context<Self>,
    ) -> bool {
        let Some(attachment) = self
            .attachments
            .iter_mut()
            .find(|attachment| attachment.id() == id)
        else {
            return false;
        };
        attachment.set_status(status);
        cx.notify();
        true
    }

    /// Attaches the files at `paths` as if the person had chosen them, from
    /// a button or a menu of the app's own: what the box does not take is
    /// refused, and each one attached is [`PromptInputEvent::Added`] and
    /// told to a screen reader.
    pub fn attach_paths(
        &mut self,
        paths: impl IntoIterator<Item = impl Into<PathBuf>>,
        cx: &mut Context<Self>,
    ) {
        let offered = paths.into_iter().map(PromptAttachment::file).collect();
        self.offer(offered, AttachmentOrigin::Picked, cx);
    }

    /// Opens the platform's dialog for choosing files, and attaches those
    /// chosen as [`Self::attach_paths`] does. The attach button
    /// ([`PromptInput::attach_button`]) does this.
    pub fn pick_files(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = cx.prompt_for_paths(PathPromptOptions {
            files: true,
            directories: false,
            multiple: true,
            prompt: Some(ui_text!("prompt.attach")),
        });
        cx.spawn_in(window, async move |this, cx| {
            let Ok(Ok(Some(paths))) = chosen.await else {
                return;
            };
            this.update_in(cx, |this, window, cx| {
                this.attach_paths(paths, cx);
                this.focus(window, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Whether the box would send now: it has words or attachments, no
    /// reply is being written, and every attachment is ready.
    pub fn can_send(&self, cx: &App) -> bool {
        self.hold(cx).is_none()
    }

    fn hold(&self, cx: &App) -> Option<Hold> {
        if self.running {
            return Some(Hold::Running);
        }
        if self
            .attachments
            .iter()
            .any(|attachment| attachment.status().is_uploading())
        {
            return Some(Hold::Uploading);
        }
        if self
            .attachments
            .iter()
            .any(|attachment| attachment.status().is_failed())
        {
            return Some(Hold::Failed);
        }
        let blank = self.text.read(cx).value().trim().is_empty();
        (blank && self.attachments.is_empty()).then_some(Hold::Empty)
    }

    /// Sends what is in the box, as Enter does, when it can
    /// ([`Self::can_send`]): [`PromptInputEvent::Send`], and the box
    /// emptied unless it keeps its words. Whether it sent.
    pub fn send(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.can_send(cx) {
            return false;
        }
        let text = self.text.read(cx).value();
        let kept = tidy_range(&text);
        let submission = PromptSubmission {
            text: text[kept.clone()].to_owned().into(),
            attachments: self.attachments.clone(),
            mentions: self.sent_mentions(kept, cx),
        };
        if self.clear_on_send {
            self.text.update(cx, |field, cx| field.clean(window, cx));
            self.attachments.clear();
        }
        cx.emit(PromptInputEvent::Send(submission));
        cx.notify();
        true
    }

    /// Asks for the reply being written to stop, as the stop button and
    /// Escape do: [`PromptInputEvent::Stop`]. Whether one was being
    /// written.
    pub fn stop(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.running {
            return false;
        }
        cx.emit(PromptInputEvent::Stop);
        true
    }

    /// Where the caret is in the words, in bytes: for a list of
    /// suggestions the app opens as the person types (`/` for commands, `@`
    /// for people or files), with [`Self::caret_bounds`] and
    /// [`Self::replace_range`].
    pub fn cursor(&self, cx: &App) -> usize {
        self.text.read(cx).cursor()
    }

    /// Where the caret was drawn in the last frame, in the window: the
    /// place to open a list of suggestions under or over. None before the
    /// box is drawn.
    pub fn caret_bounds(&self, cx: &App) -> Option<Bounds<Pixels>> {
        let field = self.text.read(cx);
        let at = field.cursor();
        field.range_to_bounds(&(at..at))
    }

    /// Writes `text` over the words in `range` (in bytes), with the caret
    /// after it, as a suggestion taken does; it can be undone.
    pub fn replace_range(
        &mut self,
        range: Range<usize>,
        text: impl Into<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let text: SharedString = text.into();
        self.text.update(cx, |field, cx| {
            let len = field.value().len();
            let range = range.start.min(len)..range.end.min(len);
            field.set_selected_range(range, cx);
            field.replace(text, window, cx);
        });
    }

    /// Whether the box would take the files at `paths`, by their kind: for
    /// the highlight while they are dragged over it.
    fn would_take(&self, paths: &[PathBuf]) -> bool {
        paths.iter().any(|path| {
            !path.is_dir()
                && (self.accept.is_empty()
                    || path
                        .extension()
                        .map(|extension| extension.to_string_lossy().to_lowercase())
                        .is_some_and(|extension| self.accept.contains(&extension)))
        })
    }

    /// Whether the box takes what `attachment` holds.
    fn takes(&self, attachment: &PromptAttachment) -> bool {
        if attachment.path().is_some_and(|path| path.is_dir()) {
            return false;
        }
        if self.accept.is_empty() || attachment.kind() == AttachmentKind::Text {
            return true;
        }
        attachment
            .extension()
            .is_some_and(|extension| self.accept.contains(&extension))
    }

    /// Attaches what the person offered, as far as the box takes it:
    /// [`PromptInputEvent::Added`] for each one taken, one
    /// [`PromptInputEvent::Refused`] for the rest, and a word to a screen
    /// reader.
    pub(super) fn offer(
        &mut self,
        offered: Vec<PromptAttachment>,
        origin: AttachmentOrigin,
        cx: &mut Context<Self>,
    ) {
        let mut added = Vec::new();
        let mut refused = Vec::new();
        for attachment in offered {
            let attachment = attachment.with_origin(origin);
            let reason = if !self.takes(&attachment) {
                Some(RefusalReason::Kind)
            } else if self
                .max_size
                .is_some_and(|max| attachment.size().is_some_and(|size| size > max))
            {
                Some(RefusalReason::TooLarge)
            } else if self
                .max_attachments
                .is_some_and(|max| self.attachments.len() >= max)
            {
                Some(RefusalReason::TooMany)
            } else {
                None
            };
            match reason {
                Some(reason) => refused.push(RefusedAttachment { attachment, reason }),
                None => {
                    self.attachments.push(attachment.clone());
                    added.push(attachment);
                }
            }
        }
        match added.as_slice() {
            [] => {}
            [one] => self.announce(ui_text!("prompt.added", name = one.name()), cx),
            many => self.announce(ui_text!("prompt.added_many", count = many.len()), cx),
        }
        for attachment in added {
            cx.emit(PromptInputEvent::Added(attachment));
        }
        if !refused.is_empty() {
            cx.emit(PromptInputEvent::Refused(refused));
        }
        cx.notify();
    }

    /// Takes the attachment `id` away for the person, says so, and gives
    /// the words the focus, as its button is gone.
    fn remove_for_person(&mut self, id: AttachmentId, window: &mut Window, cx: &mut Context<Self>) {
        let Some(removed) = self.remove_attachment(id, cx) else {
            return;
        };
        self.announce(ui_text!("prompt.removed", name = removed.name()), cx);
        cx.emit(PromptInputEvent::Removed(removed));
        self.focus(window, cx);
    }

    fn retry(&mut self, id: AttachmentId, cx: &mut Context<Self>) {
        if let Some(attachment) = self
            .attachments
            .iter()
            .find(|attachment| attachment.id() == id)
        {
            cx.emit(PromptInputEvent::Retry(attachment.clone()));
        }
    }

    /// Tells a screen reader `words`, politely, for a while.
    pub(super) fn announce(&mut self, words: SharedString, cx: &mut Context<Self>) {
        self.said_generation = self.said_generation.wrapping_add(1);
        let generation = self.said_generation;
        self.said = Some(words);
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(SAID_FOR).await;
            this.update(cx, |this, cx| {
                if this.said_generation == generation {
                    this.said = None;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Enter: ends a composition, sends, or (with Shift) leaves the field
    /// to start a new line. Whether the box took it.
    fn on_enter(&mut self, enter: &Enter, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.text.read(cx).is_composing() {
            // The input method's Enter takes what it composed, as it is.
            self.text
                .update(cx, |field, cx| field.unmark_text(window, cx));
            return true;
        }
        if enter.shift && !enter.secondary {
            return false;
        }
        // With suggestions open, Enter takes one and never sends.
        if self.suggest.is_open() {
            self.take_highlighted(window, cx);
            return true;
        }
        // While a reply is written, Enter neither sends nor breaks the line.
        self.send(window, cx);
        true
    }

    /// Escape: closes the suggestions, or else stops a reply being written.
    /// Whether the box took it.
    fn on_escape(&mut self, cx: &mut Context<Self>) -> bool {
        if self.text.read(cx).is_composing() {
            return false;
        }
        if self.suggest.is_open() {
            self.dismiss(cx);
            return true;
        }
        self.stop(cx)
    }

    /// Tab: takes the suggestion the keys are on, while there is one.
    /// Whether the box took it; without, Tab moves on.
    fn on_tab(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let has_row = self.suggest.is_open() && self.suggesting_row();
        if has_row {
            self.take_highlighted(window, cx);
        }
        has_row
    }

    /// Backspace in an empty box takes the last attachment away. Whether
    /// the box took it.
    fn on_backspace(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.text.read(cx).value().is_empty() {
            return false;
        }
        let Some(last) = self.attachments.last().map(PromptAttachment::id) else {
            return false;
        };
        self.remove_for_person(last, window, cx);
        true
    }

    /// The paste keys: files on the clipboard, or a picture with no text,
    /// become attachments, and so does a long text when the box is asked
    /// to make one. Whether the box took the paste; the field pastes the
    /// text when it did not.
    fn on_paste(&mut self, cx: &mut Context<Self>) -> bool {
        let Some(clipboard) = cx.read_from_clipboard() else {
            return false;
        };
        let mut files = Vec::new();
        let mut images = Vec::new();
        let mut has_text = false;
        for entry in clipboard.entries() {
            match entry {
                ClipboardEntry::ExternalPaths(paths) => files.extend(paths.paths().iter().cloned()),
                ClipboardEntry::Image(image) => images.push(Arc::new(image.clone())),
                ClipboardEntry::String(text) => has_text |= !text.text().trim().is_empty(),
            }
        }
        if !files.is_empty() {
            let offered = files.into_iter().map(PromptAttachment::file).collect();
            self.offer(offered, AttachmentOrigin::Pasted, cx);
            return true;
        }
        // A text copied from a document often comes with a picture of
        // itself: the text is what was meant.
        if !has_text && !images.is_empty() {
            let offered = images
                .into_iter()
                .map(|image| PromptAttachment::image(image, ui_text!("prompt.pasted_image")))
                .collect();
            self.offer(offered, AttachmentOrigin::Pasted, cx);
            return true;
        }
        match (self.long_paste, clipboard.text()) {
            (Some(limit), Some(text)) if text.chars().count() > limit => {
                self.offer(
                    vec![PromptAttachment::text(text)],
                    AttachmentOrigin::Pasted,
                    cx,
                );
                true
            }
            _ => false,
        }
    }

    /// Hands the field what this frame draws it with: whether a reply is
    /// running, if the element says, and the placeholder and the lines,
    /// when they changed.
    fn prepare(
        &mut self,
        running: Option<bool>,
        placeholder: Option<SharedString>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(running) = running {
            self.running = running;
        }
        let placeholder = placeholder
            .or_else(|| self.placeholder.clone())
            .unwrap_or_else(|| ui_text!("prompt.placeholder"));
        if self.shown_placeholder.as_ref() != Some(&placeholder) {
            self.shown_placeholder = Some(placeholder.clone());
            self.text.update(cx, |field, cx| {
                field.set_placeholder(placeholder, window, cx)
            });
        }
        if self.shown_lines != self.lines {
            self.shown_lines = self.lines;
            let lines = self.lines;
            self.text
                .update(cx, |field, cx| field.set_auto_grow(1, lines, cx));
        }
    }

    /// Whether files dragged over the box in the last frame would be
    /// taken; none when nothing was dragged over it.
    #[cfg(test)]
    pub(super) fn drop_highlight(&self) -> Option<bool> {
        self.drop_target.get()
    }

    /// The words' own state: for the suggestions to write in, and for a
    /// test to drive an input method with.
    pub(super) fn field(&self) -> &Entity<TextareaState> {
        &self.text
    }

    /// The words' own state, as it is now.
    pub(super) fn field_ref<'a>(&self, cx: &'a App) -> &'a TextareaState {
        self.text.read(cx)
    }
}

/// The part of `text` that is sent: without the blank lines before the
/// words and the space after them.
fn tidy_range(text: &str) -> Range<usize> {
    let text = text.trim_end();
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        if !line.trim().is_empty() {
            break;
        }
        start += line.len();
    }
    start..text.len()
}

/// The id of a part of the box drawn from the state `entity`.
pub(super) fn part(name: &'static str, entity: EntityId) -> ElementId {
    ElementId::NamedInteger(name.into(), entity.as_u64())
}
