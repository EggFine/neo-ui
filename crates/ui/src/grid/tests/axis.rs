// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! `AxisSizes` against the plainest model of it: a size for every line and
//! their running sums.

use super::super::AxisSizes;

/// A small, seeded source of numbers, the same on every run.
pub(super) struct Dice(u64);

impl Dice {
    pub(super) fn new(seed: u64) -> Self {
        Self(seed.wrapping_mul(0x9e37_79b9_7f4a_7c15) | 1)
    }

    pub(super) fn next(&mut self) -> u64 {
        // xorshift64*
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }

    pub(super) fn below(&mut self, n: u64) -> u64 {
        self.next() % n.max(1)
    }
}

/// Every line's size and where each starts.
struct Naive {
    sizes: Vec<f32>,
    starts: Vec<f64>,
}

impl Naive {
    fn new(count: u32, default: f32, overrides: &[(u32, f32)]) -> Self {
        let mut sizes = vec![default; count as usize];
        for &(ix, size) in overrides {
            if (ix as usize) < sizes.len() {
                sizes[ix as usize] = size.max(0.);
            }
        }
        let mut starts = Vec::with_capacity(sizes.len() + 1);
        let mut sum = 0f64;
        starts.push(0.);
        for size in &sizes {
            sum += f64::from(*size);
            starts.push(sum);
        }
        Self { sizes, starts }
    }

    fn index_at(&self, offset: f64) -> u32 {
        let count = self.sizes.len();
        if offset.is_nan() || offset <= 0. {
            return self.sizes.iter().position(|size| *size > 0.).unwrap_or(0) as u32;
        }
        if offset >= self.starts[count] {
            return count as u32 - 1;
        }
        // The last line that starts at or before the offset: never a hidden
        // one, whose next line starts where it does.
        let ix = self.starts[..count].partition_point(|start| *start <= offset) - 1;
        ix as u32
    }

    fn next_shown(&self, ix: u32, forward: bool) -> Option<u32> {
        if forward {
            (ix as usize + 1..self.sizes.len())
                .find(|at| self.sizes[*at] > 0.)
                .map(|at| at as u32)
        } else {
            (0..ix as usize)
                .rev()
                .find(|at| self.sizes[*at] > 0.)
                .map(|at| at as u32)
        }
    }
}

/// Sizes the model sums exactly: quarters of a pixel, some 0.
fn a_size(dice: &mut Dice) -> f32 {
    match dice.below(5) {
        0 => 0.,
        1 => 20.,
        _ => dice.below(400) as f32 * 0.25,
    }
}

#[test]
fn sizes_and_starts_match_the_model_past_two_to_the_24() {
    for seed in 1..=6u64 {
        let mut dice = Dice::new(seed);
        let count = 1 << 20;
        let default = [20f32, 15., 0.][seed as usize % 3];
        let mut overrides: Vec<(u32, f32)> = (0..dice.below(3000) + 1)
            .map(|_| (dice.below(u64::from(count)) as u32, a_size(&mut dice)))
            .collect();
        // Some runs of hidden lines, and the first and last lines.
        let run = dice.below(u64::from(count) - 40) as u32;
        overrides.extend((run..run + 30).map(|ix| (ix, 0.)));
        overrides.push((0, a_size(&mut dice)));
        overrides.push((count - 1, a_size(&mut dice)));
        // A few lines set twice: the later wins.
        overrides.push((7, 3.));
        overrides.push((7, 9.5));
        let sizes = AxisSizes::uniform(count, default).with(overrides.iter().copied());
        let naive = Naive::new(count, default, &overrides);
        assert_eq!(sizes.total(), naive.starts[count as usize], "seed {seed}");
        if default == 20. {
            assert!(
                sizes.total() > f64::from(1u32 << 24),
                "past f32's whole pixels"
            );
        }
        for _ in 0..4000 {
            let ix = dice.below(u64::from(count)) as u32;
            assert_eq!(sizes.size(ix), naive.sizes[ix as usize], "size of {ix}");
            assert_eq!(sizes.start(ix), naive.starts[ix as usize], "start of {ix}");
            assert_eq!(
                sizes.next_shown(ix, true),
                naive.next_shown(ix, true),
                "next after {ix}"
            );
            assert_eq!(
                sizes.next_shown(ix, false),
                naive.next_shown(ix, false),
                "next before {ix}"
            );
            let offset = dice.below(naive.starts[count as usize] as u64 + 100) as f64
                + dice.below(4) as f64 * 0.25;
            assert_eq!(
                sizes.index_at(offset),
                naive.index_at(offset),
                "line at {offset}, seed {seed}"
            );
        }
        // Each line's own start finds it, unless it is hidden.
        for ix in [0, 1, 7, run, run + 30, count / 2, count - 2, count - 1] {
            if naive.sizes[ix as usize] > 0. {
                assert_eq!(sizes.index_at(naive.starts[ix as usize]), ix);
                let end = naive.starts[ix as usize + 1];
                assert_eq!(sizes.index_at(end - 0.25), ix);
            }
        }
        assert_eq!(sizes.index_at(-5.), naive.index_at(-5.));
        assert_eq!(sizes.index_at(f64::MAX), count - 1);
    }
}

#[test]
fn set_keeps_the_sums_as_with_does() {
    let mut dice = Dice::new(99);
    let count = 100_000;
    let mut by_set = AxisSizes::uniform(count, 20.);
    let mut all = Vec::new();
    for _ in 0..2000 {
        let at = (dice.below(u64::from(count)) as u32, a_size(&mut dice));
        by_set.set(at.0, at.1);
        all.push(at);
    }
    let by_with = AxisSizes::uniform(count, 20.).with(all.iter().copied());
    assert_eq!(by_set, by_with);
    let naive = Naive::new(count, 20., &all);
    for ix in (0..count).step_by(97) {
        assert_eq!(by_set.start(ix), naive.starts[ix as usize]);
    }
    // Back to the default: no override is kept for it.
    for (ix, _) in &all {
        by_set.set(*ix, 20.);
    }
    assert!(by_set.overrides().is_empty());
    assert_eq!(by_set.total(), f64::from(count) * 20.);
}

#[test]
fn a_million_rows_of_twenty_pixels_end_exactly() {
    let rows = AxisSizes::uniform(1_048_576, 20.);
    assert_eq!(rows.total(), 20_971_520.);
    assert_eq!(rows.start(1_000_000), 20_000_000.);
    assert_eq!(rows.index_at(20_000_000.), 1_000_000);
    assert_eq!(rows.index_at(19_999_999.75), 999_999);
    // f32 cannot tell these apart; the axis can.
    assert_ne!(rows.start(1_000_000), rows.start(1_000_000) + 0.25);
    assert_eq!(rows.index_at(20_971_519.5), 1_048_575);
}

#[test]
fn hidden_lines_are_skipped_and_never_found() {
    let cols = AxisSizes::uniform(10, 64.).with([(2, 0.), (3, 0.), (9, 0.)]);
    assert!(cols.is_hidden(2));
    assert_eq!(cols.next_shown(1, true), Some(4));
    assert_eq!(cols.next_shown(4, false), Some(1));
    assert_eq!(cols.next_shown(8, true), None);
    assert_eq!(cols.last_shown(), Some(8));
    assert_eq!(cols.index_at(128.), 4, "where 2 and 3 would be, 4 starts");
    assert_eq!(cols.shown_from(3, true), Some(4));
    assert_eq!(cols.shown_from(3, false), Some(1));
    // All hidden but a few.
    let rows = AxisSizes::uniform(1000, 0.).with([(10, 20.), (500, 30.)]);
    assert_eq!(rows.first_shown(), Some(10));
    assert_eq!(rows.index_at(0.), 10);
    assert_eq!(rows.index_at(25.), 500);
    assert_eq!(rows.next_shown(10, true), Some(500));
    assert_eq!(rows.next_shown(500, true), None);
    assert_eq!(rows.next_shown(400, false), Some(10));
}
