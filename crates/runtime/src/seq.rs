// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Monotonic request-generation guards for discarding stale out-of-order async responses.
//!
//! Replaces dozens of ad-hoc `*_seq: u64` fields across NCL (`ContentTab`, `Discover`, etc.)
//! and NSL (`ConsoleState`, `DiagnosticsView`, etc.) with type-safe [`SeqToken`] guards.

use std::borrow::Borrow;
use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::sync::atomic::{AtomicU64, Ordering};

/// Opaque monotonic generation token issued by [`SeqGuard`], [`AtomicSeqGuard`], or
/// [`KeyedSeqGuard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SeqToken(u64);

impl SeqToken {
    /// Underlying raw monotonic counter value (always non-zero when issued by a guard).
    pub const fn raw(self) -> u64 {
        self.0
    }
}

impl fmt::Display for SeqToken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

const MAX_ATOMIC_GEN: u64 = u64::MAX >> 1;

#[inline]
const fn advance_nonzero(value: u64) -> u64 {
    let next = value.wrapping_add(1);
    if next == 0 { 1 } else { next }
}

#[inline]
const fn advance_nonzero_63(value: u64) -> u64 {
    let next = value.wrapping_add(1) & MAX_ATOMIC_GEN;
    if next == 0 { 1 } else { next }
}

/// Single-threaded monotonic generation guard for UI views and state structs.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct SeqGuard {
    current: u64,
    active: bool,
}

impl SeqGuard {
    /// Construct a fresh inactive guard.
    pub const fn new() -> Self {
        Self {
            current: 0,
            active: false,
        }
    }

    /// Advance the generation and return a fresh [`SeqToken`].
    ///
    /// All previously issued tokens immediately fail [`Self::is_current`].
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> SeqToken {
        self.current = advance_nonzero(self.current);
        self.active = true;
        SeqToken(self.current)
    }

    /// Returns `true` if `token` matches the currently active generation.
    pub const fn is_current(&self, token: SeqToken) -> bool {
        self.active && self.current == token.0
    }

    /// Invalidate all previously issued tokens without issuing a new active token.
    pub fn invalidate(&mut self) {
        self.current = advance_nonzero(self.current);
        self.active = false;
    }

    /// Return the currently active [`SeqToken`], or `None` if freshly created or invalidated.
    pub const fn current(&self) -> Option<SeqToken> {
        if self.active {
            Some(SeqToken(self.current))
        } else {
            None
        }
    }

    /// Returns `true` if an uninvalidated generation is currently active.
    pub const fn is_active(&self) -> bool {
        self.active
    }
}

/// Thread-safe lock-free monotonic generation guard (useful for backend global state such as
/// P2P session generations or LAN scanner stop counters).
#[derive(Debug, Default)]
pub struct AtomicSeqGuard {
    /// Encodes the 63-bit monotonic generation in bits `1..64` and the `active` flag in bit `0`.
    packed: AtomicU64,
}

impl AtomicSeqGuard {
    const ACTIVE_BIT: u64 = 1;

    /// Construct a fresh inactive atomic guard.
    pub const fn new() -> Self {
        Self {
            packed: AtomicU64::new(0),
        }
    }

    /// Atomically advance the generation and return the new active [`SeqToken`].
    pub fn next(&self) -> SeqToken {
        let mut prev = self.packed.load(Ordering::Relaxed);
        loop {
            let next_gen = advance_nonzero_63(prev >> 1);
            let desired = (next_gen << 1) | Self::ACTIVE_BIT;
            match self.packed.compare_exchange_weak(
                prev,
                desired,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => return SeqToken(next_gen),
                Err(actual) => prev = actual,
            }
        }
    }

    /// Atomically invalidate all previously issued tokens.
    pub fn invalidate(&self) {
        let mut prev = self.packed.load(Ordering::Relaxed);
        loop {
            let next_gen = advance_nonzero_63(prev >> 1);
            let desired = next_gen << 1;
            match self.packed.compare_exchange_weak(
                prev,
                desired,
                Ordering::AcqRel,
                Ordering::Relaxed,
            ) {
                Ok(_) => return,
                Err(actual) => prev = actual,
            }
        }
    }

    /// Returns `true` if `token` is still the active generation.
    pub fn is_current(&self, token: SeqToken) -> bool {
        let state = self.packed.load(Ordering::Acquire);
        (state & Self::ACTIVE_BIT) != 0 && (state >> 1) == token.0
    }

    /// Return the currently active [`SeqToken`], or `None` if inactive/invalidated.
    pub fn current(&self) -> Option<SeqToken> {
        let state = self.packed.load(Ordering::Acquire);
        if (state & Self::ACTIVE_BIT) != 0 {
            Some(SeqToken(state >> 1))
        } else {
            None
        }
    }
}

/// Per-key monotonic generation guard for per-tab, per-node, or per-operation async tracking.
///
/// Uses a single shared monotonic counter across all keys so removing or invalidating a key
/// frees its map entry immediately and can never suffer ABA token reuse if the key is recreated.
#[derive(Debug, Clone)]
pub struct KeyedSeqGuard<K> {
    next_id: u64,
    active: HashMap<K, SeqToken>,
}

impl<K> Default for KeyedSeqGuard<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K> KeyedSeqGuard<K> {
    /// Construct an empty keyed guard.
    pub fn new() -> Self {
        Self {
            next_id: 0,
            active: HashMap::new(),
        }
    }

    /// Number of keys with an active generation token.
    pub fn len(&self) -> usize {
        self.active.len()
    }

    /// Returns `true` when no keys currently hold an active token.
    pub fn is_empty(&self) -> bool {
        self.active.is_empty()
    }

    /// Invalidate all active keys while keeping the monotonic counter advancing.
    pub fn invalidate_all(&mut self) {
        self.active.clear();
    }
}

impl<K: Eq + Hash> KeyedSeqGuard<K> {
    /// Issue a fresh monotonic [`SeqToken`] for `key`, superseding any previous token for it.
    pub fn next(&mut self, key: K) -> SeqToken {
        self.next_id = advance_nonzero(self.next_id);
        let token = SeqToken(self.next_id);
        self.active.insert(key, token);
        token
    }

    /// Returns `true` if `token` is the active generation for `key`.
    pub fn is_current<Q>(&self, key: &Q, token: SeqToken) -> bool
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.active.get(key) == Some(&token)
    }

    /// Return the active [`SeqToken`] for `key`, if any.
    pub fn current<Q>(&self, key: &Q) -> Option<SeqToken>
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.active.get(key).copied()
    }

    /// Invalidate `key` (and reclaim its entry). Returns `true` if `key` had an active token.
    pub fn invalidate<Q>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Eq + Hash + ?Sized,
    {
        self.active.remove(key).is_some()
    }

    /// Retain only keys matching `predicate`, invalidating all dropped keys.
    pub fn retain(&mut self, mut predicate: impl FnMut(&K) -> bool) {
        self.active.retain(|k, _| predicate(k));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraparound_never_issues_zero_for_seq_or_atomic_guard() {
        let mut seq = SeqGuard {
            current: u64::MAX,
            active: false,
        };
        let tok = seq.next();
        assert_eq!(tok.raw(), 1);
        assert!(seq.is_current(tok));

        let atomic = AtomicSeqGuard {
            packed: AtomicU64::new(MAX_ATOMIC_GEN << 1),
        };
        let atomic_tok = atomic.next();
        assert_eq!(atomic_tok.raw(), 1);
        assert!(atomic.is_current(atomic_tok));
    }
}
