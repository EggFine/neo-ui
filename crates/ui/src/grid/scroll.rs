// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! How far the grid is scrolled, in `f64` logical pixels: eased wheel
//! notches, a reach that grows past the data as Excel's does, and the kit's
//! scroll bars driven through a handle that speaks `f32` pixels to them.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui_kit::base::ScrollbarHandle;
use gpui_kit::{Bounds, Pixels, Point, Size, point, px, size};

/// Exponential easing of wheel notches, as neo-ui's smooth scrolling eases
/// them: `alpha = 1 - exp(-dt * RATE)`.
const RATE: f64 = 22.;
/// Close enough to stop easing, logical pixels.
const SNAP: f64 = 0.5;
/// The first and the longest step of easing.
const FIRST_DT: f64 = 1. / 120.;
const MAX_DT: f64 = 0.05;

/// The grid's scroll, shared with its scroll bars.
#[derive(Clone, Debug)]
pub(crate) struct ScrollState {
    /// Where the unfrozen part is scrolled to, and where an eased wheel is
    /// taking it.
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) target_x: f64,
    pub(crate) target_y: f64,
    pub(crate) easing: bool,
    last_tick: Option<Instant>,
    /// How far it may scroll: the end of the sheet less a view.
    pub(crate) max_x: f64,
    pub(crate) max_y: f64,
    /// How far the scroll bars reach (Excel's used range, the active cell
    /// and a screen past where it is), kept while a thumb is dragged.
    pub(crate) reach_x: f64,
    pub(crate) reach_y: f64,
    pub(crate) dragging: bool,
    /// For the scroll bars: the zoom, and the unfrozen part on screen.
    pub(crate) zoom: f32,
    pub(crate) viewport: Bounds<Pixels>,
}

impl Default for ScrollState {
    fn default() -> Self {
        Self {
            x: 0.,
            y: 0.,
            target_x: 0.,
            target_y: 0.,
            easing: false,
            last_tick: None,
            max_x: 0.,
            max_y: 0.,
            reach_x: 0.,
            reach_y: 0.,
            dragging: false,
            zoom: 1.,
            viewport: Bounds::default(),
        }
    }
}

impl ScrollState {
    /// Jumps to (`x`, `y`), kept in range; easing stops.
    pub(crate) fn jump(&mut self, x: f64, y: f64) {
        self.x = x.clamp(0., self.max_x.max(0.));
        self.y = y.clamp(0., self.max_y.max(0.));
        self.target_x = self.x;
        self.target_y = self.y;
        self.easing = false;
        self.last_tick = None;
    }

    /// A wheel's move by (`dx`, `dy`), eased when `smooth`. Returns whether
    /// anything moves.
    pub(crate) fn wheel(&mut self, dx: f64, dy: f64, smooth: bool) -> bool {
        let tx = (self.target_x + dx).clamp(0., self.max_x.max(0.));
        let ty = (self.target_y + dy).clamp(0., self.max_y.max(0.));
        let moves = (tx - self.target_x).abs() > 0.01 || (ty - self.target_y).abs() > 0.01;
        if !moves {
            return self.easing;
        }
        if smooth {
            self.target_x = tx;
            self.target_y = ty;
            if !self.easing {
                self.easing = true;
                self.last_tick = None;
            }
        } else {
            self.jump(tx, ty);
        }
        true
    }

    /// One frame of easing: returns whether there is more to come.
    pub(crate) fn tick(&mut self, now: Instant) -> bool {
        if !self.easing {
            return false;
        }
        let dt = self.last_tick.replace(now).map_or(FIRST_DT, |last| {
            now.saturating_duration_since(last).as_secs_f64()
        });
        let alpha = 1. - (-dt.clamp(0., MAX_DT) * RATE).exp();
        self.x += (self.target_x - self.x) * alpha;
        self.y += (self.target_y - self.y) * alpha;
        if (self.target_x - self.x).abs() < SNAP && (self.target_y - self.y).abs() < SNAP {
            self.x = self.target_x;
            self.y = self.target_y;
            self.easing = false;
            self.last_tick = None;
        }
        self.easing
    }

    /// Keeps the scroll in range after the sheet or the view changed.
    pub(crate) fn clamp(&mut self) {
        let (max_x, max_y) = (self.max_x.max(0.), self.max_y.max(0.));
        self.x = self.x.clamp(0., max_x);
        self.y = self.y.clamp(0., max_y);
        self.target_x = self.target_x.clamp(0., max_x);
        self.target_y = self.target_y.clamp(0., max_y);
    }
}

/// How far a scroll bar reaches along one direction: past what holds data
/// (`data_end`, from the start of the unfrozen part) and past the view by a
/// screen, as Excel's grows when it is scrolled on, but no further than the
/// sheet (`total`).
pub(crate) fn reach(total: f64, data_end: f64, scroll: f64, view: f64) -> f64 {
    let shown = data_end.max(scroll + view).max(view);
    (shown + view).min(total.max(view))
}

/// The grid's scroll as the kit's scroll bars see it.
#[derive(Clone)]
pub(crate) struct GridScrollbar(pub(crate) Rc<RefCell<ScrollState>>);

impl ScrollbarHandle for GridScrollbar {
    fn viewport_bounds(&self) -> Bounds<Pixels> {
        self.0.borrow().viewport
    }

    fn offset(&self) -> Point<Pixels> {
        let state = self.0.borrow();
        let z = f64::from(state.zoom);
        point(px((-state.x * z) as f32), px((-state.y * z) as f32))
    }

    fn set_offset(&self, offset: Point<Pixels>) {
        let mut state = self.0.borrow_mut();
        let z = f64::from(state.zoom.max(0.01));
        let (x, y) = (-f64::from(offset.x) / z, -f64::from(offset.y) / z);
        // A drag along one bar leaves the other direction as it was, to the
        // pixel `f32` cannot hold that far down.
        let x = if (x - state.x).abs() * z < 0.5 {
            state.x
        } else {
            x.min(state.reach_x)
        };
        let y = if (y - state.y).abs() * z < 0.5 {
            state.y
        } else {
            y.min(state.reach_y)
        };
        state.jump(x, y);
    }

    fn content_size(&self) -> Size<Pixels> {
        let state = self.0.borrow();
        let z = f64::from(state.zoom);
        let view = state.viewport.size;
        size(
            px((state.reach_x * z) as f32).max(view.width),
            px((state.reach_y * z) as f32).max(view.height),
        )
    }

    fn start_drag(&self) {
        self.0.borrow_mut().dragging = true;
    }

    fn end_drag(&self) {
        self.0.borrow_mut().dragging = false;
    }
}
