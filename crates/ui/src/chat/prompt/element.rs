// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The prompt box as it is drawn from its state: the frame, the chips, the
//! words, the row of tools and the send button, the keys it takes before the
//! field does, and the list of suggestions over it.

use gpui_kit::assets::IconName;
use gpui_kit::base::input::{
    Backspace, Enter, Escape, IndentInline, MoveDown, MovePageDown, MovePageUp, MoveUp, Paste,
};
use gpui_kit::base::{
    ElementExt as _, RoleOverride, TestSupportExt as _, Textarea as BaseTextarea,
};
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::{ActiveTheme as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::radius_xl;

use super::super::attachment::{AttachmentOrigin, ChipActions, PromptAttachment, chip};
use super::super::suggest::{ListKey, mention_chip, popup};
use super::{Hold, KEY_CONTEXT, PromptInputState, StopReply, part};
use crate::focus::field_focus;
use crate::input::{field_accessibility, frame};
use crate::{Button, ui_text, with_shortcut};

/// The box a prompt to an AI is written in, at the foot of a conversation:
/// the words, growing from one line to a few and then scrolling; what is
/// attached, as chips above them; what goes with the prompt, in a row of the
/// app's own controls at the top ([`Self::context`]); and a row under them
/// with the app's own tools on the left and the send button on the right.
///
/// Enter sends and Shift+Enter starts a new line; Ctrl+Enter (Cmd+Enter on
/// macOS) sends too. While an input method is composing, Enter takes what
/// it composed instead. While a reply is being written
/// ([`PromptInputState::set_running`], or [`Self::running`]) the send
/// button is a stop button, and Escape stops too. Files pasted or dropped
/// on the box are attached, and so is a picture pasted alone; Backspace in
/// an empty box takes the last attachment away. A trigger the state was
/// given ([`PromptInputState::trigger`]) opens a list of suggestions under
/// it, or over the box when there is no room below; while it is open, Up,
/// Down, Page Up, Page Down, Enter, Tab and Escape are the list's, and Enter
/// never sends.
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
/// does. It is told when something is attached or taken away. While a list
/// of suggestions is open the words say they are expanded, and the list is a
/// list box of options, each named by its label and description; it is told
/// how many there are, the row the keys move to and what was taken.
#[derive(IntoElement)]
pub struct PromptInput {
    state: Entity<PromptInputState>,
    said: Option<SharedString>,
    placeholder: Option<SharedString>,
    running: Option<bool>,
    attach: bool,
    tools: Vec<AnyElement>,
    context: Vec<AnyElement>,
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
            context: Vec::new(),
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

    /// One of the app's own controls in a row at the top of the box, over
    /// the attachments and the words, in sight before anything is sent: what
    /// goes with the prompt, such as how much of a document (the selection,
    /// the whole document, nothing). A small ghost button with a caret that
    /// opens a menu of the choices ([`Button::caret`],
    /// [`DropdownMenu`](crate::DropdownMenu)) sits best there, or a small
    /// [`Select`](crate::Select) or [`Segmented`](crate::Segmented); name it
    /// for a screen reader by what it chooses as well as what is chosen.
    /// Several make a row that wraps in a narrow box. Tab meets them before
    /// the words.
    pub fn context(mut self, control: impl IntoElement) -> Self {
        self.context.push(control.into_any_element());
        self
    }
}

impl Styled for PromptInput {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// Gives `key` to the list of suggestions of `state`, and keeps it from the
/// field when the list took it.
fn list_key(state: &WeakEntity<PromptInputState>, key: ListKey, cx: &mut App) {
    let took = state
        .update(cx, |state, cx| state.list_key(key, cx))
        .unwrap_or(false);
    if took {
        cx.stop_propagation();
    }
}

impl RenderOnce for PromptInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = self.state.clone();
        let entity = state.entity_id();
        let (running, placeholder) = (self.running, self.placeholder.clone());
        state.update(cx, |state, cx| {
            state.prepare(running, placeholder, window, cx)
        });
        let (field, running, hold, attachments, said, drop_target, full, frame_bounds, listing) = {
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
                state.frame.clone(),
                state.suggest.is_open(),
            )
        };
        let focused = field.read(cx).focus_handle(cx).is_focused(window);
        let said_name = self.said.clone();
        field.update(cx, |field, _| {
            // While suggestions are open the words say so, as a combo box's
            // field does.
            let accessibility =
                field_accessibility(&field.presentation(), Role::MultilineTextInput, said_name)
                    .with_expanded((listing && focused).then_some(true));
            field.set_accessibility(accessibility);
        });
        let suggestions = popup(&state, frame_bounds.get(), focused, window, cx);
        drop_target.set(None);

        let theme = cx.theme();
        let (dark, background, primary, danger) = (
            theme.is_dark(),
            theme.background,
            theme.primary,
            theme.danger,
        );

        let context = (!self.context.is_empty()).then(|| {
            h_flex()
                .id(part("neo-prompt-context", entity))
                .test_support()
                .w_full()
                .min_w_0()
                .flex_wrap()
                .items_center()
                .gap_1()
                .children(self.context)
        });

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

        // The tools wrap onto more lines in a narrow box, such as a
        // sidebar's, and the send button stays at the end of the last.
        let row = h_flex()
            .id(part("neo-prompt-row", entity))
            .test_support()
            .w_full()
            .min_w_0()
            .items_end()
            .gap_1()
            .child(
                h_flex()
                    .id(part("neo-prompt-tools", entity))
                    .test_support()
                    .flex_1()
                    .min_w_0()
                    .flex_wrap()
                    .items_center()
                    .gap_1()
                    .children(attach)
                    .children(self.tools),
            )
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
        let (up, down, page_up, page_down, tab) = (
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
            .on_prepaint(move |bounds, _, _| frame_bounds.set(bounds))
            // Taken before the field sees them: what the box does with them
            // comes first. The list of suggestions takes Up, Down, Page Up,
            // Page Down, Enter, Tab and Escape while it is open.
            .capture_action(move |_: &MoveUp, _, cx| {
                list_key(&up, ListKey::Up, cx);
            })
            .capture_action(move |_: &MoveDown, _, cx| {
                list_key(&down, ListKey::Down, cx);
            })
            .capture_action(move |_: &MovePageUp, _, cx| {
                list_key(&page_up, ListKey::PageUp, cx);
            })
            .capture_action(move |_: &MovePageDown, _, cx| {
                list_key(&page_down, ListKey::PageDown, cx);
            })
            .capture_action(move |_: &IndentInline, window, cx| {
                let took = tab
                    .update(cx, |state, cx| state.on_tab(window, cx))
                    .unwrap_or(false);
                if took {
                    cx.stop_propagation();
                }
            })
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
            .children(context)
            .children(chips)
            .child(
                div()
                    .w_full()
                    .min_w_0()
                    .cursor_text()
                    .child(BaseTextarea::new(&field).token(mention_chip)),
            )
            .child(row)
            .children(said)
            .children(suggestions);
        // A border the app coloured keeps its colour with the focus.
        let edge = self.style.border_color;
        root.style().refine(&self.style);
        // One edge inside the border, as every field wears, and no ring
        // round it.
        let key = part("neo-prompt-focus", entity);
        field_focus(root, key, focused, edge, window, cx)
    }
}
