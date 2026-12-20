// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! `O(1)` bounded least-recently-used cache backed by [`lru::LruCache`].
//!
//! Supports both entry-count limits and optional total/per-entry byte budgets,
//! always returning evicted or replaced `(K, V)` pairs so callers holding GPU
//! [`gpui_kit::RenderImage`] handles can enqueue them into
//! [`crate::StaleImageQueue`] cleanly.

use std::borrow::Borrow;
use std::fmt;
use std::hash::Hash;
use std::num::NonZeroUsize;

use lru::LruCache;

#[derive(Debug, Clone)]
struct CacheEntry<V> {
    value: V,
    bytes: usize,
}

#[inline]
fn non_zero_cap(cap: usize) -> NonZeroUsize {
    NonZeroUsize::new(cap).unwrap_or(NonZeroUsize::MIN)
}

/// Generic `O(1)` bounded LRU cache with optional byte-budget enforcement.
///
/// Every mutating operation that can evict or replace entries returns the
/// removed `(K, V)` pairs so GPU textures or other managed resources are never
/// silently dropped without cleanup.
pub struct BoundedLru<K, V> {
    inner: LruCache<K, CacheEntry<V>>,
    max_entries: usize,
    max_bytes: Option<usize>,
    max_entry_bytes: Option<usize>,
    total_bytes: usize,
}

impl<K: Eq + Hash + fmt::Debug, V: fmt::Debug> fmt::Debug for BoundedLru<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BoundedLru")
            .field("len", &self.inner.len())
            .field("max_entries", &self.max_entries)
            .field("max_bytes", &self.max_bytes)
            .field("max_entry_bytes", &self.max_entry_bytes)
            .field("total_bytes", &self.total_bytes)
            .finish()
    }
}

impl<K: Eq + Hash + Clone, V: Clone> Clone for BoundedLru<K, V> {
    fn clone(&self) -> Self {
        Self {
            inner: self.inner.clone(),
            max_entries: self.max_entries,
            max_bytes: self.max_bytes,
            max_entry_bytes: self.max_entry_bytes,
            total_bytes: self.total_bytes,
        }
    }
}

impl<K: Eq + Hash, V> BoundedLru<K, V> {
    /// Creates an LRU cache holding at most `max_entries` items (clamped to `>= 1`).
    pub fn new(max_entries: usize) -> Self {
        let cap = max_entries.max(1);
        Self {
            inner: LruCache::new(non_zero_cap(cap)),
            max_entries: cap,
            max_bytes: None,
            max_entry_bytes: None,
            total_bytes: 0,
        }
    }

    /// Creates an LRU cache bounded by both `max_entries` (`>= 1`) and `max_bytes`.
    pub fn with_byte_budget(max_entries: usize, max_bytes: usize) -> Self {
        let mut cache = Self::new(max_entries);
        cache.max_bytes = Some(max_bytes);
        cache
    }

    /// Sets an optional maximum byte size for any single cached entry.
    ///
    /// Entries whose byte weight exceeds this cap are not retained in the cache.
    pub fn with_max_entry_bytes(mut self, max_entry_bytes: usize) -> Self {
        self.max_entry_bytes = Some(max_entry_bytes);
        self
    }

    /// Number of entries currently resident in the cache.
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Returns `true` when the cache contains zero entries.
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Configured maximum number of entries.
    pub fn max_entries(&self) -> usize {
        self.max_entries
    }

    /// Configured total byte budget, if any.
    pub fn max_bytes(&self) -> Option<usize> {
        self.max_bytes
    }

    /// Configured maximum single-entry byte cap, if any.
    pub fn max_entry_bytes(&self) -> Option<usize> {
        self.max_entry_bytes
    }

    /// Sum of tracked byte weights of all entries currently in the cache.
    pub fn total_bytes(&self) -> usize {
        self.total_bytes
    }

    /// Returns `true` if `key` exists without changing LRU recency.
    pub fn contains<Q>(&self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.inner.contains(key)
    }

    /// Looks up `key` without perturbing LRU recency.
    pub fn peek<Q>(&self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.inner.peek(key).map(|entry| &entry.value)
    }

    /// Mutably looks up `key` without perturbing LRU recency.
    pub fn peek_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.inner.peek_mut(key).map(|entry| &mut entry.value)
    }

    /// Peeks at the least-recently-used `(key, value)` pair without modifying order.
    pub fn peek_lru(&self) -> Option<(&K, &V)> {
        self.inner.peek_lru().map(|(k, entry)| (k, &entry.value))
    }

    /// Looks up `key` and promotes it to most-recently-used in `O(1)`.
    pub fn get<Q>(&mut self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.inner.get(key).map(|entry| &entry.value)
    }

    /// Mutably looks up `key` and promotes it to most-recently-used in `O(1)`.
    pub fn get_mut<Q>(&mut self, key: &Q) -> Option<&mut V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.inner.get_mut(key).map(|entry| &mut entry.value)
    }

    /// Promotes `key` to most-recently-used if present, returning whether it existed.
    pub fn promote<Q>(&mut self, key: &Q) -> bool
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.inner.promote(key)
    }

    /// Inserts or replaces `key` with zero tracked byte weight, returning any
    /// replaced or capacity-evicted `(K, V)` pairs.
    pub fn put(&mut self, key: K, value: V) -> Vec<(K, V)> {
        self.put_with_bytes(key, value, 0)
    }

    /// Inserts or replaces `key` with explicit `bytes` weight, evicting LRU entries
    /// as needed to satisfy both entry capacity and byte budget.
    ///
    /// If `bytes` exceeds [`Self::max_entry_bytes`] or [`Self::max_bytes`], the new
    /// entry is not inserted (and any existing entry for `key` is removed and returned).
    pub fn put_with_bytes(&mut self, key: K, value: V, bytes: usize) -> Vec<(K, V)> {
        let mut evicted = Vec::new();

        if let Some((old_key, old_entry)) = self.inner.pop_entry(&key) {
            self.total_bytes = self.total_bytes.saturating_sub(old_entry.bytes);
            evicted.push((old_key, old_entry.value));
        }

        let exceeds_single = self.max_entry_bytes.is_some_and(|cap| bytes > cap);
        let exceeds_budget = self.max_bytes.is_some_and(|cap| bytes > cap);
        if exceeds_single || exceeds_budget {
            return evicted;
        }

        while self.inner.len() >= self.max_entries
            || self
                .max_bytes
                .is_some_and(|limit| self.total_bytes.saturating_add(bytes) > limit)
        {
            let Some((ev_key, ev_entry)) = self.inner.pop_lru() else {
                break;
            };
            self.total_bytes = self.total_bytes.saturating_sub(ev_entry.bytes);
            evicted.push((ev_key, ev_entry.value));
        }

        if let Some((ev_key, ev_entry)) = self.inner.push(key, CacheEntry { value, bytes }) {
            self.total_bytes = self.total_bytes.saturating_sub(ev_entry.bytes);
            evicted.push((ev_key, ev_entry.value));
        }
        self.total_bytes = self.total_bytes.saturating_add(bytes);
        evicted
    }

    /// Removes `key` in `O(1)` and returns its value if present.
    pub fn remove<Q>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        self.remove_entry(key).map(|(_, v)| v)
    }

    /// Removes `key` in `O(1)` and returns its `(K, V)` pair if present.
    pub fn remove_entry<Q>(&mut self, key: &Q) -> Option<(K, V)>
    where
        K: Borrow<Q>,
        Q: Hash + Eq + ?Sized,
    {
        let (k, entry) = self.inner.pop_entry(key)?;
        self.total_bytes = self.total_bytes.saturating_sub(entry.bytes);
        Some((k, entry.value))
    }

    /// Removes and returns the least-recently-used `(K, V)` pair in `O(1)`.
    pub fn pop_lru(&mut self) -> Option<(K, V)> {
        let (k, entry) = self.inner.pop_lru()?;
        self.total_bytes = self.total_bytes.saturating_sub(entry.bytes);
        Some((k, entry.value))
    }

    /// Changes the entry capacity (`>= 1`), returning any LRU entries evicted by shrinking.
    pub fn resize(&mut self, max_entries: usize) -> Vec<(K, V)> {
        let cap = max_entries.max(1);
        let mut evicted = Vec::new();
        while self.inner.len() > cap {
            let Some((k, entry)) = self.inner.pop_lru() else {
                break;
            };
            self.total_bytes = self.total_bytes.saturating_sub(entry.bytes);
            evicted.push((k, entry.value));
        }
        self.max_entries = cap;
        self.inner.resize(non_zero_cap(cap));
        evicted
    }

    /// Updates the optional total byte budget, evicting LRU entries until satisfied.
    pub fn set_byte_budget(&mut self, max_bytes: Option<usize>) -> Vec<(K, V)> {
        self.max_bytes = max_bytes;
        let mut evicted = Vec::new();
        if let Some(limit) = max_bytes {
            while self.total_bytes > limit {
                let Some((k, entry)) = self.inner.pop_lru() else {
                    break;
                };
                self.total_bytes = self.total_bytes.saturating_sub(entry.bytes);
                evicted.push((k, entry.value));
            }
        }
        evicted
    }

    /// Retains only entries matching `keep`, preserving relative LRU order and
    /// returning all removed `(K, V)` pairs.
    pub fn retain(&mut self, mut keep: impl FnMut(&K, &mut V) -> bool) -> Vec<(K, V)> {
        let mut kept = Vec::with_capacity(self.inner.len());
        let mut evicted = Vec::new();

        while let Some((k, mut entry)) = self.inner.pop_mru() {
            if keep(&k, &mut entry.value) {
                kept.push((k, entry));
            } else {
                self.total_bytes = self.total_bytes.saturating_sub(entry.bytes);
                evicted.push((k, entry.value));
            }
        }

        for (k, entry) in kept.into_iter().rev() {
            let _ = self.inner.push(k, entry);
        }

        evicted
    }

    /// Removes every entry from the cache and returns them in LRU-to-MRU order.
    pub fn clear(&mut self) -> Vec<(K, V)> {
        let mut drained = Vec::with_capacity(self.inner.len());
        while let Some((k, entry)) = self.inner.pop_lru() {
            drained.push((k, entry.value));
        }
        self.total_bytes = 0;
        drained
    }

    /// Iterates over cached `(key, value)` pairs from most-recently-used to least-recently-used.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> {
        self.inner.iter().map(|(k, entry)| (k, &entry.value))
    }

    /// Iterates over cached values from most-recently-used to least-recently-used.
    pub fn values(&self) -> impl Iterator<Item = &V> {
        self.inner.iter().map(|(_, entry)| &entry.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evicts_least_recently_used_and_returns_evicted_pairs() {
        let mut cache: BoundedLru<String, usize> = BoundedLru::new(2);
        assert!(cache.is_empty());
        assert!(cache.put("a".into(), 1).is_empty());
        assert!(cache.put("b".into(), 2).is_empty());
        assert_eq!(cache.len(), 2);

        // `peek` must not perturb recency; `get` must promote "a" above "b".
        assert_eq!(cache.peek("a"), Some(&1));
        assert_eq!(cache.peek_lru(), Some((&"a".to_string(), &1)));
        assert_eq!(cache.get("a"), Some(&1));
        assert_eq!(cache.peek_lru(), Some((&"b".to_string(), &2)));

        let evicted = cache.put("c".into(), 3);
        assert_eq!(evicted, vec![("b".to_string(), 2)]);
        assert!(!cache.contains("b"));
        assert_eq!(cache.peek("a"), Some(&1));
        assert_eq!(cache.peek("c"), Some(&3));

        // Replacing an existing key returns its previous value without evicting others.
        let replaced = cache.put("a".into(), 10);
        assert_eq!(replaced, vec![("a".to_string(), 1)]);
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.peek("a"), Some(&10));
        assert_eq!(cache.peek("c"), Some(&3));

        assert_eq!(cache.remove("c"), Some(3));
        assert_eq!(cache.len(), 1);
        let cleared = cache.clear();
        assert_eq!(cleared, vec![("a".to_string(), 10)]);
        assert!(cache.is_empty());
    }

    #[test]
    fn enforces_byte_budget_and_single_entry_limit() {
        let mut cache = BoundedLru::<String, Vec<u8>>::with_byte_budget(10, 100)
            .with_max_entry_bytes(60);

        assert!(cache.put_with_bytes("a".into(), vec![1; 40], 40).is_empty());
        assert!(cache.put_with_bytes("b".into(), vec![2; 40], 40).is_empty());
        assert_eq!(cache.total_bytes(), 80);

        // Touch "a" so "b" is evicted when "c" (40 bytes) arrives (80 + 40 > 100).
        assert!(cache.get("a").is_some());
        let evicted = cache.put_with_bytes("c".into(), vec![3; 40], 40);
        assert_eq!(evicted.len(), 1);
        assert_eq!(evicted[0].0, "b");
        assert_eq!(cache.total_bytes(), 80);

        // Single entry exceeding max_entry_bytes is skipped; replacing an existing key removes it.
        let rejected = cache.put_with_bytes("a".into(), vec![9; 61], 61);
        assert_eq!(rejected.len(), 1);
        assert_eq!(rejected[0].0, "a");
        assert!(!cache.contains("a"));
        assert_eq!(cache.total_bytes(), 40);

        // Shrinking byte budget evicts oldest entries.
        assert!(cache.put_with_bytes("d".into(), vec![4; 30], 30).is_empty());
        assert_eq!(cache.total_bytes(), 70);
        let budget_evicted = cache.set_byte_budget(Some(35));
        assert_eq!(budget_evicted.len(), 1);
        assert_eq!(budget_evicted[0].0, "c");
        assert_eq!(cache.total_bytes(), 30);
    }

    #[test]
    fn retain_and_resize_preserve_lru_order_and_track_bytes() {
        let mut cache = BoundedLru::<String, usize>::with_byte_budget(5, 500);
        for (idx, key) in ["k1", "k2", "k3", "k4"].into_iter().enumerate() {
            assert!(cache.put_with_bytes(key.into(), idx + 1, 10).is_empty());
        }
        assert_eq!(cache.total_bytes(), 40);

        // Retain even values only -> keeps k2 (2) and k4 (4), preserving k4 MRU > k2 LRU.
        let removed = cache.retain(|_, v| *v % 2 == 0);
        assert_eq!(removed.len(), 2);
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.total_bytes(), 20);
        let order: Vec<&str> = cache.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(order, vec!["k4", "k2"]);

        // Resize down to 1 must evict k2 (LRU) and keep k4 (MRU).
        let shrunk = cache.resize(1);
        assert_eq!(shrunk, vec![("k2".to_string(), 2)]);
        assert_eq!(cache.len(), 1);
        assert_eq!(cache.total_bytes(), 10);
        assert_eq!(cache.peek("k4"), Some(&4));
    }

    #[test]
    fn zero_capacity_clamps_to_one_without_panicking() {
        let mut cache: BoundedLru<u32, u32> = BoundedLru::new(0);
        assert_eq!(cache.max_entries(), 1);
        assert!(cache.put(1, 10).is_empty());
        assert_eq!(cache.put(2, 20), vec![(1, 10)]);
        assert_eq!(cache.len(), 1);
    }
}
