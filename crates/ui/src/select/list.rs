// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The list that drops from a [`Select`](super::Select) or a
//! [`ComboBox`](super::ComboBox), and how the keys move along it.
//!
//! It is drawn on the surface menus and popovers float on, under its owner
//! while it fits there, over it when it fits there instead, else on the side
//! with more room, its rows cut short to fit: it never covers its owner. It
//! is as wide as its owner, both edges with its edges, and wider only when
//! its rows need more room, unless told otherwise. Each row fills the list's width. Only the rows in sight
//! are drawn, with a scroll bar only when they do not all fit. A screen
//! reader hears a list box of options, each with whether it is the one the
//! keys are on, and where it stands among them.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{
    Align, DeferredPopover, GlobalState, POPUP_PRIORITY, Placement, Positioner,
    TestSupportExt as _, layer_priority,
};
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, CONTROL_SM, CONTROL_XS, FAST, LIST_MENU_MAX, radius_md};

use crate::overlays::flip::{EDGE, limits, opens_above, room};
use crate::overlays::{entrance, surface};
use crate::{SmoothUniformListExt as _, SmoothUniformScroll};

/// How far a list stands off what it drops from.
const OFFSET: Pixels = px(4.);
/// How many rows Page Up and Page Down move by.
const PAGE: usize = 8;
/// How many rows are measured for how wide the list must be: a longer list
/// takes the widest of its first ones.
const MEASURED: usize = 400;
/// How wide a list grows for its rows at most.
const WIDEST: Rems = Rems(24.);

/// What a row shows in place of its label, such as a font's name in that
/// font.
pub(crate) type Preview = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
/// Called with the place of a row among the rows shown.
pub(crate) type PickHandler = Rc<dyn Fn(usize, &mut Window, &mut App)>;
pub(crate) type DismissHandler = Rc<dyn Fn(&mut Window, &mut App)>;

/// One row as the list shows it.
#[derive(Clone)]
pub(crate) struct Row {
    pub label: SharedString,
    pub hint: Option<SharedString>,
    pub preview: Option<Preview>,
    pub disabled: bool,
    /// Whether it is the one chosen, marked with a check.
    pub checked: bool,
}

/// Where a key moves the highlight.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Move {
    Up,
    Down,
    PageUp,
    PageDown,
    First,
    Last,
}

impl Move {
    /// The move a key with no modifier makes, if it makes one.
    pub(crate) fn of_key(key: &str) -> Option<Self> {
        Some(match key {
            "up" => Move::Up,
            "down" => Move::Down,
            "pageup" => Move::PageUp,
            "pagedown" => Move::PageDown,
            "home" => Move::First,
            "end" => Move::Last,
            _ => return None,
        })
    }
}

/// The row a move takes the highlight to from `at`, of the rows that `can`
/// be chosen: the next one up or down, a page on, the first or the last.
/// It stops at the ends rather than going round, as a native list does.
pub(crate) fn moved(
    len: usize,
    can: impl Fn(usize) -> bool,
    at: Option<usize>,
    to: Move,
) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let first_from = |from: usize| (from..len).find(|&row| can(row));
    let last_to = |to: usize| (0..=to.min(last)).rev().find(|&row| can(row));
    let target = match (to, at) {
        (Move::First, _) | (Move::Down | Move::PageDown, None) => return first_from(0),
        (Move::Last, _) | (Move::Up | Move::PageUp, None) => return last_to(last),
        (Move::Down, Some(at)) => first_from(at + 1),
        (Move::Up, Some(at)) => at.checked_sub(1).and_then(last_to),
        (Move::PageDown, Some(at)) => last_to(at + PAGE).filter(|&row| row > at),
        (Move::PageUp, Some(at)) => first_from(at.saturating_sub(PAGE)).filter(|&row| row < at),
    };
    // At an end, or with nothing that can be chosen past it, stay.
    target.or(at.filter(|&at| at <= last && can(at)))
}

/// The first row that can be chosen at or after `from`, else before it.
pub(crate) fn nearest_enabled(rows: &[Row], from: usize) -> Option<usize> {
    (from..rows.len())
        .chain((0..from.min(rows.len())).rev())
        .find(|&row| !rows[row].disabled)
}

/// Keeps a dropped list's place in the window: while one is open, popups
/// and Escape know there is one over the window.
#[derive(Default)]
pub(crate) struct Dropped(Option<DeferredPopover>);

impl Dropped {
    pub(crate) fn set(&mut self, open: bool, cx: &mut App) {
        if open && self.0.is_none() {
            self.0 = Some(GlobalState::register_deferred_popover(cx));
        } else if !open {
            self.0 = None;
        }
    }
}

/// A list, ready to be dropped from its owner.
pub(crate) struct DropList {
    pub id: ElementId,
    /// What a screen reader calls the list.
    pub label: SharedString,
    pub rows: Rc<Vec<Row>>,
    pub highlighted: Option<usize>,
    /// Where its owner is, in the window.
    pub anchor: Bounds<Pixels>,
    /// How wide it is, when not as wide as its owner.
    pub width: Option<Rems>,
    pub scroll: SmoothUniformScroll,
    /// The focus the list itself takes, when the keys are on it rather than
    /// in a field.
    pub focus: Option<FocusHandle>,
    /// What stands over the rows, such as a search field.
    pub header: Option<AnyElement>,
    /// What the list says when it has no rows.
    pub empty: SharedString,
    pub on_pick: PickHandler,
    pub on_hover: PickHandler,
    pub on_dismiss: DismissHandler,
}

impl DropList {
    /// The list over the window, with `keys` given to the box that holds it,
    /// for the owner's own keys.
    pub(crate) fn render(
        self,
        keys: impl FnOnce(Stateful<Div>) -> Stateful<Div>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let came = entrance((self.id.clone(), "list-entrance"), FAST, window, cx);
        let rem = window.rem_size();
        let width = match self.width {
            Some(width) => width.to_pixels(rem),
            None => self
                .anchor
                .size
                .width
                .max(rows_width(&self.rows, &self.empty, window).min(WIDEST.to_pixels(rem))),
        };
        let count = self.rows.len();
        let row = CONTROL_XS.to_pixels(rem);
        let natural = (row * count.max(1) as f32).min(LIST_MENU_MAX.to_pixels(rem));
        // The list's padding, and the search field over its rows with its
        // own padding and the line under it.
        let around = rem * 0.5
            + match self.header {
                Some(_) => CONTROL_SM.to_pixels(rem) + rem * 0.5 + px(1.),
                None => px(0.),
            };
        // Under its owner while it fits, else over it if it fits there, else
        // where there is more room, cut short to fit there.
        let (above, below) = room(self.anchor, OFFSET, limits(window));
        let up = opens_above(natural + around, above, below, false);
        let fits = if up { above } else { below } - around;
        let rows_tall = natural.min(fits.max(row));
        let all_fit = row * count as f32 <= rows_tall + px(0.5);
        let theme = cx.theme();
        let (accent, accent_text, quiet) = (
            theme.accent,
            theme.accent_foreground,
            theme.muted_foreground,
        );
        let radius = radius_md(cx);
        let list_id = self.id.clone();
        let rows = self.rows.clone();
        let highlighted = self.highlighted;
        let on_pick = self.on_pick.clone();
        let on_hover = self.on_hover.clone();

        let body = if count == 0 {
            div()
                .px_2()
                .h(CONTROL_XS)
                .flex()
                .items_center()
                .text_size(BODY)
                .text_color(quiet)
                .child(self.empty)
                .into_any_element()
        } else {
            uniform_list(
                (self.id.clone(), "rows"),
                count,
                move |range, window, cx| {
                    range
                        .map(|at| {
                            let row = &rows[at];
                            let lit = highlighted == Some(at) && !row.disabled;
                            let said = match &row.hint {
                                Some(hint) => SharedString::from(format!("{}, {hint}", row.label)),
                                None => row.label.clone(),
                            };
                            let pick = on_pick.clone();
                            let hover = on_hover.clone();
                            let preview = row.preview.clone();
                            div()
                                .id((list_id.clone(), SharedString::from(format!("option-{at}"))))
                                .test_support()
                                .role(Role::ListBoxOption)
                                .aria_label(said)
                                .aria_selected(highlighted == Some(at))
                                .aria_position_in_set(at + 1)
                                .aria_size_of_set(count)
                                .when(highlighted == Some(at), |this| {
                                    this.aria_active_descendant()
                                })
                                .when(row.disabled, |this| this.aria_disabled(true))
                                .w_full()
                                .h(CONTROL_XS)
                                .px_2()
                                .flex()
                                .items_center()
                                .gap_2()
                                .rounded(radius)
                                .text_size(BODY)
                                .line_height(relative(1.45))
                                .when(lit, |this| this.bg(accent).text_color(accent_text))
                                .when(row.disabled, |this| this.text_color(quiet).cursor_default())
                                .when(!row.disabled, |this| {
                                    this.cursor_pointer()
                                        .on_hover(move |hovered, window, cx| {
                                            if *hovered {
                                                hover(at, window, cx);
                                            }
                                        })
                                        .on_click(move |_, window, cx| {
                                            cx.stop_propagation();
                                            pick(at, window, cx);
                                        })
                                })
                                .child(div().flex_1().min_w_0().truncate().map(
                                    |this| match &preview {
                                        Some(preview) => this.child(preview(window, cx)),
                                        None => this.child(row.label.clone()),
                                    },
                                ))
                                .when_some(row.hint.clone(), |this, hint| {
                                    this.child(
                                        div()
                                            .flex_shrink_0()
                                            .text_size(CAPTION)
                                            .when(!lit, |this| this.text_color(quiet))
                                            .child(hint),
                                    )
                                })
                                .child(
                                    Icon::new(IconName::Check)
                                        .size(rems(0.875))
                                        .flex_shrink_0()
                                        .when(!row.checked, |this| this.invisible()),
                                )
                        })
                        .collect::<Vec<_>>()
                },
            )
            .h(rows_tall)
            .map(|list| {
                // A scroll bar only when there is somewhere to scroll to.
                if all_fit {
                    list.smooth_scroll((self.id.clone(), "scroll"), &self.scroll)
                        .into_any_element()
                } else {
                    list.smooth_scrollbar((self.id.clone(), "scroll"), &self.scroll)
                        .into_any_element()
                }
            })
        };

        let on_dismiss = self.on_dismiss;
        let panel = surface(came.shadow(), cx)
            .id((self.id.clone(), "list-panel"))
            .relative()
            // It slides the last stretch towards its owner, from either side.
            .top(OFFSET * (if up { -2. } else { 2. } * came.to_go))
            .opacity(came.shown)
            .w(width)
            .flex()
            .flex_col()
            .overflow_hidden()
            .children(self.header)
            .child(
                div()
                    .id(self.id.clone())
                    .test_support()
                    .role(Role::ListBox)
                    .aria_label(self.label)
                    .when_some(self.focus, |this, focus| this.track_focus(&focus))
                    .p_1()
                    .child(body),
            )
            .on_mouse_down_out(move |_, window, cx| on_dismiss(window, cx));

        deferred(
            Positioner::side(self.anchor)
                .placement(if up {
                    Placement::Top
                } else {
                    Placement::Bottom
                })
                .align(Align::Start)
                .offset(OFFSET)
                .margin(EDGE)
                .occlude()
                .child(keys(panel)),
        )
        .with_priority(layer_priority(POPUP_PRIORITY))
        .into_any_element()
    }
}

/// How wide a list must be for its widest row to show whole (of the first
/// [`MEASURED`]), or for what it says when it has none: the label and any
/// hint, the room round them, the check, and the list's own padding.
fn rows_width(rows: &[Row], empty: &SharedString, window: &mut Window) -> Pixels {
    let rem = window.rem_size();
    let font = window.text_style().font();
    let measure = |text: &SharedString, size: Rems| {
        let run = TextRun {
            len: text.len(),
            font: font.clone(),
            color: Hsla::default(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        window
            .text_system()
            .shape_line(text.clone(), size.to_pixels(rem), &[run], None)
            .width
    };
    if rows.is_empty() {
        // The list's padding and the row's.
        return measure(empty, BODY) + rem * 1.5;
    }
    let widest = rows
        .iter()
        .take(MEASURED)
        .map(|row| {
            let hint = row
                .hint
                .as_ref()
                .map_or(px(0.), |hint| measure(hint, CAPTION) + rem * 0.5);
            measure(&row.label, BODY) + hint
        })
        .fold(px(0.), Pixels::max);
    // The list's padding (0.25 rem a side), the row's (0.5), the gap before
    // the check (0.5) and the check (0.875).
    widest + rem * 2.875
}

#[cfg(test)]
mod tests {
    use super::{Move, moved};

    #[::core::prelude::v1::test]
    fn the_keys_pass_over_what_cannot_be_chosen_and_stop_at_the_ends() {
        // Rows 2 and 3 cannot be chosen.
        let can = |row: usize| row != 2 && row != 3;
        assert_eq!(moved(6, can, Some(1), Move::Down), Some(4));
        assert_eq!(moved(6, can, Some(4), Move::Up), Some(1));
        assert_eq!(
            moved(6, can, Some(5), Move::Down),
            Some(5),
            "stays at the end"
        );
        assert_eq!(
            moved(6, can, Some(0), Move::Up),
            Some(0),
            "and at the start"
        );
        assert_eq!(moved(6, can, None, Move::Down), Some(0));
        assert_eq!(moved(6, can, None, Move::Up), Some(5));
        assert_eq!(moved(6, can, Some(4), Move::First), Some(0));
        assert_eq!(moved(6, can, Some(0), Move::Last), Some(5));
        assert_eq!(moved(0, can, None, Move::Down), None);
        assert_eq!(moved(3, |_| false, None, Move::Down), None);
    }

    #[::core::prelude::v1::test]
    fn a_page_moves_eight_rows_or_to_the_end() {
        let all = |_| true;
        assert_eq!(moved(20, all, Some(0), Move::PageDown), Some(8));
        assert_eq!(moved(20, all, Some(15), Move::PageDown), Some(19));
        assert_eq!(moved(20, all, Some(19), Move::PageDown), Some(19));
        assert_eq!(moved(20, all, Some(10), Move::PageUp), Some(2));
        assert_eq!(moved(20, all, Some(3), Move::PageUp), Some(0));
        // A page that lands on what cannot be chosen goes to the nearest
        // that can, short of it.
        assert_eq!(moved(20, |row| row != 8, Some(0), Move::PageDown), Some(7));
    }
}
