// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! An overlay that eases in and out (a command palette, a quick switcher):
//! [`OverlayPhase`] says whether it is open, leaving or gone, and
//! [`OverlayMotion`] how far it has come.
//!
//! Closing leaves the overlay mounted while it eases out; the timer that
//! unmounts it carries the phase's move count, so a close that a reopen has
//! overtaken does nothing.

use std::time::{Duration, Instant};

use neo_look::ease_out_quint;

/// Where an overlay is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum OverlayPhase {
    #[default]
    Closed,
    Open {
        moves: usize,
    },
    /// Closing: still drawn while it eases out.
    Leaving {
        moves: usize,
    },
}

impl OverlayPhase {
    pub fn is_open(self) -> bool {
        matches!(self, Self::Open { .. })
    }

    /// Whether it is drawn: open, or on its way out.
    pub fn is_mounted(self) -> bool {
        !matches!(self, Self::Closed)
    }

    pub fn is_leaving(self) -> bool {
        matches!(self, Self::Leaving { .. })
    }

    /// How many times it has opened or begun to close.
    pub fn moves(self) -> usize {
        match self {
            Self::Closed => 0,
            Self::Open { moves } | Self::Leaving { moves } => moves,
        }
    }

    /// Opens it, also over a close under way; returns the new move count.
    pub fn open(&mut self) -> usize {
        let next = self.moves().wrapping_add(1);
        *self = Self::Open { moves: next };
        next
    }

    /// Begins to close an open overlay, returning the move count the timer
    /// that finishes the close must hand to [`Self::finish_close`].
    pub fn begin_close(&mut self) -> Option<usize> {
        match *self {
            Self::Open { moves } => {
                let next = moves.wrapping_add(1);
                *self = Self::Leaving { moves: next };
                Some(next)
            }
            Self::Closed | Self::Leaving { .. } => None,
        }
    }

    /// Unmounts it, but only if nothing has moved it since that close began.
    pub fn finish_close(&mut self, expected_moves: usize) -> bool {
        if *self
            == (Self::Leaving {
                moves: expected_moves,
            })
        {
            *self = Self::Closed;
            true
        } else {
            false
        }
    }
}

/// A value from `0` (gone) to `1` (in), eased out (`ease_out_quint`) over a
/// duration shortened for a part-way trip.
#[derive(Clone, Copy, Debug)]
pub struct OverlayMotion {
    from: f32,
    target: f32,
    started_at: Instant,
    duration: Duration,
}

impl Default for OverlayMotion {
    fn default() -> Self {
        Self::settled(0.0, Instant::now())
    }
}

impl OverlayMotion {
    /// Resting at `value`.
    pub fn settled(value: f32, now: Instant) -> Self {
        Self {
            from: value,
            target: value,
            started_at: now,
            duration: Duration::ZERO,
        }
    }

    /// From `from` to `target` over `base_duration`, scaled by how far it
    /// goes (a quarter of it at least). A zero duration snaps.
    pub fn start(from: f32, target: f32, base_duration: Duration, now: Instant) -> Self {
        let travel = (target - from).abs();
        if base_duration.is_zero() || travel <= 0.001 {
            return Self::settled(target, now);
        }
        let duration = base_duration.mul_f32(travel.clamp(0.25, 1.0));
        Self {
            from,
            target,
            started_at: now,
            duration,
        }
    }

    /// Turns towards `target` from wherever it is now; returns how long the
    /// rest of the trip takes.
    pub fn retarget(&mut self, target: f32, base_duration: Duration, now: Instant) -> Duration {
        let (current, _) = self.sample(now);
        *self = Self::start(current, target, base_duration, now);
        self.duration
    }

    /// The value at `now`, and whether it is still moving.
    pub fn sample(&self, now: Instant) -> (f32, bool) {
        if self.duration.is_zero() || (self.target - self.from).abs() <= 0.001 {
            return (self.target, false);
        }
        let raw = (now.saturating_duration_since(self.started_at).as_secs_f32()
            / self.duration.as_secs_f32())
        .clamp(0.0, 1.0);
        if raw >= 1.0 {
            return (self.target, false);
        }
        let eased = ease_out_quint(raw);
        (
            (self.from + (self.target - self.from) * eased).clamp(0.0, 1.0),
            true,
        )
    }
}

#[cfg(test)]
mod tests {
    use neo_look::{BASE, FAST};

    use super::*;

    #[::core::prelude::v1::test]
    fn phase_tracks_enter_and_exit_and_ignores_stale_close_timers() {
        let mut phase = OverlayPhase::default();
        assert!(!phase.is_mounted());

        assert_eq!(phase.open(), 1);
        assert!(phase.is_open());

        let leaving = phase.begin_close().expect("begin close");
        assert!(phase.is_leaving() && phase.is_mounted());
        assert_eq!(phase.begin_close(), None);

        phase.open();
        assert!(!phase.finish_close(leaving));
        assert!(phase.is_open());

        let again = phase.begin_close().expect("begin close again");
        assert!(phase.finish_close(again));
        assert!(!phase.is_mounted());
    }

    #[::core::prelude::v1::test]
    fn motion_reverses_mid_flight_and_snaps_without_a_duration() {
        let t0 = Instant::now();
        let mut motion = OverlayMotion::start(0.0, 1.0, BASE, t0);
        let (mid, running) = motion.sample(t0 + Duration::from_millis(60));
        assert!(running && mid > 0.0 && mid < 1.0);

        let rest = motion.retarget(0.0, FAST, t0 + Duration::from_millis(60));
        assert!(rest > Duration::ZERO && rest <= FAST);
        let (turning, running) = motion.sample(t0 + Duration::from_millis(60));
        assert!(running && (turning - mid).abs() < 0.001);
        let (gone, running) = motion.sample(t0 + Duration::from_millis(60) + rest);
        assert!(!running && gone == 0.0);

        let instant = OverlayMotion::start(0.0, 1.0, Duration::ZERO, t0);
        assert_eq!(instant.sample(t0), (1.0, false));
    }
}
