// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What a split keeps: its panes, how large each is, which are collapsed,
//! and the drag or the glide under way.

use std::time::Instant;

use gpui_kit::{Context, EventEmitter, Pixels, px};
use neo_look::{BASE, Motion, SPLIT_PANE_MIN, ease_out_quint};

/// Less than this is no size, and no change.
const EPS: f32 = 0.01;

/// Which way a split lays its panes out.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SplitAxis {
    /// Side by side, with upright dividers: a sidebar beside a page.
    #[default]
    Horizontal,
    /// One over another, with dividers lying across: an editor over its
    /// notes.
    Vertical,
}

/// What a pane does when the split grows or shrinks, as when its window is
/// resized.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PaneResize {
    /// It keeps its size while a pane that grows can take the change: a side
    /// pane.
    #[default]
    Keep,
    /// It takes its part of the change, in proportion to its size: the main
    /// pane.
    Grow,
}

/// One pane of a split: how large it starts, how small and how large it may
/// be, whether it can be collapsed, and what it does when the split is
/// resized. A pane with no starting size shares the room the others leave.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SplitPane {
    size: Option<Pixels>,
    min: Option<Pixels>,
    max: Option<Pixels>,
    collapsible: bool,
    collapsed: bool,
    resize: PaneResize,
}

impl SplitPane {
    /// A pane that shares the room the others leave, at least
    /// `neo_look::SPLIT_PANE_MIN`, keeping its size when the split is
    /// resized.
    pub fn new() -> Self {
        Self::default()
    }

    /// How large it starts, along the split.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = Some(size);
        self
    }

    /// How small the user can make it: `neo_look::SPLIT_PANE_MIN` until told
    /// otherwise.
    pub fn min(mut self, min: Pixels) -> Self {
        self.min = Some(min);
        self
    }

    /// How large the user can make it: as large as the split allows until
    /// told otherwise.
    pub fn max(mut self, max: Pixels) -> Self {
        self.max = Some(max);
        self
    }

    /// Whether it can be collapsed: dragged past half its least size, it
    /// snaps shut, and a double click on its divider or Enter there shuts it
    /// or opens it again.
    pub fn collapsible(mut self, collapsible: bool) -> Self {
        self.collapsible = collapsible;
        self
    }

    /// Whether it starts collapsed; a collapsed pane is collapsible.
    pub fn collapsed(mut self, collapsed: bool) -> Self {
        self.collapsed = collapsed;
        self.collapsible |= collapsed;
        self
    }

    /// What it does when the split grows or shrinks: [`PaneResize::Keep`]
    /// until told otherwise.
    pub fn resize(mut self, resize: PaneResize) -> Self {
        self.resize = resize;
        self
    }

    /// It takes its part when the split grows or shrinks
    /// ([`PaneResize::Grow`]): the main pane.
    pub fn grows(self) -> Self {
        self.resize(PaneResize::Grow)
    }
}

/// What the user did to a split, for the app to keep.
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SplitEvent {
    /// The divider `divider` (0 between the first two panes) is being
    /// dragged, and the panes have the sizes [`SplitState::sizes`] reads:
    /// sent as the pointer moves.
    Resizing { divider: usize },
    /// The user is done moving the divider `divider`: a drag was let go, a
    /// key moved it, or a pane beside it was collapsed or opened. The sizes
    /// to keep are those [`SplitState::sizes`] reads.
    Resized { divider: usize },
    /// The user collapsed the pane `pane`, or opened it again.
    Collapsed { pane: usize, collapsed: bool },
}

/// A drag of a divider, from where it was pressed.
#[derive(Clone, Debug)]
struct Press {
    divider: usize,
    from: f32,
    sizes: Vec<f32>,
    open: Vec<f32>,
    collapsed: Vec<bool>,
    moved: bool,
}

/// The panes moving to their sizes after one was collapsed or opened.
#[derive(Clone, Debug)]
struct Glide {
    from: Vec<f32>,
    started: Instant,
}

/// What a [`Split`](super::Split) keeps from frame to frame: its panes and
/// their sizes. Made once with `cx.new(..)` and kept by the view; the app
/// reads the sizes to save them and sets them to restore them, and hears
/// [`SplitEvent`] as the user moves a divider.
pub struct SplitState {
    axis: SplitAxis,
    panes: Vec<SplitPane>,
    /// Each pane's size as drawn, 0 while it is collapsed.
    sizes: Vec<f32>,
    /// Each pane's size while open: what a collapsed one opens to.
    open: Vec<f32>,
    collapsed: Vec<bool>,
    /// The room the panes share, the split's length less its dividers, as
    /// last laid out.
    room: Option<f32>,
    /// Whether the sizes were set by the app, to be fitted to the room as
    /// they are rather than worked out from the panes' starting sizes.
    given: bool,
    rem: f32,
    press: Option<Press>,
    glide: Option<Glide>,
}

impl EventEmitter<SplitEvent> for SplitState {}

impl SplitState {
    /// A split laid out along `axis`, with no panes yet: add them with
    /// [`pane`](Self::pane).
    pub fn new(axis: SplitAxis) -> Self {
        Self {
            axis,
            panes: Vec::new(),
            sizes: Vec::new(),
            open: Vec::new(),
            collapsed: Vec::new(),
            room: None,
            given: false,
            rem: 16.,
            press: None,
            glide: None,
        }
    }

    /// Adds a pane after the others.
    pub fn pane(mut self, pane: SplitPane) -> Self {
        self.push(pane);
        self
    }

    fn push(&mut self, pane: SplitPane) {
        let size = pane.size.map_or(0., f32::from);
        self.collapsed.push(pane.collapsed);
        self.sizes.push(if pane.collapsed { 0. } else { size });
        self.open.push(size);
        self.panes.push(pane);
    }

    /// Which way the panes are laid out.
    pub fn axis(&self) -> SplitAxis {
        self.axis
    }

    /// How many panes there are.
    pub fn pane_count(&self) -> usize {
        self.panes.len()
    }

    /// Each pane's size along the split, as drawn: 0 for a collapsed one.
    pub fn sizes(&self) -> Vec<Pixels> {
        self.sizes.iter().map(|size| px(*size)).collect()
    }

    /// The size of the pane `pane` as drawn: 0 while it is collapsed.
    pub fn size(&self, pane: usize) -> Option<Pixels> {
        self.sizes.get(pane).map(|size| px(*size))
    }

    /// The size of the pane `pane` while open: the size it has, or, while
    /// it is collapsed, the size it opens to.
    pub fn open_size(&self, pane: usize) -> Option<Pixels> {
        self.open.get(pane).map(|size| px(*size))
    }

    /// Whether the pane `pane` is collapsed.
    pub fn is_collapsed(&self, pane: usize) -> bool {
        self.collapsed.get(pane).copied().unwrap_or(false)
    }

    /// Whether the user is dragging a divider.
    pub fn is_resizing(&self) -> bool {
        self.press.as_ref().is_some_and(|press| press.moved)
    }

    /// Gives the panes these sizes, in their order, as saved with a
    /// document: each kept between its least and most size, and the room
    /// left over, or wanting, taken up by the panes that grow (by every
    /// pane, if none is marked to). A collapsed pane keeps its size for when
    /// it opens. Nobody is told.
    pub fn set_sizes(&mut self, sizes: impl IntoIterator<Item = Pixels>, cx: &mut Context<Self>) {
        for (pane, size) in sizes.into_iter().enumerate().take(self.panes.len()) {
            let size = self.clamped(pane, f32::from(size));
            self.open[pane] = size;
            if !self.collapsed[pane] {
                self.sizes[pane] = size;
            }
        }
        self.given = true;
        self.glide = None;
        if let Some(room) = self.room {
            self.fit(room);
        }
        cx.notify();
    }

    /// Gives the pane `pane` the size `size`: the other panes make room,
    /// those that grow first, then the rest. A collapsed pane keeps it for
    /// when it opens. Nobody is told.
    pub fn set_size(&mut self, pane: usize, size: Pixels, cx: &mut Context<Self>) {
        if pane >= self.panes.len() {
            return;
        }
        let size = self.clamped(pane, f32::from(size));
        self.open[pane] = size;
        if !self.collapsed[pane] {
            let delta = size - self.sizes[pane];
            self.sizes[pane] = size;
            self.make_room(pane, delta);
        }
        self.glide = None;
        cx.notify();
    }

    /// Collapses the pane `pane`, or opens it again at its open size: the
    /// pane beside it (one that grows, if either does) gives or takes the
    /// room. Nobody is told.
    pub fn set_collapsed(&mut self, pane: usize, collapsed: bool, cx: &mut Context<Self>) {
        if pane < self.panes.len() && self.collapsed[pane] != collapsed {
            let beside = self.beside(pane);
            self.collapse(pane, collapsed, beside);
            self.glide = None;
            cx.notify();
        }
    }

    // What the element asks of it.

    /// One rem, as the split was last drawn.
    pub(crate) fn set_rem(&mut self, rem: Pixels) {
        self.rem = f32::from(rem);
    }

    /// Makes sure there are `count` panes: the element's panes beyond those
    /// the state was made with are plain ones ([`SplitPane::new`]).
    pub(crate) fn ensure(&mut self, count: usize) {
        while self.panes.len() < count {
            self.push(SplitPane::new());
            if self.room.is_some() {
                // Laid out already: it opens at its least size, the others
                // making room.
                let pane = self.panes.len() - 1;
                let least = self.least(pane);
                self.sizes[pane] = least;
                self.make_room(pane, least);
            }
        }
    }

    /// Fits the panes into `room` (the split's length less its dividers):
    /// whether any size changed.
    pub(crate) fn lay_out(&mut self, room: Pixels) -> bool {
        let room = f32::from(room).max(0.);
        let before = self.sizes.clone();
        match self.room {
            None if !self.given => self.start(room),
            Some(was) if (was - room).abs() < EPS && !self.given => {}
            _ => self.fit(room),
        }
        self.room = Some(room);
        self.given = false;
        changed(&before, &self.sizes)
    }

    /// Whether it has been laid out yet.
    pub(crate) fn is_laid_out(&self) -> bool {
        self.room.is_some()
    }

    /// The sizes to draw now, with a glide under way, and whether one is.
    pub(crate) fn drawn(&mut self, now: Instant, motion: Motion) -> (Vec<f32>, bool) {
        let Some(glide) = &self.glide else {
            return (self.sizes.clone(), false);
        };
        let along = now.saturating_duration_since(glide.started).as_secs_f32() / BASE.as_secs_f32();
        if motion != Motion::Full || along >= 1. || glide.from.len() != self.sizes.len() {
            self.glide = None;
            return (self.sizes.clone(), false);
        }
        let eased = ease_out_quint(along);
        let sizes = glide
            .from
            .iter()
            .zip(&self.sizes)
            .map(|(from, to)| from + (to - from) * eased)
            .collect();
        (sizes, true)
    }

    /// Whether the pane `pane` takes its part when the split is resized:
    /// marked to grow, or every pane when none is.
    pub(crate) fn grows(&self, pane: usize) -> bool {
        let marked = |pane: &SplitPane| pane.resize == PaneResize::Grow;
        !self.panes.iter().any(marked) || self.panes.get(pane).is_some_and(marked)
    }

    /// Whether the pane `pane` has a starting size of its own.
    pub(crate) fn has_size(&self, pane: usize) -> bool {
        self.panes.get(pane).is_some_and(|pane| pane.size.is_some())
    }

    pub(crate) fn least(&self, pane: usize) -> f32 {
        self.panes[pane]
            .min
            .map_or(SPLIT_PANE_MIN.0 * self.rem, f32::from)
            .max(0.)
    }

    pub(crate) fn most(&self, pane: usize) -> f32 {
        self.panes[pane]
            .max
            .map_or(f32::INFINITY, f32::from)
            .max(self.least(pane))
    }

    pub(crate) fn collapsible(&self, pane: usize) -> bool {
        self.panes.get(pane).is_some_and(|pane| pane.collapsible)
    }

    /// The pane a divider collapses and opens: of the two beside it, the
    /// one that can be; of two that can, the collapsed one, else the one
    /// that keeps its size, else the smaller.
    pub(crate) fn collapses(&self, divider: usize) -> Option<usize> {
        let (a, b) = (divider, divider + 1);
        if b >= self.panes.len() {
            return None;
        }
        match (self.collapsible(a), self.collapsible(b)) {
            (false, false) => None,
            (true, false) => Some(a),
            (false, true) => Some(b),
            (true, true) => Some(match (self.collapsed[a], self.collapsed[b]) {
                (true, false) => a,
                (false, true) => b,
                _ => self
                    .keeper(a, b)
                    .unwrap_or(if self.sizes[b] < self.sizes[a] { b } else { a }),
            }),
        }
    }

    /// The pane a divider's value is the size of, as a screen reader hears
    /// it and Home and End move it: the one it collapses, else the one of
    /// the two that keeps its size, else the one before it.
    pub(crate) fn primary(&self, divider: usize) -> usize {
        self.collapses(divider)
            .or_else(|| self.keeper(divider, divider + 1))
            .unwrap_or(divider)
    }

    /// Of `a` and `b`, the one that keeps its size while the other grows.
    fn keeper(&self, a: usize, b: usize) -> Option<usize> {
        match (self.grows(a), self.grows(b)) {
            (false, true) => Some(a),
            (true, false) => Some(b),
            _ => None,
        }
    }

    /// The room the panes share, as last laid out, or what they take now.
    pub(crate) fn room(&self) -> f32 {
        self.room.unwrap_or_else(|| self.sizes.iter().sum())
    }

    // The user's moves.

    /// The divider `divider` was pressed at `at`, along the split.
    pub(crate) fn press(&mut self, divider: usize, at: Pixels) {
        if divider + 1 < self.panes.len() {
            self.press = Some(Press {
                divider,
                from: f32::from(at),
                sizes: self.sizes.clone(),
                open: self.open.clone(),
                collapsed: self.collapsed.clone(),
                moved: false,
            });
        }
    }

    /// The divider pressed, if one is.
    pub(crate) fn pressed(&self) -> Option<usize> {
        self.press.as_ref().map(|press| press.divider)
    }

    /// The pointer of a drag is at `at`: the divider follows it, a pane that
    /// can collapse snapping shut past half its least size. What the user
    /// is to be told.
    pub(crate) fn drag_to(&mut self, at: Pixels) -> Vec<SplitEvent> {
        let Some(press) = self.press.as_mut() else {
            return Vec::new();
        };
        press.moved = true;
        let press = press.clone();
        let was = (self.sizes.clone(), self.collapsed.clone());
        self.sizes.clone_from(&press.sizes);
        self.open.clone_from(&press.open);
        self.collapsed.clone_from(&press.collapsed);
        let delta = f32::from(at) - press.from;
        self.move_divider(press.divider, press.sizes[press.divider] + delta, true);
        self.glide = None;
        let mut said = Vec::new();
        for pane in [press.divider, press.divider + 1] {
            if self.collapsed[pane] != was.1[pane] {
                said.push(SplitEvent::Collapsed {
                    pane,
                    collapsed: self.collapsed[pane],
                });
            }
        }
        if changed(&was.0, &self.sizes) || !said.is_empty() {
            said.push(SplitEvent::Resizing {
                divider: press.divider,
            });
        }
        said
    }

    /// The pointer was let go: what the user is to be told.
    pub(crate) fn release(&mut self) -> Vec<SplitEvent> {
        let Some(press) = self.press.take() else {
            return Vec::new();
        };
        if press.moved && (changed(&press.sizes, &self.sizes) || press.collapsed != self.collapsed)
        {
            vec![SplitEvent::Resized {
                divider: press.divider,
            }]
        } else {
            Vec::new()
        }
    }

    /// The divider `divider` moved `by` along the split, by a key: no pane
    /// snaps shut, and a collapsed one opens only when the divider moves
    /// away from it. Whether anything changed.
    pub(crate) fn step(&mut self, divider: usize, by: f32) -> bool {
        let (a, b) = (divider, divider + 1);
        if b >= self.panes.len() || by == 0. {
            return false;
        }
        if (self.collapsed[a] && by < 0.) || (self.collapsed[b] && by > 0.) {
            return false;
        }
        let before = (self.sizes.clone(), self.collapsed.clone());
        self.move_divider(divider, self.sizes[a] + by, false);
        changed(&before.0, &self.sizes) || before.1 != self.collapsed
    }

    /// Home and End: the divider's [primary](Self::primary) pane at its
    /// least size or at its most (opened, if it was collapsed). Whether
    /// anything changed.
    pub(crate) fn move_to_limit(&mut self, divider: usize, largest: bool) -> bool {
        let (a, b) = (divider, divider + 1);
        if b >= self.panes.len() {
            return false;
        }
        let primary = self.primary(divider);
        let target = if largest {
            self.most(primary)
        } else {
            self.least(primary)
        };
        let total = self.sizes[a] + self.sizes[b];
        let to = if primary == a { target } else { total - target };
        let before = (self.sizes.clone(), self.collapsed.clone());
        self.move_divider(divider, to, false);
        changed(&before.0, &self.sizes) || before.1 != self.collapsed
    }

    /// The primary pane of `divider` set to `percent` of the room, as a
    /// screen reader asks: 0 collapses one that can be. Whether anything
    /// changed.
    pub(crate) fn set_percent(&mut self, divider: usize, percent: f32) -> bool {
        let (a, b) = (divider, divider + 1);
        if b >= self.panes.len() || !percent.is_finite() {
            return false;
        }
        let primary = self.primary(divider);
        let before = (self.sizes.clone(), self.collapsed.clone());
        if percent <= 0. && self.collapsible(primary) {
            if !self.collapsed[primary] {
                self.collapse(primary, true, Some(if primary == a { b } else { a }));
            }
        } else {
            let target = self.room() * percent.clamp(0., 100.) / 100.;
            let total = self.sizes[a] + self.sizes[b];
            let to = if primary == a { target } else { total - target };
            self.move_divider(divider, to, false);
        }
        changed(&before.0, &self.sizes) || before.1 != self.collapsed
    }

    /// A double click on the divider, or Enter on it: the pane it collapses
    /// shut, or opened again. The pane that changed, if one did.
    pub(crate) fn toggle(&mut self, divider: usize, motion: Motion) -> Option<usize> {
        let pane = self.collapses(divider)?;
        let other = if pane == divider {
            divider + 1
        } else {
            divider
        };
        let from = self.sizes.clone();
        let shut = !self.collapsed[pane];
        self.collapse(pane, shut, Some(other));
        if self.collapsed[pane] != shut {
            return None;
        }
        if motion == Motion::Full {
            self.glide = Some(Glide {
                from,
                started: Instant::now(),
            });
        }
        Some(pane)
    }

    /// Whether the pane `pane`'s content is to be drawn: it is open, or
    /// still gliding shut.
    pub(crate) fn shows(&self, pane: usize, drawn: &[f32]) -> bool {
        !self.collapsed[pane] || drawn.get(pane).is_some_and(|size| *size > EPS)
    }

    // The arithmetic.

    fn clamped(&self, pane: usize, size: f32) -> f32 {
        size.clamp(self.least(pane), self.most(pane))
    }

    /// The panes laid out from their starting sizes in `room`: those with
    /// one take it, those without share what is left evenly, and the rest
    /// is fitted as a resize would fit it.
    fn start(&mut self, room: f32) {
        let mut flexible = Vec::new();
        for pane in 0..self.panes.len() {
            match self.panes[pane].size {
                Some(size) => {
                    let size = self.clamped(pane, f32::from(size));
                    self.open[pane] = size;
                    self.sizes[pane] = if self.collapsed[pane] { 0. } else { size };
                }
                None => {
                    let least = self.least(pane);
                    self.open[pane] = least;
                    if self.collapsed[pane] {
                        self.sizes[pane] = 0.;
                    } else {
                        self.sizes[pane] = least;
                        flexible.push(pane);
                    }
                }
            }
        }
        let left = room - self.sizes.iter().sum::<f32>();
        if left > 0. && !flexible.is_empty() {
            self.share(left, |_, pane| flexible.contains(&pane), true);
        }
        self.fit(room);
        for pane in flexible {
            self.open[pane] = self.sizes[pane];
        }
    }

    /// The panes fitted into `room` from the sizes they have: the change
    /// goes to the panes that grow, in proportion to their sizes, and what
    /// they cannot take (past their least or most size) to the others.
    fn fit(&mut self, room: f32) {
        let delta = room - self.sizes.iter().sum::<f32>();
        let delta = self.share(delta, |this, pane| this.grows(pane), false);
        let delta = self.share(delta, |this, pane| !this.grows(pane), false);
        // Past every pane's most size: the last open pane fills the rest.
        if delta > EPS
            && let Some(last) = (0..self.panes.len())
                .rev()
                .find(|pane| !self.collapsed[*pane])
        {
            self.sizes[last] += delta;
        }
        self.keep_open_sizes();
    }

    /// The pane `pane` grew by `delta` (shrank, when negative): the others
    /// make up for it, those beside it that grow first, and the room is
    /// filled again.
    fn make_room(&mut self, pane: usize, delta: f32) {
        let rest = self.share(
            -delta,
            |this, other| other != pane && this.grows(other),
            false,
        );
        let rest = self.share(
            rest,
            |this, other| other != pane && !this.grows(other),
            false,
        );
        // Nobody could make room: the pane gives back what is wanting.
        if rest.abs() > EPS {
            let size = self.sizes[pane] + rest;
            self.sizes[pane] = size.max(self.least(pane));
        }
        if let Some(room) = self.room {
            self.fit(room);
        } else {
            self.keep_open_sizes();
        }
    }

    /// Gives `delta` (takes it, when negative) to the open panes `which`
    /// picks, in proportion to their sizes or `even`ly, each kept between
    /// its least and most size: what none of them can take is given back.
    fn share(&mut self, mut delta: f32, which: impl Fn(&Self, usize) -> bool, even: bool) -> f32 {
        let count = self.panes.len();
        let mut full = vec![false; count];
        for _ in 0..=count {
            if delta.abs() < EPS {
                break;
            }
            let takers: Vec<usize> = (0..count)
                .filter(|&pane| !self.collapsed[pane] && !full[pane] && which(self, pane))
                .filter(|&pane| {
                    if delta > 0. {
                        self.sizes[pane] < self.most(pane) - EPS
                    } else {
                        self.sizes[pane] > self.least(pane) + EPS
                    }
                })
                .collect();
            if takers.is_empty() {
                break;
            }
            let mut weights: Vec<f32> = takers
                .iter()
                .map(|pane| if even { 1. } else { self.sizes[*pane].max(0.) })
                .collect();
            if weights.iter().sum::<f32>() <= EPS {
                weights.fill(1.);
            }
            let total: f32 = weights.iter().sum();
            let mut given = 0.;
            for (&pane, weight) in takers.iter().zip(&weights) {
                let wanted = self.sizes[pane] + delta * weight / total;
                let got = wanted.clamp(self.least(pane), self.most(pane));
                if (got - wanted).abs() > EPS {
                    full[pane] = true;
                }
                given += got - self.sizes[pane];
                self.sizes[pane] = got;
            }
            delta -= given;
        }
        delta
    }

    /// Moves the divider `divider` so that the pane before it is `to` large
    /// (the one after taking the rest of their two sizes), within both
    /// panes' least and most sizes; with `snap`, a pane that can collapse
    /// and is left under half its least size collapses, and a collapsed
    /// one dragged past that opens.
    fn move_divider(&mut self, divider: usize, to: f32, snap: bool) {
        let (a, b) = (divider, divider + 1);
        let total = self.sizes[a] + self.sizes[b];
        if snap && self.collapsible(a) && to < self.least(a) / 2. {
            self.set_pair(a, 0., b, total);
        } else if snap && self.collapsible(b) && total - to < self.least(b) / 2. {
            self.set_pair(a, total, b, 0.);
        } else {
            let low = self.least(a).max(total - self.most(b));
            let high = self.most(a).min(total - self.least(b));
            if low <= high + EPS {
                let size = to.clamp(low, high.max(low));
                self.set_pair(a, size, b, total - size);
            }
        }
    }

    /// The panes `a` and `b` at these sizes: one at 0 collapsed, one above
    /// it open.
    fn set_pair(&mut self, a: usize, size_a: f32, b: usize, size_b: f32) {
        for (pane, size) in [(a, size_a), (b, size_b)] {
            self.sizes[pane] = size;
            if size <= EPS && self.collapsible(pane) {
                self.collapsed[pane] = true;
                self.sizes[pane] = 0.;
            } else {
                self.collapsed[pane] = false;
                self.open[pane] = size;
            }
        }
    }

    /// Collapses the pane `pane` (`shut`) or opens it, `beside` giving or
    /// taking the room first.
    fn collapse(&mut self, pane: usize, shut: bool, beside: Option<usize>) {
        if shut {
            let size = self.sizes[pane];
            if size > EPS {
                self.open[pane] = size;
            }
            self.sizes[pane] = 0.;
            self.collapsed[pane] = true;
            match beside {
                Some(beside) if !self.collapsed[beside] => self.sizes[beside] += size,
                _ => {
                    if let Some(room) = self.room {
                        self.fit(room);
                    }
                }
            }
        } else {
            let was = self.sizes.clone();
            let want = self.clamped(pane, self.open[pane]);
            self.collapsed[pane] = false;
            self.sizes[pane] = 0.;
            // The pane beside it first, down to its least size, then the
            // panes that grow, then the rest.
            let mut wanting = want;
            if let Some(beside) = beside.filter(|beside| !self.collapsed[*beside]) {
                let spare = (self.sizes[beside] - self.least(beside)).max(0.);
                let taken = spare.min(wanting);
                self.sizes[beside] -= taken;
                wanting -= taken;
            }
            let wanting = self.share(
                -wanting,
                |this, other| other != pane && this.grows(other),
                false,
            );
            let wanting = -self.share(
                wanting,
                |this, other| other != pane && !this.grows(other),
                false,
            );
            let size = want - wanting;
            if size + EPS < self.least(pane) {
                // No room for it: it stays shut, and the others are put back.
                self.collapsed[pane] = true;
                self.sizes = was;
                return;
            }
            self.sizes[pane] = size;
            self.open[pane] = size;
        }
    }

    /// The pane beside `pane` that gives or takes its room: of the open ones
    /// before and after it, one that grows, else the one after.
    fn beside(&self, pane: usize) -> Option<usize> {
        let before = pane.checked_sub(1).filter(|other| !self.collapsed[*other]);
        let after =
            Some(pane + 1).filter(|other| *other < self.panes.len() && !self.collapsed[*other]);
        match (before, after) {
            (Some(before), Some(after)) if self.grows(before) && !self.grows(after) => Some(before),
            (_, Some(after)) => Some(after),
            (before, None) => before,
        }
    }

    fn keep_open_sizes(&mut self) {
        for pane in 0..self.panes.len() {
            if !self.collapsed[pane] {
                self.open[pane] = self.sizes[pane];
            }
        }
    }
}

fn changed(before: &[f32], after: &[f32]) -> bool {
    before.len() != after.len()
        || before
            .iter()
            .zip(after)
            .any(|(was, now)| (was - now).abs() > EPS)
}
