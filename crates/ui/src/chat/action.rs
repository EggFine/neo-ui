// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The app's own actions on a message: [`ChatAction`], shown with the
//! message's own copy, retry and edit.

use std::rc::Rc;

use gpui_kit::component::Icon;
use gpui_kit::*;

type Handler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// One of the app's own actions on a [`ChatMessage`](super::ChatMessage),
/// such as "Undo this change" under a reply that edited a document: an icon
/// and what it does, shown with the message's own copy, retry and edit and
/// by the same rules.
///
/// ```ignore
/// ChatMessage::new("a-7", ChatRole::Assistant)
///     .reply(&self.reply)
///     .action(
///         ChatAction::new("undo", IconName::Undo2, "Undo this change")
///             .show_label(true)
///             .disabled(!self.can_undo)
///             .tooltip(if self.can_undo { "Undo the 3 edits" } else { "Edited since: undo step by step" })
///             .on_click(cx.listener(|this, _, window, cx| this.undo_reply(window, cx))),
///     )
///     .latest(true)
/// ```
///
/// Under the newest reply ([`ChatMessage::latest`]) it is a button in the
/// row that is always in sight, after the message's own, with its label
/// beside its icon when [`Self::show_label`] says so. On older messages it
/// is the icon alone in the toolbar that shows while the pointer is over the
/// message or the focus is inside it, with its label as its tooltip. Tab
/// reaches it in either, and a screen reader names it by its label. A
/// message being written has none, as it has none of its own.
#[derive(Clone)]
pub struct ChatAction {
    pub(super) name: SharedString,
    pub(super) icon: Icon,
    pub(super) label: SharedString,
    pub(super) tooltip: Option<SharedString>,
    pub(super) show_label: bool,
    pub(super) disabled: bool,
    pub(super) on_click: Option<Handler>,
}

impl ChatAction {
    /// An action called `label` ("Undo this change"), drawn as `icon`.
    /// `name` tells it from the message's other actions; its element id is
    /// the message's id with `name`, as `(message_id, name)`.
    pub fn new(
        name: impl Into<SharedString>,
        icon: impl Into<Icon>,
        label: impl Into<SharedString>,
    ) -> Self {
        Self {
            name: name.into(),
            icon: icon.into(),
            label: label.into(),
            tooltip: None,
            show_label: false,
            disabled: false,
            on_click: None,
        }
    }

    /// What it does.
    pub fn on_click(
        mut self,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(on_click));
        self
    }

    /// Whether its label is written beside its icon in the row under the
    /// newest reply, for an action that matters more than the message's own;
    /// default false, the icon alone, as theirs are. In an older message's
    /// toolbar it is always the icon alone.
    pub fn show_label(mut self, show_label: bool) -> Self {
        self.show_label = show_label;
        self
    }

    /// Whether it cannot be pressed now. Say why in [`Self::tooltip`].
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What the pointer resting on it shows, in place of its label: more
    /// than its name, such as what it would undo or why it cannot.
    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = Some(tooltip.into());
        self
    }
}
