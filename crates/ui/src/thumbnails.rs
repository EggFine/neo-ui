// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! A list of thumbnails, as PowerPoint's pane of slides draws one, or a
//! viewer's pane of pages: each a picture the owner draws, with its number
//! beside it, all of one shape, chosen one or several at a time and
//! dragged to another place.
//!
//! [`ThumbnailList`] asks its [`ThumbnailDelegate`] how many there are, the
//! key of each (which stays with it when it moves), their shape and what
//! each shows, and draws only those in view. It keeps which are chosen, by
//! key, and tells the owner what the user asks for with [`ThumbnailEvent`]:
//! to open one, move some, delete them, insert one, open a menu.
//!
//! The keys follow PowerPoint's pane: Up and Down (Left and Right along a
//! row) move, with Shift to choose a run; Home, End, Page Up and Page Down;
//! Ctrl+Up and Ctrl+Down move the chosen ones a place, with Shift to the
//! start or the end; Ctrl+A chooses all; Enter asks for a new one after the
//! current one; Delete and Backspace ask to delete the chosen ones;
//! Shift+F10 asks for their menu. A click chooses one, Ctrl+click adds or
//! takes away one, Shift+click a run, a double click opens one. A screen
//! reader hears a list box whose options are called by
//! [`ThumbnailDelegate::label`].
//!
//! A chosen one is framed in the look's accent a little way out from its
//! edge, with the pane showing between the frame and the picture, as
//! PowerPoint frames a chosen slide: the frame stands out from the pane, and
//! the strip of pane inside it from a white slide, or the frame from a dark
//! one, in a light look and a dark one alike. The frame is thick while the
//! list has the focus and thin while it has not. The one under the pointer
//! is framed in grey there. The frame is also the keyboard's focus: the
//! current one, while the keyboard has the list, wears it in the focus
//! line's colour if it is not chosen, and nothing else is drawn round it.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use gpui_kit::base::{
    AutoScroll, ElementExt as _, LayoutDirection, ScrollableMask, TestSupportExt as _,
};
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use neo_look::{BODY, CAPTION, THUMB_GAP, THUMB_NUMBER, radius_md, radius_sm};

use crate::contrast::readable_on;
use crate::{SmoothUniformListExt as _, SmoothUniformScroll, ui_text};

/// How thick the frame round a chosen thumbnail is while the list has the
/// focus, and how far out from the picture it stands: the pane shows between
/// them. While the list has not the focus the frame is [`MARK_IDLE`] thick,
/// its outer edge where it was.
const MARK: Pixels = px(2.);
const MARK_IDLE: Pixels = px(1.);
const MARK_GAP: Pixels = px(2.);

/// The frame a thumbnail wears, if any, and how thick: `chosen`, in a list
/// that is `focused` (by any means) or not, and `ringed` when the keyboard's
/// keys act on it. The one frame is the keyboard's focus too, so that a
/// chosen and focused one shows one line, not a ring round a frame.
fn frame_of(
    chosen: bool,
    focused: bool,
    ringed: bool,
    marks: Marks,
    ring: Hsla,
) -> Option<(Pixels, Hsla)> {
    if chosen {
        Some((if focused { MARK } else { MARK_IDLE }, marks.chosen))
    } else if ringed {
        Some((MARK, ring))
    } else {
        None
    }
}

/// The colours a thumbnail is marked in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Marks {
    /// The frame round a chosen one: the look's accent, kept at 3:1 or more
    /// against each surface the list may be drawn on.
    pub(crate) chosen: Hsla,
    /// The frame round one under the pointer that is not chosen.
    pub(crate) hover: Hsla,
}

impl Marks {
    pub(crate) fn new(cx: &App) -> Self {
        let theme = cx.theme();
        let ink = theme.foreground;
        let on_panes = |colour: Hsla| {
            panes(cx)
                .into_iter()
                .fold(colour, |colour, pane| readable_on(colour, pane, ink))
        };
        Self {
            chosen: on_panes(theme.primary),
            hover: crate::mixed(ink, 0.3, theme.background),
        }
    }
}

/// What a list of thumbnails may be drawn on: the window's ground, a
/// sidebar, a card.
pub(crate) fn panes(cx: &App) -> [Hsla; 3] {
    let theme = cx.theme();
    [theme.background, theme.sidebar, neo_look::card(cx)]
}

/// What a [`ThumbnailList`] asks of its owner.
pub trait ThumbnailDelegate: Sized + 'static {
    /// How many there are.
    fn count(&self, cx: &App) -> usize;

    /// The key of the one at `ix`, which stays with it when it moves.
    fn key(&self, ix: usize, cx: &App) -> u64;

    /// How wide each is for how tall: the same for all.
    fn aspect_ratio(&self, cx: &App) -> f32;

    /// What the one at `ix` shows, at `size`: asked only of those in view.
    fn render(
        &self,
        ix: usize,
        size: Size<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement;

    /// What a screen reader calls the one at `ix`: "Slide 3: Results".
    fn label(&self, ix: usize, cx: &App) -> SharedString;

    /// The number shown beside it, if any: its place, counting from one,
    /// until told otherwise.
    fn number(&self, ix: usize, cx: &App) -> Option<SharedString> {
        let _ = cx;
        Some((ix + 1).to_string().into())
    }

    /// Whether it is drawn dimmed, as a hidden slide is.
    fn dimmed(&self, ix: usize, cx: &App) -> bool {
        let _ = (ix, cx);
        false
    }
}

/// Which way the list runs: down a pane, or along a strip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ThumbnailAxis {
    #[default]
    Vertical,
    Horizontal,
}

/// What the user asks of the owner of a [`ThumbnailList`].
#[derive(Clone, Debug, PartialEq)]
pub enum ThumbnailEvent {
    /// Which are chosen, or which is current, changed.
    SelectionChanged,
    /// One was opened, by a double click: for the owner to show it, and
    /// give its canvas the focus.
    Activated(u64),
    /// These, in their order, are to go before `before`: `None` for the end.
    Reorder { keys: Vec<u64>, before: Option<u64> },
    /// These are to be deleted.
    Delete(Vec<u64>),
    /// A new one is to go after `after`: `None` for the start.
    Insert { after: Option<u64> },
    /// The menu of these, at `position` in the window.
    ContextMenu {
        keys: Vec<u64>,
        position: Point<Pixels>,
    },
}

/// What is dragged: thumbnails of the list `list`.
#[derive(Clone)]
struct ThumbDrag {
    list: EntityId,
    keys: Vec<u64>,
    said: SharedString,
}

/// The ghost of what is dragged, under the pointer.
struct DragGhost {
    said: SharedString,
}

impl Render for DragGhost {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .px_2()
            .py_1()
            .rounded(radius_sm(cx))
            .border_1()
            .border_color(theme.primary)
            .bg(theme.background)
            .text_size(CAPTION)
            .text_color(theme.foreground)
            .opacity(0.85)
            .shadow_md()
            .child(self.said.clone())
    }
}

/// Where moving `dragged` (in any order) leaves it when put at `at`, from
/// 0 (the start) to `keys.len()` (the end): the key it is to go before,
/// `None` for the end. `None` overall when that leaves the order as it is.
pub(crate) fn moved_before(keys: &[u64], dragged: &[u64], at: usize) -> Option<Option<u64>> {
    let at = at.min(keys.len());
    let before = keys[at..]
        .iter()
        .find(|key| !dragged.contains(key))
        .copied();
    let moved: Vec<u64> = keys
        .iter()
        .filter(|key| dragged.contains(key))
        .copied()
        .collect();
    if moved.is_empty() {
        return None;
    }
    let mut order: Vec<u64> = keys
        .iter()
        .filter(|key| !dragged.contains(key))
        .copied()
        .collect();
    let to = before
        .and_then(|before| order.iter().position(|key| *key == before))
        .unwrap_or(order.len());
    order.splice(to..to, moved);
    (order != keys).then_some(before)
}

/// Where a key moves the current one from `at` of `len`, `page` in view at
/// once, if it is one that moves it.
fn stepped(len: usize, at: Option<usize>, key: Step, page: usize) -> Option<usize> {
    let last = len.checked_sub(1)?;
    let Some(at) = at else {
        return Some(if matches!(key, Step::Back | Step::PageBack) {
            last
        } else {
            0
        });
    };
    Some(match key {
        Step::Back => at.saturating_sub(1),
        Step::On => (at + 1).min(last),
        Step::PageBack => at.saturating_sub(page.max(1)),
        Step::PageOn => (at + page.max(1)).min(last),
        Step::First => 0,
        Step::Last => last,
    })
}

/// A move of the current one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Back,
    On,
    PageBack,
    PageOn,
    First,
    Last,
}

/// The step a key takes along `axis`, if it takes one.
fn step_of(key: &str, axis: ThumbnailAxis, rtl: bool) -> Option<Step> {
    let (back, on) = match axis {
        ThumbnailAxis::Vertical => ("up", "down"),
        ThumbnailAxis::Horizontal if rtl => ("right", "left"),
        ThumbnailAxis::Horizontal => ("left", "right"),
    };
    Some(match key {
        _ if key == back => Step::Back,
        _ if key == on => Step::On,
        "pageup" => Step::PageBack,
        "pagedown" => Step::PageOn,
        "home" => Step::First,
        "end" => Step::Last,
        _ => return None,
    })
}

/// A list of thumbnails; see the [module](self).
pub struct ThumbnailList<D: ThumbnailDelegate> {
    delegate: D,
    axis: ThumbnailAxis,
    reorderable: bool,
    said: Option<SharedString>,
    /// The keys, in their order, as last read from the delegate.
    keys: Vec<u64>,
    /// The chosen ones, in the list's order, and the current one.
    selected: Vec<u64>,
    active: Option<u64>,
    /// Where a run chosen with Shift starts.
    anchor: Option<u64>,
    focus: FocusHandle,
    scroll: SmoothUniformScroll,
    strip: ScrollHandle,
    /// How large the list was last drawn, how much room each thumbnail took
    /// along it, and where each one in view was.
    extent: Rc<Cell<Size<Pixels>>>,
    item: Size<Pixels>,
    drawn: Rc<RefCell<HashMap<u64, Bounds<Pixels>>>>,
    /// Over which a drag is, and whether on its far half.
    drop: Option<(usize, bool)>,
    auto: AutoScroll,
}

impl<D: ThumbnailDelegate> EventEmitter<ThumbnailEvent> for ThumbnailList<D> {}

impl<D: ThumbnailDelegate> Focusable for ThumbnailList<D> {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl<D: ThumbnailDelegate> ThumbnailList<D> {
    pub fn new(delegate: D, _: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut list = Self {
            delegate,
            axis: ThumbnailAxis::Vertical,
            reorderable: true,
            said: None,
            keys: Vec::new(),
            selected: Vec::new(),
            active: None,
            anchor: None,
            focus: cx.focus_handle().tab_stop(true),
            scroll: SmoothUniformScroll::new(),
            strip: ScrollHandle::new(),
            extent: Rc::new(Cell::new(Size::default())),
            item: Size::default(),
            drawn: Rc::new(RefCell::new(HashMap::new())),
            drop: None,
            auto: AutoScroll::default(),
        };
        list.read_keys(cx);
        list
    }

    /// Which way the list runs: down, until told otherwise.
    pub fn axis(mut self, axis: ThumbnailAxis) -> Self {
        self.axis = axis;
        self
    }

    /// Whether the thumbnails can be moved, by a drag or from the keys:
    /// they can until told otherwise.
    pub fn reorderable(mut self, reorderable: bool) -> Self {
        self.reorderable = reorderable;
        self
    }

    /// What a screen reader calls the list: "Thumbnails" until told
    /// otherwise.
    pub fn accessibility_label(mut self, said: impl Into<SharedString>) -> Self {
        self.said = Some(said.into());
        self
    }

    /// The keys of the chosen ones, in the list's order, and of the current
    /// one.
    pub fn selection(&self) -> (&[u64], Option<u64>) {
        (&self.selected, self.active)
    }

    /// Chooses `keys`, and makes `active` the current one, scrolled into
    /// view. Nobody is told.
    pub fn set_selection(
        &mut self,
        keys: impl IntoIterator<Item = u64>,
        active: Option<u64>,
        cx: &mut Context<Self>,
    ) {
        let chosen: Vec<u64> = keys.into_iter().collect();
        self.selected = self
            .keys
            .iter()
            .filter(|key| chosen.contains(key))
            .copied()
            .collect();
        self.active = active.filter(|key| self.keys.contains(key));
        self.anchor = self.active;
        if let Some(active) = self.active {
            self.scroll_to(active, cx);
        }
        cx.notify();
    }

    /// Scrolls the thumbnail `key` into view.
    pub fn scroll_to(&mut self, key: u64, cx: &mut Context<Self>) {
        let Some(ix) = self.index(key) else {
            return;
        };
        match self.axis {
            ThumbnailAxis::Vertical => self.scroll.scroll_to_item(ix, ScrollStrategy::Nearest),
            ThumbnailAxis::Horizontal => {
                let item = self.item.width;
                let view = self.strip.bounds().size.width;
                let mut offset = self.strip.offset();
                let (start, end) = (item * ix as f32, item * (ix + 1) as f32);
                if start < -offset.x {
                    offset.x = -start;
                } else if end > -offset.x + view {
                    offset.x = view - end;
                }
                offset.x = offset.x.clamp(-self.strip.max_offset().x, px(0.));
                self.strip.set_offset(offset);
            }
        }
        cx.notify();
    }

    /// Reads the thumbnails afresh from the delegate, after they changed:
    /// the chosen ones that are gone are let go of, and the rest kept in
    /// their new order.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        self.read_keys(cx);
        cx.notify();
    }

    pub fn delegate(&self) -> &D {
        &self.delegate
    }

    pub fn delegate_mut(&mut self) -> &mut D {
        &mut self.delegate
    }

    fn read_keys(&mut self, cx: &App) {
        let count = self.delegate.count(cx);
        self.keys = (0..count).map(|ix| self.delegate.key(ix, cx)).collect();
        let keys = &self.keys;
        self.selected = keys
            .iter()
            .filter(|key| self.selected.contains(key))
            .copied()
            .collect();
        self.active = self.active.filter(|key| keys.contains(key));
        self.anchor = self.anchor.filter(|key| keys.contains(key));
        self.drawn.borrow_mut().retain(|key, _| keys.contains(key));
    }

    fn index(&self, key: u64) -> Option<usize> {
        self.keys.iter().position(|kept| *kept == key)
    }

    /// Tells of a change of the chosen ones or the current one.
    fn chose(&mut self, selected: Vec<u64>, active: Option<u64>, cx: &mut Context<Self>) {
        let selected: Vec<u64> = self
            .keys
            .iter()
            .filter(|key| selected.contains(key))
            .copied()
            .collect();
        if selected != self.selected || active != self.active {
            self.selected = selected;
            self.active = active;
            cx.emit(ThumbnailEvent::SelectionChanged);
        }
        if let Some(active) = active {
            self.scroll_to(active, cx);
        }
        cx.notify();
    }

    /// A click on the one at `ix`, with what was held.
    fn clicked(&mut self, ix: usize, modifiers: Modifiers, cx: &mut Context<Self>) {
        let Some(key) = self.keys.get(ix).copied() else {
            return;
        };
        if modifiers.shift {
            self.extend_to(ix, modifiers.secondary(cx), cx);
        } else if modifiers.secondary(cx) {
            let mut selected = self.selected.clone();
            if selected.contains(&key) {
                selected.retain(|kept| *kept != key);
            } else {
                selected.push(key);
            }
            self.anchor = Some(key);
            self.chose(selected, Some(key), cx);
        } else {
            self.anchor = Some(key);
            self.chose(vec![key], Some(key), cx);
        }
    }

    /// Chooses the run from the anchor to the one at `ix`, beside the
    /// chosen ones when `adding`.
    fn extend_to(&mut self, ix: usize, adding: bool, cx: &mut Context<Self>) {
        let from = self
            .anchor
            .and_then(|anchor| self.index(anchor))
            .unwrap_or(ix);
        let run = from.min(ix)..=from.max(ix);
        let mut selected = if adding {
            self.selected.clone()
        } else {
            Vec::new()
        };
        selected.extend(self.keys[run].iter().copied());
        if self.anchor.is_none() {
            self.anchor = self.keys.get(ix).copied();
        }
        let active = self.keys.get(ix).copied();
        self.chose(selected, active, cx);
    }

    /// How many fit in view at once.
    fn page(&self) -> usize {
        let extent = self.extent.get();
        let (view, along) = match self.axis {
            ThumbnailAxis::Vertical => (extent.height, self.item.height),
            ThumbnailAxis::Horizontal => (extent.width, self.item.width),
        };
        if along <= px(0.) {
            1
        } else {
            ((view / along).floor() as usize).max(1)
        }
    }

    /// How large a thumbnail's picture is, and how much room it takes with
    /// its number and the space round it, in a list drawn at `extent`.
    fn sizes(&self, extent: Size<Pixels>, rem: Pixels, cx: &App) -> (Size<Pixels>, Size<Pixels>) {
        let aspect = self.delegate.aspect_ratio(cx);
        let aspect = if aspect.is_finite() && aspect > 0. {
            aspect
        } else {
            16. / 9.
        };
        let (gap, number) = (THUMB_GAP.to_pixels(rem), THUMB_NUMBER.to_pixels(rem));
        match self.axis {
            ThumbnailAxis::Vertical => {
                let width = (extent.width - number - gap * 3.).max(rem * 2.);
                let thumb = size(width, width / aspect);
                (thumb, size(extent.width, thumb.height + gap * 2.))
            }
            ThumbnailAxis::Horizontal => {
                let height = (extent.height - rem * 1.25 - gap * 3.).max(rem * 2.);
                let thumb = size(height * aspect, height);
                (thumb, size(thumb.width + gap * 2., extent.height))
            }
        }
    }

    /// A key pressed with the focus on the list.
    fn keyed(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let modifiers = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        let rtl = LayoutDirection::global(cx).is_rtl();
        let len = self.keys.len();
        let at = self.active.and_then(|active| self.index(active));
        let secondary = modifiers.secondary(cx);
        let handled = match step_of(key, self.axis, rtl) {
            // Ctrl+Up and Ctrl+Down move the chosen ones a place; with
            // Shift, to the start or the end.
            Some(step) if secondary && !modifiers.alt => {
                self.move_chosen(step, modifiers.shift, cx);
                true
            }
            Some(step) if !modifiers.alt => {
                let page = self.page();
                if let Some(to) = stepped(len, at, step, page) {
                    if modifiers.shift {
                        self.extend_to(to, false, cx);
                    } else {
                        let key = self.keys[to];
                        self.anchor = Some(key);
                        self.chose(vec![key], Some(key), cx);
                    }
                }
                true
            }
            _ => match key {
                "a" if secondary && !modifiers.shift => {
                    let keys = self.keys.clone();
                    let active = self.active.or_else(|| keys.first().copied());
                    self.chose(keys, active, cx);
                    true
                }
                "enter" if !modifiers.modified() => {
                    cx.emit(ThumbnailEvent::Insert { after: self.active });
                    true
                }
                "delete" | "backspace" if !modifiers.modified() => {
                    if !self.selected.is_empty() {
                        cx.emit(ThumbnailEvent::Delete(self.selected.clone()));
                    }
                    true
                }
                "f10" if modifiers.shift && !secondary && !modifiers.alt => {
                    self.ask_for_menu(window, cx);
                    true
                }
                "menu" if !modifiers.modified() => {
                    self.ask_for_menu(window, cx);
                    true
                }
                _ => false,
            },
        };
        if handled {
            cx.stop_propagation();
        }
    }

    /// Ctrl+Up or Ctrl+Down (`step`): the chosen ones a place back or on,
    /// or with Shift (`far`) to the start or the end.
    fn move_chosen(&mut self, step: Step, far: bool, cx: &mut Context<Self>) {
        if !self.reorderable || self.selected.is_empty() {
            return;
        }
        let places: Vec<usize> = self
            .selected
            .iter()
            .filter_map(|key| self.index(*key))
            .collect();
        let (Some(&first), Some(&last)) = (places.iter().min(), places.iter().max()) else {
            return;
        };
        let back = matches!(step, Step::Back | Step::PageBack | Step::First);
        let at = match (back, far) {
            (true, true) => 0,
            (false, true) => self.keys.len(),
            (true, false) => first.saturating_sub(1),
            (false, false) => last + 2,
        };
        if let Some(before) = moved_before(&self.keys, &self.selected, at) {
            cx.emit(ThumbnailEvent::Reorder {
                keys: self.selected.clone(),
                before,
            });
        }
    }

    /// Shift+F10: the menu of the chosen ones, under the current one.
    fn ask_for_menu(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let keys = if self.selected.is_empty() {
            self.active.into_iter().collect()
        } else {
            self.selected.clone()
        };
        let position = self
            .active
            .and_then(|active| self.drawn.borrow().get(&active).copied())
            .map(|bounds| bounds.bottom_left())
            .unwrap_or_else(|| window.bounds().origin);
        cx.emit(ThumbnailEvent::ContextMenu { keys, position });
    }

    /// Where a drag over the one at `ix` lands, from the pointer at `at`
    /// over its `bounds`.
    fn dragged_over(
        &mut self,
        ix: usize,
        at: Point<Pixels>,
        bounds: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let rtl = LayoutDirection::global(cx).is_rtl();
        let after = match self.axis {
            ThumbnailAxis::Vertical => at.y > bounds.center().y,
            ThumbnailAxis::Horizontal => (at.x > bounds.center().x) != rtl,
        };
        if self.drop != Some((ix, after)) {
            self.drop = Some((ix, after));
            cx.notify();
        }
    }

    /// A drop of `drag` at `at` (from 0 to the count).
    fn dropped(&mut self, drag: &ThumbDrag, at: usize, cx: &mut Context<Self>) {
        self.drop = None;
        self.auto.stop();
        if drag.list != cx.entity_id() {
            return;
        }
        if let Some(before) = moved_before(&self.keys, &drag.keys, at) {
            let keys: Vec<u64> = self
                .keys
                .iter()
                .filter(|key| drag.keys.contains(key))
                .copied()
                .collect();
            // What was dragged stays chosen, wherever it goes.
            let active = self
                .active
                .filter(|key| keys.contains(key))
                .or(keys.first().copied());
            self.chose(keys.clone(), active, cx);
            cx.emit(ThumbnailEvent::Reorder { keys, before });
        }
        cx.notify();
    }

    /// The pointer of a drag is at `at` over the list in `bounds`: near an
    /// end, the list scrolls on its own.
    fn drag_near_ends(
        &mut self,
        at: Point<Pixels>,
        bounds: Bounds<Pixels>,
        cx: &mut Context<Self>,
    ) {
        let delta = match self.axis {
            ThumbnailAxis::Vertical => AutoScroll::compute_delta(at.y, bounds),
            // Across: the same reckoning with the axes swapped.
            ThumbnailAxis::Horizontal => AutoScroll::compute_delta(
                at.x,
                Bounds::new(
                    point(bounds.origin.y, bounds.origin.x),
                    size(bounds.size.height, bounds.size.width),
                ),
            ),
        };
        let axis = self.axis;
        self.auto.set(delta, cx, move |delta, this: &mut Self, cx| {
            if !cx.has_active_drag() {
                this.auto.stop();
                return;
            }
            match axis {
                ThumbnailAxis::Vertical => {
                    let mut offset = this.scroll.offset();
                    let most = this.scroll.max_offset().y;
                    offset.y = (offset.y - delta).clamp(-most, px(0.));
                    this.scroll.set_offset(offset);
                }
                ThumbnailAxis::Horizontal => {
                    let mut offset = this.strip.offset();
                    let most = this.strip.max_offset().x;
                    offset.x = (offset.x - delta).clamp(-most, px(0.));
                    this.strip.set_offset(offset);
                }
            }
            cx.notify();
        });
    }

    /// The thumbnail at `ix`, its picture `thumb` large.
    fn render_item(
        &mut self,
        ix: usize,
        thumb: Size<Pixels>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let key = self.keys[ix];
        let count = self.keys.len();
        let chosen = self.selected.contains(&key);
        let current = self.active == Some(key);
        let label = self.delegate.label(ix, cx);
        let number = self.delegate.number(ix, cx);
        let dimmed = self.delegate.dimmed(ix, cx);
        let picture = self.delegate.render(ix, thumb, window, cx);
        let theme = cx.theme();
        let (primary, border, muted_fg) = (theme.primary, theme.border, theme.muted_foreground);
        let marks = Marks::new(cx);
        let (radius, ring_radius) = (radius_sm(cx), radius_md(cx));
        let focused = self.focus.is_focused(window);
        let keyboard = focused && window.last_input_was_keyboard();
        // The ring shows where the keys act: on the current thumbnail, or
        // the first while there is none, which an arrow key makes current.
        let ringed = keyboard && (current || (self.active.is_none() && ix == 0));
        let frame = frame_of(chosen, focused, ringed, marks, theme.ring);
        let idle = if focused { MARK } else { MARK_IDLE };
        let vertical = self.axis == ThumbnailAxis::Vertical;
        let line = match self.drop {
            Some((over, after)) if over == ix && cx.has_active_drag() => Some(after),
            _ => None,
        };
        let entity = cx.entity();
        let drawn = self.drawn.clone();
        let drag = ThumbDrag {
            list: cx.entity_id(),
            keys: if chosen {
                self.selected.clone()
            } else {
                vec![key]
            },
            said: if chosen && self.selected.len() > 1 {
                ui_text!("thumbnails.dragged", count = self.selected.len())
            } else {
                label.clone()
            },
        };
        let (on_click, on_menu, over, on_drop) =
            (entity.clone(), entity.clone(), entity.clone(), entity);
        let gap = THUMB_GAP;

        div()
            .id(("thumbnail", key))
            .test_support()
            .role(Role::ListBoxOption)
            .aria_label(label)
            .aria_selected(chosen)
            .aria_position_in_set(ix + 1)
            .aria_size_of_set(count)
            .when(current, |this| this.aria_active_descendant())
            .relative()
            .flex()
            .when(vertical, |this| this.flex_row().items_start())
            .when(!vertical, |this| this.flex_col().items_center())
            .p(gap)
            .gap(gap)
            .rounded(ring_radius)
            .group("thumbnail")
            .cursor_pointer()
            .on_prepaint(move |bounds, _, _| {
                drawn.borrow_mut().insert(key, bounds);
            })
            .child(
                div()
                    .when(vertical, |this| this.w(THUMB_NUMBER).flex().justify_end())
                    .pt(rems(0.125))
                    .text_size(CAPTION)
                    .text_color(muted_fg)
                    .when(dimmed, |this| this.line_through())
                    .children(number),
            )
            .child(
                div()
                    .relative()
                    .flex_shrink_0()
                    .w(thumb.width)
                    .h(thumb.height)
                    .child(
                        div()
                            .size_full()
                            .rounded(radius)
                            .overflow_hidden()
                            .border_1()
                            .border_color(border)
                            .when(dimmed, |this| this.opacity(0.5))
                            .child(picture),
                    )
                    // The frame round a chosen one, the one the keys act on
                    // or one under the pointer, out from the picture with the
                    // pane between: it takes no room, so choosing moves
                    // nothing.
                    .child(
                        div()
                            .when(ringed && cfg!(test), |this| {
                                this.debug_selector(|| "neo-focus-ring".into())
                            })
                            .absolute()
                            .top(-(MARK + MARK_GAP))
                            .left(-(MARK + MARK_GAP))
                            .right(-(MARK + MARK_GAP))
                            .bottom(-(MARK + MARK_GAP))
                            .rounded(radius + MARK + MARK_GAP)
                            .map(|this| match frame {
                                Some((width, colour)) => this.border(width).border_color(colour),
                                None => this
                                    .border(idle)
                                    .border_color(gpui_kit::transparent_black())
                                    .group_hover("thumbnail", move |style| {
                                        style.border_color(marks.hover)
                                    }),
                            }),
                    ),
            )
            .on_click(move |event, window, cx| {
                let modifiers = event.modifiers();
                let twice = event.click_count() >= 2;
                on_click.update(cx, |this, cx| {
                    window.focus(&this.focus, cx);
                    if twice {
                        cx.emit(ThumbnailEvent::Activated(key));
                    } else {
                        this.clicked(ix, modifiers, cx);
                    }
                });
            })
            .on_mouse_down(MouseButton::Right, move |event, window, cx| {
                let position = event.position;
                on_menu.update(cx, |this, cx| {
                    window.focus(&this.focus, cx);
                    if !this.selected.contains(&key) {
                        this.anchor = Some(key);
                        this.chose(vec![key], Some(key), cx);
                    }
                    cx.emit(ThumbnailEvent::ContextMenu {
                        keys: this.selected.clone(),
                        position,
                    });
                });
            })
            .when(self.reorderable, |this| {
                this.on_drag(drag, |drag, _, _, cx| {
                    let said = drag.said.clone();
                    cx.new(|_| DragGhost { said })
                })
                .on_drag_move::<ThumbDrag>(move |event, _, cx| {
                    if event.bounds.contains(&event.event.position) {
                        let (at, bounds) = (event.event.position, event.bounds);
                        over.update(cx, |this, cx| this.dragged_over(ix, at, bounds, cx));
                    }
                })
                .on_drop::<ThumbDrag>(move |drag, _, cx| {
                    on_drop.update(cx, |this, cx| {
                        let after = this.drop.is_some_and(|(over, after)| over == ix && after);
                        this.dropped(drag, ix + usize::from(after), cx);
                    });
                })
            })
            // Where what is dragged would land: a line before or after.
            .children(line.map(|after| {
                let line = div().absolute().bg(primary);
                match (vertical, after) {
                    (true, false) => line.top_0().left_0().right_0().h(px(2.)),
                    (true, true) => line.bottom_0().left_0().right_0().h(px(2.)),
                    (false, false) => line.top_0().bottom_0().left_0().w(px(2.)),
                    (false, true) => line.top_0().bottom_0().right_0().w(px(2.)),
                }
            }))
            .into_any_element()
    }

    /// The range of thumbnails in view along a strip, a few beyond each end.
    fn strip_range(&self, len: usize) -> Range<usize> {
        let along = self.item.width;
        if along <= px(0.) {
            return 0..len.min(1);
        }
        let start = -self.strip.offset().x;
        let view = self.extent.get().width;
        let first = (start / along).floor().max(0.) as usize;
        let last = ((start + view) / along).ceil().max(0.) as usize;
        first.saturating_sub(1)..(last + 1).min(len)
    }
}

impl<D: ThumbnailDelegate> Render for ThumbnailList<D> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // The delegate's count changed without a refresh: read it again.
        if self.delegate.count(cx) != self.keys.len() {
            self.read_keys(cx);
        }
        let rem = window.rem_size();
        let extent = self.extent.get();
        let extent = if extent.width <= px(0.) || extent.height <= px(0.) {
            size(rem * 12., rem * 30.)
        } else {
            extent
        };
        let (thumb, item) = self.sizes(extent, rem, cx);
        self.item = item;
        let len = self.keys.len();
        let measured = self.extent.clone();
        let (end_drop, near_ends) = (cx.entity(), cx.entity());
        let said = self
            .said
            .clone()
            .unwrap_or_else(|| ui_text!("thumbnails.list"));

        let body = match self.axis {
            ThumbnailAxis::Vertical => uniform_list(
                "thumbnail-items",
                len,
                cx.processor(move |this, range: Range<usize>, window, cx| {
                    range
                        .map(|ix| this.render_item(ix, thumb, window, cx))
                        .collect::<Vec<_>>()
                }),
            )
            .size_full()
            .smooth_scrollbar("thumbnail-scroll", &self.scroll)
            .into_any_element(),
            ThumbnailAxis::Horizontal => {
                let range = self.strip_range(len);
                let items: Vec<AnyElement> = range
                    .map(|ix| {
                        let left = item.width * ix as f32;
                        div()
                            .absolute()
                            .top_0()
                            .left(left)
                            .child(self.render_item(ix, thumb, window, cx))
                            .into_any_element()
                    })
                    .collect();
                div()
                    .relative()
                    .size_full()
                    .child(
                        div()
                            .id("thumbnail-strip")
                            .size_full()
                            .overflow_x_scroll()
                            .track_scroll(&self.strip)
                            .child(
                                div()
                                    .relative()
                                    .h_full()
                                    .w(item.width * len as f32)
                                    .children(items),
                            ),
                    )
                    .child(ScrollableMask::vertical_wheel(&self.strip))
                    .into_any_element()
            }
        };

        let multiselectable = |builder: &mut A11ySubtreeBuilder| {
            builder.parent_node().set_multiselectable();
        };
        div()
            .id("thumbnails")
            .test_support()
            .role(Role::ListBox)
            .aria_label(said)
            .a11y_synthetic_children(multiselectable)
            .track_focus(&self.focus)
            .key_context("ThumbnailList")
            .on_key_down(cx.listener(Self::keyed))
            .size_full()
            .min_h_0()
            .min_w_0()
            .rounded(radius_md(cx))
            .text_size(BODY)
            .on_prepaint(move |bounds, _, _| measured.set(bounds.size))
            .on_drag_move::<ThumbDrag>(move |event, _, cx| {
                let (at, bounds) = (event.event.position, event.bounds);
                near_ends.update(cx, |this, cx| this.drag_near_ends(at, bounds, cx));
            })
            // Past the last one: to the end.
            .on_drop::<ThumbDrag>(move |drag, _, cx| {
                end_drop.update(cx, |this, cx| {
                    if this.drop.is_none() {
                        let len = this.keys.len();
                        this.dropped(drag, len, cx);
                    }
                    this.drop = None;
                    this.auto.stop();
                });
            })
            .child(body)
    }
}

#[cfg(test)]
mod tests {
    use super::{Step, ThumbnailAxis, moved_before, step_of, stepped};

    #[::core::prelude::v1::test]
    fn a_move_says_which_to_go_before_and_leaves_alone_what_stays() {
        let keys = [1, 2, 3, 4, 5];
        // One to before another, or to the end.
        assert_eq!(moved_before(&keys, &[1], 3), Some(Some(4)));
        assert_eq!(moved_before(&keys, &[1], 5), Some(None));
        assert_eq!(moved_before(&keys, &[5], 0), Some(Some(1)));
        // Onto itself or next to itself: no move.
        assert_eq!(moved_before(&keys, &[2], 1), None);
        assert_eq!(moved_before(&keys, &[2], 2), None);
        assert_eq!(moved_before(&keys, &[5], 5), None);
        // Several, wherever they were, keep their order and go together.
        assert_eq!(
            moved_before(&keys, &[4, 1], 3),
            Some(Some(5)),
            "1 and 4 before 5"
        );
        assert_eq!(moved_before(&keys, &[2, 3], 5), Some(None));
        // A place among those moved is the next one not moved.
        assert_eq!(
            moved_before(&keys, &[2, 3], 2),
            None,
            "they are there already"
        );
        assert_eq!(moved_before(&keys, &[2, 4], 3), Some(Some(5)));
        // Nothing to move.
        assert_eq!(moved_before(&keys, &[], 0), None);
        assert_eq!(moved_before(&keys, &[9], 0), None);
    }

    #[::core::prelude::v1::test]
    fn the_keys_step_along_and_stop_at_the_ends() {
        assert_eq!(stepped(10, Some(3), Step::On, 4), Some(4));
        assert_eq!(stepped(10, Some(0), Step::Back, 4), Some(0));
        assert_eq!(stepped(10, Some(9), Step::On, 4), Some(9));
        assert_eq!(stepped(10, Some(3), Step::PageOn, 4), Some(7));
        assert_eq!(stepped(10, Some(8), Step::PageOn, 4), Some(9));
        assert_eq!(stepped(10, Some(3), Step::PageBack, 4), Some(0));
        assert_eq!(stepped(10, Some(5), Step::First, 4), Some(0));
        assert_eq!(stepped(10, Some(5), Step::Last, 4), Some(9));
        assert_eq!(stepped(10, None, Step::On, 4), Some(0), "into the list");
        assert_eq!(stepped(10, None, Step::Back, 4), Some(9));
        assert_eq!(stepped(0, None, Step::On, 4), None);
        assert_eq!(
            step_of("down", ThumbnailAxis::Vertical, false),
            Some(Step::On)
        );
        assert_eq!(step_of("left", ThumbnailAxis::Vertical, false), None);
        assert_eq!(
            step_of("right", ThumbnailAxis::Horizontal, false),
            Some(Step::On)
        );
        assert_eq!(
            step_of("right", ThumbnailAxis::Horizontal, true),
            Some(Step::Back)
        );
        assert_eq!(
            step_of("end", ThumbnailAxis::Horizontal, false),
            Some(Step::Last)
        );
    }
}

// Kept apart from `tests`, which may glob-import GPUI's `test` attribute.
#[cfg(test)]
mod window_tests {
    use std::cell::Cell;
    use std::rc::Rc;

    use gpui_kit::test::{TestQueryExt, TestWindowExt};
    use gpui_kit::{
        AnyElement, AnyWindowHandle, App, AppContext, Bounds, Context, ElementId, Entity,
        IntoElement, Modifiers, ParentElement, Pixels, Render, Role, SharedString, Size, Styled,
        Subscription, TestAppContext, Window, WindowBounds, WindowOptions, div, point, px, size,
    };
    use neo_look::{Look, Motion};

    use super::{ThumbnailAxis, ThumbnailDelegate, ThumbnailEvent, ThumbnailList};

    /// A presentation's slides: their keys in order, and which are hidden.
    struct Slides {
        keys: Vec<u64>,
        hidden: Vec<u64>,
        drawn: Rc<Cell<usize>>,
    }

    impl ThumbnailDelegate for Slides {
        fn count(&self, _: &App) -> usize {
            self.keys.len()
        }

        fn key(&self, ix: usize, _: &App) -> u64 {
            self.keys[ix]
        }

        fn aspect_ratio(&self, _: &App) -> f32 {
            16. / 9.
        }

        fn render(&self, ix: usize, _: Size<Pixels>, _: &mut Window, _: &mut App) -> AnyElement {
            self.drawn.set(self.drawn.get() + 1);
            div()
                .size_full()
                .child(format!("{}", self.keys[ix]))
                .into_any_element()
        }

        fn label(&self, ix: usize, _: &App) -> SharedString {
            format!("幻灯片 {}", ix + 1).into()
        }

        fn dimmed(&self, ix: usize, _: &App) -> bool {
            self.hidden.contains(&self.keys[ix])
        }
    }

    /// The pane, and what it told.
    struct Harness {
        axis: ThumbnailAxis,
        list: Entity<ThumbnailList<Slides>>,
        heard: Vec<ThumbnailEvent>,
        _subscription: Subscription,
    }

    impl Render for Harness {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            match self.axis {
                ThumbnailAxis::Vertical => div().w(px(220.)).h(px(600.)),
                ThumbnailAxis::Horizontal => div().w(px(380.)).h(px(110.)),
            }
            .child(self.list.clone())
        }
    }

    async fn open(
        count: u64,
        cx: &mut TestAppContext,
    ) -> (AnyWindowHandle, Entity<Harness>, Rc<Cell<usize>>) {
        open_along(count, ThumbnailAxis::Vertical, cx).await
    }

    async fn open_along(
        count: u64,
        axis: ThumbnailAxis,
        cx: &mut TestAppContext,
    ) -> (AnyWindowHandle, Entity<Harness>, Rc<Cell<usize>>) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default().with_motion(Motion::Off), cx);
        });
        let drawn = Rc::new(Cell::new(0));
        let made = Rc::new(std::cell::RefCell::new(None));
        let (keep, counted) = (made.clone(), drawn.clone());
        let (window, _) = cx
            .update(|cx| {
                gpui_kit::open_window(
                    WindowOptions {
                        window_bounds: Some(WindowBounds::Windowed(Bounds::new(
                            Default::default(),
                            size(px(400.), px(640.)),
                        ))),
                        ..Default::default()
                    },
                    cx,
                    move |window, cx| {
                        let slides = Slides {
                            keys: (1..=count).collect(),
                            hidden: vec![3],
                            drawn: counted,
                        };
                        let list = cx.new(|cx| ThumbnailList::new(slides, window, cx).axis(axis));
                        let harness = cx.new(|cx| Harness {
                            axis,
                            list: list.clone(),
                            heard: Vec::new(),
                            _subscription: cx.subscribe(
                                &list,
                                |this: &mut Harness, list, event: &ThumbnailEvent, cx| {
                                    this.heard.push(event.clone());
                                    // The owner moves the slides as asked.
                                    if let ThumbnailEvent::Reorder { keys, before } = event {
                                        let (keys, before) = (keys.clone(), *before);
                                        list.update(cx, |list, cx| {
                                            let slides = &mut list.delegate_mut().keys;
                                            slides.retain(|key| !keys.contains(key));
                                            let to = before
                                                .and_then(|before| {
                                                    slides.iter().position(|key| *key == before)
                                                })
                                                .unwrap_or(slides.len());
                                            slides.splice(to..to, keys);
                                            list.refresh(cx);
                                        });
                                    }
                                    cx.notify();
                                },
                            ),
                        });
                        *keep.borrow_mut() = Some(harness.clone());
                        harness
                    },
                )
            })
            .await
            .expect("open test window");
        let harness = made.borrow_mut().take().expect("the harness is made");
        cx.update_window(window, |_, window, _| window.activate_window())
            .expect("window is open");
        settle(window, cx);
        (window, harness, drawn)
    }

    fn settle(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..4 {
            cx.update_window(window, |_, window, cx| window.render_frame(cx))
                .expect("window is open");
            cx.run_until_parked();
        }
    }

    fn with_window<R>(
        window: AnyWindowHandle,
        cx: &mut TestAppContext,
        f: impl FnOnce(&mut Window, &mut App) -> R,
    ) -> R {
        cx.update_window(window, |_, window, cx| f(window, cx))
            .expect("window is open")
    }

    fn press(keys: &str, window: AnyWindowHandle, cx: &mut TestAppContext) {
        for key in keys.split_whitespace() {
            with_window(window, cx, |window, cx| window.press(key, cx));
            settle(window, cx);
        }
    }

    fn thumb(key: u64) -> ElementId {
        ("thumbnail", key).into()
    }

    fn click(key: u64, modifiers: Modifiers, window: AnyWindowHandle, cx: &mut TestAppContext) {
        with_window(window, cx, |window, cx| {
            window.click_with_modifiers(thumb(key), modifiers, cx)
        });
        settle(window, cx);
    }

    fn selection(harness: &Entity<Harness>, cx: &mut TestAppContext) -> (Vec<u64>, Option<u64>) {
        cx.update(|cx| {
            let list = harness.read(cx).list.read(cx);
            let (keys, active) = list.selection();
            (keys.to_vec(), active)
        })
    }

    fn heard(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<ThumbnailEvent> {
        cx.update(|cx| {
            harness.update(cx, |this, _| {
                std::mem::take(&mut this.heard)
                    .into_iter()
                    .filter(|event| *event != ThumbnailEvent::SelectionChanged)
                    .collect()
            })
        })
    }

    fn order(harness: &Entity<Harness>, cx: &mut TestAppContext) -> Vec<u64> {
        cx.update(|cx| harness.read(cx).list.read(cx).delegate().keys.clone())
    }

    /// Gives the list the focus, as Tab does.
    fn focus_list(window: AnyWindowHandle, cx: &mut TestAppContext) {
        for _ in 0..6 {
            let there = with_window(window, cx, |window, cx| {
                window.render_frame(cx);
                if window.find("thumbnails").focused() == Some(true) {
                    return true;
                }
                window.focus_next(cx);
                false
            });
            if there {
                return;
            }
        }
        panic!("Tab never reached the list");
    }

    /// The platform's secondary key, Ctrl or Cmd, as `Modifiers::secondary` reads it.
    fn secondary() -> Modifiers {
        Modifiers {
            control: !cfg!(target_os = "macos"),
            platform: cfg!(target_os = "macos"),
            ..Default::default()
        }
    }

    fn shift() -> Modifiers {
        Modifiers {
            shift: true,
            ..Default::default()
        }
    }

    #[gpui_kit::test]
    async fn the_list_is_a_list_box_of_named_options_in_their_places(cx: &mut TestAppContext) {
        let _locale = crate::test_locale("zh-CN");
        let (window, harness, _) = open(5, cx).await;
        cx.update(|cx| {
            harness.update(cx, |this, cx| {
                this.list
                    .update(cx, |list, cx| list.set_selection([2], Some(2), cx))
            })
        });
        settle(window, cx);
        with_window(window, cx, |window, _| {
            let list = window.find("thumbnails");
            assert_eq!(list.role(), Some(Role::ListBox));
            assert_eq!(list.label(), Some("缩略图"));
            let options = window.find_all_by_role(Role::ListBoxOption);
            assert_eq!(options.len(), 5);
            assert_eq!(options[0].label(), Some("幻灯片 1"));
            assert_eq!(options[1].selected(), Some(true));
            assert_eq!(options[0].selected(), Some(false));
        });
        assert!(heard(&harness, cx).is_empty(), "set_selection tells nobody");
    }

    #[gpui_kit::test]
    async fn the_keys_move_choose_and_ask(cx: &mut TestAppContext) {
        let (window, harness, _) = open(8, cx).await;
        focus_list(window, cx);
        press("down", window, cx);
        assert_eq!(selection(&harness, cx), (vec![1], Some(1)), "into the list");
        press("down down", window, cx);
        assert_eq!(selection(&harness, cx), (vec![3], Some(3)));
        press("shift-down shift-down", window, cx);
        assert_eq!(selection(&harness, cx), (vec![3, 4, 5], Some(5)));
        press("shift-up", window, cx);
        assert_eq!(selection(&harness, cx), (vec![3, 4], Some(4)));
        press("end", window, cx);
        assert_eq!(selection(&harness, cx), (vec![8], Some(8)));
        press("home", window, cx);
        assert_eq!(selection(&harness, cx), (vec![1], Some(1)));
        press("secondary-a", window, cx);
        assert_eq!(selection(&harness, cx).0.len(), 8);
        press("home enter", window, cx);
        assert_eq!(
            heard(&harness, cx),
            [ThumbnailEvent::Insert { after: Some(1) }]
        );
        press("shift-down delete", window, cx);
        assert_eq!(heard(&harness, cx), [ThumbnailEvent::Delete(vec![1, 2])]);
        press("backspace", window, cx);
        assert_eq!(heard(&harness, cx), [ThumbnailEvent::Delete(vec![1, 2])]);
        press("shift-f10", window, cx);
        let asked = heard(&harness, cx);
        assert!(
            matches!(&asked[..], [ThumbnailEvent::ContextMenu { keys, .. }] if *keys == [1, 2]),
            "{asked:?}"
        );
    }

    #[gpui_kit::test]
    async fn ctrl_arrows_move_the_chosen_ones_and_they_stay_chosen(cx: &mut TestAppContext) {
        let (window, harness, _) = open(5, cx).await;
        focus_list(window, cx);
        press("down down", window, cx);
        press("secondary-down", window, cx);
        assert_eq!(
            heard(&harness, cx),
            [ThumbnailEvent::Reorder {
                keys: vec![2],
                before: Some(4)
            }]
        );
        assert_eq!(order(&harness, cx), [1, 3, 2, 4, 5]);
        assert_eq!(
            selection(&harness, cx),
            (vec![2], Some(2)),
            "by key, where it went"
        );
        press("secondary-shift-up", window, cx);
        assert_eq!(order(&harness, cx), [2, 1, 3, 4, 5]);
        press("secondary-up", window, cx);
        assert!(heard(&harness, cx).len() == 1, "at the start: nothing more");
        press("secondary-shift-down", window, cx);
        assert_eq!(order(&harness, cx), [1, 3, 4, 5, 2]);
        with_window(window, cx, |window, _| {
            let options = window.find_all_by_role(Role::ListBoxOption);
            assert_eq!(options[4].selected(), Some(true));
            assert_eq!(options[4].label(), Some("幻灯片 5"));
        });
    }

    #[gpui_kit::test]
    async fn clicks_choose_one_add_one_or_a_run_and_twice_opens(cx: &mut TestAppContext) {
        let (window, harness, _) = open(6, cx).await;
        click(2, Modifiers::default(), window, cx);
        assert_eq!(selection(&harness, cx), (vec![2], Some(2)));
        click(4, secondary(), window, cx);
        assert_eq!(selection(&harness, cx), (vec![2, 4], Some(4)));
        click(2, secondary(), window, cx);
        assert_eq!(selection(&harness, cx), (vec![4], Some(2)), "taken away");
        click(1, Modifiers::default(), window, cx);
        click(3, shift(), window, cx);
        assert_eq!(selection(&harness, cx), (vec![1, 2, 3], Some(3)));
        heard(&harness, cx);
        with_window(window, cx, |window, cx| window.double_click(thumb(5), cx));
        settle(window, cx);
        assert!(heard(&harness, cx).contains(&ThumbnailEvent::Activated(5)));
        with_window(window, cx, |window, cx| window.right_click(thumb(4), cx));
        settle(window, cx);
        let asked = heard(&harness, cx);
        assert!(
            matches!(&asked[..], [ThumbnailEvent::ContextMenu { keys, .. }] if *keys == [4]),
            "a right click chooses what it is on: {asked:?}"
        );
    }

    #[gpui_kit::test]
    async fn a_drag_moves_one_or_all_that_are_chosen(cx: &mut TestAppContext) {
        let (window, harness, _) = open(6, cx).await;
        with_window(window, cx, |window, cx| {
            window.drag_to(thumb(1), thumb(4), cx)
        });
        settle(window, cx);
        assert_eq!(order(&harness, cx), [2, 3, 1, 4, 5, 6]);
        assert_eq!(selection(&harness, cx), (vec![1], Some(1)));
        // Two chosen, dragged by one of them onto the far half of 5.
        click(2, Modifiers::default(), window, cx);
        click(3, shift(), window, cx);
        let (from, to) = with_window(window, cx, |window, _| {
            (
                window.find(thumb(3)).bounds(),
                window.find(thumb(5)).bounds(),
            )
        });
        with_window(window, cx, |window, cx| {
            window.drag(
                from.center(),
                point(to.center().x, to.bottom() - px(4.)),
                cx,
            )
        });
        settle(window, cx);
        assert_eq!(order(&harness, cx), [1, 4, 5, 2, 3, 6]);
        assert_eq!(selection(&harness, cx).0, [2, 3], "still chosen");
        // Onto itself: nothing.
        heard(&harness, cx);
        with_window(window, cx, |window, cx| {
            window.drag_to(thumb(4), thumb(4), cx)
        });
        settle(window, cx);
        assert!(
            !heard(&harness, cx)
                .iter()
                .any(|event| matches!(event, ThumbnailEvent::Reorder { .. }))
        );
    }

    #[gpui_kit::test]
    async fn a_thousand_draws_only_those_in_view(cx: &mut TestAppContext) {
        let (window, harness, drawn) = open(1000, cx).await;
        drawn.set(0);
        with_window(window, cx, |window, cx| window.render_frame(cx));
        let one_frame = drawn.get();
        assert!(
            one_frame > 0 && one_frame <= 12,
            "{one_frame} drawn in a frame"
        );
        cx.update(|cx| {
            harness.update(cx, |this, cx| {
                this.list
                    .update(cx, |list, cx| list.set_selection([900], Some(900), cx))
            })
        });
        settle(window, cx);
        with_window(window, cx, |window, _| {
            let options = window.find_all_by_role(Role::ListBoxOption);
            assert!(options.len() <= 12, "{} options drawn", options.len());
            assert!(window.find(thumb(900)).visible(), "scrolled to it");
            assert_eq!(window.find(thumb(900)).label(), Some("幻灯片 900"));
            assert!(window.try_find(thumb(1)).is_none());
        });
    }

    #[gpui_kit::test]
    async fn a_strip_runs_across_and_draws_only_those_in_view(cx: &mut TestAppContext) {
        let (window, harness, drawn) = open_along(50, ThumbnailAxis::Horizontal, cx).await;
        drawn.set(0);
        with_window(window, cx, |window, cx| window.render_frame(cx));
        let one_frame = drawn.get();
        assert!(
            one_frame > 0 && one_frame <= 8,
            "{one_frame} drawn in a frame"
        );
        focus_list(window, cx);
        press("right right", window, cx);
        assert_eq!(selection(&harness, cx), (vec![2], Some(2)));
        press("down", window, cx);
        assert_eq!(
            selection(&harness, cx),
            (vec![2], Some(2)),
            "Down is not along a strip"
        );
        press("end", window, cx);
        assert_eq!(selection(&harness, cx), (vec![50], Some(50)));
        with_window(window, cx, |window, _| {
            let last = window.find(thumb(50)).bounds();
            let strip = window.find("thumbnails").bounds();
            assert!(
                last.right() <= strip.right() + px(1.),
                "the last is scrolled into view"
            );
            assert!(window.try_find(thumb(1)).is_none());
        });
    }
    /// Where the focus ring was drawn in the last frame, if anywhere.
    fn ring(window: AnyWindowHandle, cx: &mut TestAppContext) -> Option<Bounds<Pixels>> {
        gpui_kit::VisualTestContext::from_window(window, cx).debug_bounds("neo-focus-ring")
    }

    /// The keyboard's focus is the one frame round the picture of the
    /// thumbnail the keys act on (the first while none is current, then the
    /// one an arrow key makes current), out from the picture where the chosen
    /// frame is, and nothing round the whole of it, number and all. A click
    /// shows none.
    #[gpui_kit::test]
    async fn the_keyboards_focus_is_the_one_frame_round_the_picture(cx: &mut TestAppContext) {
        let (window, _, _) = open(5, cx).await;
        assert_eq!(ring(window, cx), None, "nothing has the focus");
        for _ in 0..6 {
            if with_window(window, cx, |window, _| {
                window.find("thumbnails").focused() == Some(true)
            }) {
                break;
            }
            press("tab", window, cx);
        }
        let near = |a: Pixels, b: Pixels| (a - b).abs() < px(0.5);
        for (keys, key) in [("", 1), ("down", 1), ("down", 2)] {
            press(keys, window, cx);
            let (whole, gap) = with_window(window, cx, |window, _| {
                let gap = neo_look::THUMB_GAP.to_pixels(window.rem_size());
                (window.find(thumb(key)).bounds(), gap)
            });
            let drawn = ring(window, cx).unwrap_or_else(|| panic!("{key} wears no ring"));
            // The frame stands MARK and MARK_GAP out from the picture, which
            // sits `gap` in from the thumbnail's edges, its number beside it.
            let out = super::MARK + super::MARK_GAP;
            assert!(
                near(drawn.top(), whole.top() + gap - out)
                    && near(drawn.right(), whole.right() - gap + out)
                    && near(drawn.bottom(), whole.bottom() - gap + out)
                    && drawn.left() > whole.left() + gap,
                "the ring {drawn:?} is the frame round {key}'s picture in {whole:?}"
            );
        }
        click(4, Modifiers::default(), window, cx);
        assert_eq!(ring(window, cx), None, "a click wears no ring");
    }

    /// One line marks a thumbnail, never two: chosen, the frame is thick
    /// while the list has the focus and thin while it has not, and it is the
    /// keyboard's focus too; the one the keys act on without being chosen
    /// wears the same frame in the focus line's colour.
    #[gpui_kit::test]
    fn a_thumbnail_wears_one_frame_thick_with_the_focus_and_thin_without(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            neo_look::choose(Look::default(), cx);
            let marks = super::Marks::new(cx);
            let ring = gpui_kit::component::ActiveTheme::theme(cx).ring;
            let frame =
                |chosen, focused, ringed| super::frame_of(chosen, focused, ringed, marks, ring);
            let thick = Some((super::MARK, marks.chosen));
            assert_eq!(frame(true, true, true), thick, "chosen with the keys on it");
            assert_eq!(
                frame(true, true, false),
                thick,
                "chosen, focused by a click"
            );
            assert_eq!(
                frame(true, false, false),
                Some((super::MARK_IDLE, marks.chosen))
            );
            assert!(super::MARK_IDLE < super::MARK);
            assert_eq!(frame(false, true, true), Some((super::MARK, ring)));
            assert_eq!(frame(false, true, false), None);
            assert_eq!(frame(false, false, false), None);
        });
    }
}

// The marks' colours in every look, kept apart from `tests` as the window's
// tests are.
#[cfg(test)]
mod mark_tests {
    use gpui_kit::{Hsla, TestAppContext, rgb};
    use neo_look::{Accent, Look, Mode, Tone};

    use super::{Marks, panes};
    use crate::contrast::{MARK_CONTRAST, contrast};

    /// The stronger edge a chosen thumbnail shows against its own picture:
    /// the frame, or the strip of pane between the frame and the picture.
    fn against_slide(marks: Marks, pane: Hsla, slide: Hsla) -> f32 {
        contrast(marks.chosen, slide).max(contrast(pane, slide))
    }

    #[gpui_kit::test]
    fn the_chosen_frame_shows_on_the_pane_and_on_white_and_dark_slides_in_every_look(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let (white, black): (Hsla, Hsla) = (rgb(0xffffff).into(), rgb(0x000000).into());
            let mut least = (f32::MAX, String::new());
            for &mode in Mode::ALL {
                for &accent in Accent::ALL {
                    for &tone in Tone::ALL {
                        let look = Look::default()
                            .with_mode(mode)
                            .with_accent(accent)
                            .with_tone(tone);
                        neo_look::choose(look, cx);
                        let marks = Marks::new(cx);
                        let theme = gpui_kit::component::ActiveTheme::theme(cx);
                        let dark_slide = theme.background;
                        for (place, pane) in
                            ["ground", "sidebar", "card"].into_iter().zip(panes(cx))
                        {
                            let what = format!("{mode:?} {accent:?} {tone:?} on the {place}");
                            let frame = contrast(marks.chosen, pane);
                            assert!(frame >= MARK_CONTRAST, "frame {frame:.2}:1, {what}");
                            // The focus ring is the theme's, drawn by
                            // `focus_ring`.
                            let focus = contrast(theme.ring, pane);
                            assert!(focus >= MARK_CONTRAST, "focus {focus:.2}:1, {what}");
                            for (paper, slide) in
                                [("white", white), ("black", black), ("dark", dark_slide)]
                            {
                                if paper == "dark" && !mode.is_dark() {
                                    continue;
                                }
                                let edge = against_slide(marks, pane, slide);
                                assert!(
                                    edge >= MARK_CONTRAST,
                                    "against a {paper} slide {edge:.2}:1, {what}"
                                );
                                if edge < least.0 {
                                    least = (edge, format!("{what}, {paper} slide"));
                                }
                            }
                            // The pointer's frame is not the chosen one's.
                            assert_ne!(marks.hover, marks.chosen, "{what}");
                        }
                    }
                }
            }
            eprintln!(
                "weakest edge of a chosen one {:.2}:1 in {}",
                least.0, least.1
            );
        });
    }

    #[gpui_kit::test]
    fn a_dark_look_with_a_pale_accent_frames_a_white_slide_through_the_pane(
        cx: &mut TestAppContext,
    ) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            let look = Look::default()
                .with_mode(Mode::Dark)
                .with_accent(Accent::Mono);
            neo_look::choose(look, cx);
            let marks = Marks::new(cx);
            let white: Hsla = rgb(0xffffff).into();
            // The accent alone is white on white: what was drawn before.
            let theirs = gpui_kit::component::ActiveTheme::theme(cx).primary;
            assert!(contrast(theirs, white) < MARK_CONTRAST);
            // The pane between the frame and the slide is what shows there.
            let ground = panes(cx)[0];
            assert!(contrast(ground, white) >= MARK_CONTRAST);
            assert!(contrast(marks.chosen, ground) >= MARK_CONTRAST);
        });
    }
}
