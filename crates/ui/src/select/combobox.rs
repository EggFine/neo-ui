// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A field that takes a value of its own or one of the suggestions under
//! it: the font size box, the name box, the zoom box.
//!
//! The kit's unstyled combo box root (`gpui_kit::base::Combobox`) gives the
//! field the combo box's part for a screen reader: the field itself is the
//! editable combo box, named, valued by its text and saying whether its list
//! is open. The field is neo-ui's [`Input`]; the list is the one a
//! [`Select`](super::Select) drops.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::input::{
    Enter, Escape, InputEvent, InputState, MoveDown, MovePageDown, MovePageUp, MoveUp,
};
use gpui_kit::base::{
    Align, Combobox as BaseCombobox, ElementExt as _, POPUP_PRIORITY, Placement, Positioner,
    TestSupportExt as _, layer_priority,
};
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{CAPTION, CONTROL_2XS, radius_control_xs};

use super::SelectSize;
use super::list::{DismissHandler, DropList, Dropped, Move, PickHandler, Row, moved};
use crate::overlays::surface;
use crate::{Input, SmoothUniformScroll, ui_text};

/// Which suggestions the list shows as the user types.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ComboFilter {
    /// All of them, the first that starts with the text marked: the font
    /// size box.
    #[default]
    None,
    /// Those that start with the text.
    Prefix,
    /// Those that hold the text anywhere.
    Contains,
}

impl ComboFilter {
    /// Whether the list shows a suggestion, by its text and its search
    /// aliases, for what is typed.
    fn keeps(self, suggestion: &str, aliases: &[SharedString], typed: &str) -> bool {
        let typed = typed.to_lowercase();
        let mut names = names_of(suggestion, aliases);
        match self {
            ComboFilter::None => true,
            ComboFilter::Prefix => names.any(|name| name.starts_with(&typed)),
            ComboFilter::Contains => names.any(|name| name.contains(&typed)),
        }
    }
}

/// A suggestion's text and its search aliases, in lower case.
fn names_of<'a>(
    suggestion: &'a str,
    aliases: &'a [SharedString],
) -> impl Iterator<Item = String> + 'a {
    std::iter::once(suggestion)
        .chain(aliases.iter().map(SharedString::as_ref))
        .map(str::to_lowercase)
}

type CommitHandler = Rc<dyn Fn(&str, &mut Window, &mut App) -> Result<(), SharedString>>;
type CancelHandler = DismissHandler;
/// Commits a text, as the field shows it.
type CommitText = Rc<dyn Fn(SharedString, &mut Window, &mut App)>;

/// A field that takes a value of its own or one of its suggestions.
///
/// Its owner keeps the value: [`ComboBox::new`] is told it on every frame,
/// and [`ComboBox::on_commit`] hears the text the user commits, with Enter,
/// a suggestion picked or the focus leaving. A commit the owner refuses
/// (`Err` with what is wrong) keeps the text in the field and says why
/// under it.
///
/// Down and Up open the suggestions and move along them; Enter commits the
/// one the keys are on, or the text; Escape closes the list, then puts the
/// owner's value back.
#[derive(IntoElement)]
pub struct ComboBox {
    id: ElementId,
    text: SharedString,
    suggestions: Rc<[SharedString]>,
    aliases: Rc<[Rc<[SharedString]>]>,
    filter: ComboFilter,
    on_commit: Option<CommitHandler>,
    on_cancel: Option<CancelHandler>,
    numeric: bool,
    size: SelectSize,
    said: Option<SharedString>,
    style: StyleRefinement,
}

impl ComboBox {
    /// The field, showing `text`, the value its owner keeps.
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            suggestions: Rc::from(Vec::new()),
            aliases: Rc::from(Vec::new()),
            filter: ComboFilter::default(),
            on_commit: None,
            on_cancel: None,
            numeric: false,
            size: SelectSize::default(),
            said: None,
            style: StyleRefinement::default(),
        }
    }

    /// What the list under it offers, in order. With none, the field has
    /// no arrow.
    pub fn suggestions(mut self, suggestions: Rc<[SharedString]>) -> Self {
        self.suggestions = suggestions;
        self
    }

    /// Other names each suggestion is also found by as the user types, in
    /// the suggestions' order: `aliases[i]` for the `i`th suggestion, none
    /// for those past the end. A font's English and Chinese names, so that
    /// "SimSun" finds 宋体. They filter and mark the list as its text does,
    /// but are never shown or read out, and what is committed is the
    /// suggestion's own text.
    pub fn search_aliases(mut self, aliases: Rc<[Rc<[SharedString]>]>) -> Self {
        self.aliases = aliases;
        self
    }

    /// Which suggestions the list shows as the user types.
    pub fn filter(mut self, filter: ComboFilter) -> Self {
        self.filter = filter;
        self
    }

    /// Called with the text the user commits. `Err` says what is wrong with
    /// it: the text stays, and the message shows under the field.
    pub fn on_commit(
        mut self,
        handler: impl Fn(&str, &mut Window, &mut App) -> Result<(), SharedString> + 'static,
    ) -> Self {
        self.on_commit = Some(Rc::new(handler));
        self
    }

    /// Called when Escape puts the owner's value back.
    pub fn on_cancel(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_cancel = Some(Rc::new(handler));
        self
    }

    /// For a number, such as a font size: its text is selected when the
    /// field takes the focus, and Up and Down, while the list is closed,
    /// commit the next suggestion above or below it.
    pub fn numeric(mut self, numeric: bool) -> Self {
        self.numeric = numeric;
        self
    }

    pub fn size(mut self, size: SelectSize) -> Self {
        self.size = size;
        self
    }

    /// The name a screen reader gives the field: what it is for.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }
}

impl crate::FieldControl for ComboBox {
    fn label_from_field(mut self, label: SharedString) -> Self {
        self.said.get_or_insert(label);
        self
    }
}

impl Styled for ComboBox {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a combo box keeps under its id between frames.
struct Memory {
    field: Entity<InputState>,
    open: bool,
    /// Whether the list shows what the typed text keeps, rather than all.
    filtered: bool,
    /// The suggestion the keys are on.
    highlighted: Option<usize>,
    /// The owner's value the field last showed.
    shown: Option<SharedString>,
    /// The user has changed the text since.
    edited: bool,
    error: Option<SharedString>,
    numeric: bool,
    on_commit: Option<CommitHandler>,
    anchor: Rc<Cell<Bounds<Pixels>>>,
    scroll: SmoothUniformScroll,
    reveal: Option<ScrollStrategy>,
    dropped: Dropped,
    _field_events: Subscription,
}

impl Memory {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx));
        let events = cx.subscribe_in(
            &field,
            window,
            |this, field, event, window, cx| match event {
                InputEvent::Change => {
                    this.edited = true;
                    this.error = None;
                    this.filtered = true;
                    this.highlighted = None;
                    this.reveal = Some(ScrollStrategy::Top);
                    this.set_open(true, cx);
                }
                InputEvent::Focus if this.numeric => {
                    field.update(cx, |field, cx| field.select_all(window, cx));
                }
                InputEvent::Blur => {
                    this.set_open(false, cx);
                    if this.edited {
                        let text = field.read(cx).value();
                        this.commit(text, window, cx);
                    }
                }
                _ => {}
            },
        );
        Self {
            field,
            open: false,
            filtered: false,
            highlighted: None,
            shown: None,
            edited: false,
            error: None,
            numeric: false,
            on_commit: None,
            anchor: Rc::default(),
            scroll: SmoothUniformScroll::new(),
            reveal: None,
            dropped: Dropped::default(),
            _field_events: events,
        }
    }

    fn set_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.open != open {
            self.open = open;
            self.dropped.set(open, cx);
            if !open {
                self.filtered = false;
            }
            cx.notify();
        }
    }

    /// Commits `text`: the owner takes it, or says what is wrong with it.
    fn commit(&mut self, text: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        self.set_open(false, cx);
        let taken = match self.on_commit.clone() {
            Some(on_commit) => on_commit(&text, window, cx),
            None => Ok(()),
        };
        match taken {
            Ok(()) => {
                self.edited = false;
                self.error = None;
                // Show the owner's value afresh, as it takes the text.
                self.shown = None;
            }
            Err(message) => self.error = Some(message),
        }
        cx.notify();
    }

    /// Puts `text` in the field without counting it as typed.
    fn show(&mut self, text: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        self.field
            .update(cx, |field, cx| field.set_value(text, window, cx));
    }
}

/// The suggestion after (`up`) or before the number `text` holds, of those
/// that are numbers: the first or the last when `text` is not one.
fn stepped(suggestions: &[SharedString], text: &str, up: bool) -> Option<usize> {
    let numbers: Vec<(usize, f64)> = suggestions
        .iter()
        .enumerate()
        .filter_map(|(at, suggestion)| Some((at, suggestion.trim().parse::<f64>().ok()?)))
        .collect();
    let Ok(now) = text.trim().parse::<f64>() else {
        return if up { numbers.first() } else { numbers.last() }.map(|(at, _)| *at);
    };
    if up {
        numbers
            .iter()
            .filter(|(_, number)| *number > now)
            .min_by(|a, b| a.1.total_cmp(&b.1))
    } else {
        numbers
            .iter()
            .filter(|(_, number)| *number < now)
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }
    .map(|(at, _)| *at)
}

impl RenderOnce for ComboBox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let memory = window.use_keyed_state((id.clone(), "combobox-memory"), cx, |window, cx| {
            Memory::new(window, cx)
        });
        let text = self.text.clone();
        // Follow the owner, unless the user is changing the text.
        memory.update(cx, |memory, cx| {
            memory.on_commit = self.on_commit.clone();
            memory.numeric = self.numeric;
            if !memory.edited && memory.shown.as_ref() != Some(&text) {
                memory.show(text.clone(), window, cx);
                memory.shown = Some(text.clone());
            }
        });
        let (field, open, filtered, error, anchor) = {
            let memory = memory.read(cx);
            (
                memory.field.clone(),
                memory.open,
                memory.filtered,
                memory.error.clone(),
                memory.anchor.clone(),
            )
        };
        let typed = field.read(cx).value();
        let field_focus = field.read(cx).focus_handle(cx);

        // The suggestions in sight, by their place among all of them.
        let suggestions = self.suggestions.clone();
        let aliases = self.aliases.clone();
        let aliases_of = |at: usize| aliases.get(at).map_or(&[][..], |names| &names[..]);
        let shown: Rc<Vec<usize>> = Rc::new(
            (0..suggestions.len())
                .filter(|&at| {
                    !filtered || self.filter.keeps(&suggestions[at], aliases_of(at), &typed)
                })
                .collect(),
        );
        let listed = open && !shown.is_empty();
        let highlighted = memory.update(cx, |memory, _| {
            let lower = typed.to_lowercase();
            let mut at = memory
                .highlighted
                .and_then(|index| shown.iter().position(|&shown| shown == index));
            if at.is_none() && !typed.is_empty() {
                // The first that starts with the text, or holds it, by its
                // own text or a search alias.
                let names = |index: usize| names_of(&suggestions[index], aliases_of(index));
                at = shown
                    .iter()
                    .position(|&index| names(index).any(|name| name.starts_with(&lower)))
                    .or_else(|| {
                        (self.filter == ComboFilter::Contains)
                            .then(|| {
                                shown.iter().position(|&index| {
                                    names(index).any(|name| name.contains(&lower))
                                })
                            })
                            .flatten()
                    });
            }
            if listed && let (Some(row), Some(strategy)) = (at, memory.reveal.take()) {
                memory.scroll.scroll_to_item(row, strategy);
            }
            at
        });

        let commit_memory = memory.clone();
        let commit: CommitText = Rc::new(move |value, window, cx| {
            commit_memory.update(cx, |memory, cx| {
                memory.show(value.clone(), window, cx);
                memory.commit(value, window, cx);
            });
        });

        let theme = cx.theme();
        let danger = theme.danger;
        let quiet = theme.muted_foreground;
        let toggle_memory = memory.clone();
        let toggle_focus = field_focus.clone();
        // Opens the list of all the suggestions, or closes it.
        let toggle: DismissHandler = Rc::new(move |window, cx| {
            toggle_memory.update(cx, |memory, cx| {
                memory.filtered = false;
                memory.reveal = Some(ScrollStrategy::Center);
                memory.set_open(!listed, cx);
            });
            toggle_focus.focus(window, cx);
        });
        let toggle = div()
            .id((id.clone(), "combobox-toggle"))
            .test_support()
            .role(Role::Button)
            .aria_label(ui_text!("combobox.show"))
            .aria_expanded(listed)
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_color(quiet)
            .child(Icon::new(IconName::ChevronDown).size(rems(0.875)))
            // On the press, as the list is seen then: the press also lands
            // outside the open list, which closes it.
            .on_mouse_down(MouseButton::Left, {
                let toggle = toggle.clone();
                move |_, window, cx| {
                    window.prevent_default();
                    cx.stop_propagation();
                    toggle(window, cx);
                }
            })
            .on_a11y_action(AccessibleAction::Click, move |_, window, cx| toggle(window, cx));

        // With nothing to suggest, no arrow.
        let mut input = Input::new(&field);
        if !self.suggestions.is_empty() {
            input = input.suffix(toggle);
        }
        if let Some(said) = self.said.clone() {
            input = input.accessibility_label(said);
        }
        input = match self.size {
            SelectSize::Form => input,
            SelectSize::Small => input.small(),
            SelectSize::Compact => input
                .h(CONTROL_2XS)
                .px(rems(0.5))
                .rounded(radius_control_xs(cx)),
        };
        if error.is_some() {
            input = input.border_color(danger);
        }

        let open_memory = memory.clone();
        let root = BaseCombobox::new((id.clone(), "combobox-root"))
            .open(listed)
            .when_some(self.said.clone(), |this, said| {
                this.accessibility_label(said)
            })
            .accessibility_value(typed.clone())
            .content_focus_handle(&field_focus)
            .on_open_change(move |now_open, _, cx| {
                open_memory.update(cx, |memory, cx| {
                    memory.filtered = false;
                    memory.set_open(now_open, cx);
                });
            })
            .w_full()
            .child(input);

        let list = listed.then(|| {
            let rows: Rc<Vec<Row>> = Rc::new(
                shown
                    .iter()
                    .map(|&index| Row {
                        label: suggestions[index].clone(),
                        hint: None,
                        preview: None,
                        disabled: false,
                        checked: suggestions[index] == text,
                    })
                    .collect(),
            );
            let on_pick: PickHandler = {
                let commit = commit.clone();
                let shown = shown.clone();
                let suggestions = suggestions.clone();
                Rc::new(move |row, window, cx| {
                    if let Some(&index) = shown.get(row) {
                        commit(suggestions[index].clone(), window, cx);
                    }
                })
            };
            let on_hover: PickHandler = {
                let memory = memory.clone();
                let shown = shown.clone();
                Rc::new(move |row, _, cx| {
                    let index = shown.get(row).copied();
                    memory.update(cx, |memory, cx| {
                        if memory.highlighted != index {
                            memory.highlighted = index;
                            cx.notify();
                        }
                    });
                })
            };
            let dismiss_memory = memory.clone();
            DropList {
                id: (id.clone(), "combobox-list").into(),
                label: ui_text!("combobox.suggestions"),
                rows,
                highlighted,
                anchor: anchor.get(),
                width: None,
                scroll: memory.read(cx).scroll.clone(),
                focus: None,
                header: None,
                empty: SharedString::default(),
                on_pick,
                on_hover,
                on_dismiss: Rc::new(move |_, cx| {
                    dismiss_memory.update(cx, |memory, cx| memory.set_open(false, cx));
                }),
            }
            .render(|panel| panel, window, cx)
        });

        // Said while the field has the focus, over what the list would cover.
        let said_wrong = error
            .filter(|_| !listed && field_focus.is_focused(window))
            .map(|message| {
                deferred(
                    Positioner::side(anchor.get())
                        .placement(Placement::Bottom)
                        .align(Align::Start)
                        .offset(px(4.))
                        .margin(px(8.))
                        .child(
                            surface(1., cx)
                                .id((id.clone(), "combobox-error"))
                                .test_support()
                                .role(Role::Alert)
                                .aria_label(message.clone())
                                .max_w(rems(20.))
                                .px_2()
                                .py_1()
                                .text_size(CAPTION)
                                .text_color(danger)
                                .child(message),
                        ),
                )
                .with_priority(layer_priority(POPUP_PRIORITY))
            });

        let keys_memory = memory.clone();
        let step_suggestions = suggestions.clone();
        let step_commit = commit.clone();
        let step_shown = shown.clone();
        let numeric = self.numeric;
        let step = move |to: Move, window: &mut Window, cx: &mut App| {
            let (open, typed) = {
                let memory = keys_memory.read(cx);
                (memory.open && listed, memory.field.read(cx).value())
            };
            if !open {
                let up = matches!(to, Move::Up | Move::PageUp);
                if numeric && matches!(to, Move::Up | Move::Down) {
                    if let Some(index) = stepped(&step_suggestions, &typed, up) {
                        step_commit(step_suggestions[index].clone(), window, cx);
                    }
                    return;
                }
                keys_memory.update(cx, |memory, cx| {
                    memory.filtered = false;
                    memory.reveal = Some(ScrollStrategy::Center);
                    memory.set_open(true, cx);
                });
                return;
            }
            let shown = step_shown.clone();
            keys_memory.update(cx, |memory, cx| {
                let at = moved(shown.len(), |_| true, highlighted, to);
                if at.is_some() && at != highlighted {
                    memory.highlighted = at.map(|row| shown[row]);
                    memory.reveal = Some(ScrollStrategy::Nearest);
                    cx.notify();
                }
            });
        };
        let step = Rc::new(step);
        let (up, down, page_up, page_down) = (step.clone(), step.clone(), step.clone(), step);
        let enter_memory = memory.clone();
        let enter_suggestions = suggestions.clone();
        let picked = highlighted.filter(|_| listed).and_then(|row| {
            shown
                .get(row)
                .map(|&index| enter_suggestions[index].clone())
        });
        let escape_memory = memory.clone();
        let on_cancel = self.on_cancel.clone();
        let owners = text.clone();

        let mut frame = div()
            .id(id.clone())
            .w_full()
            .min_w_0()
            .relative()
            .on_prepaint(move |bounds, _, _| anchor.set(bounds))
            .capture_action(move |_: &MoveUp, window, cx| {
                cx.stop_propagation();
                up(Move::Up, window, cx);
            })
            .capture_action(move |_: &MoveDown, window, cx| {
                cx.stop_propagation();
                down(Move::Down, window, cx);
            })
            .capture_action(move |_: &MovePageUp, window, cx| {
                cx.stop_propagation();
                page_up(Move::PageUp, window, cx);
            })
            .capture_action(move |_: &MovePageDown, window, cx| {
                cx.stop_propagation();
                page_down(Move::PageDown, window, cx);
            })
            .capture_action(move |enter: &Enter, window, cx| {
                if enter.secondary || enter.shift {
                    return;
                }
                cx.stop_propagation();
                let value = picked
                    .clone()
                    .unwrap_or_else(|| enter_memory.read(cx).field.read(cx).value());
                commit(value, window, cx);
            })
            .capture_action(move |_: &Escape, window, cx| {
                let (open, edited) = {
                    let memory = escape_memory.read(cx);
                    (memory.open, memory.edited || memory.error.is_some())
                };
                if open {
                    cx.stop_propagation();
                    escape_memory.update(cx, |memory, cx| memory.set_open(false, cx));
                } else if edited {
                    cx.stop_propagation();
                    escape_memory.update(cx, |memory, cx| {
                        memory.show(owners.clone(), window, cx);
                        memory.shown = Some(owners.clone());
                        memory.edited = false;
                        memory.error = None;
                        cx.notify();
                    });
                    if let Some(on_cancel) = &on_cancel {
                        on_cancel(window, cx);
                    }
                }
            })
            .child(root)
            .children(list)
            .children(said_wrong);
        frame.style().refine(&self.style);
        frame
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::SharedString;

    use super::{ComboFilter, stepped};

    fn sizes() -> Vec<SharedString> {
        ["8", "9", "10", "10.5", "12", "初号", "72"]
            .into_iter()
            .map(SharedString::from)
            .collect()
    }

    #[::core::prelude::v1::test]
    fn the_arrows_step_to_the_next_number_up_or_down() {
        let sizes = sizes();
        assert_eq!(stepped(&sizes, "10", true), Some(3));
        assert_eq!(stepped(&sizes, "10", false), Some(1));
        assert_eq!(stepped(&sizes, "11", true), Some(4));
        assert_eq!(stepped(&sizes, "11", false), Some(3));
        assert_eq!(
            stepped(&sizes, " 12 ", true),
            Some(6),
            "a name is passed over"
        );
        assert_eq!(stepped(&sizes, "72", true), None);
        assert_eq!(stepped(&sizes, "8", false), None);
        // Not a number: the first or the last.
        assert_eq!(stepped(&sizes, "小初", true), Some(0));
        assert_eq!(stepped(&sizes, "", false), Some(6));
    }

    #[::core::prelude::v1::test]
    fn a_filter_keeps_what_starts_with_or_holds_the_text() {
        assert!(ComboFilter::None.keeps("Arial", &[], "zz"));
        assert!(ComboFilter::Prefix.keeps("Arial", &[], "ar"));
        assert!(!ComboFilter::Prefix.keeps("Arial", &[], "ri"));
        assert!(ComboFilter::Contains.keeps("Arial", &[], "RI"));
        assert!(!ComboFilter::Contains.keeps("Arial", &[], "x"));
    }

    #[::core::prelude::v1::test]
    fn a_filter_keeps_what_a_search_alias_starts_with_or_holds() {
        let song = [SharedString::from("SimSun"), SharedString::from("Song")];
        assert!(ComboFilter::Prefix.keeps("宋体", &song, "sim"));
        assert!(ComboFilter::Prefix.keeps("宋体", &song, "宋"));
        assert!(!ComboFilter::Prefix.keeps("宋体", &song, "sun"));
        assert!(ComboFilter::Contains.keeps("宋体", &song, "SUN"));
        assert!(!ComboFilter::Contains.keeps("宋体", &song, "hei"));
    }
}
