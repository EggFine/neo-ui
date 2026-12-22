// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! One out of a list that drops down ([`Select`]), and a field that takes
//! a value of its own or one of the suggestions under it ([`ComboBox`]).
//!
//! Both are kept by their owner: told on every frame what is chosen or
//! written, they say what the user asks for and change nothing themselves.
//! Opening, closing and where the focus goes are the kit's unstyled select
//! and combo box roots (`gpui_kit::base::{Select, Combobox}`); the list they
//! drop is drawn here (`list`), and so is typing a choice's name to go to it
//! (`typeahead`).
//!
//! A screen reader hears a combo box named by what it is for and valued by
//! what is chosen: give each one `.accessibility_label(...)`.

mod combobox;
mod kit;
mod list;
#[cfg(test)]
mod tests;
mod typeahead;

pub(crate) use list::Dropped;

pub use combobox::{ComboBox, ComboFilter};
#[allow(deprecated)]
pub use kit::{select, select_compact, select_small};

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::actions::{Cancel, Confirm, SelectDown, SelectUp};
use gpui_kit::base::input::{InputState, MoveDown, MovePageDown, MovePageUp, MoveUp};
use gpui_kit::base::{ElementExt as _, Select as BaseSelect, TestSupportExt as _};
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{
    BODY, CONTROL, CONTROL_2XS, CONTROL_SM, FAST, radius_control_sm, radius_control_xs, radius_lg,
};

use crate::focus::field_focus;
use crate::motion::transition_color;
use crate::{Input, SmoothUniformScroll, ui_text};
use list::{DismissHandler, DropList, Move, PickHandler, Preview, Row, moved, nearest_enabled};
use typeahead::Typeahead;

/// How tall a select or a combo box stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SelectSize {
    /// As tall as a field, for a form.
    #[default]
    Form,
    /// As tall as the small controls, for a toolbar.
    Small,
    /// As tall as a ribbon's row of compact controls, as Word's font and
    /// font size lists are.
    Compact,
}

impl SelectSize {
    /// Its height, its padding at either side, its corners and the size of
    /// its arrow.
    fn metrics(self, cx: &App) -> (Rems, Rems, Pixels, Rems) {
        match self {
            SelectSize::Form => (CONTROL, rems(0.75), radius_lg(cx), rems(1.)),
            SelectSize::Small => (CONTROL_SM, rems(0.625), radius_control_sm(cx), rems(1.)),
            SelectSize::Compact => (CONTROL_2XS, rems(0.5), radius_control_xs(cx), rems(0.875)),
        }
    }
}

/// One choice of a [`Select`]: the value it stands for and the name it is
/// shown and read by.
pub struct SelectOption<V> {
    value: V,
    label: SharedString,
    aliases: Vec<SharedString>,
    hint: Option<SharedString>,
    disabled: bool,
    preview: Option<Preview>,
}

impl<V> SelectOption<V> {
    pub fn new(value: V, label: impl Into<SharedString>) -> Self {
        Self {
            value,
            label: label.into(),
            aliases: Vec::new(),
            hint: None,
            disabled: false,
            preview: None,
        }
    }

    /// Other names a [searchable](Select::searchable) select's search also
    /// finds it by, such as a font's English and Chinese names (宋体 by
    /// "SimSun"). They are never shown or read out: the row and a screen
    /// reader still give its label. Typing a name into a select that is not
    /// searchable goes by the labels alone, as their first letters are what
    /// the user sees.
    pub fn search_aliases(
        mut self,
        aliases: impl IntoIterator<Item = impl Into<SharedString>>,
    ) -> Self {
        self.aliases = aliases.into_iter().map(Into::into).collect();
        self
    }

    /// A quieter note at the end of its row, such as a shortcut or a size.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Shown, greyed out, but passed over by the pointer, the keys and the
    /// typed name.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// What its row shows in place of its label: a font's name in that
    /// font, a number in a format. The label is still what the trigger
    /// shows and what a screen reader reads.
    pub fn preview<E: IntoElement>(
        mut self,
        preview: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.preview = Some(Rc::new(move |window, cx| {
            preview(window, cx).into_any_element()
        }));
        self
    }

    pub fn value(&self) -> &V {
        &self.value
    }

    pub fn label(&self) -> &SharedString {
        &self.label
    }
}

type ChangeHandler<V> = Rc<dyn Fn(&V, &mut Window, &mut App)>;

/// One out of a list that drops down: the select of a form, a toolbar or a
/// ribbon.
///
/// Its owner keeps the value: [`Select::selected`] on every frame, and
/// [`Select::on_change`] to hear the one the user picks. Give the same
/// `Rc` of options from frame to frame.
///
/// Down, Up, Enter and Space open the list, and so does a click; in it the
/// arrows, Page Up, Page Down, Home and End move, Enter picks and Escape
/// closes. Typing a choice's name goes to it, in the list or, closed, picks
/// it outright; a [searchable](Select::searchable) select types into its
/// search field instead.
#[derive(IntoElement)]
pub struct Select<V: Clone + PartialEq + 'static> {
    id: ElementId,
    options: Rc<[SelectOption<V>]>,
    selected: Option<V>,
    shown_text: Option<SharedString>,
    on_change: Option<ChangeHandler<V>>,
    searchable: bool,
    placeholder: Option<SharedString>,
    size: SelectSize,
    menu_width: Option<Rems>,
    disabled: bool,
    said: Option<SharedString>,
    style: StyleRefinement,
}

impl<V: Clone + PartialEq + 'static> Select<V> {
    pub fn new(id: impl Into<ElementId>, options: Rc<[SelectOption<V>]>) -> Self {
        Self {
            id: id.into(),
            options,
            selected: None,
            shown_text: None,
            on_change: None,
            searchable: false,
            placeholder: None,
            size: SelectSize::default(),
            menu_width: None,
            disabled: false,
            said: None,
            style: StyleRefinement::default(),
        }
    }

    /// The value chosen now, kept by the owner.
    pub fn selected(mut self, value: Option<V>) -> Self {
        self.selected = value;
        self
    }

    /// What it shows when the value chosen is none of its options, such as
    /// the font of a selection in two fonts, or one not installed.
    pub fn shown_text(mut self, text: impl Into<SharedString>) -> Self {
        self.shown_text = Some(text.into());
        self
    }

    /// Called with the value the user picks, when it is another one.
    pub fn on_change(mut self, handler: impl Fn(&V, &mut Window, &mut App) + 'static) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    /// A search field over the list, which typing goes into: for a long
    /// list, such as the fonts.
    pub fn searchable(mut self, searchable: bool) -> Self {
        self.searchable = searchable;
        self
    }

    /// What it shows, quieter, while nothing is chosen.
    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = Some(placeholder.into());
        self
    }

    pub fn size(mut self, size: SelectSize) -> Self {
        self.size = size;
        self
    }

    /// How wide the list is, when not as wide as the select.
    pub fn menu_width(mut self, width: Rems) -> Self {
        self.menu_width = Some(width);
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The name a screen reader gives it: what it chooses, usually the label
    /// of its field. What is chosen is its value.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }
}

impl<V: Clone + PartialEq + 'static> crate::FieldControl for Select<V> {
    fn label_from_field(mut self, label: SharedString) -> Self {
        self.said.get_or_insert(label);
        self
    }
}

impl<V: Clone + PartialEq + 'static> Styled for Select<V> {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

/// What a select keeps under its id between frames.
struct Memory {
    open: bool,
    /// The option the keys are on while the list is open.
    highlighted: Option<usize>,
    trigger: FocusHandle,
    list: FocusHandle,
    query: Option<Entity<InputState>>,
    /// The search changed: the keys go to its first match.
    searched: bool,
    typeahead: Typeahead,
    anchor: Rc<std::cell::Cell<Bounds<Pixels>>>,
    hovered: bool,
    scroll: SmoothUniformScroll,
    /// Bring the highlighted row into sight as the list is next drawn.
    reveal: Option<ScrollStrategy>,
    dropped: Dropped,
    _searches: Option<Subscription>,
}

impl Memory {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            open: false,
            highlighted: None,
            trigger: cx.focus_handle(),
            list: cx.focus_handle(),
            query: None,
            searched: false,
            typeahead: Typeahead::default(),
            anchor: Rc::default(),
            hovered: false,
            scroll: SmoothUniformScroll::new(),
            reveal: None,
            dropped: Dropped::default(),
            _searches: None,
        }
    }

    /// The search field, made the first time a searchable select needs it.
    fn query(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Entity<InputState> {
        if let Some(query) = &self.query {
            return query.clone();
        }
        let placeholder = ui_text!("select.search");
        let query = cx.new(|cx| InputState::new(window, cx).placeholder(placeholder));
        self._searches = Some(cx.subscribe(&query, |this, _, event, cx| {
            if matches!(event, gpui_kit::base::input::InputEvent::Change) {
                this.searched = true;
                this.reveal = Some(ScrollStrategy::Top);
                cx.notify();
            }
        }));
        self.query = Some(query.clone());
        query
    }

    fn open(&mut self, highlighted: Option<usize>, cx: &mut Context<Self>) {
        self.open = true;
        self.highlighted = highlighted;
        self.reveal = Some(ScrollStrategy::Center);
        self.typeahead.reset();
        self.dropped.set(true, cx);
        cx.notify();
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.open = false;
        self.typeahead.reset();
        self.dropped.set(false, cx);
        self.searched = false;
        if let Some(query) = &self.query
            && !query.read(cx).value().is_empty()
        {
            query.update(cx, |query, cx| query.set_value("", window, cx));
        }
        cx.notify();
    }

    /// Whether the focus is on the select or in its list.
    fn has_focus(&self, window: &Window, cx: &App) -> bool {
        self.trigger.is_focused(window)
            || self.list.is_focused(window)
            || self
                .query
                .as_ref()
                .is_some_and(|query| query.read(cx).focus_handle(cx).is_focused(window))
    }
}

/// Whether an option is found by `query`: its label or one of its search
/// aliases holds it, case aside.
pub(crate) fn found(label: &str, aliases: &[SharedString], query: &str) -> bool {
    if query.is_empty() {
        return true;
    }
    let query = query.to_lowercase();
    std::iter::once(label)
        .chain(aliases.iter().map(SharedString::as_ref))
        .any(|name| name.to_lowercase().contains(&query))
}

impl<V: Clone + PartialEq + 'static> RenderOnce for Select<V> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let memory =
            window.use_keyed_state((id.clone(), "select-memory"), cx, |_, cx| Memory::new(cx));
        let query = self
            .searchable
            .then(|| memory.update(cx, |memory, cx| memory.query(window, cx)));
        // The focus went elsewhere, by Tab or a click: the list closes.
        if memory.read(cx).open && (self.disabled || !memory.read(cx).has_focus(window, cx)) {
            memory.update(cx, |memory, cx| memory.close(window, cx));
        }

        let options = self.options.clone();
        let chosen = self
            .selected
            .as_ref()
            .and_then(|value| options.iter().position(|option| &option.value == value));
        let (open, trigger, list_focus, anchor) = {
            let memory = memory.read(cx);
            (
                memory.open,
                memory.trigger.clone(),
                memory.list.clone(),
                memory.anchor.clone(),
            )
        };
        let content_focus = match &query {
            Some(query) => query.read(cx).focus_handle(cx),
            None => list_focus.clone(),
        };
        let first_enabled = options.iter().position(|option| !option.disabled);
        let opening_on = chosen.filter(|&at| !options[at].disabled).or(first_enabled);

        let shown = chosen
            .map(|at| options[at].label.clone())
            .or_else(|| self.shown_text.clone());
        let placeholder = self
            .placeholder
            .clone()
            .unwrap_or_else(|| ui_text!("select.placeholder"));
        let value_said = shown.clone().unwrap_or_else(|| placeholder.clone());

        let on_change = self.on_change.clone();
        // Picks the option at `index`, closes the list and gives the focus
        // back to the select.
        let pick: PickHandler = {
            let memory = memory.clone();
            let options = options.clone();
            let trigger = trigger.clone();
            let on_change = on_change.clone();
            Rc::new(move |index, window, cx| {
                memory.update(cx, |memory, cx| memory.close(window, cx));
                trigger.focus(window, cx);
                if Some(index) != chosen
                    && let (Some(option), Some(on_change)) = (options.get(index), &on_change)
                {
                    on_change(&option.value, window, cx);
                }
            })
        };

        let (height, pad, radius, arrow) = self.size.metrics(cx);
        let theme = cx.theme();
        let dark = theme.is_dark();
        let focused = trigger.is_focused(window);
        let hovered = memory.read(cx).hovered;
        let border_target = if open || focused {
            theme.ring
        } else if hovered && !self.disabled {
            theme.foreground.opacity(if dark { 0.28 } else { 0.22 })
        } else {
            theme.input
        };
        let (input_edge, quiet, foreground) =
            (theme.input, theme.muted_foreground, theme.foreground);
        let border = transition_color(
            (id.clone(), "select-border"),
            border_target,
            FAST,
            window,
            cx,
        );

        let face_memory = memory.clone();
        let hover_memory = memory.clone();
        let face_content = content_focus.clone();
        let disabled = self.disabled;
        let face = div()
            .id((id.clone(), "select-face"))
            .test_support()
            .size_full()
            .min_w_0()
            .flex()
            .items_center()
            .gap_1()
            .when(!disabled, |this| this.cursor_pointer())
            .on_hover(move |hovered, _, cx| {
                hover_memory.update(cx, |memory, cx| {
                    if memory.hovered != *hovered {
                        memory.hovered = *hovered;
                        cx.notify();
                    }
                });
            })
            .when(!open && !disabled, |this| {
                this.on_click(move |_, window, cx| {
                    face_memory.update(cx, |memory, cx| memory.open(opening_on, cx));
                    face_content.focus(window, cx);
                })
            })
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .when(shown.is_none(), |this| this.text_color(quiet))
                    .child(shown.clone().unwrap_or(placeholder)),
            )
            .child(
                Icon::new(IconName::ChevronDown)
                    .size(arrow)
                    .flex_shrink_0()
                    .text_color(quiet),
            );

        let open_memory = memory.clone();
        let mut root = BaseSelect::new(id.clone())
            .open(open)
            .disabled(disabled)
            .when_some(self.said.clone(), |this, said| {
                this.accessibility_label(said)
            })
            .accessibility_value(value_said)
            .focus_handle(&trigger)
            .content_focus_handle(&content_focus)
            .on_open_change(move |now_open, window, cx| {
                open_memory.update(cx, |memory, cx| {
                    if now_open {
                        memory.open(opening_on, cx);
                    } else {
                        memory.close(window, cx);
                    }
                });
            })
            .h(height)
            .w_full()
            .px(pad)
            .flex()
            .items_center()
            .rounded(radius)
            .border_1()
            .border_color(border)
            .when(dark, |this| this.bg(input_edge.opacity(0.3)))
            .text_size(BODY)
            .line_height(relative(1.45))
            .text_color(foreground)
            .when(disabled, |this| this.opacity(0.5))
            .child(face);
        // Its border is the accent while it is open or has the focus, as a
        // text field's is; it thickens as theirs does, with no ring outside.
        let lit = open || focused;
        root = field_focus(root, (id.clone(), "select-focus"), lit, None, window, cx);

        let popup =
            open.then(|| self.drop_list(&memory, chosen, query.as_ref(), pick.clone(), window, cx));

        // Closed, a typed name picks its choice outright; a searchable
        // select opens and types it into its search.
        let typed_memory = memory.clone();
        let typed_options = options.clone();
        let typed_query = query.clone();
        let searchable = self.searchable;
        let typed_content = content_focus;
        let typed_on_change = on_change;
        let mut frame = div()
            .id((id.clone(), "select-frame"))
            .w_full()
            .min_w_0()
            .relative()
            .on_prepaint(move |bounds, _, _| anchor.set(bounds))
            .when(!open && !disabled, |this| {
                this.on_key_down(move |event: &KeyDownEvent, window, cx| {
                    let Some(text) = typed_text(event) else {
                        return;
                    };
                    cx.stop_propagation();
                    if searchable {
                        typed_memory.update(cx, |memory, cx| {
                            memory.open(opening_on, cx);
                            memory.searched = true;
                        });
                        if let Some(query) = &typed_query {
                            // The caret goes to the end of what is set.
                            query.update(cx, |query, cx| query.set_value(text.clone(), window, cx));
                        }
                        typed_content.focus(window, cx);
                        return;
                    }
                    let now = cx.background_executor().now();
                    let to = typed_memory.update(cx, |memory, _| {
                        let typed = memory.typeahead.push(&text, now).to_string();
                        typeahead::find(
                            typed_options
                                .iter()
                                .map(|option| (option.label.as_ref(), !option.disabled)),
                            chosen,
                            &typed,
                        )
                    });
                    // Picked outright, the typed name kept for the next key.
                    if let Some(to) = to
                        && Some(to) != chosen
                        && let Some(on_change) = &typed_on_change
                    {
                        on_change(&typed_options[to].value, window, cx);
                    }
                })
            })
            .child(root)
            .children(popup);
        frame.style().refine(&self.style);
        frame
    }
}

/// The text a key types, when it types one and is not a shortcut.
fn typed_text(event: &KeyDownEvent) -> Option<String> {
    let keys = &event.keystroke;
    let modifiers = keys.modifiers;
    if modifiers.control || modifiers.alt || modifiers.platform || modifiers.function {
        return None;
    }
    keys.key_char
        .clone()
        .filter(|text| !text.is_empty() && text.chars().all(|letter| !letter.is_control()))
}

impl<V: Clone + PartialEq + 'static> Select<V> {
    /// The list, open under the select, of the options `query` finds.
    fn drop_list(
        &self,
        memory: &Entity<Memory>,
        chosen: Option<usize>,
        query: Option<&Entity<InputState>>,
        pick: PickHandler,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let options = &self.options;
        let (anchor, list_focus, trigger) = {
            let memory = memory.read(cx);
            (
                memory.anchor.get(),
                memory.list.clone(),
                memory.trigger.clone(),
            )
        };
        let searched_for = query
            .map(|query| query.read(cx).value())
            .unwrap_or_default();
        // The options in sight, by their place among all of them.
        let shown: Vec<usize> = (0..options.len())
            .filter(|&at| found(&options[at].label, &options[at].aliases, &searched_for))
            .collect();
        let rows: Rc<Vec<Row>> = Rc::new(
            shown
                .iter()
                .map(|&at| {
                    let option = &options[at];
                    Row {
                        label: option.label.clone(),
                        hint: option.hint.clone(),
                        preview: option.preview.clone(),
                        disabled: option.disabled,
                        checked: Some(at) == chosen,
                    }
                })
                .collect(),
        );
        // Keep the highlight on an option in sight that can be chosen: the
        // first match after a search.
        let highlighted = memory.update(cx, |memory, _| {
            let mut at = memory
                .highlighted
                .and_then(|index| shown.iter().position(|&shown| shown == index));
            if std::mem::take(&mut memory.searched) || at.is_none() {
                at = nearest_enabled(&rows, 0);
            }
            if let Some(row) = at
                && rows[row].disabled
            {
                at = nearest_enabled(&rows, row);
            }
            memory.highlighted = at.map(|row| shown[row]);
            if let (Some(row), Some(strategy)) = (at, memory.reveal.take()) {
                memory.scroll.scroll_to_item(row, strategy);
            }
            at
        });

        let shown = Rc::new(shown);
        let by_row = {
            let shown = shown.clone();
            move |row: usize| shown.get(row).copied()
        };
        let on_pick: PickHandler = {
            let by_row = by_row.clone();
            Rc::new(move |row, window, cx| {
                if let Some(index) = by_row(row) {
                    pick(index, window, cx);
                }
            })
        };
        let on_hover: PickHandler = {
            let memory = memory.clone();
            let by_row = by_row.clone();
            Rc::new(move |row, _, cx| {
                let index = by_row(row);
                memory.update(cx, |memory, cx| {
                    if memory.highlighted != index {
                        memory.highlighted = index;
                        cx.notify();
                    }
                });
            })
        };
        let on_dismiss: DismissHandler = {
            let memory = memory.clone();
            Rc::new(move |window, cx| {
                let inside = memory.read(cx).has_focus(window, cx);
                memory.update(cx, |memory, cx| memory.close(window, cx));
                if inside {
                    trigger.focus(window, cx);
                }
            })
        };

        let header = query.map(|query| {
            div()
                .p_1()
                .border_b_1()
                .border_color(cx.theme().border)
                .child(
                    Input::new(query)
                        .small()
                        .accessibility_label(ui_text!("select.search"))
                        .prefix(Icon::new(IconName::Search).size(rems(0.875))),
                )
                .into_any_element()
        });

        let label = self
            .said
            .clone()
            .unwrap_or_else(|| ui_text!("select.options"));
        let list = DropList {
            id: (self.id.clone(), "select-list").into(),
            label,
            rows: rows.clone(),
            highlighted,
            anchor,
            width: self.menu_width,
            scroll: memory.read(cx).scroll.clone(),
            focus: query.is_none().then_some(list_focus),
            header,
            empty: ui_text!("select.nothing"),
            on_pick: on_pick.clone(),
            on_hover,
            on_dismiss: on_dismiss.clone(),
        };

        let searchable = query.is_some();
        let keys = move |panel: Stateful<Div>| {
            let step = {
                let memory = memory.clone();
                let rows = rows.clone();
                let shown = shown.clone();
                move |to: Move, cx: &mut App| {
                    memory.update(cx, |memory, cx| {
                        let at = moved(rows.len(), |row| !rows[row].disabled, highlighted, to);
                        if at.is_some() && at != highlighted {
                            memory.highlighted = at.map(|row| shown[row]);
                            memory.reveal = Some(ScrollStrategy::Nearest);
                            cx.notify();
                        }
                    });
                }
            };
            let step = Rc::new(step);
            let (up, down, page_up, page_down, by_key) = (
                step.clone(),
                step.clone(),
                step.clone(),
                step.clone(),
                step.clone(),
            );
            let (field_up, field_down) = (step.clone(), step);
            let confirm = on_pick.clone();
            let cancel = on_dismiss.clone();
            let typed_memory = memory.clone();
            let typed_rows = rows.clone();
            let typed_shown = shown.clone();
            panel
                .key_context("Select")
                .on_action(move |_: &SelectUp, _, cx| up(Move::Up, cx))
                .on_action(move |_: &SelectDown, _, cx| down(Move::Down, cx))
                // A search field keeps the arrows for itself: take them first.
                .capture_action(move |_: &MoveUp, _, cx| {
                    cx.stop_propagation();
                    field_up(Move::Up, cx);
                })
                .capture_action(move |_: &MoveDown, _, cx| {
                    cx.stop_propagation();
                    field_down(Move::Down, cx);
                })
                .capture_action(move |_: &MovePageUp, _, cx| {
                    cx.stop_propagation();
                    page_up(Move::PageUp, cx);
                })
                .capture_action(move |_: &MovePageDown, _, cx| {
                    cx.stop_propagation();
                    page_down(Move::PageDown, cx);
                })
                .on_action(move |_: &Confirm, window, cx| {
                    if let Some(row) = highlighted {
                        confirm(row, window, cx);
                    }
                })
                .on_action(move |_: &Cancel, window, cx| cancel(window, cx))
                .on_key_down(move |event: &KeyDownEvent, _, cx| {
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    if let Some(to) = Move::of_key(&event.keystroke.key)
                        && !(searchable && matches!(to, Move::First | Move::Last))
                    {
                        cx.stop_propagation();
                        by_key(to, cx);
                        return;
                    }
                    if searchable {
                        return;
                    }
                    let Some(text) = typed_text(event) else {
                        return;
                    };
                    cx.stop_propagation();
                    let now = cx.background_executor().now();
                    typed_memory.update(cx, |memory, cx| {
                        let typed = memory.typeahead.push(&text, now).to_string();
                        let to = typeahead::find(
                            typed_rows
                                .iter()
                                .map(|row| (row.label.as_ref(), !row.disabled)),
                            highlighted,
                            &typed,
                        );
                        if let Some(to) = to
                            && Some(to) != highlighted
                        {
                            memory.highlighted = Some(typed_shown[to]);
                            memory.reveal = Some(ScrollStrategy::Nearest);
                            cx.notify();
                        }
                    });
                })
        };
        list.render(keys, window, cx)
    }
}
