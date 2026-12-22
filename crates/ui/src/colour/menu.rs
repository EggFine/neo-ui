// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What a colour button of Word, Excel or PowerPoint drops (font colour,
//! fill, outline, a sheet tab's colour): "Automatic", the theme's colours
//! with their lighter and darker shades, the standard ones, those used
//! lately, "No colour", and "More colours…", which opens a
//! [`ColourPicker`] beside it.
//!
//! [`ColourMenu`] is what the panel holds: its owner puts it in the popover
//! that its button opens, keeps the colour, and closes the popover when
//! told of a pick. Each part is one stop for Tab; the arrow keys move inside
//! a part, and on from its edge to the next part, keeping to the column.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::{Selectable, TestSupportExt as _};
use gpui_kit::component::{ActiveTheme as _, Icon};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{
    BODY, CAPTION, CONTROL_XS, Hex, SWATCH, SWATCH_GAP, picked, picker_inks, radius_control_xs,
};

use super::picker::ColourPicker;
use super::swatches::{ColourSwatches, Named, swatch_id};
use crate::focus::{Ring, focus_ring};
use crate::{Button, Popover, keyboard_focus, ui_text};

type PickHandler = Rc<dyn Fn(Option<Hex>, Option<f32>, &mut Window, &mut App)>;
type Pressed = Rc<dyn Fn(&mut Window, &mut App)>;

/// How many colours a row of the menu holds, and so how many lately used
/// ones it keeps: Office's ten.
const ROW: usize = 10;

/// The panel of an Office colour button: parts given by its owner, in this
/// order, each left out until given.
///
/// [`ColourMenu::on_pick`] is told the colour picked, or `None` for
/// "Automatic" and for "No colour", and how opaque it is when the menu
/// [shows that](ColourMenu::alpha) (a swatch is wholly so).
#[derive(IntoElement)]
pub struct ColourMenu {
    id: ElementId,
    automatic: Option<SharedString>,
    none: Option<SharedString>,
    theme: Vec<Vec<Hex>>,
    standard: Vec<Hex>,
    recent: Vec<Hex>,
    selected: Option<Hex>,
    alpha: bool,
    more: Option<SharedString>,
    named: Option<Named>,
    said: Option<SharedString>,
    on_pick: Option<PickHandler>,
}

impl ColourMenu {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            automatic: None,
            none: None,
            theme: Vec::new(),
            standard: Vec::new(),
            recent: Vec::new(),
            selected: None,
            alpha: false,
            more: None,
            named: None,
            said: None,
            on_pick: None,
        }
    }

    /// A row at the top for the colour that follows the text and the
    /// theme ("Automatic"), picked as `None`.
    pub fn automatic(mut self, label: impl Into<SharedString>) -> Self {
        self.automatic = Some(label.into());
        self
    }

    /// A row after the swatches for no colour at all ("No Fill"), picked as
    /// `None`.
    pub fn none(mut self, label: impl Into<SharedString>) -> Self {
        self.none = Some(label.into());
        self
    }

    /// The theme's colours, in rows: its own colours first, then their
    /// shades, as [`theme_shades`] makes them.
    pub fn theme(mut self, rows: Vec<Vec<Hex>>) -> Self {
        self.theme = rows;
        self
    }

    /// The standard colours, such as `neo_look::standard_colours()`.
    pub fn standard(mut self, colours: impl IntoIterator<Item = Hex>) -> Self {
        self.standard = colours.into_iter().collect();
        self
    }

    /// The colours used lately, the latest first: the first ten are shown
    /// (see [`ColourMenu::remember`]).
    pub fn recent(mut self, colours: impl IntoIterator<Item = Hex>) -> Self {
        self.recent = colours.into_iter().take(ROW).collect();
        self
    }

    /// The colour there is, ringed wherever it is shown; `None` marks
    /// "Automatic", or else "No colour".
    pub fn selected(mut self, selected: Option<Hex>) -> Self {
        self.selected = selected;
        self
    }

    /// Whether the colour has an opacity: the picker behind "More colours…"
    /// then shows a strip for it, and a pick tells it.
    pub fn alpha(mut self, alpha: bool) -> Self {
        self.alpha = alpha;
        self
    }

    /// A row at the foot ("More colours…") that opens a picker for any
    /// colour, with OK and Cancel.
    pub fn more(mut self, label: impl Into<SharedString>) -> Self {
        self.more = Some(label.into());
        self
    }

    /// What each swatch is called, in its tooltip and to a screen reader:
    /// its standard name, or else its hex code, until told otherwise.
    pub fn named(mut self, named: impl Fn(Hex) -> SharedString + 'static) -> Self {
        self.named = Some(Rc::new(named));
        self
    }

    /// What a screen reader calls the menu: "Colours" until told otherwise.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// Called with the colour picked (`None` for "Automatic" and "No
    /// Colour") and, when the menu [shows it](ColourMenu::alpha), how
    /// opaque.
    pub fn on_pick(
        mut self,
        handler: impl Fn(Option<Hex>, Option<f32>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_pick = Some(Rc::new(handler));
        self
    }

    /// Puts `colour` first among those used lately, once, keeping ten.
    pub fn remember(recent: &mut Vec<Hex>, colour: Hex) {
        recent.retain(|kept| *kept != colour);
        recent.insert(0, colour);
        recent.truncate(ROW);
    }
}

/// A theme's colours (Office's ten: two backgrounds, two texts and six
/// accents) with five shades of each under them, as Office's colour menus
/// make them: a very light colour gets darker ones, a very dark one
/// lighter ones, and the rest 80%, 60% and 40% lighter, 25% and 50%
/// darker. The first row is `base` itself.
pub fn theme_shades(base: &[Hex]) -> Vec<Vec<Hex>> {
    let mut rows = vec![base.to_vec()];
    for row in 0..5 {
        rows.push(base.iter().map(|&colour| shade(colour, row)).collect());
    }
    rows
}

/// The shade of `colour` in row `row` (0 to 4) under it.
fn shade(colour: Hex, row: usize) -> Hex {
    let mut hsla = picked(colour);
    let lightness = hsla.l;
    // Positive: that much of the way to white; negative: that much darker.
    let steps: [f32; 5] = if lightness >= 0.99 {
        [-0.05, -0.15, -0.25, -0.35, -0.5]
    } else if lightness <= 0.01 {
        [0.5, 0.35, 0.25, 0.15, 0.05]
    } else if lightness < 0.2 {
        [0.9, 0.75, 0.5, 0.25, 0.1]
    } else if lightness > 0.8 {
        [-0.1, -0.25, -0.5, -0.75, -0.9]
    } else {
        [0.8, 0.6, 0.4, -0.25, -0.5]
    };
    let step = steps[row.min(4)];
    hsla.l = if step >= 0. {
        lightness + (1. - lightness) * step
    } else {
        lightness * (1. + step)
    };
    let rgba = hsla.to_rgb();
    Hex::from_parts([rgba.r, rgba.g, rgba.b])
}

/// One of the menu's parts, as the arrow keys go between them.
enum Stop {
    /// A row, such as "Automatic".
    Row(FocusHandle),
    /// A grid of swatches, so many to a row.
    Grid(Vec<FocusHandle>, usize),
}

impl Stop {
    fn handles(&self) -> &[FocusHandle] {
        match self {
            Stop::Row(handle) => std::slice::from_ref(handle),
            Stop::Grid(handles, _) => handles,
        }
    }

    fn columns(&self) -> usize {
        match self {
            Stop::Row(_) => 1,
            Stop::Grid(_, columns) => (*columns).max(1),
        }
    }
}

/// Where Up or Down goes from the edge of a part: to the part before or
/// after, in the same column. `from` is the part and the place in it that
/// has the focus; `lens` and `columns` say how many each part holds, and
/// how many to a row.
fn next_stop(
    lens: &[usize],
    columns: &[usize],
    (part, place): (usize, usize),
    down: bool,
) -> Option<(usize, usize)> {
    let column = place % columns.get(part).copied().unwrap_or(1).max(1);
    let mut to = part;
    loop {
        to = if down { to + 1 } else { to.checked_sub(1)? };
        let len = *lens.get(to)?;
        if len == 0 {
            continue;
        }
        let across = columns[to].max(1);
        let row_start = if down { 0 } else { (len - 1) / across * across };
        return Some((to, (row_start + column.min(across - 1)).min(len - 1)));
    }
}

/// A row of the menu: a mark, then its words, and a check when it is what
/// there is. "Automatic" and "No colour" are pressed or not, as a toggle
/// button is; "More colours…" opens its popover, and says so.
#[derive(IntoElement)]
struct MenuRow {
    id: ElementId,
    focus: FocusHandle,
    label: SharedString,
    mark: AnyElement,
    chosen: Option<bool>,
    open: Option<bool>,
    on_click: Option<Pressed>,
}

impl MenuRow {
    fn new(id: ElementId, focus: FocusHandle, label: SharedString, mark: AnyElement) -> Self {
        Self {
            id,
            focus,
            label,
            mark,
            chosen: None,
            open: None,
            on_click: None,
        }
    }
}

impl Selectable for MenuRow {
    fn selected(mut self, selected: bool) -> Self {
        self.open = Some(selected);
        self
    }

    fn is_selected(&self) -> bool {
        self.open == Some(true)
    }
}

impl RenderOnce for MenuRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let ringed = self.focus.is_focused(window) && window.last_input_was_keyboard();
        let focus = self.focus;
        let theme = cx.theme();
        let (hover, foreground) = (theme.muted, theme.foreground);
        let on_click = self.on_click;
        let (chosen, open) = (self.chosen == Some(true), self.open == Some(true));
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Button)
            .aria_label(self.label.clone())
            .when_some(self.chosen, |this, chosen| {
                this.aria_toggled(if chosen {
                    Toggled::True
                } else {
                    Toggled::False
                })
            })
            .when_some(self.open, |this, open| this.aria_expanded(open))
            .track_focus(&focus.tab_stop(true))
            .h(CONTROL_XS)
            .w_full()
            .px(rems(0.375))
            .flex()
            .items_center()
            .gap(rems(0.5))
            .rounded(radius_control_xs(cx))
            .text_size(BODY)
            .text_color(foreground)
            .cursor_pointer()
            .hover(move |style| style.bg(hover))
            .when(open, |this| this.bg(hover))
            .child(self.mark)
            .child(div().flex_1().min_w_0().truncate().child(self.label))
            .when(chosen, |this| {
                this.child(Icon::new(IconName::Check).size_3p5().text_color(foreground))
            })
            .when_some(on_click, |this, on_click| {
                this.on_click(move |_, window, cx| on_click(window, cx))
            })
            // A row of a menu touches the rows over and under it.
            .when(ringed, |this| focus_ring(this, Ring::Edge, window, cx))
    }
}

/// The swatch a row shows for "Automatic": the colour of text.
fn automatic_mark(edge: Hsla) -> AnyElement {
    let (_, black) = picker_inks();
    div()
        .size(SWATCH)
        .flex_shrink_0()
        .rounded(px(2.))
        .border_1()
        .border_color(edge)
        .bg(black)
        .into_any_element()
}

/// An icon in a swatch's room, for a row.
fn icon_mark(icon: IconName, colour: Option<Hsla>) -> AnyElement {
    div()
        .size(SWATCH)
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .child(
            Icon::new(icon)
                .size_3p5()
                .when_some(colour, |icon, colour| icon.text_color(colour)),
        )
        .into_any_element()
}

/// The heading over a part of the menu.
fn heading(text: SharedString, muted: Hsla) -> Div {
    div()
        .pt(rems(0.25))
        .pb(rems(0.125))
        .text_size(CAPTION)
        .font_weight(FontWeight::MEDIUM)
        .text_color(muted)
        .child(text)
}

/// What the picker behind "More colours…" keeps: the picker, and whether
/// its popover is open.
struct More {
    picker: Entity<ColourPicker>,
    open: bool,
}

impl ColourMenu {
    /// The ids of the menu's parts.
    fn part(&self, name: &'static str) -> ElementId {
        (self.id.clone(), name).into()
    }

    fn pick(
        on_pick: &Option<PickHandler>,
        alpha: bool,
    ) -> impl Fn(Hex, &mut Window, &mut App) + use<> {
        let on_pick = on_pick.clone();
        move |colour, window, cx| {
            if let Some(on_pick) = &on_pick {
                on_pick(Some(colour), alpha.then_some(1.), window, cx);
            }
        }
    }

    fn cleared(on_pick: &Option<PickHandler>) -> Pressed {
        let on_pick = on_pick.clone();
        Rc::new(move |window, cx| {
            if let Some(on_pick) = &on_pick {
                on_pick(None, None, window, cx);
            }
        })
    }

    /// The row that opens the picker, and the picker in its popover.
    fn render_more(
        &self,
        label: SharedString,
        focus: FocusHandle,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let start = self.selected.unwrap_or(Hex::new(0, 0, 0));
        let alpha = self.alpha;
        let more = window.use_keyed_state(self.part("more-state"), cx, |window, cx| {
            let picker = cx.new(|cx| {
                let picker = ColourPicker::new(start, window, cx);
                if alpha { picker.with_alpha(1.) } else { picker }
            });
            More {
                picker,
                open: false,
            }
        });
        let (picker, open) = {
            let more = more.read(cx);
            (more.picker.clone(), more.open)
        };
        let selected = self.selected;
        let set_open = {
            let more = more.clone();
            move |open: bool, window: &mut Window, cx: &mut App| {
                more.update(cx, |more, cx| {
                    if more.open != open {
                        more.open = open;
                        // Opened on the colour there is, and with its
                        // opacity if it has one now.
                        if open {
                            more.picker.update(cx, |picker, cx| {
                                if let Some(colour) = selected {
                                    picker.show(colour, window, cx);
                                }
                                if alpha && picker.alpha().is_none() {
                                    picker.show_alpha(1., window, cx);
                                }
                            });
                        }
                        cx.notify();
                    }
                })
            }
        };
        let on_pick = self.on_pick.clone();
        let apply = {
            let (picker, set_open) = (picker.clone(), set_open.clone());
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| {
                let (colour, alpha) = {
                    let picker = picker.read(cx);
                    (picker.colour(), picker.alpha())
                };
                set_open(false, window, cx);
                if let Some(on_pick) = &on_pick {
                    on_pick(Some(colour), alpha, window, cx);
                }
            }
        };
        let cancel = {
            let set_open = set_open.clone();
            move |_: &ClickEvent, window: &mut Window, cx: &mut App| set_open(false, window, cx)
        };
        let row = MenuRow::new(
            self.part("more"),
            focus,
            label.clone(),
            icon_mark(IconName::Palette, None),
        );
        Popover::new(self.part("more-popover"))
            .open(open)
            .on_open_change(move |open, window, cx| set_open(*open, window, cx))
            .accessibility_label(label)
            .trigger(row)
            .w(rems(17.))
            .child(picker)
            .child(
                div()
                    .pt_3()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        Button::new(self.part("more-cancel"))
                            .ghost()
                            .small()
                            .label(ui_text!("colour.cancel"))
                            .on_click(cancel),
                    )
                    .child(
                        Button::new(self.part("more-apply"))
                            .primary()
                            .small()
                            .label(ui_text!("colour.apply"))
                            .on_click(apply),
                    ),
            )
            .into_any_element()
    }
}

impl RenderOnce for ColourMenu {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let (muted, edge) = (theme.muted_foreground, theme.foreground.opacity(0.15));
        let on_pick = self.on_pick.clone();
        let named = self.named.clone();
        let cleared = self.selected.is_none();
        let mut stops: Vec<Stop> = Vec::new();
        let mut parts: Vec<AnyElement> = Vec::new();

        if let Some(label) = self.automatic.clone() {
            let id = self.part("automatic");
            let focus = keyboard_focus(&id, window, cx).0;
            stops.push(Stop::Row(focus.clone()));
            let mut row = MenuRow::new(id, focus, label, automatic_mark(edge));
            row.chosen = Some(cleared);
            row.on_click = Some(Self::cleared(&on_pick));
            parts.push(row.into_any_element());
        }

        let theme_colours: Vec<Hex> = self.theme.iter().flatten().copied().collect();
        let theme_columns = self.theme.first().map_or(ROW, Vec::len).max(1);
        let sections = [
            ("theme", "colour.theme", theme_colours, theme_columns),
            ("standard", "colour.standard", self.standard.clone(), ROW),
            ("recent", "colour.recent", self.recent.clone(), ROW),
        ];
        for (name, title, colours, columns) in sections {
            if colours.is_empty() {
                continue;
            }
            let id = self.part(name);
            let handles: Vec<FocusHandle> = (0..colours.len())
                .map(|place| keyboard_focus(&swatch_id(&id, place), window, cx).0)
                .collect();
            stops.push(Stop::Grid(handles.clone(), columns));
            let title = ui_text!(title);
            parts.push(heading(title.clone(), muted).into_any_element());
            parts.push(
                ColourSwatches::new(id, colours, columns)
                    .selected(self.selected)
                    .named_by(named.clone())
                    .focus_handles(handles)
                    .accessibility_label(title)
                    .on_pick(Self::pick(&on_pick, self.alpha))
                    .into_any_element(),
            );
        }

        if let Some(label) = self.none.clone() {
            let id = self.part("none");
            let focus = keyboard_focus(&id, window, cx).0;
            stops.push(Stop::Row(focus.clone()));
            let mut row = MenuRow::new(id, focus, label, icon_mark(IconName::Ban, Some(muted)));
            row.chosen = Some(cleared && self.automatic.is_none());
            row.on_click = Some(Self::cleared(&on_pick));
            parts.push(row.into_any_element());
        }

        if let Some(label) = self.more.clone() {
            let focus = keyboard_focus(&self.part("more"), window, cx).0;
            stops.push(Stop::Row(focus.clone()));
            parts.push(self.render_more(label, focus, window, cx));
        }

        // The widest part, so that the rows line up with the swatches.
        let widest = stops.iter().map(Stop::columns).max().unwrap_or(ROW);
        let width = rems(SWATCH.0 * widest as f32 + SWATCH_GAP.0 * widest.saturating_sub(1) as f32);
        div()
            .id(self.id.clone())
            .test_support()
            .role(Role::Group)
            .aria_label(self.said.clone().unwrap_or_else(|| ui_text!("colour.menu")))
            .on_key_down(move |event: &KeyDownEvent, window, cx| {
                let key = event.keystroke.key.as_str();
                if event.keystroke.modifiers.modified() || !matches!(key, "up" | "down") {
                    return;
                }
                let lens: Vec<usize> = stops.iter().map(|stop| stop.handles().len()).collect();
                let columns: Vec<usize> = stops.iter().map(Stop::columns).collect();
                let from = stops.iter().enumerate().find_map(|(part, stop)| {
                    let place = stop
                        .handles()
                        .iter()
                        .position(|handle| handle.is_focused(window))?;
                    Some((part, place))
                });
                let Some(from) = from else {
                    return;
                };
                if let Some((part, place)) = next_stop(&lens, &columns, from, key == "down") {
                    window.focus(&stops[part].handles()[place], cx);
                    cx.stop_propagation();
                }
            })
            .w(width)
            .flex()
            .flex_col()
            .gap(rems(0.25))
            .children(parts)
    }
}

#[cfg(test)]
mod tests {
    use neo_look::{Hex, theme_colours};

    use super::{ColourMenu, next_stop, theme_shades};

    #[::core::prelude::v1::test]
    fn the_theme_gets_office_shades() {
        let rows = theme_shades(&theme_colours());
        assert_eq!(rows.len(), 6);
        assert!(rows.iter().all(|row| row.len() == 10));
        assert_eq!(rows[0], theme_colours());
        // White gets darker: 5% darker is F2F2F2, 50% is 808080.
        assert_eq!(rows[1][0], Hex::new(0xf2, 0xf2, 0xf2));
        assert_eq!(rows[5][0], Hex::new(0x80, 0x80, 0x80));
        // Black gets lighter: 50% lighter is 808080, 5% is 0D0D0D.
        assert_eq!(rows[1][1], Hex::new(0x80, 0x80, 0x80));
        assert_eq!(rows[5][1], Hex::new(0x0d, 0x0d, 0x0d));
        // Blue (accent 1, 4472C4): 80% lighter is DAE3F3, 50% darker 203864.
        assert_eq!(rows[1][4], Hex::new(0xda, 0xe3, 0xf3));
        assert_eq!(rows[5][4], Hex::new(0x20, 0x38, 0x64));
        // Background 2 (E7E6E6) is light: 10% darker, D0CECE.
        assert_eq!(rows[1][2], Hex::new(0xd0, 0xce, 0xce));
    }

    #[::core::prelude::v1::test]
    fn the_latest_colour_comes_first_once_and_ten_are_kept() {
        let mut recent = Vec::new();
        for value in 0..12u8 {
            ColourMenu::remember(&mut recent, Hex::new(value, 0, 0));
        }
        assert_eq!(recent.len(), 10);
        assert_eq!(recent[0], Hex::new(11, 0, 0));
        assert_eq!(recent[9], Hex::new(2, 0, 0));
        ColourMenu::remember(&mut recent, Hex::new(5, 0, 0));
        assert_eq!(recent[0], Hex::new(5, 0, 0));
        assert_eq!(
            recent
                .iter()
                .filter(|kept| **kept == Hex::new(5, 0, 0))
                .count(),
            1
        );
        assert_eq!(recent.len(), 10);
    }

    #[::core::prelude::v1::test]
    fn up_and_down_go_on_to_the_next_part_in_the_same_column() {
        // Automatic, a theme of 60 in tens, standard 10, no recent, more.
        let lens = [1, 60, 10, 0, 1];
        let columns = [1, 10, 10, 10, 1];
        assert_eq!(next_stop(&lens, &columns, (0, 0), true), Some((1, 0)));
        // From the theme's last row, column 3, to the standard row's.
        assert_eq!(next_stop(&lens, &columns, (1, 53), true), Some((2, 3)));
        // Up from the standard row, column 7, to the theme's last row.
        assert_eq!(next_stop(&lens, &columns, (2, 7), false), Some((1, 57)));
        // The empty part is passed over.
        assert_eq!(next_stop(&lens, &columns, (2, 4), true), Some((4, 0)));
        assert_eq!(next_stop(&lens, &columns, (4, 0), false), Some((2, 0)));
        // The ends stop.
        assert_eq!(next_stop(&lens, &columns, (4, 0), true), None);
        assert_eq!(next_stop(&lens, &columns, (0, 0), false), None);
        // A short row keeps to what it has.
        assert_eq!(next_stop(&[10, 3], &[10, 10], (0, 8), true), Some((1, 2)));
    }
}
