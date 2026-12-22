// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A grid of ready colours to pick one of, as Word's and Excel's colour
//! menus lay theirs out: so many to a row, the one chosen ringed.
//!
//! The grid is one stop for Tab, entered on the colour chosen, or else on
//! the first; the arrow keys move along the rows and between them, and
//! Enter or Space picks. A key that would leave the grid is left to what
//! holds it ([`super::ColourMenu`] goes on to its next part), so the grid
//! stops at its edges.

use std::rc::Rc;

use gpui_kit::base::{LayoutDirection, TestSupportExt as _};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{Hex, SWATCH, SWATCH_GAP, picked, radius_sm, standard_colours};

use crate::focus::{Ring, focus_ring};
use crate::{Tooltip, keyboard_focus, ui_text};

/// What a swatch is called, by its colour.
pub(super) type Named = Rc<dyn Fn(Hex) -> SharedString>;
/// Told the place of the swatch picked, from 0, and its colour.
type PickHandler = Rc<dyn Fn(usize, Hex, &mut Window, &mut App)>;

/// Which swatch is chosen: the first with a colour, or the one at a place.
#[derive(Clone, Copy)]
enum Chosen {
    Colour(Option<Hex>),
    Place(Option<usize>),
}

/// A grid of colours, `columns` to a row, one of which may be chosen.
///
/// A screen reader hears a radio group of radio buttons, each called by
/// [`ColourSwatches::named`], or else by its standard name ("Dark red") or
/// its hex code, the chosen one checked.
#[derive(IntoElement)]
pub struct ColourSwatches {
    id: ElementId,
    colours: Vec<Hex>,
    columns: usize,
    selected: Chosen,
    named: Option<Named>,
    said: Option<SharedString>,
    on_pick: Option<PickHandler>,
    focus: Option<Vec<FocusHandle>>,
}

impl ColourSwatches {
    /// `colours`, in rows of `columns`.
    pub fn new(
        id: impl Into<ElementId>,
        colours: impl IntoIterator<Item = Hex>,
        columns: usize,
    ) -> Self {
        Self {
            id: id.into(),
            colours: colours.into_iter().collect(),
            columns: columns.max(1),
            selected: Chosen::Colour(None),
            named: None,
            said: None,
            on_pick: None,
            focus: None,
        }
    }

    /// The colour chosen, ringed and said to be checked, if it is one of
    /// these.
    pub fn selected(mut self, selected: Option<Hex>) -> Self {
        self.selected = Chosen::Colour(selected);
        self
    }

    /// The swatch chosen, by its place: for a grid that may show a colour
    /// twice, such as the theme's of a [`super::ColourMenu`].
    pub(super) fn selected_place(mut self, place: Option<usize>) -> Self {
        self.selected = Chosen::Place(place);
        self
    }

    /// What each swatch is called, in its tooltip and to a screen reader.
    pub fn named(mut self, named: impl Fn(Hex) -> SharedString + 'static) -> Self {
        self.named = Some(Rc::new(named));
        self
    }

    pub(super) fn named_by(mut self, named: Option<Named>) -> Self {
        self.named = named;
        self
    }

    /// The focus each swatch takes, kept by what holds the grid, which moves
    /// the focus into it from outside.
    pub(super) fn focus_handles(mut self, focus: Vec<FocusHandle>) -> Self {
        self.focus = Some(focus);
        self
    }

    /// What a screen reader calls the grid: "Colors" until told otherwise.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// Called with the colour picked, by a click, Enter or Space.
    pub fn on_pick(mut self, handler: impl Fn(Hex, &mut Window, &mut App) + 'static) -> Self {
        self.on_pick = Some(Rc::new(move |_, colour, window, cx| {
            handler(colour, window, cx)
        }));
        self
    }

    /// Called with the place of the swatch picked and its colour, for what
    /// holds the grid and says where a pick came from.
    pub(super) fn on_pick_at(
        mut self,
        handler: impl Fn(usize, Hex, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pick = Some(Rc::new(handler));
        self
    }
}

/// The id of the swatch at `place` in the grid `grid`.
pub(super) fn swatch_id(grid: &ElementId, place: usize) -> ElementId {
    (grid.clone(), SharedString::from(format!("swatch-{place}"))).into()
}

/// A colour's own name, when it is one of the standard ones, as Office
/// names them; else its hex code.
pub(super) fn standard_name(colour: Hex) -> SharedString {
    const NAMES: [&str; 10] = [
        "colour.dark_red",
        "colour.red",
        "colour.orange",
        "colour.yellow",
        "colour.light_green",
        "colour.green",
        "colour.light_blue",
        "colour.blue",
        "colour.dark_blue",
        "colour.purple",
    ];
    match standard_colours()
        .iter()
        .position(|standard| *standard == colour)
    {
        Some(place) => ui_text!(NAMES[place]),
        None => colour.text().to_uppercase().into(),
    }
}

/// Where the focus goes from `at` in a grid of `count`, `columns` to a row,
/// for `key`: Left and Right along the row and on to the next, Up and Down
/// a row (Down from a short last row's column to the last swatch), Home and
/// End to the first and the last. `None` when the key does not move it, or
/// would take it out of the grid.
pub(super) fn grid_step(
    count: usize,
    columns: usize,
    at: usize,
    key: &str,
    rtl: bool,
) -> Option<usize> {
    let last = count.checked_sub(1)?;
    let columns = columns.max(1);
    let back = at.checked_sub(1);
    let on = (at < last).then_some(at + 1);
    match key {
        "left" => {
            if rtl {
                on
            } else {
                back
            }
        }
        "right" => {
            if rtl {
                back
            } else {
                on
            }
        }
        "up" => at.checked_sub(columns),
        "down" => {
            if at + columns <= last {
                Some(at + columns)
            } else if at / columns < last / columns {
                Some(last)
            } else {
                None
            }
        }
        "home" => (at != 0).then_some(0),
        "end" => (at != last).then_some(last),
        _ => None,
    }
}

/// Moves the focus along the grid of `swatches` for the key of `event`,
/// and keeps the key from going further if it did.
fn move_in_grid(
    swatches: &[FocusHandle],
    columns: usize,
    event: &KeyDownEvent,
    window: &mut Window,
    cx: &mut App,
) {
    if event.keystroke.modifiers.modified() {
        return;
    }
    let Some(at) = swatches.iter().position(|swatch| swatch.is_focused(window)) else {
        return;
    };
    let rtl = LayoutDirection::global(cx).is_rtl();
    let key = event.keystroke.key.as_str();
    if let Some(to) = grid_step(swatches.len(), columns, at, key, rtl) {
        window.focus(&swatches[to], cx);
        cx.stop_propagation();
    }
}

impl RenderOnce for ColourSwatches {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let strong = cx.theme().foreground;
        let radius = radius_sm(cx);
        let (count, columns) = (self.colours.len(), self.columns);
        let keyboard = window.last_input_was_keyboard();
        let focus: Vec<(FocusHandle, bool)> = match self.focus.take() {
            Some(handles) if handles.len() == count => handles
                .into_iter()
                .map(|handle| {
                    let ringed = handle.is_focused(window) && keyboard;
                    (handle, ringed)
                })
                .collect(),
            _ => (0..count)
                .map(|place| keyboard_focus(&swatch_id(&self.id, place), window, cx))
                .collect(),
        };
        let chosen = match self.selected {
            Chosen::Colour(selected) => selected
                .and_then(|selected| self.colours.iter().position(|colour| *colour == selected)),
            Chosen::Place(place) => place.filter(|place| *place < count),
        };
        let stop = focus
            .iter()
            .position(|(focus, _)| focus.is_focused(window))
            .or(chosen)
            .unwrap_or(0);
        let handles: Vec<FocusHandle> = focus.iter().map(|(focus, _)| focus.clone()).collect();
        let named = self.named.clone();
        let name = move |colour: Hex| match &named {
            Some(named) => named(colour),
            None => standard_name(colour),
        };
        let grid = self.id.clone();
        let on_pick = self.on_pick.clone();

        let rows = self
            .colours
            .chunks(columns)
            .enumerate()
            .map(|(row, colours)| {
                let swatches = colours.iter().enumerate().map(|(column, &colour)| {
                    let place = row * columns + column;
                    let is_chosen = chosen == Some(place);
                    let (focus, ringed) = &focus[place];
                    let said = name(colour);
                    let on_pick = on_pick.clone();
                    let swatch = div()
                        .id(swatch_id(&grid, place))
                        .role(Role::RadioButton)
                        .aria_label(said.clone())
                        .aria_toggled(if is_chosen {
                            Toggled::True
                        } else {
                            Toggled::False
                        })
                        .aria_selected(is_chosen)
                        .aria_position_in_set(place + 1)
                        .aria_size_of_set(count)
                        .test_support()
                        .track_focus(&focus.clone().tab_stop(place == stop))
                        .size(SWATCH)
                        .flex_shrink_0()
                        .rounded(radius)
                        .cursor_pointer()
                        .bg(picked(colour))
                        .map(|this| {
                            if is_chosen {
                                this.border_2().border_color(strong)
                            } else {
                                this.border_1()
                                    .border_color(strong.opacity(0.15))
                                    .hover(|style| style.border_color(strong.opacity(0.6)))
                            }
                        })
                        .when_some(on_pick, |this, on_pick| {
                            this.on_click(move |_, window, cx| on_pick(place, colour, window, cx))
                        })
                        .when(*ringed, |this| focus_ring(this, Ring::Outside, window, cx));
                    StatefulInteractiveElement::tooltip(swatch, move |window, cx| {
                        Tooltip::new(said.clone()).build(window, cx)
                    })
                });
                div().flex().gap(SWATCH_GAP).children(swatches)
            });

        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::RadioGroup)
            .aria_label(self.said.unwrap_or_else(|| ui_text!("colour.swatches")))
            .on_key_down(move |event, window, cx| {
                move_in_grid(&handles, columns, event, window, cx);
            })
            .flex()
            .flex_col()
            .gap(SWATCH_GAP)
            .children(rows)
    }
}

#[cfg(test)]
mod tests {
    use super::grid_step;

    #[::core::prelude::v1::test]
    fn the_arrows_move_along_and_between_rows_and_stop_at_the_edges() {
        // Twelve in rows of five: 0-4, 5-9, 10-11.
        assert_eq!(grid_step(12, 5, 0, "right", false), Some(1));
        assert_eq!(
            grid_step(12, 5, 4, "right", false),
            Some(5),
            "on to the next row"
        );
        assert_eq!(
            grid_step(12, 5, 5, "left", false),
            Some(4),
            "back to the last row"
        );
        assert_eq!(grid_step(12, 5, 0, "left", false), None, "the first stops");
        assert_eq!(grid_step(12, 5, 11, "right", false), None, "the last stops");
        assert_eq!(grid_step(12, 5, 2, "down", false), Some(7));
        assert_eq!(grid_step(12, 5, 7, "up", false), Some(2));
        assert_eq!(grid_step(12, 5, 2, "up", false), None, "the top row stops");
        assert_eq!(grid_step(12, 5, 6, "down", false), Some(11));
        assert_eq!(
            grid_step(12, 5, 8, "down", false),
            Some(11),
            "a short last row: to its last"
        );
        assert_eq!(
            grid_step(12, 5, 11, "down", false),
            None,
            "the bottom row stops"
        );
        assert_eq!(grid_step(12, 5, 7, "home", false), Some(0));
        assert_eq!(grid_step(12, 5, 7, "end", false), Some(11));
        assert_eq!(grid_step(12, 5, 0, "home", false), None);
        assert_eq!(grid_step(12, 5, 3, "a", false), None);
        assert_eq!(grid_step(0, 5, 0, "down", false), None);
        // Right to left, Left goes on.
        assert_eq!(grid_step(12, 5, 1, "left", true), Some(2));
        assert_eq!(grid_step(12, 5, 1, "right", true), Some(0));
        // One to a row is a column.
        assert_eq!(grid_step(3, 1, 0, "down", false), Some(1));
        assert_eq!(
            grid_step(3, 0, 0, "down", false),
            Some(1),
            "no columns is one"
        );
    }
}
