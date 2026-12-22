// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A menu of commands (`dropdown-menu.tsx`, `context-menu.tsx`): dropped
//! from a button with [`DropdownMenu::dropdown_menu`], or opened where the
//! pointer is with a right click, or Shift+F10, with
//! [`ContextMenuExt::context_menu`].
//!
//! The kit's popup menu draws it and gives it its keys (the arrows, Enter,
//! Escape, into and out of a submenu), its check marks and what a screen
//! reader hears: a menu, and items named by their labels, counted, checked
//! or not. What it holds is said here, in [`Menu`] and [`MenuItem`], so that
//! an application names nothing of the kit's. A command runs once the menu
//! has closed and given the focus back, so that one which opens a dialog
//! keeps it.
//!
//! [`more_button`] and [`menu_picker`] are the two buttons that open most of
//! the launcher's menus, and [`track_open_row`] keeps note of which row of a
//! list has its menu open.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::component::menu::{ContextMenuExt as KitContextMenuExt, PopupMenu, PopupMenuItem};
use gpui_kit::component::popover::{Popover as KitPopover, PopoverState};
use gpui_kit::component::{ActiveTheme as _, Icon, Selectable, Side, h_flex, v_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::CAPTION;

use super::flip::{Measured, limits, opens_above, room};
use crate::{Button, ui_text};

/// How tall the first line of an item with a description under it is: its
/// icon sits on the middle of that line, not of the two.
const TITLE_LINE: Rems = Rems(1.375);
/// The space over that line, inside the item, and the kit's icon size.
const TITLE_TOP: Rems = Rems(0.125);
const ITEM_ICON: Rems = Rems(0.75);

type Builder = Rc<dyn Fn(Menu, &mut Window, &mut App) -> Menu>;
type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type Draw = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
type OpenChange = Rc<dyn Fn(&bool, &mut Window, &mut App)>;

/// What a menu holds, from the top down, and how wide it is.
///
/// A menu is said afresh each time it opens, in the closure given to
/// [`DropdownMenu::dropdown_menu`] or [`ContextMenuExt::context_menu`]: it
/// starts out empty and is handed back filled.
#[derive(Default)]
pub struct Menu {
    rows: Vec<Row>,
    min_width: Option<AbsoluteLength>,
    max_width: Option<AbsoluteLength>,
    max_height: Option<AbsoluteLength>,
    scrollable: bool,
    checks_right: bool,
    said: Option<SharedString>,
}

enum Row {
    Item(Box<MenuItem>),
    Separator,
    Label(SharedString),
}

impl Menu {
    /// One item: a [`MenuItem`], or a label alone (`"Rename"`), which does
    /// nothing until the menu gets an [`MenuItem::on_click`].
    pub fn item(mut self, item: impl Into<MenuItem>) -> Self {
        self.rows.push(Row::Item(Box::new(item.into())));
        self
    }

    /// Each of `items`, in order, as [`Menu::item`] would add it: a list the
    /// app keeps, such as its recent files.
    ///
    /// ```
    /// use neo_ui::{Menu, MenuItem};
    ///
    /// let recent = ["周报.knd", "预算.kns"];
    /// let menu = Menu::default()
    ///     .items(recent.map(|name| MenuItem::new(name)))
    ///     .when(recent.is_empty(), |menu| menu.item(MenuItem::new("无").disabled(true)))
    ///     .when_some(Some("清除列表"), |menu, clear| menu.separator().item(clear));
    /// # let _ = menu;
    /// ```
    pub fn items<I: Into<MenuItem>>(mut self, items: impl IntoIterator<Item = I>) -> Self {
        let rows = items
            .into_iter()
            .map(|item| Row::Item(Box::new(item.into())));
        self.rows.extend(rows);
        self
    }

    /// What `then` makes of the menu when `condition` holds, else the menu as
    /// it is: an item or a group that only some menus have, in place.
    pub fn when(self, condition: bool, then: impl FnOnce(Self) -> Self) -> Self {
        if condition { then(self) } else { self }
    }

    /// What `then` makes of the menu and the value when there is one, else
    /// the menu as it is.
    pub fn when_some<T>(self, value: Option<T>, then: impl FnOnce(Self, T) -> Self) -> Self {
        match value {
            Some(value) => then(self, value),
            None => self,
        }
    }

    /// A line between one group of items and the next. One at the top, at
    /// the bottom or next to another is left out.
    pub fn separator(mut self) -> Self {
        self.rows.push(Row::Separator);
        self
    }

    /// A quiet heading over the items under it, which cannot be chosen.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.rows.push(Row::Label(label.into()));
        self
    }

    /// An item that opens a menu of its own beside this one.
    pub fn submenu(
        self,
        label: impl Into<SharedString>,
        builder: impl Fn(Menu, &mut Window, &mut App) -> Menu + 'static,
    ) -> Self {
        self.item(MenuItem::submenu(label, builder))
    }

    /// How narrow it may get: `rems(13.)`, or a width in pixels. Eight rems
    /// until told otherwise.
    pub fn min_w(mut self, width: impl Into<AbsoluteLength>) -> Self {
        self.min_width = Some(width.into());
        self
    }

    /// How wide it may get, past which a label is cut short.
    pub fn max_w(mut self, width: impl Into<AbsoluteLength>) -> Self {
        self.max_width = Some(width.into());
        self
    }

    /// How tall it may get once it [scrolls](Menu::scrollable); half the
    /// window until told otherwise.
    pub fn max_h(mut self, height: impl Into<AbsoluteLength>) -> Self {
        self.max_height = Some(height.into());
        self
    }

    /// Whether it scrolls, with a scroll bar, rather than growing past
    /// [`Menu::max_h`]. One of more than twenty items scrolls anyway.
    pub fn scrollable(mut self, scrollable: bool) -> Self {
        self.scrollable = scrollable;
        self
    }

    /// Which side of its items a check mark is on: `Left`, the default, in
    /// place of an icon; `Right`, after the label, for a menu that picks one
    /// of several.
    pub fn check_side(mut self, side: Side) -> Self {
        self.checks_right = side.is_right();
        self
    }

    /// What a screen reader calls the menu as it opens: what the button
    /// that opens it says. A submenu is called by its item.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// Fills the kit's popup menu with what this one holds.
    pub(crate) fn into_popup(
        self,
        popup: PopupMenu,
        window: &mut Window,
        cx: &mut App,
    ) -> PopupMenu {
        self.into_popup_within(popup, None, window, cx)
    }

    /// Fills the kit's popup menu with what this one holds, scrolling
    /// within `cut` when it is given: the room beside its trigger, when the
    /// whole menu is taller than that.
    fn into_popup_within(
        self,
        popup: PopupMenu,
        cut: Option<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> PopupMenu {
        let rem = window.rem_size();
        let tallest = self.max_height.map(|height| height.to_pixels(rem));
        let mut popup = popup
            .scrollable(self.scrollable)
            .check_side(if self.checks_right {
                Side::Right
            } else {
                Side::Left
            })
            .when_some(self.min_width, |menu, width| {
                menu.min_w(width.to_pixels(rem))
            })
            .when_some(self.max_width, |menu, width| {
                menu.max_w(width.to_pixels(rem))
            })
            .when_some(self.max_height, |menu, height| {
                menu.max_h(height.to_pixels(rem))
            })
            .when_some(self.said, |menu, said| menu.accessibility_label(said))
            .when_some(cut, |menu, cut| {
                menu.scrollable(true)
                    .max_h(tallest.map_or(cut, |tallest| tallest.min(cut)))
            });
        for row in self.rows {
            popup = match row {
                Row::Item(item) => popup.item(item.into_popup_item(window, cx)),
                Row::Separator => popup.separator(),
                Row::Label(label) => popup.label(label),
            };
        }
        popup
    }
}

enum Kind {
    Command {
        label: SharedString,
        hint: Option<SharedString>,
        description: Option<SharedString>,
    },
    Element(Draw),
    Submenu {
        label: SharedString,
        builder: Builder,
    },
}

/// One item of a [`Menu`]: a command with its label, something drawn of its
/// own, or a submenu.
pub struct MenuItem {
    kind: Kind,
    icon: Option<Icon>,
    disabled: bool,
    checked: bool,
    danger: bool,
    on_click: Option<ClickHandler>,
    said: Option<SharedString>,
}

impl MenuItem {
    /// A command saying `label`.
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self::of(Kind::Command {
            label: label.into(),
            hint: None,
            description: None,
        })
    }

    /// An item showing what `builder` draws in place of a label. Give it
    /// [`MenuItem::accessibility_label`]: there is no label for a screen
    /// reader to read.
    pub fn element<E, F>(builder: F) -> Self
    where
        E: IntoElement,
        F: Fn(&mut Window, &mut App) -> E + 'static,
    {
        Self::of(Kind::Element(Rc::new(move |window, cx| {
            builder(window, cx).into_any_element()
        })))
    }

    /// An item saying `label` that opens the menu `builder` fills beside
    /// this one, from the pointer or the right arrow key.
    pub fn submenu(
        label: impl Into<SharedString>,
        builder: impl Fn(Menu, &mut Window, &mut App) -> Menu + 'static,
    ) -> Self {
        Self::of(Kind::Submenu {
            label: label.into(),
            builder: Rc::new(builder),
        })
    }

    fn of(kind: Kind) -> Self {
        Self {
            kind,
            icon: None,
            disabled: false,
            checked: false,
            danger: false,
            on_click: None,
            said: None,
        }
    }

    /// An icon before it. The items of a menu line up whether they have one
    /// or not.
    pub fn icon(mut self, icon: impl Into<Icon>) -> Self {
        self.icon = Some(icon.into());
        self
    }

    /// Greyed out, and passed over by the pointer and the keys.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Marked with a check, on the side the menu puts its checks.
    pub fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }

    /// In the red of what cannot be taken back, on a command saying its
    /// label alone: delete, stop, end.
    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    /// A short, quieter note after a command's label, at the far end: how
    /// else to do it ("Double-click").
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        if let Kind::Command { hint: slot, .. } = &mut self.kind {
            *slot = Some(hint.into());
        }
        self
    }

    /// A line under a command's label, smaller and quieter, saying more of
    /// what it does.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        if let Kind::Command {
            description: slot, ..
        } = &mut self.kind
        {
            *slot = Some(description.into());
        }
        self
    }

    /// What it does when chosen, once the menu has closed.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// What a screen reader calls an item drawn by [`MenuItem::element`].
    /// The others are called by their label, and its hint or description.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    fn into_popup_item(self, window: &mut Window, cx: &mut App) -> PopupMenuItem {
        // With a description under it, the icon sits on the label's line.
        let described = matches!(
            &self.kind,
            Kind::Command {
                description: Some(_),
                ..
            }
        );
        let icon = self.icon.map(|icon| {
            if described {
                icon.self_start()
                    .mt(Rems(TITLE_TOP.0 + (TITLE_LINE.0 - ITEM_ICON.0) / 2.))
            } else {
                icon
            }
        });
        let item = match self.kind {
            Kind::Command {
                label,
                hint: None,
                description: None,
            } => PopupMenuItem::new(label).when(self.danger, PopupMenuItem::danger),
            Kind::Command {
                label,
                hint,
                description,
            } => {
                let said = [Some(&label), hint.as_ref(), description.as_ref()]
                    .into_iter()
                    .flatten()
                    .map(SharedString::as_ref)
                    .collect::<Vec<_>>()
                    .join(", ");
                let danger = self.danger;
                PopupMenuItem::element(move |_, cx| {
                    command_row(&label, hint.as_ref(), description.as_ref(), danger, cx)
                })
                .accessibility_label(said)
            }
            Kind::Element(draw) => PopupMenuItem::element(move |window, cx| draw(window, cx))
                .when_some(self.said, PopupMenuItem::accessibility_label),
            Kind::Submenu { label, builder } => {
                let menu = PopupMenu::build(window, cx, move |menu, window, cx| {
                    let cx: &mut App = cx;
                    builder(Menu::default(), window, cx).into_popup(menu, window, cx)
                });
                PopupMenuItem::submenu(label, menu)
            }
        };
        item.when_some(icon, PopupMenuItem::icon)
            .disabled(self.disabled)
            .checked(self.checked)
            .when_some(self.on_click, |item, handler| {
                item.on_click(move |event, window, cx| {
                    let (handler, event) = (handler.clone(), event.clone());
                    // After the menu has closed and put the focus back.
                    window.defer(cx, move |window, cx| handler(&event, window, cx));
                })
            })
    }
}

impl From<&'static str> for MenuItem {
    fn from(label: &'static str) -> Self {
        MenuItem::new(label)
    }
}

impl From<SharedString> for MenuItem {
    fn from(label: SharedString) -> Self {
        MenuItem::new(label)
    }
}

/// A command's label with its hint after it, or its description under it,
/// drawn as the kit draws a label.
fn command_row(
    label: &SharedString,
    hint: Option<&SharedString>,
    description: Option<&SharedString>,
    danger: bool,
    cx: &App,
) -> Div {
    let theme = cx.theme();
    let line = |text: &SharedString| {
        div()
            .flex_1()
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_ellipsis()
            .child(text.clone())
    };
    let quiet = |text: &SharedString| {
        div()
            .text_size(CAPTION)
            .text_color(theme.muted_foreground)
            .child(text.clone())
    };
    let title = h_flex()
        .min_w_0()
        .items_center()
        .justify_between()
        .gap_3()
        .when(description.is_some(), |title| title.line_height(TITLE_LINE))
        .child(line(label))
        .when_some(hint, |row, hint| row.child(quiet(hint).flex_shrink_0()));
    v_flex()
        .flex_1()
        .min_w_0()
        .when(danger, |this| this.text_color(theme.danger))
        .when(description.is_some(), |this| {
            this.pt(TITLE_TOP).pb_0p5().gap(px(2.))
        })
        .child(title)
        .when_some(description, |this, description| {
            this.child(quiet(description).min_w_0().truncate())
        })
}

/// An element that drops a [`Menu`] when pressed: a [`Button`], a
/// [`crate::ribbon::RibbonButton`], or anything else that is styled, takes
/// presses and shows when it is open ([`Selectable`]).
///
/// The menu opens on the side of the trigger its anchor asks for while it
/// fits there, on the other side when it fits there instead, else on the
/// side with more room, scrolling to fit: it never covers its trigger.
pub trait DropdownMenu: Styled + Selectable + InteractiveElement + IntoElement + 'static {
    /// Drops the menu `builder` fills, under the trigger and lined up on its
    /// left.
    fn dropdown_menu(
        self,
        builder: impl Fn(Menu, &mut Window, &mut App) -> Menu + 'static,
    ) -> DropdownMenuPopover<Self> {
        <Self as DropdownMenu>::dropdown_menu_with_anchor(self, Anchor::TopLeft, builder)
    }

    /// Drops the menu `builder` fills with its `anchor` corner on the
    /// trigger: `TopRight` lines it up on the trigger's right, for a button
    /// at the end of a row; a `Bottom` corner opens it over the trigger. It
    /// takes the other side when there is no room on that one.
    fn dropdown_menu_with_anchor(
        self,
        anchor: impl Into<Anchor>,
        builder: impl Fn(Menu, &mut Window, &mut App) -> Menu + 'static,
    ) -> DropdownMenuPopover<Self> {
        DropdownMenuPopover {
            trigger: self,
            anchor: anchor.into(),
            builder: Rc::new(builder),
            on_open_change: None,
        }
    }
}

impl<T: Styled + Selectable + InteractiveElement + IntoElement + 'static> DropdownMenu for T {}

/// A trigger with the menu it drops; see [`DropdownMenu`].
#[derive(IntoElement)]
pub struct DropdownMenuPopover<T: DropdownMenu> {
    trigger: T,
    anchor: Anchor,
    builder: Builder,
    on_open_change: Option<OpenChange>,
}

impl<T: DropdownMenu> DropdownMenuPopover<T> {
    /// Which corner of the menu meets the trigger.
    pub fn anchor(mut self, anchor: impl Into<Anchor>) -> Self {
        self.anchor = anchor.into();
        self
    }

    /// Called with whether the menu is now open, each time it opens or
    /// closes: see [`track_open_row`].
    pub fn on_open_change(
        mut self,
        callback: impl Fn(&bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_open_change = Some(Rc::new(callback));
        self
    }
}

impl<T: DropdownMenu> RenderOnce for DropdownMenuPopover<T> {
    fn render(mut self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id: ElementId = SharedString::from(format!(
            "dropdown-menu:{:?}",
            self.trigger
                .interactivity()
                .element_id
                .clone()
                .unwrap_or(0.into())
        ))
        .into();
        let dropped = window.use_keyed_state(id.clone(), cx, |_, _| Dropped::default());
        let (trigger_at, fit) = {
            let dropped = dropped.read(cx);
            (dropped.trigger.clone(), dropped.fit.clone())
        };
        let asked = self.anchor;
        let prefers_above = is_above(asked);
        // The side it went to as it was last drawn, until it is measured.
        let anchor = fit
            .get()
            .above
            .map_or(asked, |above| vertical(asked, above));
        let drawn_above = is_above(anchor);
        let flips = vertical(asked, !prefers_above) != asked;
        let builder = self.builder;
        KitPopover::new(SharedString::from(format!("popover:{id}")))
            .appearance(false)
            .overlay_closable(false)
            .trigger(Trigger {
                inner: self.trigger,
                at: trigger_at.clone(),
            })
            .anchor(anchor)
            .when_some(self.on_open_change, |this, callback| {
                this.on_open_change(move |open, window, cx| callback(open, window, cx))
            })
            .content(move |_, window, cx| {
                let (menu, cut) = shown_menu(&dropped, &builder, window, cx);
                let (trigger_at, fit) = (trigger_at.clone(), fit.clone());
                // Placed: whether it fits on the side it is on, and where it
                // belongs if not, moved there now and anchored there from the
                // next frame on.
                let measure = move |bounds: Bounds<Pixels>, window: &mut Window, _: &mut App| {
                    if !flips {
                        return Point::default();
                    }
                    let trigger = trigger_at.get();
                    let gap = window.rem_size() * GAP;
                    let edges = limits(window);
                    let (above, below) = room(trigger, gap, edges);
                    let height = bounds.size.height;
                    let mut now = fit.get();
                    if cut.is_none() {
                        now.natural = Some(height);
                    }
                    let whole = now.natural.unwrap_or(height);
                    let up = opens_above(whole, above, below, prefers_above);
                    now.above = Some(up);
                    now.room = if up { above } else { below };
                    fit.set(now);
                    if up != drawn_above || now.cut() != cut {
                        window.request_animation_frame();
                    }
                    let to = if up {
                        trigger.top() - gap - height
                    } else {
                        trigger.bottom() + gap
                    };
                    let shift = to.min(edges.1 - height).max(edges.0) - bounds.top();
                    if shift.abs() < px(1.) {
                        Point::default()
                    } else {
                        point(px(0.), shift)
                    }
                };
                Measured::new(menu.into_any_element(), Box::new(measure))
            })
    }
}

/// The gap between a trigger and its menu, in rems: the kit's popover's.
const GAP: f32 = 0.25;

/// What a dropped menu keeps between frames under its trigger's id.
#[derive(Default)]
struct Dropped {
    /// The menu, from when it opens until it is dismissed.
    menu: Option<Entity<PopupMenu>>,
    /// How tall the menu is cut to, when it is.
    cut: Option<Pixels>,
    /// Where the trigger was drawn.
    trigger: Rc<Cell<Bounds<Pixels>>>,
    fit: Rc<Cell<Fit>>,
}

/// Where a menu went, as it was last drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Fit {
    /// Whether it opened over its trigger.
    above: Option<bool>,
    /// How tall it is whole.
    natural: Option<Pixels>,
    /// The room on the side it opened on.
    room: Pixels,
}

impl Fit {
    /// How tall the menu is cut to: the room on its side, when it is taller
    /// than that.
    fn cut(self) -> Option<Pixels> {
        self.natural
            .filter(|&natural| natural > self.room + px(0.5))
            .map(|_| self.room)
    }
}

/// The menu a trigger drops, made as it opens, and how tall it is cut to.
/// It is made again, the same, cut or whole, when it must be.
fn shown_menu(
    dropped: &Entity<Dropped>,
    builder: &Builder,
    window: &mut Window,
    cx: &mut Context<PopoverState>,
) -> (Entity<PopupMenu>, Option<Pixels>) {
    let (menu, cut, fit) = {
        let dropped = dropped.read(cx);
        (dropped.menu.clone(), dropped.cut, dropped.fit.get())
    };
    let fill = |cut: Option<Pixels>| {
        let builder = builder.clone();
        move |popup: PopupMenu, window: &mut Window, cx: &mut Context<PopupMenu>| {
            let cx: &mut App = cx;
            builder(Menu::default(), window, cx).into_popup_within(popup, cut, window, cx)
        }
    };
    if let Some(menu) = menu {
        let wanted = fit.cut();
        if wanted != cut {
            menu.update(cx, |menu, cx| menu.rebuild(window, cx, fill(wanted)));
            dropped.update(cx, |dropped, _| dropped.cut = wanted);
        }
        return (menu, wanted);
    }
    let menu = PopupMenu::build(window, cx, fill(None));
    menu.focus_handle(cx).focus(window, cx);
    dropped.update(cx, |dropped, _| {
        dropped.menu = Some(menu.clone());
        dropped.cut = None;
    });
    // Dismissed, it closes the popover and is let go, to be made afresh on
    // the next open. Held weakly: the menu keeps this as long as it lives.
    let popover = cx.entity().downgrade();
    let dropped = dropped.downgrade();
    window
        .subscribe(&menu, cx, move |_, _: &DismissEvent, window, cx| {
            if let Some(popover) = popover.upgrade() {
                popover.update(cx, |popover, cx| popover.dismiss(window, cx));
            }
            _ = dropped.update(cx, |dropped, _| {
                dropped.menu = None;
                dropped.cut = None;
            });
        })
        .detach();
    (menu, None)
}

/// Whether a menu anchored at `anchor` opens over its trigger.
fn is_above(anchor: Anchor) -> bool {
    matches!(
        anchor,
        Anchor::BottomLeft | Anchor::BottomCenter | Anchor::BottomRight
    )
}

/// `anchor` on the side of its trigger `above` says, lined up the same way.
/// A menu beside its trigger stays there.
fn vertical(anchor: Anchor, above: bool) -> Anchor {
    match (anchor, above) {
        (Anchor::TopLeft | Anchor::BottomLeft, false) => Anchor::TopLeft,
        (Anchor::TopLeft | Anchor::BottomLeft, true) => Anchor::BottomLeft,
        (Anchor::TopCenter | Anchor::BottomCenter, false) => Anchor::TopCenter,
        (Anchor::TopCenter | Anchor::BottomCenter, true) => Anchor::BottomCenter,
        (Anchor::TopRight | Anchor::BottomRight, false) => Anchor::TopRight,
        (Anchor::TopRight | Anchor::BottomRight, true) => Anchor::BottomRight,
        (beside, _) => beside,
    }
}

/// A trigger as the kit's popover takes it, which notes where it is drawn
/// for its menu to keep clear of. Everything else is the trigger's own,
/// handed on as it is.
struct Trigger<T> {
    inner: T,
    at: Rc<Cell<Bounds<Pixels>>>,
}

impl<T: IntoElement> IntoElement for Trigger<T> {
    type Element = Measured<T::Element>;

    fn into_element(self) -> Self::Element {
        let at = self.at;
        Measured::new(
            self.inner.into_element(),
            Box::new(move |bounds, _, _| {
                at.set(bounds);
                Point::default()
            }),
        )
    }
}

impl<T: Styled> Styled for Trigger<T> {
    fn style(&mut self) -> &mut StyleRefinement {
        self.inner.style()
    }
}

impl<T: InteractiveElement> InteractiveElement for Trigger<T> {
    fn interactivity(&mut self) -> &mut Interactivity {
        self.inner.interactivity()
    }
}

impl<T: Selectable> Selectable for Trigger<T> {
    fn selected(self, selected: bool) -> Self {
        Self {
            inner: self.inner.selected(selected),
            at: self.at,
        }
    }

    fn is_selected(&self) -> bool {
        self.inner.is_selected()
    }

    fn secondary_selected(self, selected: bool) -> Self {
        Self {
            inner: self.inner.secondary_selected(selected),
            at: self.at,
        }
    }

    fn selected_neighbors(self, previous: bool, next: bool) -> Self {
        Self {
            inner: self.inner.selected_neighbors(previous, next),
            at: self.at,
        }
    }

    fn open(self, open: bool) -> Self {
        Self {
            inner: self.inner.open(open),
            at: self.at,
        }
    }

    fn is_open(&self) -> bool {
        self.inner.is_open()
    }
}

/// An element that opens a [`Menu`] where it is right-clicked, or under its
/// corner on Shift+F10 while the focus is in it.
pub trait ContextMenuExt: InteractiveElement + ParentElement + Styled + Sized {
    /// Opens the menu `builder` fills on a right click.
    ///
    /// What comes back is still the element ([`ContextMenuArea`]): it can be
    /// styled further and given children and handlers. One with no id keeps
    /// its menu by where this is called, so the rows one call draws share
    /// it, as they share their look.
    #[track_caller]
    fn context_menu(
        self,
        builder: impl Fn(Menu, &mut Window, &mut App) -> Menu + 'static,
    ) -> ContextMenuArea<Self> {
        ContextMenuArea {
            element: Some(self),
            builder: Rc::new(builder),
            caller: std::panic::Location::caller(),
            namespace: None,
            spare: None,
        }
    }
}

impl<E: InteractiveElement + ParentElement + Styled> ContextMenuExt for E {}

/// An element with the menu it opens on a right click, made by
/// [`ContextMenuExt::context_menu`]. The styles, children and handlers given
/// to it are the element's own.
pub struct ContextMenuArea<E> {
    /// Until it is laid out, when the kit's menu takes it.
    element: Option<E>,
    builder: Builder,
    /// Where [`ContextMenuExt::context_menu`] was called.
    caller: &'static std::panic::Location<'static>,
    /// For an element with no id, where it was made: the kit's menu names
    /// itself by where it is made, which is here for every area, so each is
    /// drawn inside a namespace of its caller's instead.
    namespace: Option<ElementId>,
    /// What `Styled` and `InteractiveElement` would hand out once the
    /// element has gone to the kit's menu: nothing asks for them then.
    spare: Option<Box<Spare>>,
}

#[derive(Default)]
struct Spare {
    style: StyleRefinement,
    interactivity: Interactivity,
}

impl<E> ContextMenuArea<E> {
    /// Runs `f` in the area's namespace, if it has one.
    fn within<R>(&self, window: &mut Window, f: impl FnOnce(&mut Window) -> R) -> R {
        match self.namespace.clone() {
            Some(namespace) => window.with_element_namespace(namespace, f),
            None => f(window),
        }
    }
}

impl<E: Styled> Styled for ContextMenuArea<E> {
    fn style(&mut self) -> &mut StyleRefinement {
        match &mut self.element {
            Some(element) => element.style(),
            None => &mut self.spare.get_or_insert_with(Box::default).style,
        }
    }
}

impl<E: ParentElement> ParentElement for ContextMenuArea<E> {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        if let Some(element) = &mut self.element {
            element.extend(elements);
        }
    }
}

impl<E: InteractiveElement> InteractiveElement for ContextMenuArea<E> {
    fn interactivity(&mut self) -> &mut Interactivity {
        match &mut self.element {
            Some(element) => element.interactivity(),
            None => &mut self.spare.get_or_insert_with(Box::default).interactivity,
        }
    }
}

impl<E: StatefulInteractiveElement> StatefulInteractiveElement for ContextMenuArea<E> {}

impl<E> Element for ContextMenuArea<E>
where
    E: InteractiveElement + ParentElement + Styled + IntoElement + 'static,
{
    type RequestLayoutState = AnyElement;
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        Some(self.caller)
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, AnyElement) {
        let Some(mut element) = self.element.take() else {
            let mut empty = Empty.into_any_element();
            return (empty.request_layout(window, cx), empty);
        };
        if element.interactivity().element_id.is_none() {
            self.namespace = Some(ElementId::CodeLocation(*self.caller));
        }
        let builder = self.builder.clone();
        let mut drawn = KitContextMenuExt::context_menu(element, move |popup, window, cx| {
            let cx: &mut App = cx;
            builder(Menu::default(), window, cx).into_popup(popup, window, cx)
        })
        .into_any_element();
        let layout = self.within(window, |window| drawn.request_layout(window, cx));
        (layout, drawn)
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        drawn: &mut AnyElement,
        window: &mut Window,
        cx: &mut App,
    ) {
        self.within(window, |window| drawn.prepaint(window, cx));
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        drawn: &mut AnyElement,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.within(window, |window| drawn.paint(window, cx));
    }
}

/// A [`Menu`] open at a point of the window that its owner chooses, rather
/// than where the pointer was right-clicked or under an element's corner:
/// at the text cursor on Shift+F10, as a document's menu opens in a word
/// processor, or where a right click lands once the owner has moved the
/// cursor there.
///
/// The owner keeps it while it is open and draws [`PointMenu::render`]
/// anywhere in its tree. The menu takes the focus as it opens; `on_dismiss`
/// runs as it closes, by Escape, a click outside or a command chosen, for
/// the owner to let it go and put the focus back. A command runs after that.
///
/// ```ignore
/// self.menu = Some(PointMenu::open(caret, window, cx, |menu, _, _| {
///     menu.item("Cut").item("Copy")
/// }, |this, window, cx| {
///     this.menu = None;
///     window.focus(&this.text, cx);
/// }));
/// ```
pub struct PointMenu {
    at: Point<Pixels>,
    popup: Entity<PopupMenu>,
    _dismissed: Subscription,
}

impl PointMenu {
    /// Opens the menu `builder` fills with its top left corner at `at`, in
    /// window coordinates, moved in as far as it must to stay in the window.
    pub fn open<V: 'static>(
        at: Point<Pixels>,
        window: &mut Window,
        cx: &mut Context<V>,
        builder: impl Fn(Menu, &mut Window, &mut App) -> Menu + 'static,
        on_dismiss: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    ) -> Self {
        let popup = PopupMenu::build(window, cx, move |popup, window, cx| {
            let cx: &mut App = cx;
            builder(Menu::default(), window, cx).into_popup(popup, window, cx)
        });
        let dismissed = cx.subscribe_in(
            &popup,
            window,
            move |this, _, _: &DismissEvent, window, cx| on_dismiss(this, window, cx),
        );
        popup.focus_handle(cx).focus(window, cx);
        Self {
            at,
            popup,
            _dismissed: dismissed,
        }
    }

    /// Where it opened, in window coordinates.
    pub fn position(&self) -> Point<Pixels> {
        self.at
    }

    /// The menu, over the rest of the window, where it opened.
    pub fn render(&self) -> impl IntoElement + use<> {
        deferred(
            anchored()
                .position(self.at)
                .snap_to_window_with_margin(px(8.))
                .child(div().occlude().child(self.popup.clone())),
        )
        .with_priority(2)
    }
}

/// The quiet "…" button at the end of a row or a toolbar that drops the
/// rest of what can be done there: drop its menu with
/// `.dropdown_menu_with_anchor(Anchor::TopRight, ...)`.
///
/// It says "More" as its tooltip and its name, until given a tooltip of its
/// own, and a press on it goes no further: not to the row it is in.
pub fn more_button(id: impl Into<ElementId>) -> Button {
    Button::new(id)
        .ghost()
        .icon(IconName::Ellipsis)
        .tooltip(ui_text!("menu.more"))
        .on_click(|_, _, cx| cx.stop_propagation())
}

/// A button saying what is `picked` out of a few, with the arrow that says
/// there are others: the trigger of a menu that picks one, whose items are
/// [checked](MenuItem::checked) on the [right](Menu::check_side).
///
/// It is as wide as it is told (`.w(...)`, `.w_full()`); a screen reader
/// calls it by what is picked, until given a name of its own.
pub fn menu_picker(id: impl Into<ElementId>, picked: impl Into<SharedString>, cx: &App) -> Button {
    let picked = picked.into();
    Button::new(id)
        .outline()
        .justify_between()
        .pl(rems(0.75))
        .pr(rems(0.625))
        .font_weight(FontWeight::NORMAL)
        .accessibility_label(picked.clone())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_left()
                .truncate()
                .child(picked),
        )
        .child(
            Icon::new(IconName::ChevronDown)
                .size(rems(1.))
                .flex_shrink_0()
                .text_color(cx.theme().muted_foreground),
        )
}

/// Keeps `open` naming the row whose menu, or popover, is open, as the one
/// of the row `key` opens or closes.
///
/// A close takes the name away only while it is still this row's: when one
/// row's menu opens as another's closes, the close can come second, and
/// must not take away the row that is now open.
pub fn track_open_row<K: PartialEq>(open: &mut Option<K>, key: K, is_open: bool) {
    if is_open {
        *open = Some(key);
    } else if open.as_ref() == Some(&key) {
        *open = None;
    }
}

#[cfg(test)]
mod built {
    use super::{Kind, Menu, MenuItem, Row};

    /// What the menu holds, top down: a label, `-` for a line, `[heading]`.
    fn rows(menu: &Menu) -> Vec<String> {
        menu.rows
            .iter()
            .map(|row| match row {
                Row::Item(item) => match &item.kind {
                    Kind::Command { label, .. } | Kind::Submenu { label, .. } => label.to_string(),
                    Kind::Element(_) => "(drawn)".to_owned(),
                },
                Row::Separator => "-".to_owned(),
                Row::Label(label) => format!("[{label}]"),
            })
            .collect()
    }

    #[test]
    fn items_adds_each_in_order_after_what_is_there() {
        let menu = Menu::default()
            .label("最近")
            .items(["周报.knd", "预算.kns"])
            .items(vec![MenuItem::new("发布会.knp").disabled(true)])
            .items(Vec::<MenuItem>::new())
            .separator()
            .item("清除列表");
        assert_eq!(
            rows(&menu),
            [
                "[最近]",
                "周报.knd",
                "预算.kns",
                "发布会.knp",
                "-",
                "清除列表"
            ]
        );
        let Row::Item(kept) = &menu.rows[3] else {
            panic!("an item")
        };
        assert!(kept.disabled, "an item keeps what it was given");
    }

    #[test]
    fn when_and_when_some_add_only_what_holds() {
        let pasted: Option<&str> = None;
        let menu = Menu::default()
            .item("复制")
            .when(true, |menu| menu.item("剪切"))
            .when(false, |menu| menu.item("删除"))
            .when_some(Some("粘贴为纯文本"), |menu, label| menu.item(label))
            .when_some(pasted, |menu, label| menu.item(label))
            .when(true, |menu| {
                menu.separator().submenu("更多", |menu, _, _| menu)
            });
        assert_eq!(rows(&menu), ["复制", "剪切", "粘贴为纯文本", "-", "更多"]);
    }
}
