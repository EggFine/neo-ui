// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! The sizes of a grid's rows or columns: a million of them, nearly all the
//! same, kept as the few that differ.

/// How large each of `count` lines (rows or columns) is: all `default`
/// except a few, in logical pixels at 100% zoom; 0 is a hidden line.
///
/// Where a line starts is reckoned in `f64`: 1,048,576 rows of 20 px reach
/// 21 M px, past the 2^24 where `f32` stops counting whole pixels. Asking
/// the size of a line or where it starts is O(log k) for k lines that
/// differ; [`AxisSizes::set`] is O(k).
#[derive(Clone, Debug, PartialEq)]
pub struct AxisSizes {
    count: u32,
    default: f32,
    /// The lines that differ from `default`, by index, each once.
    overrides: Vec<(u32, f32)>,
    /// `prefix[k]`: how much the first `k` overrides add to the default
    /// total. One longer than `overrides`.
    prefix: Vec<f64>,
}

impl AxisSizes {
    /// `count` lines, each `default` large.
    pub fn uniform(count: u32, default: f32) -> Self {
        Self {
            count,
            default: clean(default),
            overrides: Vec::new(),
            prefix: vec![0.],
        }
    }

    /// These lines at these sizes; a later size for the same line wins, and
    /// lines past the count are left out.
    pub fn with(mut self, sizes: impl IntoIterator<Item = (u32, f32)>) -> Self {
        let mut all: Vec<(u32, f32)> = self.overrides;
        all.extend(
            sizes
                .into_iter()
                .filter(|(ix, _)| *ix < self.count)
                .map(|(ix, size)| (ix, clean(size))),
        );
        // A stable sort keeps the later of two sizes for a line after the
        // earlier, so keeping the last of each run lets the later win.
        all.sort_by_key(|(ix, _)| *ix);
        let mut kept: Vec<(u32, f32)> = Vec::with_capacity(all.len());
        for (ix, size) in all {
            match kept.last_mut() {
                Some(last) if last.0 == ix => last.1 = size,
                _ => kept.push((ix, size)),
            }
        }
        let default = self.default;
        kept.retain(|(_, size)| *size != default);
        self.overrides = kept;
        self.rebuild_from(0);
        self
    }

    /// Makes line `ix` `size` large: 0 hides it.
    pub fn set(&mut self, ix: u32, size: f32) {
        if ix >= self.count {
            return;
        }
        let size = clean(size);
        let at = self.overrides.partition_point(|(kept, _)| *kept < ix);
        let there = self.overrides.get(at).is_some_and(|(kept, _)| *kept == ix);
        match (there, size == self.default) {
            (true, true) => {
                self.overrides.remove(at);
            }
            (true, false) => self.overrides[at].1 = size,
            (false, true) => return,
            (false, false) => self.overrides.insert(at, (ix, size)),
        }
        self.rebuild_from(at);
    }

    /// How many lines there are.
    pub fn count(&self) -> u32 {
        self.count
    }

    /// The size of a line nobody set.
    pub fn default_size(&self) -> f32 {
        self.default
    }

    /// The lines whose size differs from the default, by index.
    pub fn overrides(&self) -> &[(u32, f32)] {
        &self.overrides
    }

    /// The size of line `ix`; 0 past the last.
    pub fn size(&self, ix: u32) -> f32 {
        if ix >= self.count {
            return 0.;
        }
        match self.overrides.binary_search_by_key(&ix, |(kept, _)| *kept) {
            Ok(at) => self.overrides[at].1,
            Err(_) => self.default,
        }
    }

    /// Whether line `ix` is hidden (0 large).
    pub fn is_hidden(&self, ix: u32) -> bool {
        self.size(ix) <= 0.
    }

    /// Where line `ix` starts, from the start of line 0; `ix` may be the
    /// count, where the last line ends.
    pub fn start(&self, ix: u32) -> f64 {
        let ix = ix.min(self.count);
        let before = self.overrides.partition_point(|(kept, _)| *kept < ix);
        f64::from(ix) * f64::from(self.default) + self.prefix[before]
    }

    /// Where line `ix` ends.
    pub fn end(&self, ix: u32) -> f64 {
        self.start(ix) + f64::from(self.size(ix))
    }

    /// How large all the lines are together.
    pub fn total(&self) -> f64 {
        self.start(self.count)
    }

    /// The line at `offset` from the start of line 0, clamped to the first
    /// and the last line; a hidden line takes no room, so it is never the
    /// answer unless the offset lies past every shown line.
    pub fn index_at(&self, offset: f64) -> u32 {
        let Some(last) = self.count.checked_sub(1) else {
            return 0;
        };
        if offset.is_nan() || offset <= 0. {
            return self.shown_from(0, true).unwrap_or(0);
        }
        if offset >= self.total() {
            return last;
        }
        let default = f64::from(self.default);
        // The overrides that start at or before the offset.
        let starts = |k: usize| {
            let (ix, _) = self.overrides[k];
            f64::from(ix) * default + self.prefix[k]
        };
        let (mut lo, mut hi) = (0, self.overrides.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            if starts(mid) <= offset {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        let (from, base) = match lo.checked_sub(1) {
            None => (0u32, 0.),
            Some(k) => {
                let (ix, size) = self.overrides[k];
                let start = starts(k);
                let end = start + f64::from(size);
                if offset < end {
                    return ix;
                }
                (ix + 1, end)
            }
        };
        if default <= 0. {
            // Past a shown override, only hidden defaults until the next
            // override, which starts later: the offset is past them all.
            return last;
        }
        let ahead = ((offset - base) / default).floor();
        let mut ix = ((f64::from(from) + ahead).min(f64::from(last)) as u32).max(from.min(last));
        // Rounding at a boundary: step to the line that holds the offset.
        if ix > from && self.start(ix) > offset {
            ix -= 1;
        } else if ix < last && self.end(ix) <= offset {
            ix += 1;
        }
        ix
    }

    /// The next shown line after `ix` (`forward`) or before it.
    pub fn next_shown(&self, ix: u32, forward: bool) -> Option<u32> {
        if forward {
            let next = ix.checked_add(1)?;
            self.shown_from(next, true)
        } else {
            let previous = ix.checked_sub(1)?;
            self.shown_from(previous, false)
        }
    }

    /// `ix` if it is shown, or the next shown line from it that way.
    pub fn shown_from(&self, ix: u32, forward: bool) -> Option<u32> {
        if ix >= self.count {
            return if forward {
                None
            } else {
                self.shown_from(self.count.checked_sub(1)?, false)
            };
        }
        if self.default > 0. {
            // Only hidden overrides are in the way: walk the run of them.
            let mut at = ix;
            let mut k = self.overrides.partition_point(|(kept, _)| *kept < at);
            loop {
                match self.overrides.get(k) {
                    Some(&(kept, size)) if kept == at && size <= 0. => {
                        if forward {
                            at = at.checked_add(1)?;
                            if at >= self.count {
                                return None;
                            }
                            k += 1;
                        } else {
                            at = at.checked_sub(1)?;
                            k = k.checked_sub(1).unwrap_or(usize::MAX);
                            if k == usize::MAX {
                                return Some(at);
                            }
                        }
                    }
                    _ => return Some(at),
                }
            }
        }
        // Hidden by default: only the shown overrides are shown.
        let k = self.overrides.partition_point(|(kept, _)| *kept < ix);
        if forward {
            self.overrides[k..]
                .iter()
                .find(|(_, size)| *size > 0.)
                .map(|(kept, _)| *kept)
        } else {
            let end = if self.overrides.get(k).is_some_and(|(kept, _)| *kept == ix) {
                k + 1
            } else {
                k
            };
            self.overrides[..end]
                .iter()
                .rev()
                .find(|(_, size)| *size > 0.)
                .map(|(kept, _)| *kept)
        }
    }

    /// The first and the last shown line.
    pub fn first_shown(&self) -> Option<u32> {
        self.shown_from(0, true)
    }

    pub fn last_shown(&self) -> Option<u32> {
        self.shown_from(self.count.checked_sub(1)?, false)
    }

    /// Steps `steps` shown lines from `ix` that way, stopping at the last.
    pub(crate) fn step_shown(&self, ix: u32, steps: u32, forward: bool) -> u32 {
        let mut at = ix;
        for _ in 0..steps {
            match self.next_shown(at, forward) {
                Some(next) => at = next,
                None => break,
            }
        }
        at
    }

    fn rebuild_from(&mut self, from: usize) {
        self.prefix.truncate(from + 1);
        if self.prefix.is_empty() {
            self.prefix.push(0.);
        }
        let default = f64::from(self.default);
        let mut sum = self.prefix[from];
        for &(_, size) in &self.overrides[from..] {
            sum += f64::from(size) - default;
            self.prefix.push(sum);
        }
    }
}

/// A size as kept: not negative, not NaN.
fn clean(size: f32) -> f32 {
    if size.is_finite() && size > 0. {
        size
    } else {
        0.
    }
}
