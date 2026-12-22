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

use std::cell::Cell;
use std::ops::Range;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::time::Duration;

use gpui_kit::assets::IconName;
use gpui_kit::base::input::{Backspace, Enter, Escape, InputEvent, Paste, TextareaState};
use gpui_kit::base::{RoleOverride, TestSupportExt as _, Textarea as BaseTextarea};
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::{ActiveTheme as _, ThemeStyled as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{PROMPT_LINES, radius_xl};

use super::attachment::{
    AttachmentId, AttachmentKind, AttachmentOrigin, AttachmentStatus, ChipActions,
    PromptAttachment, RefusalReason, RefusedAttachment, chip,
};
use crate::input::{field_accessibility, frame};
use crate::{Button, FEEDBACK_DEBOUNCE, ui_text, with_shortcut};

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
    _text_events: Subscription,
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
        let events = cx.subscribe(&text, |_, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                cx.emit(PromptInputEvent::Changed);
                cx.notify();
            }
        });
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
            _text_events: events,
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

    /// Puts a prompt that was sent back in the box, its words and its
    /// attachments, as after a send that failed.
    pub fn restore(
        &mut self,
        submission: PromptSubmission,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_text(submission.text, window, cx);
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
        let submission = PromptSubmission {
            text: tidy(&text).to_owned().into(),
            attachments: self.attachments.clone(),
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
    fn announce(&mut self, words: SharedString, cx: &mut Context<Self>) {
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
        // While a reply is written, Enter neither sends nor breaks the line.
        self.send(window, cx);
        true
    }

    /// Escape: stops a reply being written. Whether the box took it.
    fn on_escape(&mut self, cx: &mut Context<Self>) -> bool {
        if self.text.read(cx).is_composing() {
            return false;
        }
        self.stop(cx)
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

    /// The words' own state, for a test to drive an input method with.
    #[cfg(test)]
    pub(super) fn field(&self) -> &Entity<TextareaState> {
        &self.text
    }
}

/// `text` as it is sent: without the blank lines before the words and the
/// space after them.
fn tidy(text: &str) -> &str {
    let text = text.trim_end();
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        if !line.trim().is_empty() {
            break;
        }
        start += line.len();
    }
    &text[start..]
}

/// The box a prompt to an AI is written in, at the foot of a conversation:
/// the words, growing from one line to a few and then scrolling; what is
/// attached, as chips above them; and a row under them with the app's own
/// tools on the left and the send button on the right.
///
/// Enter sends and Shift+Enter starts a new line; Ctrl+Enter (Cmd+Enter on
/// macOS) sends too. While an input method is composing, Enter takes what
/// it composed instead. While a reply is being written
/// ([`PromptInputState::set_running`], or [`Self::running`]) the send
/// button is a stop button, and Escape stops too. Files pasted or dropped
/// on the box are attached, and so is a picture pasted alone; Backspace in
/// an empty box takes the last attachment away.
///
/// ```ignore
/// PromptInput::new(&self.prompt)
///     .accessibility_label("Message Claude")
///     .running(self.replying)
///     .attach_button(true)
///     .tool(model_picker)
/// ```
///
/// A screen reader meets the words as a field of several lines, named by
/// [`Self::accessibility_label`] or the placeholder; the attachments as a
/// list, each one by its name, size and state; and each button by what it
/// does. It is told when something is attached or taken away.
#[derive(IntoElement)]
pub struct PromptInput {
    state: Entity<PromptInputState>,
    said: Option<SharedString>,
    placeholder: Option<SharedString>,
    running: Option<bool>,
    attach: bool,
    tools: Vec<AnyElement>,
    style: StyleRefinement,
}

impl PromptInput {
    pub fn new(state: &Entity<PromptInputState>) -> Self {
        Self {
            state: state.clone(),
            said: None,
            placeholder: None,
            running: None,
            attach: false,
            tools: Vec::new(),
            style: StyleRefinement::default(),
        }
    }

    /// The name a screen reader gives the words, such as "Message Claude".
    /// Without it they are named by the placeholder.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// What the empty box says, in place of its state's
    /// ([`PromptInputState::placeholder`]).
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    /// Whether a reply is being written, from the view's own flag: the same
    /// as [`PromptInputState::set_running`], told on every frame.
    pub fn running(mut self, running: bool) -> Self {
        self.running = Some(running);
        self
    }

    /// Whether the row under the words starts with a paperclip button that
    /// opens the platform's dialog for choosing files to attach
    /// ([`PromptInputState::pick_files`]).
    pub fn attach_button(mut self, shown: bool) -> Self {
        self.attach = shown;
        self
    }

    /// One of the app's own controls in the row under the words, on the
    /// left, after the attach button: a model picker, a tool switch. Small
    /// ghost buttons ([`Button::ghost`], [`Button::small`]) sit best there.
    pub fn tool(mut self, tool: impl IntoElement) -> Self {
        self.tools.push(tool.into_any_element());
        self
    }

    /// Several of the app's own controls, as [`Self::tool`] puts one.
    pub fn tools(mut self, tools: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.tools
            .extend(tools.into_iter().map(IntoElement::into_any_element));
        self
    }
}

impl Styled for PromptInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// The id of a part of the box drawn from the state `entity`.
pub(super) fn part(name: &'static str, entity: EntityId) -> ElementId {
    ElementId::NamedInteger(name.into(), entity.as_u64())
}

impl RenderOnce for PromptInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.clone();
        let entity = state.entity_id();
        let (running, placeholder) = (self.running, self.placeholder.clone());
        state.update(cx, |state, cx| {
            state.prepare(running, placeholder, window, cx)
        });
        let (field, running, hold, attachments, said, drop_target, full) = {
            let state = state.read(cx);
            (
                state.text.clone(),
                state.running,
                state.hold(cx),
                state.attachments.clone(),
                state.said.clone(),
                state.drop_target.clone(),
                state
                    .max_attachments
                    .is_some_and(|max| state.attachments.len() >= max),
            )
        };
        let said_name = self.said.clone();
        field.update(cx, |field, _| {
            let accessibility =
                field_accessibility(&field.presentation(), Role::MultilineTextInput, said_name);
            field.set_accessibility(accessibility);
        });
        let focused = field.read(cx).focus_handle(cx).is_focused(window);
        drop_target.set(None);

        let theme = cx.theme();
        let (dark, background, primary, danger) = (
            theme.is_dark(),
            theme.background,
            theme.primary,
            theme.danger,
        );

        let chips = (!attachments.is_empty()).then(|| {
            h_flex()
                .id(part("neo-prompt-chips", entity))
                .test_support()
                .role(Role::List)
                .aria_label(ui_text!("prompt.attachments"))
                .w_full()
                .flex_wrap()
                .gap_1p5()
                .pb_1()
                .children(attachments.iter().map(|attachment| {
                    let id = attachment.id();
                    let (remover, retrier) = (state.downgrade(), state.downgrade());
                    let actions = ChipActions {
                        remove: Box::new(move |window, cx| {
                            remover
                                .update(cx, |state, cx| state.remove_for_person(id, window, cx))
                                .ok();
                        }),
                        retry: Box::new(move |_, cx| {
                            retrier.update(cx, |state, cx| state.retry(id, cx)).ok();
                        }),
                    };
                    chip(attachment, actions, window, cx)
                }))
        });

        let attach = self.attach.then(|| {
            let picker = state.downgrade();
            let label = ui_text!("prompt.attach");
            Button::new(part("neo-prompt-attach", entity))
                .ghost()
                .small()
                .icon(IconName::Paperclip)
                .tooltip(label.clone())
                .accessibility_label(label)
                .disabled(full)
                .on_click(move |_, window, cx| {
                    picker
                        .update(cx, |state, cx| state.pick_files(window, cx))
                        .ok();
                })
        });

        let action = part("neo-prompt-send", entity);
        let send = if running {
            let stopper = state.downgrade();
            let label = ui_text!("prompt.stop");
            Button::new(action)
                .primary()
                .small()
                .icon(IconName::Square)
                .tooltip(with_shortcut(&label, "escape"))
                .accessibility_label(label)
                .on_click(move |_, _, cx| {
                    stopper.update(cx, |state, cx| state.stop(cx)).ok();
                })
        } else {
            let sender = state.downgrade();
            let label = ui_text!("prompt.send");
            let tip = match hold {
                Some(Hold::Uploading) => ui_text!("prompt.wait_uploads"),
                Some(Hold::Failed) => ui_text!("prompt.fix_failed"),
                _ => with_shortcut(&label, "enter"),
            };
            Button::new(action)
                .primary()
                .small()
                .icon(IconName::ArrowUp)
                .tooltip(tip)
                .accessibility_label(label)
                .disabled(hold.is_some())
                .on_click(move |_, window, cx| {
                    sender.update(cx, |state, cx| state.send(window, cx)).ok();
                })
        }
        .rounded_full();

        let row = h_flex()
            .w_full()
            .min_w_0()
            .items_center()
            .gap_1()
            .children(attach)
            .children(self.tools)
            .child(div().flex_1())
            .child(send);

        let said = said.map(|words| {
            LiveRegion::new(part("neo-prompt-said", entity), words)
                .absolute()
                .size_0()
                .overflow_hidden()
        });

        let (enter, escape, back, paste, stop) = (
            state.downgrade(),
            state.downgrade(),
            state.downgrade(),
            state.downgrade(),
            state.downgrade(),
        );
        let (dropper, dragged) = (state.downgrade(), state.downgrade());
        let toucher = field.downgrade();
        let mut root = frame(part("neo-prompt", entity), focused, window, cx)
            // The words speak for the box; the frame says nothing of its own.
            .role(RoleOverride::Presentational)
            .key_context(KEY_CONTEXT)
            .relative()
            .flex_col()
            .gap_1()
            .py_2()
            .rounded(radius_xl(cx))
            .when(!dark, |root| root.bg(background))
            // Taken before the field sees them: what the box does with them
            // comes first. A list of suggestions under the caret (`/`, `@`)
            // will take Up, Down, Enter, Tab and Escape here too, while it
            // is open.
            .capture_action(move |action: &Enter, window, cx| {
                let took = enter
                    .update(cx, |state, cx| state.on_enter(action, window, cx))
                    .unwrap_or(false);
                if took {
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &Escape, _, cx| {
                let took = escape
                    .update(cx, |state, cx| state.on_escape(cx))
                    .unwrap_or(false);
                if took {
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &Backspace, window, cx| {
                let took = back
                    .update(cx, |state, cx| state.on_backspace(window, cx))
                    .unwrap_or(false);
                if took {
                    cx.stop_propagation();
                }
            })
            .capture_action(move |_: &Paste, _, cx| {
                let took = paste
                    .update(cx, |state, cx| state.on_paste(cx))
                    .unwrap_or(false);
                if took {
                    cx.stop_propagation();
                }
            })
            .on_action(move |_: &StopReply, _, cx| {
                let took = stop
                    .update(cx, |state, cx| state.stop(cx))
                    .unwrap_or(false);
                if !took {
                    cx.propagate();
                }
            })
            .on_drop(move |paths: &ExternalPaths, window, cx| {
                dropper
                    .update(cx, |state, cx| {
                        let offered = paths
                            .paths()
                            .iter()
                            .cloned()
                            .map(PromptAttachment::file)
                            .collect();
                        state.offer(offered, AttachmentOrigin::Dropped, cx);
                        state.focus(window, cx);
                    })
                    .ok();
            })
            .drag_over::<ExternalPaths>(move |style, paths, _, cx| {
                let takes = dragged
                    .upgrade()
                    .is_some_and(|state| state.read(cx).would_take(paths.paths()));
                drop_target.set(Some(takes));
                let colour = if takes { primary } else { danger };
                style.border_color(colour).bg(colour.opacity(0.06))
            })
            // A press on the box, round the words, puts the caret in them.
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                if let Some(field) = toucher.upgrade()
                    && !field.read(cx).focus_handle(cx).is_focused(window)
                {
                    field.update(cx, |field, cx| field.focus(window, cx));
                }
            })
            .children(chips)
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .cursor_text()
                    .child(BaseTextarea::new(&field)),
            )
            .child(row)
            .children(said);
        root.style().refine(&self.style);
        root.when(focused, |root| root.focus_ring_style(window, cx))
    }
}
