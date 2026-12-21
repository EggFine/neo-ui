// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The row of sheet tabs at the foot of a workbook's window, as Excel draws
//! it: buttons that scroll the tabs, the tabs themselves, one for each sheet
//! shown, and a button for a new sheet.
//!
//! [`SheetTabs`] knows the sheets by keys of their owner's, not by where
//! they stand, since a workbook counts the sheets it hides and the row does
//! not show them. The owner keeps which sheet is active and which tab is
//! being renamed, and is told what the user asks for: another sheet, a new
//! one, a name, a move (the key of the tab to go before, `None` for the
//! end), a delete, the commands of a tab's menu.
//!
//! The tabs are one stop for Tab, a tab list to a screen reader. Left and
//! Right move between them, Home and End to the ends, Enter or Space opens
//! a sheet, F2 or a double click renames it (Enter or leaving the field
//! keeps the name, Escape gives it up, and a name the owner refuses stays
//! in the field with what is wrong with it), Ctrl+Shift+Left and
//! Ctrl+Shift+Right move it and say where it went, Delete asks the owner to
//! delete it, and Shift+F10 opens its menu. A tab can be dragged to another
//! place, the row scrolling at its ends; the wheel scrolls the row sideways.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::base::input::{InputEvent, InputState};
use gpui_kit::base::{ElementExt as _, LayoutDirection, ScrollableMask, TestSupportExt as _};
use gpui_kit::component::live_region::LiveRegion;
use gpui_kit::component::{ActiveTheme as _, h_flex};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, SHEET_TAB, SHEET_TAB_MIN, radius_sm};

use crate::{
    Button, ContextMenuExt as _, DropdownMenu as _, Input, Menu, MenuItem, keyboard_focus,
    ring_inside, ui_text,
};

/// How near the ends of the row, as a part of a rem, a dragged tab scrolls
/// it, and by how much each move of the pointer there.
const DRAG_EDGE: f32 = 1.5;
const DRAG_SCROLL: f32 = 0.75;

/// One sheet's tab: the owner's key for the sheet, its name and its colour.
#[derive(Clone)]
pub struct SheetTab {
    key: u64,
    name: SharedString,
    colour: Option<Hsla>,
}

impl SheetTab {
    pub fn new(key: u64, name: impl Into<SharedString>) -> Self {
        Self {
            key,
            name: name.into(),
            colour: None,
        }
    }

    /// The tab's colour: a line under the tab while its sheet is active, a
    /// faint tint of the tab while it is not.
    pub fn colour(mut self, colour: impl Into<Option<Hsla>>) -> Self {
        self.colour = colour.into();
        self
    }
}

type KeyHandler = Rc<dyn Fn(u64, &mut Window, &mut App)>;
type RenamingHandler = Rc<dyn Fn(Option<u64>, &mut Window, &mut App)>;
type AddHandler = Rc<dyn Fn(&mut Window, &mut App)>;
type RenameHandler = Rc<dyn Fn(u64, &str, &mut Window, &mut App) -> Result<(), SharedString>>;
type ReorderHandler = Rc<dyn Fn(u64, Option<u64>, &mut Window, &mut App)>;
type MenuBuilder = Rc<dyn Fn(u64, Menu, &mut Window, &mut App) -> Menu>;

/// A workbook's sheet tabs; see the [module](self).
#[derive(IntoElement)]
pub struct SheetTabs {
    id: ElementId,
    tabs: Vec<SheetTab>,
    active: Option<u64>,
    renaming: Option<u64>,
    on_renaming_change: Option<RenamingHandler>,
    on_select: Option<KeyHandler>,
    on_add: Option<AddHandler>,
    on_rename: Option<RenameHandler>,
    on_reorder: Option<ReorderHandler>,
    on_delete: Option<KeyHandler>,
    context_menu: Option<MenuBuilder>,
    trailing: Option<AnyElement>,
}

impl SheetTabs {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            tabs: Vec::new(),
            active: None,
            renaming: None,
            on_renaming_change: None,
            on_select: None,
            on_add: None,
            on_rename: None,
            on_reorder: None,
            on_delete: None,
            context_menu: None,
            trailing: None,
        }
    }

    /// The tabs, in the order the row shows them.
    pub fn tabs(mut self, tabs: impl IntoIterator<Item = SheetTab>) -> Self {
        self.tabs = tabs.into_iter().collect();
        self
    }

    /// The key of the active sheet, whose tab is drawn raised and scrolled
    /// into view.
    pub fn active(mut self, key: u64) -> Self {
        self.active = Some(key);
        self
    }

    /// The key of the tab being renamed, kept by the owner: its name is
    /// then a field. Give [`SheetTabs::on_renaming_change`] too.
    pub fn renaming(mut self, key: Option<u64>) -> Self {
        self.renaming = key;
        self
    }

    /// Called when renaming starts (F2, a double click), with the tab's
    /// key, and when it ends, with `None`.
    pub fn on_renaming_change(
        mut self,
        handler: impl Fn(Option<u64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_renaming_change = Some(Rc::new(handler));
        self
    }

    /// Called with the key of the sheet the user opens.
    pub fn on_select(mut self, handler: impl Fn(u64, &mut Window, &mut App) + 'static) -> Self {
        self.on_select = Some(Rc::new(handler));
        self
    }

    /// Shows the button for a new sheet, which calls this.
    pub fn on_add(mut self, handler: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.on_add = Some(Rc::new(handler));
        self
    }

    /// Called with a tab's key and the name typed for it, as renaming ends
    /// with Enter or with the focus leaving the field. An `Err` keeps the
    /// field open with its message.
    pub fn on_rename(
        mut self,
        handler: impl Fn(u64, &str, &mut Window, &mut App) -> Result<(), SharedString> + 'static,
    ) -> Self {
        self.on_rename = Some(Rc::new(handler));
        self
    }

    /// Called with the key of a tab moved, by a drag or from the keys, and
    /// the key of the tab it is to go before: `None` for the end.
    pub fn on_reorder(
        mut self,
        handler: impl Fn(u64, Option<u64>, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_reorder = Some(Rc::new(handler));
        self
    }

    /// Called with the key of the tab Delete was pressed on, for the owner
    /// to ask and delete.
    pub fn on_delete(mut self, handler: impl Fn(u64, &mut Window, &mut App) + 'static) -> Self {
        self.on_delete = Some(Rc::new(handler));
        self
    }

    /// Fills the menu a tab opens on a right click or Shift+F10, given the
    /// tab's key.
    pub fn context_menu(
        mut self,
        builder: impl Fn(u64, Menu, &mut Window, &mut App) -> Menu + 'static,
    ) -> Self {
        self.context_menu = Some(Rc::new(builder));
        self
    }

    /// What follows the tabs at the end of the row, such as a scroll bar.
    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }
}

/// Where a tab dragged with key `dragged` goes when dropped on the tab at
/// `on` of `keys`, on its far half (`after`) or its near one: the key of
/// the tab it is to go before, `None` for the end. `None` overall when the
/// drop leaves it where it is.
pub(crate) fn drop_before(
    keys: &[u64],
    dragged: u64,
    on: usize,
    after: bool,
) -> Option<Option<u64>> {
    let before = if after {
        keys.get(on + 1).copied()
    } else {
        Some(*keys.get(on)?)
    };
    moved_before(keys, dragged, before)
}

/// `before` for a tab dragged with key `dragged`, if that moves it.
fn moved_before(keys: &[u64], dragged: u64, before: Option<u64>) -> Option<Option<u64>> {
    let from = keys.iter().position(|key| *key == dragged)?;
    let next = keys.get(from + 1).copied();
    (before != Some(dragged) && before != next).then_some(before)
}

/// Where Ctrl+Shift+Left (`back`) or Ctrl+Shift+Right moves the tab at `at`:
/// the key it is to go before, `None` for the end. `None` overall at the
/// end it moves towards.
fn keyed_before(keys: &[u64], at: usize, back: bool) -> Option<Option<u64>> {
    if back {
        Some(Some(*keys.get(at.checked_sub(1)?)?))
    } else if at + 1 < keys.len() {
        Some(keys.get(at + 2).copied())
    } else {
        None
    }
}

/// Where the arrow keys, Home and End move the focus from `at` of `len`
/// tabs: round from either end, as tabs go.
fn roam(len: usize, at: usize, key: &str, rtl: bool) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let back = at.checked_sub(1).unwrap_or(last);
    let on = if at >= last { 0 } else { at + 1 };
    match key {
        "left" => Some(if rtl { on } else { back }),
        "right" => Some(if rtl { back } else { on }),
        "home" => Some(0),
        "end" => Some(last),
        _ => None,
    }
}

/// The offset that brings `tab` wholly into the view `view` of a row
/// scrolled by `offset` (its x negative to the right), up to `most`.
fn into_view(view: Bounds<Pixels>, offset: Pixels, most: Pixels, tab: Bounds<Pixels>) -> Pixels {
    let mut offset = offset;
    if tab.left() < view.left() {
        offset += view.left() - tab.left();
    } else if tab.right() > view.right() {
        offset -= tab.right() - view.right();
    }
    offset.clamp(-most, px(0.))
}

fn reveal(scroll: &ScrollHandle, tab: Bounds<Pixels>) {
    let mut offset = scroll.offset();
    offset.x = into_view(scroll.bounds(), offset.x, scroll.max_offset().x, tab);
    scroll.set_offset(offset);
}

/// What is dragged: a tab of the row `row`.
#[derive(Clone)]
struct SheetTabDrag {
    row: ElementId,
    key: u64,
    name: SharedString,
}

/// The ghost of a dragged tab, under the pointer.
struct DragGhost {
    name: SharedString,
}

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .px(rems(0.75))
            .h(SHEET_TAB)
            .flex()
            .items_center()
            .rounded(radius_sm(cx))
            .border_1()
            .border_color(theme.border)
            .bg(theme.background)
            .text_size(BODY)
            .text_color(theme.foreground)
            .opacity(0.8)
            .shadow_md()
            .cursor_grabbing()
            .child(self.name.clone())
    }
}

/// What the row keeps from one frame to the next: where each tab was drawn
/// and where the row itself was, which tab to bring into view, and where a
/// dragged tab would land.
#[derive(Default)]
struct Strip {
    tabs: HashMap<u64, Bounds<Pixels>>,
    row: Bounds<Pixels>,
    shown_active: Option<u64>,
    focused: Option<u64>,
    reveal: Option<u64>,
    /// Over which tab a drag is, and whether on its far half.
    drop: Option<(u64, bool)>,
    /// A tab moved from the keys, to say where it went once it is drawn
    /// there; and what was said last.
    moved: Option<u64>,
    said: SharedString,
}

/// The field a tab is renamed in, and what it ends with.
struct Rename {
    field: Entity<InputState>,
    /// The tab being renamed, while it is.
    key: Option<u64>,
    /// What the owner said last of the tab being renamed, to tell a change.
    asked: Option<u64>,
    error: Option<SharedString>,
    on_rename: Option<RenameHandler>,
    on_renaming_change: Option<RenamingHandler>,
    /// The focus the renamed tab takes back.
    tab_focus: Option<FocusHandle>,
    _subscription: Subscription,
}

impl Rename {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| InputState::new(window, cx));
        let subscription =
            cx.subscribe_in(&field, window, |this, _, event, window, cx| match event {
                InputEvent::PressEnter { .. } => this.commit(window, cx),
                InputEvent::Blur => this.commit(window, cx),
                InputEvent::Change if this.error.is_some() => {
                    this.error = None;
                    cx.notify();
                }
                _ => {}
            });
        Self {
            field,
            key: None,
            asked: None,
            error: None,
            on_rename: None,
            on_renaming_change: None,
            tab_focus: None,
            _subscription: subscription,
        }
    }

    /// Starts renaming the tab `key`, named `name`.
    fn start(&mut self, key: u64, name: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        self.key = Some(key);
        self.error = None;
        let field = self.field.clone();
        field.update(cx, |field, cx| {
            field.set_value(name, window, cx);
            field.select_all(window, cx);
        });
        // Once the field is drawn.
        window.defer(cx, move |window, cx| {
            field.update(cx, |field, cx| field.focus(window, cx));
        });
        cx.notify();
    }

    /// Hands the name typed to the owner: renaming ends if it takes it.
    fn commit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(key) = self.key else {
            return;
        };
        let name = self.field.read(cx).value();
        let taken = match self.on_rename.clone() {
            Some(on_rename) => on_rename(key, &name, window, cx),
            None => Ok(()),
        };
        match taken {
            Ok(()) => self.finish(window, cx),
            Err(error) => {
                self.error = Some(error);
                cx.notify();
            }
        }
    }

    /// Ends renaming, the name kept or not, and gives the tab the focus.
    fn finish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.key.take().is_none() {
            return;
        }
        self.error = None;
        let refocus = self
            .field
            .read(cx)
            .focus_handle(cx)
            .contains_focused(window, cx);
        if let Some(on_renaming_change) = self.on_renaming_change.clone() {
            on_renaming_change(None, window, cx);
        }
        if refocus && let Some(tab) = self.tab_focus.clone() {
            window.focus(&tab, cx);
        }
        cx.notify();
    }
}

impl SheetTabs {
    fn part(&self, name: &'static str) -> ElementId {
        (self.id.clone(), name).into()
    }

    fn tab_id(&self, key: u64) -> ElementId {
        (self.id.clone(), SharedString::from(format!("tab-{key}"))).into()
    }
}

impl RenderOnce for SheetTabs {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.id.clone();
        let strip = window
            .use_keyed_state(self.part("strip"), cx, |_, _| {
                Rc::new(RefCell::new(Strip::default()))
            })
            .read(cx)
            .clone();
        let scroll = window
            .use_keyed_state(self.part("scroll"), cx, |_, _| ScrollHandle::new())
            .read(cx)
            .clone();
        let rename = window.use_keyed_state(self.part("rename"), cx, Rename::new);

        let keys: Rc<[u64]> = self.tabs.iter().map(|tab| tab.key).collect();
        let count = keys.len();
        let active = self.active.filter(|key| keys.contains(key));
        let handles: Rc<[FocusHandle]> = self
            .tabs
            .iter()
            .map(|tab| keyboard_focus(&self.tab_id(tab.key), window, cx).0)
            .collect();
        let focused = handles.iter().position(|handle| handle.is_focused(window));
        let stop = focused
            .or_else(|| active.and_then(|active| keys.iter().position(|key| *key == active)))
            .unwrap_or(0);

        // Follow the owner: whom to tell, and which tab it renames.
        let renaming = self.renaming.filter(|key| keys.contains(key));
        rename.update(cx, |rename, cx| {
            rename.on_rename = self.on_rename.clone();
            rename.on_renaming_change = self.on_renaming_change.clone();
            rename.tab_focus = renaming
                .and_then(|key| keys.iter().position(|kept| *kept == key))
                .map(|at| handles[at].clone());
            if rename.asked != renaming {
                rename.asked = renaming;
                match renaming {
                    Some(key) => {
                        let name = self
                            .tabs
                            .iter()
                            .find(|tab| tab.key == key)
                            .map(|tab| tab.name.clone())
                            .unwrap_or_default();
                        rename.start(key, name, window, cx);
                    }
                    None => {
                        rename.key = None;
                        rename.error = None;
                    }
                }
            }
        });
        let (renamed, rename_error, field) = {
            let rename = rename.read(cx);
            (rename.key, rename.error.clone(), rename.field.clone())
        };

        // What to bring into view: the active tab when it changes, and the
        // tab the keys move to.
        {
            let mut strip = strip.borrow_mut();
            if strip.shown_active != active {
                strip.shown_active = active;
                strip.reveal = active;
            }
            let focused_key = focused.map(|at| keys[at]);
            if strip.focused != focused_key {
                strip.focused = focused_key;
                if focused_key.is_some() && window.last_input_was_keyboard() {
                    strip.reveal = focused_key;
                }
            }
            if let Some(moved) = strip.moved
                && let Some(at) = keys.iter().position(|key| *key == moved)
            {
                strip.moved = None;
                strip.said = ui_text!(
                    "sheet_tabs.moved",
                    name = self.tabs[at].name.clone(),
                    position = at + 1,
                    count = count
                );
            }
        }

        let theme = cx.theme();
        let (foreground, muted_fg, muted, background, border, primary, ring) = (
            theme.foreground,
            theme.muted_foreground,
            theme.muted,
            theme.background,
            theme.border,
            theme.primary,
            theme.ring,
        );
        let (danger, danger_text) = (theme.danger, theme.danger_foreground);
        let rtl = LayoutDirection::global(cx).is_rtl();

        let mut tabs: Vec<AnyElement> = Vec::with_capacity(count);
        for (at, tab) in self.tabs.iter().enumerate() {
            let key = tab.key;
            let tab_id = self.tab_id(key);
            let is_active = active == Some(key);
            let handle = &handles[at];
            let group = SharedString::from(format!("{id}-sheet-tab-{key}"));
            let drop_after = matches!(strip.borrow().drop, Some((over, true)) if over == key);
            let tint = tab.colour.map(|colour| colour.opacity(0.18));
            let underline = if is_active {
                Some(tab.colour.unwrap_or(primary))
            } else {
                None
            };

            let label = if renamed == Some(key) {
                let cancel = rename.clone();
                div()
                    .id(self.part("rename"))
                    .on_key_down(move |event: &KeyDownEvent, window, cx| {
                        if event.keystroke.key == "escape" {
                            cx.stop_propagation();
                            cancel.update(cx, |rename, cx| rename.finish(window, cx));
                        }
                    })
                    .w(rems(
                        (tab.name.chars().count() as f32 * 0.6 + 2.).clamp(5., 16.),
                    ))
                    .child(
                        Input::new(&field)
                            .small()
                            .accessibility_label(ui_text!("sheet_tabs.name")),
                    )
                    .into_any_element()
            } else {
                div().child(tab.name.clone()).into_any_element()
            };

            let on_select = self.on_select.clone();
            let on_renaming = self.on_renaming_change.clone();
            let drag = SheetTabDrag {
                row: id.clone(),
                key,
                name: tab.name.clone(),
            };
            let (over, dropped, row) = (strip.clone(), strip.clone(), id.clone());
            let (drop_keys, on_reorder) = (keys.clone(), self.on_reorder.clone());
            let measured = strip.clone();
            let element = div()
                .id(tab_id)
                .test_support()
                .role(Role::Tab)
                .aria_label(tab.name.clone())
                .aria_selected(is_active)
                .aria_position_in_set(at + 1)
                .aria_size_of_set(count)
                .track_focus(&handle.clone().tab_stop(at == stop))
                .group(group.clone())
                .relative()
                .h_full()
                .min_w(SHEET_TAB_MIN)
                .px(rems(0.75))
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_center()
                .whitespace_nowrap()
                .text_size(BODY)
                .cursor_pointer()
                .map(|this| {
                    if is_active {
                        this.bg(background)
                            .text_color(foreground)
                            .font_weight(FontWeight::MEDIUM)
                    } else {
                        this.text_color(muted_fg)
                            .when_some(tint, |this, tint| this.bg(tint))
                            .hover(move |style| style.text_color(foreground).bg(muted))
                    }
                })
                .focus_visible(ring_inside(ring))
                .on_prepaint(move |bounds, _, _| {
                    measured.borrow_mut().tabs.insert(key, bounds);
                })
                .on_click(move |event, window, cx| {
                    if event.click_count() >= 2 {
                        if let Some(on_renaming) = &on_renaming {
                            on_renaming(Some(key), window, cx);
                        }
                    } else if let Some(on_select) = &on_select {
                        on_select(key, window, cx);
                    }
                })
                .on_drag(drag, |drag, _, _, cx| {
                    let name = drag.name.clone();
                    cx.new(|_| DragGhost { name })
                })
                .on_drag_move::<SheetTabDrag>(move |event, _, cx| {
                    if !event.bounds.contains(&event.event.position) {
                        return;
                    }
                    let after = (event.event.position.x > event.bounds.center().x) != rtl;
                    let mut strip = over.borrow_mut();
                    if strip.drop != Some((key, after)) {
                        strip.drop = Some((key, after));
                        cx.refresh_windows();
                    }
                })
                .on_drop::<SheetTabDrag>(move |drag, window, cx| {
                    let side = dropped.borrow_mut().drop.take();
                    // A tab of another row lands in its own.
                    if drag.row != row {
                        return;
                    }
                    let after = side.is_some_and(|(over, after)| over == key && after);
                    if let Some(before) = drop_before(&drop_keys, drag.key, at, after)
                        && let Some(on_reorder) = &on_reorder
                    {
                        dropped.borrow_mut().moved = Some(drag.key);
                        on_reorder(drag.key, before, window, cx);
                    }
                })
                // Where a dragged tab would land: a line on the near or the
                // far edge, mirrored right to left.
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .w(px(2.))
                        .map(|this| {
                            if drop_after != rtl {
                                this.right_0()
                            } else {
                                this.left_0()
                            }
                        })
                        .group_drag_over::<SheetTabDrag>(group, move |this| this.bg(primary)),
                )
                .children(underline.map(|colour| {
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(3.))
                        .bg(colour)
                }))
                .child(label);
            let element = match self.context_menu.clone() {
                Some(build) => element
                    .context_menu(move |menu, window, cx| build(key, menu, window, cx))
                    .into_any_element(),
                None => element.into_any_element(),
            };
            tabs.push(element);
        }

        // The keys of the row, heard on whichever tab has the focus.
        let on_keys = {
            let (keys, handles, strip) = (keys.clone(), handles.clone(), strip.clone());
            let on_renaming = self.on_renaming_change.clone();
            let on_reorder = self.on_reorder.clone();
            let on_delete = self.on_delete.clone();
            move |event: &KeyDownEvent, window: &mut Window, cx: &mut App| {
                let Some(at) = handles.iter().position(|handle| handle.is_focused(window)) else {
                    return;
                };
                let modifiers = event.keystroke.modifiers;
                let key = event.keystroke.key.as_str();
                let key_of = keys[at];
                if modifiers.control && modifiers.shift && !modifiers.alt {
                    let back = (key == "left") != rtl;
                    if !matches!(key, "left" | "right") {
                        return;
                    }
                    cx.stop_propagation();
                    if let Some(before) = keyed_before(&keys, at, back)
                        && let Some(on_reorder) = &on_reorder
                    {
                        strip.borrow_mut().moved = Some(key_of);
                        on_reorder(key_of, before, window, cx);
                    }
                    return;
                }
                if modifiers.modified() {
                    return;
                }
                match key {
                    "f2" => {
                        if let Some(on_renaming) = &on_renaming {
                            on_renaming(Some(key_of), window, cx);
                        }
                    }
                    "delete" => {
                        if let Some(on_delete) = &on_delete {
                            on_delete(key_of, window, cx);
                        }
                    }
                    _ => {
                        let Some(to) = roam(handles.len(), at, key, rtl) else {
                            return;
                        };
                        window.focus(&handles[to], cx);
                    }
                }
                cx.stop_propagation();
            }
        };

        // Bring a tab into view, once it has been drawn somewhere.
        let revealed = strip.clone();
        let revealing = scroll.clone();
        let dragging = scroll.clone();
        let (end_strip, end_keys, end_reorder, end_row) = (
            strip.clone(),
            keys.clone(),
            self.on_reorder.clone(),
            id.clone(),
        );
        let end_group = SharedString::from(format!("{id}-sheet-tab-end"));
        let list = h_flex()
            .id(self.part("list"))
            .test_support()
            .role(Role::TabList)
            .aria_label(ui_text!("sheet_tabs.tabs"))
            .aria_orientation(Orientation::Horizontal)
            .on_key_down(on_keys)
            .h_full()
            .flex_shrink_0()
            .on_prepaint(move |_, window, _| {
                let mut strip = revealed.borrow_mut();
                if let Some(key) = strip.reveal
                    && let Some(tab) = strip.tabs.get(&key).copied()
                {
                    strip.reveal = None;
                    reveal(&revealing, tab);
                    window.on_next_frame(|window, _| window.refresh());
                }
            })
            .children(tabs);
        // After the last tab: a drop there goes to the end.
        let end = div()
            .id(self.part("end"))
            .test_support()
            .group(end_group.clone())
            .relative()
            .h_full()
            .min_w(rems(2.))
            .flex_1()
            .on_drop::<SheetTabDrag>(move |drag, window, cx| {
                end_strip.borrow_mut().drop = None;
                if drag.row != end_row {
                    return;
                }
                if let Some(before) = moved_before(&end_keys, drag.key, None)
                    && let Some(on_reorder) = &end_reorder
                {
                    end_strip.borrow_mut().moved = Some(drag.key);
                    on_reorder(drag.key, before, window, cx);
                }
            })
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(px(2.))
                    .group_drag_over::<SheetTabDrag>(end_group, move |this| this.bg(primary)),
            );
        let scroller = div()
            .relative()
            .h_full()
            .flex_1()
            .min_w_0()
            .overflow_x_hidden()
            .child(
                h_flex()
                    .id(self.part("scroller"))
                    .test_support()
                    .h_full()
                    .min_w_0()
                    .overflow_x_scroll()
                    .restrict_scroll_to_axis()
                    .track_scroll(&scroll)
                    // A dragged tab scrolls the row at its ends.
                    .on_drag_move::<SheetTabDrag>(move |event, window, _| {
                        let edge = window.rem_size() * DRAG_EDGE;
                        let step = window.rem_size() * DRAG_SCROLL;
                        let (x, bounds) = (event.event.position.x, event.bounds);
                        let mut offset = dragging.offset();
                        if x < bounds.left() + edge {
                            offset.x = (offset.x + step).min(px(0.));
                        } else if x > bounds.right() - edge {
                            offset.x = (offset.x - step).max(-dragging.max_offset().x);
                        } else {
                            return;
                        }
                        dragging.set_offset(offset);
                        window.refresh();
                    })
                    .child(list)
                    .child(end),
            )
            .child(ScrollableMask::vertical_wheel(&scroll));

        // The buttons that scroll the row by a tab, and the menu of all.
        let offset = scroll.offset().x;
        let most = scroll.max_offset().x;
        let (before, after) = (strip.clone(), strip.clone());
        let (back_scroll, on_scroll) = (scroll.clone(), scroll.clone());
        let (back_keys, on_keys) = (keys.clone(), keys.clone());
        let previous = Button::new(self.part("previous"))
            .ghost()
            .xsmall()
            .icon(IconName::ChevronLeft)
            .accessibility_label(ui_text!("sheet_tabs.previous"))
            .tooltip(ui_text!("sheet_tabs.previous"))
            .disabled(offset >= px(0.))
            .on_click(move |_, window, _| {
                let view = back_scroll.bounds();
                let strip = before.borrow();
                let hidden = back_keys
                    .iter()
                    .rev()
                    .filter_map(|key| strip.tabs.get(key))
                    .find(|tab| tab.left() < view.left() - px(0.5));
                if let Some(tab) = hidden.copied() {
                    reveal(&back_scroll, tab);
                    window.refresh();
                }
            });
        let next = Button::new(self.part("next"))
            .ghost()
            .xsmall()
            .icon(IconName::ChevronRight)
            .accessibility_label(ui_text!("sheet_tabs.next"))
            .tooltip(ui_text!("sheet_tabs.next"))
            .disabled(offset <= -most)
            .on_click(move |_, window, _| {
                let view = on_scroll.bounds();
                let strip = after.borrow();
                let hidden = on_keys
                    .iter()
                    .filter_map(|key| strip.tabs.get(key))
                    .find(|tab| tab.right() > view.right() + px(0.5));
                if let Some(tab) = hidden.copied() {
                    reveal(&on_scroll, tab);
                    window.refresh();
                }
            });
        let all_tabs: Vec<(u64, SharedString)> = self
            .tabs
            .iter()
            .map(|tab| (tab.key, tab.name.clone()))
            .collect();
        let on_pick = self.on_select.clone();
        let all = Button::new(self.part("all"))
            .ghost()
            .xsmall()
            .icon(IconName::Ellipsis)
            .accessibility_label(ui_text!("sheet_tabs.all"))
            .tooltip(ui_text!("sheet_tabs.all"))
            .dropdown_menu_with_anchor(Anchor::BottomLeft, move |mut menu, _, _| {
                menu = menu.accessibility_label(ui_text!("sheet_tabs.all"));
                for (key, name) in &all_tabs {
                    let (key, on_pick) = (*key, on_pick.clone());
                    menu = menu.item(
                        MenuItem::new(name.clone())
                            .checked(active == Some(key))
                            .on_click(move |_, window, cx| {
                                if let Some(on_pick) = &on_pick {
                                    on_pick(key, window, cx);
                                }
                            }),
                    );
                }
                menu
            });
        let add = self.on_add.clone().map(|on_add| {
            Button::new(self.part("add"))
                .ghost()
                .xsmall()
                .icon(IconName::Plus)
                .accessibility_label(ui_text!("sheet_tabs.add"))
                .tooltip(ui_text!("sheet_tabs.add"))
                .on_click(move |_, window, cx| on_add(window, cx))
        });

        // A name the owner refused, over the tab it was typed in.
        let refused_id = self.part("refused");
        let refused = rename_error.zip(renamed).map(|(error, key)| {
            let left = {
                let strip = strip.borrow();
                strip
                    .tabs
                    .get(&key)
                    .map_or(px(0.), |tab| (tab.left() - strip.row.left()).max(px(0.)))
            };
            div()
                .id(refused_id)
                .test_support()
                .absolute()
                .bottom(relative(1.))
                .left(left)
                .mb_1()
                .child(
                    LiveRegion::new((self.id.clone(), "refused-text"), error)
                        .assertive()
                        .px_2()
                        .py_1()
                        .rounded(radius_sm(cx))
                        .bg(danger)
                        .text_color(danger_text)
                        .text_size(CAPTION)
                        .whitespace_nowrap(),
                )
        });
        let said = LiveRegion::new(self.part("said"), strip.borrow().said.clone())
            .absolute()
            .size_0()
            .overflow_hidden();
        let measured_row = strip.clone();

        h_flex()
            .id(id)
            .test_support()
            .relative()
            .w_full()
            .min_w_0()
            .h(SHEET_TAB)
            .flex_shrink_0()
            .border_t_1()
            .border_color(border)
            .bg(muted)
            .on_prepaint(move |bounds, _, _| measured_row.borrow_mut().row = bounds)
            .child(
                h_flex()
                    .h_full()
                    .flex_shrink_0()
                    .px(rems(0.125))
                    .gap(rems(0.125))
                    .child(previous)
                    .child(next)
                    .child(all),
            )
            .child(scroller)
            .children(add.map(|add| div().px(rems(0.25)).flex_shrink_0().child(add)))
            .children(self.trailing)
            .children(refused)
            .child(said)
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::{Bounds, point, px, size};

    use super::{drop_before, into_view, keyed_before, moved_before, roam};

    #[::core::prelude::v1::test]
    fn a_drop_says_which_tab_to_go_before() {
        let keys = [10, 20, 30, 40];
        // Dragging 10 onto 30: its near half goes before 30, its far half
        // before 40.
        assert_eq!(drop_before(&keys, 10, 2, false), Some(Some(30)));
        assert_eq!(drop_before(&keys, 10, 2, true), Some(Some(40)));
        // Onto the last tab's far half: to the end.
        assert_eq!(drop_before(&keys, 10, 3, true), Some(None));
        // Back to the start.
        assert_eq!(drop_before(&keys, 40, 0, false), Some(Some(10)));
        // Onto itself, or where it already is: no move.
        assert_eq!(drop_before(&keys, 20, 1, false), None);
        assert_eq!(drop_before(&keys, 20, 1, true), None);
        assert_eq!(drop_before(&keys, 20, 2, false), None, "before its next");
        assert_eq!(drop_before(&keys, 20, 0, true), None, "after its last");
        assert_eq!(drop_before(&keys, 40, 3, true), None, "the last to the end");
        // A tab not in the row, or no tab there.
        assert_eq!(drop_before(&keys, 99, 0, false), None);
        assert_eq!(drop_before(&keys, 10, 9, false), None);
        // The end of the row.
        assert_eq!(moved_before(&keys, 20, None), Some(None));
        assert_eq!(moved_before(&keys, 40, None), None);
    }

    #[::core::prelude::v1::test]
    fn the_keys_move_a_tab_one_place_and_stop_at_the_ends() {
        let keys = [10, 20, 30];
        assert_eq!(keyed_before(&keys, 1, true), Some(Some(10)));
        assert_eq!(keyed_before(&keys, 0, false), Some(Some(30)));
        assert_eq!(keyed_before(&keys, 1, false), Some(None), "to the end");
        assert_eq!(keyed_before(&keys, 0, true), None);
        assert_eq!(keyed_before(&keys, 2, false), None);
    }

    #[::core::prelude::v1::test]
    fn the_arrows_go_round_the_tabs() {
        assert_eq!(roam(3, 0, "left", false), Some(2));
        assert_eq!(roam(3, 2, "right", false), Some(0));
        assert_eq!(roam(3, 1, "right", true), Some(0), "right to left");
        assert_eq!(roam(3, 1, "home", false), Some(0));
        assert_eq!(roam(3, 1, "end", false), Some(2));
        assert_eq!(roam(3, 1, "up", false), None);
        assert_eq!(roam(0, 0, "left", false), None);
    }

    #[::core::prelude::v1::test]
    fn a_tab_is_scrolled_wholly_into_view_by_as_little_as_it_takes() {
        let view = Bounds::new(point(px(100.), px(0.)), size(px(300.), px(28.)));
        let tab = |left: f32| Bounds::new(point(px(left), px(0.)), size(px(60.), px(28.)));
        // In view: as it is.
        assert_eq!(into_view(view, px(-50.), px(500.), tab(150.)), px(-50.));
        // Past the right edge by 20: 20 further.
        assert_eq!(into_view(view, px(-50.), px(500.), tab(360.)), px(-70.));
        // Before the left edge by 30: 30 back.
        assert_eq!(into_view(view, px(-50.), px(500.), tab(70.)), px(-20.));
        // Never past the ends.
        assert_eq!(into_view(view, px(-10.), px(500.), tab(0.)), px(0.));
        assert_eq!(into_view(view, px(-480.), px(500.), tab(900.)), px(-500.));
    }
}

// Kept apart from `tests`, which may glob-import GPUI's `test` attribute.
#[cfg(test)]
mod window_tests {
    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AnyWindowHandle, App, AppContext, Bounds, Context, ElementId, Entity, IntoElement,
        ParentElement, Render, Role, SharedString, Styled, TestAppContext, WeakEntity, Window,
        WindowBounds, WindowOptions, div, point, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{SheetTab, SheetTabs};
    use crate::MenuItem;

    /// A workbook's sheets, kept here as an owner keeps them.
    struct Harness {
        sheets: Vec<(u64, SharedString)>,
        active: u64,
        renaming: Option<u64>,
        renamed: Vec<(u64, String)>,
        refused: usize,
        deleted: Vec<u64>,
        added: usize,
        menu_deleted: Vec<u64>,
    }

    impl Harness {
        fn new(count: u64) -> Self {
            Self {
                sheets: (1..=count)
                    .map(|key| (key, SharedString::from(format!("Sheet{key}"))))
                    .collect(),
                active: 1,
                renaming: None,
                renamed: Vec::new(),
                refused: 0,
                deleted: Vec::new(),
                added: 0,
                menu_deleted: Vec::new(),
            }
        }

        fn order(&self) -> Vec<u64> {
            self.sheets.iter().map(|(key, _)| *key).collect()
        }

        fn rename(&mut self, key: u64, name: &str) -> Result<(), SharedString> {
            if name.is_empty() || name.contains('/') {
                self.refused += 1;
                return Err("名称无效".into());
            }
            self.renamed.push((key, name.to_owned()));
            if let Some(sheet) = self.sheets.iter_mut().find(|(kept, _)| *kept == key) {
                sheet.1 = name.to_owned().into();
            }
            Ok(())
        }

        fn reorder(&mut self, key: u64, before: Option<u64>) {
            let Some(from) = self.sheets.iter().position(|(kept, _)| *kept == key) else {
                return;
            };
            let sheet = self.sheets.remove(from);
            let to = before
                .and_then(|before| self.sheets.iter().position(|(kept, _)| *kept == before))
                .unwrap_or(self.sheets.len());
            self.sheets.insert(to, sheet);
        }
    }

    /// Tells the harness what the row says, and draws it again.
    fn hear(view: &WeakEntity<Harness>, cx: &mut App, heard: impl FnOnce(&mut Harness)) {
        view.update(cx, |this, cx| {
            heard(this);
            cx.notify();
        })
        .ok();
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.weak_entity();
            let tabs = self.sheets.iter().map(|(key, name)| {
                let tab = SheetTab::new(*key, name.clone());
                if *key == 2 {
                    tab.colour(gpui_kit::red())
                } else {
                    tab
                }
            });
            let (select, renaming, rename, reorder) =
                (view.clone(), view.clone(), view.clone(), view.clone());
            let (delete, add, menu_view) = (view.clone(), view.clone(), view);
            let row = SheetTabs::new("sheets")
                .tabs(tabs)
                .active(self.active)
                .renaming(self.renaming)
                .on_select(move |key, _, cx| hear(&select, cx, |this| this.active = key))
                .on_renaming_change(move |key, _, cx| {
                    hear(&renaming, cx, |this| this.renaming = key)
                })
                .on_rename(move |key, name, _, cx| {
                    rename
                        .update(cx, |this, cx| {
                            cx.notify();
                            this.rename(key, name)
                        })
                        .unwrap_or(Ok(()))
                })
                .on_reorder(move |key, before, _, cx| {
                    hear(&reorder, cx, |this| this.reorder(key, before))
                })
                .on_delete(move |key, _, cx| hear(&delete, cx, |this| this.deleted.push(key)))
                .on_add(move |_, cx| hear(&add, cx, |this| this.added += 1))
                .context_menu(move |key, menu, _, _| {
                    let owner = menu_view.clone();
                    menu.item(MenuItem::new("删除").on_click(move |_, _, cx| {
                        hear(&owner, cx, |this| this.menu_deleted.push(key))
                    }))
                });
            div().size_full().flex().flex_col().justify_end().child(row)
        }
    }

    async fn open(
        count: u64,
        width: f32,
        cx: &mut TestAppContext,
    ) -> (AnyWindowHandle, Entity<Harness>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let harness = cx.new(|_| Harness::new(count));
        let view = harness.clone();
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(width), px(900.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |_, _| view,
                )
            })
            .await
            .expect("open test window");
        // Focus and blur are told only in a window in front, as a real one is.
        cx.update_window(window, |_, window, _| window.activate_window())
            .expect("window is open");
        settle(window, cx);
        (window, harness)
    }

    /// Draws a few frames, running what they set off.
    fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..4 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
    }

    fn press(keys: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        for key in keys.split_whitespace() {
            cx.update_window(window, |_, window, cx| window.press(key, cx))
                .expect("window is open");
            settle(window, cx);
        }
    }

    fn type_text(text: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        cx.update_window(window, |_, window, cx| window.input(text, cx))
            .expect("window is open");
        settle(window, cx);
    }

    fn with_window<R>(
        window: AnyWindowHandle,
        cx: &mut TestAppContext,
        f: impl FnOnce(&mut Window, &mut App) -> R,
    ) -> R {
        cx.update_window(window, |_, window, cx| f(window, cx))
            .expect("window is open")
    }

    fn tab(key: u64) -> ElementId {
        (
            ElementId::from("sheets"),
            SharedString::from(format!("tab-{key}")),
        )
            .into()
    }

    fn part(name: &'static str) -> ElementId {
        (ElementId::from("sheets"), name).into()
    }

    fn focused(key: u64, window: AnyWindowHandle, cx: &mut TestAppContext) -> bool {
        with_window(window, cx, |window, _| {
            window.find(tab(key)).focused() == Some(true)
        })
    }

    /// Moves the focus as Tab does until a tab has it.
    fn tab_into_row(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..12 {
            let there = with_window(window, cx, |window, cx| {
                window.render_frame(cx);
                if window
                    .find_all_by_role(Role::Tab)
                    .iter()
                    .any(|tab| tab.focused() == Some(true))
                {
                    return true;
                }
                window.focus_next(cx);
                false
            });
            if there {
                return;
            }
        }
        panic!("Tab never reached the tabs");
    }

    fn read<R>(
        harness: &Entity<Harness>,
        cx: &mut TestAppContext,
        f: impl FnOnce(&Harness) -> R,
    ) -> R {
        cx.update(|cx| f(harness.read(cx)))
    }

    #[gpui_kit::test]
    async fn the_row_is_a_tab_list_of_named_tabs_in_their_places(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("zh-CN");
        let (window, harness) = open(4, 800., cx).await;
        with_window(window, cx, |window, _| {
            let list = window.find(part("list"));
            assert_eq!(list.role(), Some(Role::TabList));
            assert_eq!(list.label(), Some("工作表"));
            let tabs = window.find_all_by_role(Role::Tab);
            let said: Vec<_> = tabs
                .iter()
                .map(|tab| (tab.label().map(str::to_owned), tab.selected()))
                .collect();
            assert_eq!(
                said,
                [
                    (Some("Sheet1".to_owned()), Some(true)),
                    (Some("Sheet2".to_owned()), Some(false)),
                    (Some("Sheet3".to_owned()), Some(false)),
                    (Some("Sheet4".to_owned()), Some(false)),
                ]
            );
            assert_eq!(window.find(part("add")).label(), Some("新工作表"));
            assert_eq!(window.find(part("all")).label(), Some("所有工作表"));
            assert_eq!(
                window.find(part("previous")).label(),
                Some("向左滚动工作表标签")
            );
        });
        with_window(window, cx, |window, cx| window.click(tab(3), cx));
        settle(window, cx);
        assert_eq!(read(&harness, cx, |this| this.active), 3);
        with_window(window, cx, |window, _| {
            assert_eq!(window.find(tab(3)).selected(), Some(true));
            assert_eq!(window.find(tab(1)).selected(), Some(false));
        });
        with_window(window, cx, |window, cx| window.click(part("add"), cx));
        settle(window, cx);
        assert_eq!(read(&harness, cx, |this| this.added), 1);
    }

    #[gpui_kit::test]
    async fn the_keys_roam_the_tabs_and_open_delete_and_rename(cx: &mut TestAppContext) {
        let (window, harness) = open(4, 800., cx).await;
        tab_into_row(window, cx);
        assert!(focused(1, window, cx), "Tab enters on the active sheet");
        press("right right", window, cx);
        assert!(focused(3, window, cx));
        assert_eq!(
            read(&harness, cx, |this| this.active),
            1,
            "moving opens nothing"
        );
        press("enter", window, cx);
        assert_eq!(read(&harness, cx, |this| this.active), 3);
        press("end", window, cx);
        assert!(focused(4, window, cx));
        press("right", window, cx);
        assert!(focused(1, window, cx), "round from the end");
        press("delete", window, cx);
        assert_eq!(read(&harness, cx, |this| this.deleted.clone()), [1]);
        press("f2", window, cx);
        assert_eq!(read(&harness, cx, |this| this.renaming), Some(1));
    }

    #[gpui_kit::test]
    async fn a_tab_is_renamed_in_place_and_a_refused_name_stays(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("zh-CN");
        let (window, harness) = open(3, 800., cx).await;
        with_window(window, cx, |window, cx| window.double_click(tab(2), cx));
        settle(window, cx);
        assert_eq!(read(&harness, cx, |this| this.renaming), Some(2));
        with_window(window, cx, |window, _| {
            let field = window.find_by_label("工作表名称");
            assert_eq!(field.value(), Some("Sheet2"));
            assert_eq!(field.focused(), Some(true), "the field takes the focus");
        });
        // The name is selected: typing replaces it.
        type_text("Q1/", window, cx);
        press("enter", window, cx);
        assert_eq!(read(&harness, cx, |this| this.refused), 1);
        assert_eq!(
            read(&harness, cx, |this| this.renaming),
            Some(2),
            "still renaming"
        );
        with_window(window, cx, |window, _| {
            assert!(
                window.try_find(part("refused")).is_some(),
                "what is wrong is shown"
            );
            assert_eq!(window.find_by_label("工作表名称").value(), Some("Q1/"));
        });
        press("backspace", window, cx);
        with_window(window, cx, |window, _| {
            assert!(
                window.try_find(part("refused")).is_none(),
                "typing clears it"
            );
        });
        press("enter", window, cx);
        assert_eq!(
            read(&harness, cx, |this| this.renamed.clone()),
            [(2, "Q1".to_owned())]
        );
        assert_eq!(read(&harness, cx, |this| this.renaming), None);
        with_window(window, cx, |window, _| {
            assert!(window.try_find_by_label("工作表名称").is_none());
            assert_eq!(window.find(tab(2)).label(), Some("Q1"));
            assert_eq!(window.find(tab(2)).focused(), Some(true), "back on its tab");
        });

        // Escape gives the name up.
        press("f2", window, cx);
        type_text("Other", window, cx);
        press("escape", window, cx);
        assert_eq!(read(&harness, cx, |this| this.renaming), None);
        assert_eq!(read(&harness, cx, |this| this.renamed.len()), 1);
        with_window(window, cx, |window, _| {
            assert_eq!(window.find(tab(2)).label(), Some("Q1"));
        });
    }

    #[gpui_kit::test]
    async fn ctrl_shift_arrows_move_a_tab_and_it_keeps_the_focus(cx: &mut TestAppContext) {
        let (window, harness) = open(4, 800., cx).await;
        tab_into_row(window, cx);
        press("ctrl-shift-right", window, cx);
        assert_eq!(read(&harness, cx, |this| this.order()), [2, 1, 3, 4]);
        assert!(focused(1, window, cx));
        press("ctrl-shift-right ctrl-shift-right", window, cx);
        assert_eq!(read(&harness, cx, |this| this.order()), [2, 3, 4, 1]);
        press("ctrl-shift-right", window, cx);
        assert_eq!(
            read(&harness, cx, |this| this.order()),
            [2, 3, 4, 1],
            "the end stops"
        );
        press("ctrl-shift-left", window, cx);
        assert_eq!(read(&harness, cx, |this| this.order()), [2, 3, 1, 4]);
        with_window(window, cx, |window, _| {
            let tab = window.find(tab(1));
            assert_eq!(tab.focused(), Some(true));
            let places: Vec<_> = window
                .find_all_by_role(Role::Tab)
                .iter()
                .map(|tab| tab.label().map(str::to_owned))
                .collect();
            assert_eq!(
                places,
                [
                    Some("Sheet2".to_owned()),
                    Some("Sheet3".to_owned()),
                    Some("Sheet1".to_owned()),
                    Some("Sheet4".to_owned()),
                ]
            );
        });
    }

    #[gpui_kit::test]
    async fn a_dragged_tab_goes_before_the_one_it_is_dropped_on(cx: &mut TestAppContext) {
        let (window, harness) = open(4, 800., cx).await;
        with_window(window, cx, |window, cx| window.drag_to(tab(1), tab(3), cx));
        settle(window, cx);
        assert_eq!(read(&harness, cx, |this| this.order()), [2, 1, 3, 4]);
        // On the far half of a tab: after it.
        let (from, to) = with_window(window, cx, |window, _| {
            (window.find(tab(4)).bounds(), window.find(tab(2)).bounds())
        });
        with_window(window, cx, |window, cx| {
            window.drag(from.center(), point(to.right() - px(3.), to.center().y), cx)
        });
        settle(window, cx);
        assert_eq!(read(&harness, cx, |this| this.order()), [2, 4, 1, 3]);
        // Past the last tab: to the end.
        with_window(window, cx, |window, cx| {
            window.drag_to(tab(2), part("end"), cx)
        });
        settle(window, cx);
        assert_eq!(read(&harness, cx, |this| this.order()), [4, 1, 3, 2]);
        // Onto itself: nothing.
        with_window(window, cx, |window, cx| window.drag_to(tab(1), tab(1), cx));
        settle(window, cx);
        assert_eq!(read(&harness, cx, |this| this.order()), [4, 1, 3, 2]);
    }

    #[gpui_kit::test]
    async fn the_active_tab_is_scrolled_into_view_and_all_are_in_the_menu(cx: &mut TestAppContext) {
        let (window, harness) = open(24, 420., cx).await;
        let in_view = |key: u64, window: AnyWindowHandle, cx: &mut TestAppContext| {
            with_window(window, cx, |window, _| {
                let tab = window.find(tab(key)).bounds();
                let row = window.find(part("scroller")).bounds();
                tab.left() >= row.left() - px(1.) && tab.right() <= row.right() + px(1.)
            })
        };
        assert!(in_view(1, window, cx));
        assert!(!in_view(24, window, cx), "the row is too narrow for all");
        with_window(window, cx, |window, _| {
            assert_eq!(window.find(part("previous")).disabled(), Some(true));
            assert_ne!(window.find(part("next")).disabled(), Some(true));
        });
        cx.update(|cx| {
            harness.update(cx, |this, cx| {
                this.active = 24;
                cx.notify();
            })
        });
        settle(window, cx);
        assert!(in_view(24, window, cx), "the active tab comes into view");
        assert!(!in_view(1, window, cx));
        with_window(window, cx, |window, cx| window.click(part("previous"), cx));
        settle(window, cx);
        with_window(window, cx, |window, _| {
            assert_ne!(window.find(part("next")).disabled(), Some(true));
        });

        with_window(window, cx, |window, cx| window.click(part("all"), cx));
        settle(window, cx);
        let items = with_window(window, cx, |window, _| {
            window
                .within("popup-menu")
                .find_all_by_role(Role::MenuItemCheckBox)
                .len()
                + window
                    .within("popup-menu")
                    .find_all_by_role(Role::MenuItem)
                    .len()
                + window
                    .within("popup-menu")
                    .find_all_by_role(Role::MenuItemRadio)
                    .len()
        });
        assert_eq!(items, 24, "every sheet is in the menu");
        with_window(window, cx, |window, cx| {
            // The menu opens on the active sheet, near the end of the list.
            window.within("popup-menu").click(21usize, cx)
        });
        settle(window, cx);
        assert_eq!(read(&harness, cx, |this| this.active), 22);
        assert!(in_view(22, window, cx));
    }

    #[gpui_kit::test]
    async fn shift_f10_opens_a_tabs_menu(cx: &mut TestAppContext) {
        let (window, harness) = open(3, 800., cx).await;
        tab_into_row(window, cx);
        press("right shift-f10", window, cx);
        let menus = with_window(window, cx, |window, _| {
            window.find_all_by_role(Role::Menu).len()
        });
        assert_eq!(menus, 1, "the tab's menu is open");
        with_window(window, cx, |window, cx| {
            window.within("popup-menu").click(0usize, cx)
        });
        settle(window, cx);
        assert_eq!(read(&harness, cx, |this| this.menu_deleted.clone()), [2]);
    }
}
