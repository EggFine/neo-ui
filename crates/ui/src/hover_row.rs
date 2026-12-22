// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A row whose fill eases in under the pointer ([`HoverRow`]), for an app's
//! own lists, trees, rails, palettes and cards: what the settings sidebar's
//! rows ([`crate::settings::nav_row`]) are made of, with the pressed,
//! selected, disabled and focused states neo-ui's rows show.

use std::rc::Rc;

use gpui_kit::base::TestSupportExt as _;
use gpui_kit::component::{ActiveTheme as _, Selectable, StyledExt as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, chrome_hover, mix, radius_lg};

use crate::chrome::hover_progress;
use crate::focus::{Ring, focus_ring};
use crate::keyboard_focus;

type Clicked = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type Hovered = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// How far a [`HoverRow`]'s hover has come, read while the row is built
/// ([`HoverRow::hover_state`]), so that it can show more of itself under the
/// pointer: a button that appears, a line of text that brightens.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RowHover {
    /// Whether the pointer is over the row.
    pub hovered: bool,
    /// How far its fill has eased in: 0 at rest, 1 under the pointer, in
    /// [`neo_look::FAST`] with `ease_out_quint`, and at once when the look
    /// asks for less motion. A selected or disabled row draws no hover
    /// fill, but still says how far the hover has come.
    pub progress: f32,
}

/// What a [`HoverRow`] stands on, which chooses the fills it eases to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum RowSurface {
    /// A sidebar, a rail or the title bar: the settings sidebar's colours
    /// ([`crate::settings::nav_row`]). Its words come up from a little
    /// quieter under the pointer, and a selected row is the sidebar's
    /// accent, its words heavier.
    #[default]
    Sidebar,
    /// The page, a card or a popover (a list, a tree, a command palette):
    /// the list colours of the look, as a [`crate::Select`]'s rows have, and
    /// a selected row in the accent.
    Page,
}

/// The focus a [`HoverRow`] keeps, if any.
enum RowFocus {
    None,
    /// A Tab stop of its own, under the row's id.
    Own,
    /// The app's, for a list that moves one stop along its rows.
    Given(FocusHandle),
}

/// A row whose background eases in under the pointer, made for an app's own
/// lists: a sidebar or rail, a tree, a list of rows, a command palette, a
/// card. It is a flexible row (`h_flex`, as wide as its parent), rounded as
/// neo-ui's rows are; give it its height, padding and children.
///
/// - **Hover.** Its fill eases in over [`neo_look::FAST`] and out again, at
///   once when the look asks for less motion, and draws no frames at rest.
///   [`HoverRow::hover_state`] says how far it has come while the row is built.
///   A background the app gave it stays under the fill.
/// - **Pressed, selected, disabled.** A press shows the selected fill while
///   the button is down; [`HoverRow::selected`] keeps it, and tells a
///   screen reader; [`HoverRow::disabled`] quiets its words, takes no
///   clicks, shows no hover and says so.
/// - **Focus.** [`HoverRow::focusable`] makes it a Tab stop of its own, and
///   [`HoverRow::track_focus`] gives it the focus of a list that moves one
///   stop along its rows with the arrow keys. While the keyboard put the
///   focus there it wears the one focus ring, on its edge, as a row of a
///   list does; Enter and Space press it.
/// - **Screen reader.** One with [`HoverRow::on_click`] is a button unless
///   [`HoverRow::role`] says otherwise (a tab, a tree item, a list item);
///   name it with `aria_label`.
///
/// ```ignore
/// let row = HoverRow::new(("instance", ix), window, cx)
///     .surface(RowSurface::Page)
///     .selected(ix == chosen)
///     .focusable()
///     .on_click(move |_, window, cx| open(ix, window, cx));
/// let hover = row.hover_state();
/// row.h(rems(2.5))
///     .px_2()
///     .gap_2()
///     .aria_label(name.clone())
///     .child(div().flex_1().truncate().child(name))
///     // The row's own button shows while the pointer is over it.
///     .when(hover.hovered, |row| row.child(more_button(..)))
/// ```
#[derive(IntoElement)]
pub struct HoverRow {
    id: ElementId,
    base: Stateful<Div>,
    hovered: Entity<bool>,
    hover: RowHover,
    surface: RowSurface,
    hover_fill: Option<Hsla>,
    selected: Option<bool>,
    disabled: bool,
    focus: RowFocus,
    role: Option<Role>,
    on_click: Option<Clicked>,
    on_hover: Option<Hovered>,
}

impl HoverRow {
    /// A row under `id`, which keeps its hover from frame to frame: give it
    /// the same id each time it is drawn, and one no other row has.
    pub fn new(id: impl Into<ElementId>, window: &mut Window, cx: &mut App) -> Self {
        let id = id.into();
        let (progress, hovered) = hover_progress(&id, window, cx);
        let hover = RowHover {
            hovered: *hovered.read(cx),
            progress,
        };
        let base = h_flex()
            .id(id.clone())
            .w_full()
            .flex_shrink_0()
            .rounded(radius_lg(cx))
            .text_size(BODY);
        Self {
            id,
            base,
            hovered,
            hover,
            surface: RowSurface::default(),
            hover_fill: None,
            selected: None,
            disabled: false,
            focus: RowFocus::None,
            role: None,
            on_click: None,
            on_hover: None,
        }
    }

    /// How far its hover has come, for what it shows under the pointer.
    pub fn hover_state(&self) -> RowHover {
        self.hover
    }

    /// What it stands on ([`RowSurface::Sidebar`] until told otherwise).
    pub fn surface(mut self, surface: RowSurface) -> Self {
        self.surface = surface;
        self
    }

    /// The fill it eases to under the pointer, in place of its surface's:
    /// for a card with a background of its own, say.
    pub fn hover_fill(mut self, fill: impl Into<Hsla>) -> Self {
        self.hover_fill = Some(fill.into());
        self
    }

    /// Whether it is the one chosen: it keeps the selected fill, shows no
    /// hover, and a screen reader hears it as selected.
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }

    /// Whether it is out of use: its words are quiet, it takes no clicks,
    /// shows no hover, leaves the Tab order and says it is disabled.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Makes it a Tab stop of its own, which the keyboard rings and Enter or
    /// Space presses.
    pub fn focusable(mut self) -> Self {
        self.focus = RowFocus::Own;
        self
    }

    /// Gives it `focus`, for a list that keeps one Tab stop and moves the
    /// focus along its rows with the arrow keys: the row wears the ring
    /// while the keyboard put that focus there.
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = RowFocus::Given(focus.clone());
        self
    }

    /// What a screen reader hears it as: a button when it has
    /// [`HoverRow::on_click`] and nothing else is said.
    pub fn role(mut self, role: Role) -> Self {
        self.role = Some(role);
        self
    }

    /// Called when it is clicked, or pressed with Enter or Space while it
    /// has the focus; never while it is disabled.
    pub fn on_click(mut self, f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Rc::new(f));
        self
    }

    /// Called when the pointer comes onto it or leaves it, besides the row
    /// keeping its own hover.
    pub fn on_hover(mut self, f: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_hover = Some(Rc::new(f));
        self
    }
}

/// So that a popover or a menu can hold it as its trigger, selected while
/// open.
impl Selectable for HoverRow {
    fn selected(self, selected: bool) -> Self {
        HoverRow::selected(self, selected)
    }

    fn is_selected(&self) -> bool {
        self.selected == Some(true)
    }
}

impl Styled for HoverRow {
    fn style(&mut self) -> &mut StyleRefinement {
        self.base.style()
    }
}

impl InteractiveElement for HoverRow {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.base.interactivity()
    }
}

/// Its accessibility properties beyond its role, such as `aria_label`.
impl StatefulInteractiveElement for HoverRow {}

impl ParentElement for HoverRow {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.base.extend(elements);
    }
}

/// The colours a row takes on its surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct RowInks {
    /// What its fill eases to under the pointer.
    pub(crate) hover: Hsla,
    /// A selected row's fill, which a press shows too.
    pub(crate) selected: Hsla,
    /// Its words at rest, under the pointer, selected and disabled.
    pub(crate) rest_text: Hsla,
    pub(crate) hover_text: Hsla,
    pub(crate) selected_text: Hsla,
    pub(crate) disabled_text: Hsla,
}

impl RowInks {
    pub(crate) fn new(surface: RowSurface, hover_fill: Option<Hsla>, cx: &App) -> Self {
        let theme = cx.theme();
        let disabled_text = theme.muted_foreground;
        let inks = match surface {
            RowSurface::Sidebar => {
                let plain = theme.sidebar_foreground;
                Self {
                    hover: chrome_hover(cx),
                    selected: theme.sidebar_accent,
                    rest_text: plain.opacity(0.85),
                    hover_text: plain,
                    selected_text: theme.sidebar_accent_foreground,
                    disabled_text,
                }
            }
            RowSurface::Page => Self {
                hover: theme.list_hover,
                selected: theme.list_active,
                rest_text: theme.foreground,
                hover_text: theme.foreground,
                selected_text: theme.accent_foreground,
                disabled_text,
            },
        };
        Self {
            hover: hover_fill.unwrap_or(inks.hover),
            ..inks
        }
    }

    /// Its fill and its words with the hover `progress` far in.
    pub(crate) fn at(&self, progress: f32, selected: bool, disabled: bool) -> (Option<Hsla>, Hsla) {
        if disabled {
            (None, self.disabled_text)
        } else if selected {
            (Some(self.selected), self.selected_text)
        } else if progress > 0.001 {
            (
                Some(self.hover.opacity(progress)),
                mix(self.hover_text, progress, self.rest_text),
            )
        } else {
            (None, self.rest_text)
        }
    }
}

impl RenderOnce for HoverRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let disabled = self.disabled;
        let selected = self.selected == Some(true);
        let pressable = self.on_click.is_some() && !disabled;
        let inks = RowInks::new(self.surface, self.hover_fill, cx);
        let (fill, text) = inks.at(self.hover.progress, selected, disabled);

        let mut row = self.base;
        // A background the app gave the row stays under the fill, and words
        // it coloured keep their colour until the row is selected or out of
        // use.
        let style = row.style();
        let rest = style
            .background
            .as_ref()
            .and_then(Fill::color)
            .and_then(|background| background.as_solid());
        let own_text = style.text.color.is_some();
        let over = |fill: Hsla| rest.map_or(fill, |rest| rest.blend(fill));

        let focus = match self.focus {
            RowFocus::None => None,
            RowFocus::Own => Some(keyboard_focus(&self.id, window, cx).0.tab_stop(!disabled)),
            RowFocus::Given(focus) => Some(focus),
        };
        let ringed = focus
            .as_ref()
            .is_some_and(|focus| focus.is_focused(window) && window.last_input_was_keyboard());

        if let Some(role) = self.role.or(pressable.then_some(Role::Button)) {
            row = row.role(role);
        }
        if let Some(selected) = self.selected {
            row = row.aria_selected(selected);
        }
        if disabled {
            row = row.aria_disabled(true);
        }

        // One listener keeps the row's hover and tells the app's: an
        // element takes only one.
        let (hovered, theirs) = (self.hovered, self.on_hover);
        let row = row.on_hover(move |over: &bool, window, cx| {
            if *hovered.read(cx) != *over {
                hovered.update(cx, |hovered, cx| {
                    *hovered = *over;
                    cx.notify();
                });
            }
            if let Some(theirs) = &theirs {
                theirs(over, window, cx);
            }
        });
        // The kit's tests find the focus only when it is tracked after this.
        let row = row
            .test_support()
            .when_some(focus, |row, focus| row.track_focus(&focus))
            .when_some(fill, |row, fill| row.bg(over(fill)))
            .when(selected && self.surface == RowSurface::Sidebar, |row| {
                row.font_medium()
            })
            .when(!own_text || selected || disabled, |row| {
                row.text_color(text)
            })
            .when_some(self.on_click.filter(|_| pressable), |row, on_click| {
                let pressed = over(inks.selected);
                let pressed_text = inks.selected_text;
                row.cursor_pointer()
                    .active(move |style| style.bg(pressed).text_color(pressed_text))
                    .on_click(move |event, window, cx| on_click(event, window, cx))
            });
        // A row touches its neighbours: the ring is on its own edge.
        row.when(ringed, |row| focus_ring(row, Ring::Edge, window, cx))
    }
}

#[cfg(test)]
mod tests;
