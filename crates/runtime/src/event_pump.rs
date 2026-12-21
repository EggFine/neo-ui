// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Bounded, backpressure-aware, coalescing event pump for delivering backend updates to GPUI.
//!
//! Replaces unbounded `mpsc` channels so high-frequency game logs or 1Hz telemetry bursts never
//! grow memory without bound and never starve the GPUI foreground frame loop.

use std::collections::HashSet;
use std::fmt;
use std::hash::Hash;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use gpui_kit::{Context, Task};
use tokio::sync::mpsc;
use tokio::sync::mpsc::error::TrySendError;

/// Configuration for a bounded [`EventPump`], built with
/// [`EventPumpConfig::new`] or [`EventPumpConfig::default`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct EventPumpConfig {
    /// Maximum buffered events before [`EventSender::try_send`] applies backpressure.
    pub capacity: usize,
    /// Maximum number of events drained per tick/batch to keep GPUI frame times bounded.
    pub max_batch: usize,
}

impl Default for EventPumpConfig {
    fn default() -> Self {
        Self {
            capacity: 512,
            max_batch: 64,
        }
    }
}

impl EventPumpConfig {
    /// Create a validated config with `capacity >= 1` and `max_batch >= 1`.
    pub const fn new(capacity: usize, max_batch: usize) -> Self {
        Self {
            capacity: if capacity == 0 { 1 } else { capacity },
            max_batch: if max_batch == 0 { 1 } else { max_batch },
        }
    }
}

/// Failure returned by non-blocking [`EventSender::try_send`].
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum PushError<E> {
    /// The bounded buffer is full; the event was not queued and the drop counter was incremented.
    Full(E),
    /// The receiving [`EventPump`] has been dropped.
    Closed(E),
}

impl<E> PushError<E> {
    /// Returns `true` if the channel was full (backpressure).
    pub fn is_full(&self) -> bool {
        matches!(self, Self::Full(_))
    }

    /// Returns `true` if the receiver was dropped.
    pub fn is_closed(&self) -> bool {
        matches!(self, Self::Closed(_))
    }

    /// Recover the rejected event payload.
    pub fn into_inner(self) -> E {
        match self {
            Self::Full(ev) | Self::Closed(ev) => ev,
        }
    }
}

impl<E> fmt::Display for PushError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Full(_) => f.write_str("event pump channel is full"),
            Self::Closed(_) => f.write_str("event pump receiver is closed"),
        }
    }
}

impl<E: fmt::Debug> std::error::Error for PushError<E> {}

/// A bounded batch of events drained in one tick, together with backpressure lag metadata.
///
/// The pump makes these; [`EventBatch::new`] makes one to hand a batch
/// handler in a test.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct EventBatch<E> {
    /// Events collected in FIFO arrival order (at most `max_batch`).
    pub events: Vec<E>,
    /// Number of events dropped via non-blocking [`EventSender::try_send`] since the prior batch.
    pub dropped_since_last: u64,
}

impl<E> EventBatch<E> {
    /// A batch of `events`, none dropped before it.
    pub fn new(events: Vec<E>) -> Self {
        Self {
            events,
            dropped_since_last: 0,
        }
    }

    /// How many events were dropped since the batch before it.
    pub fn with_dropped_since_last(mut self, dropped: u64) -> Self {
        self.dropped_since_last = dropped;
        self
    }

    /// Number of events in this batch.
    pub fn len(&self) -> usize {
        self.events.len()
    }

    /// Returns `true` when `events` is empty.
    pub fn is_empty(&self) -> bool {
        self.events.is_empty()
    }

    /// Returns `true` if any events were dropped due to backpressure since the previous batch.
    pub fn has_dropped(&self) -> bool {
        self.dropped_since_last > 0
    }

    /// Consume the batch and return the raw event vector.
    pub fn into_events(self) -> Vec<E> {
        self.events
    }

    /// Coalesce events sharing the same `Some(key)`, keeping only the latest occurrence of each
    /// key while preserving relative order and leaving `None`-keyed events untouched.
    pub fn coalesce_latest_by<K>(self, mut key_fn: impl FnMut(&E) -> Option<K>) -> Self
    where
        K: Eq + Hash,
    {
        if self.events.len() <= 1 {
            return self;
        }
        let mut seen = HashSet::new();
        let mut kept: Vec<E> = self
            .events
            .into_iter()
            .rev()
            .filter(|event| match key_fn(event) {
                Some(key) => seen.insert(key),
                None => true,
            })
            .collect();
        kept.reverse();
        Self {
            events: kept,
            dropped_since_last: self.dropped_since_last,
        }
    }
}

#[derive(Debug, Default)]
struct PumpMetrics {
    dropped_since_last: AtomicU64,
    total_dropped: AtomicU64,
}

impl PumpMetrics {
    fn record_drop(&self) {
        self.dropped_since_last.fetch_add(1, Ordering::Relaxed);
        self.total_dropped.fetch_add(1, Ordering::Relaxed);
    }

    fn take_dropped_since_last(&self) -> u64 {
        self.dropped_since_last.swap(0, Ordering::AcqRel)
    }

    fn total_dropped(&self) -> u64 {
        self.total_dropped.load(Ordering::Relaxed)
    }
}

/// Cloneable producer handle feeding events into a bounded [`EventPump`].
#[derive(Debug)]
pub struct EventSender<E> {
    tx: mpsc::Sender<E>,
    metrics: Arc<PumpMetrics>,
    capacity: usize,
}

impl<E> Clone for EventSender<E> {
    fn clone(&self) -> Self {
        Self {
            tx: self.tx.clone(),
            metrics: Arc::clone(&self.metrics),
            capacity: self.capacity,
        }
    }
}

impl<E> EventSender<E> {
    /// Attempt to enqueue an event without blocking.
    ///
    /// Returns [`PushError::Full`] and increments the backpressure drop counter when the bounded
    /// buffer is full, preventing unbounded memory growth during bursts.
    pub fn try_send(&self, event: E) -> Result<(), PushError<E>> {
        match self.tx.try_send(event) {
            Ok(()) => Ok(()),
            Err(TrySendError::Full(ev)) => {
                self.metrics.record_drop();
                Err(PushError::Full(ev))
            }
            Err(TrySendError::Closed(ev)) => Err(PushError::Closed(ev)),
        }
    }

    /// Asynchronously enqueue an event, awaiting channel capacity (true async backpressure).
    pub async fn send(&self, event: E) -> Result<(), E> {
        self.tx.send(event).await.map_err(|err| err.0)
    }

    /// Returns `true` if the receiving [`EventPump`] has been dropped.
    pub fn is_closed(&self) -> bool {
        self.tx.is_closed()
    }

    /// Configured bounded channel capacity.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Lifetime count of events rejected by non-blocking [`Self::try_send`] backpressure.
    pub fn total_dropped(&self) -> u64 {
        self.metrics.total_dropped()
    }
}

/// Bounded, batched event consumer designed for driving GPUI foreground updates.
#[derive(Debug)]
pub struct EventPump<E> {
    rx: mpsc::Receiver<E>,
    metrics: Arc<PumpMetrics>,
    config: EventPumpConfig,
}

impl<E> EventPump<E> {
    /// Construct a paired `(EventSender<E>, EventPump<E>)` with the given [`EventPumpConfig`].
    pub fn channel(config: EventPumpConfig) -> (EventSender<E>, Self) {
        let normalized = EventPumpConfig::new(config.capacity, config.max_batch);
        let (tx, rx) = mpsc::channel(normalized.capacity);
        let metrics = Arc::new(PumpMetrics::default());
        let sender = EventSender {
            tx,
            metrics: Arc::clone(&metrics),
            capacity: normalized.capacity,
        };
        let pump = Self {
            rx,
            metrics,
            config: normalized,
        };
        (sender, pump)
    }

    /// Convenience constructor from raw `capacity` and `max_batch` limits.
    pub fn bounded(capacity: usize, max_batch: usize) -> (EventSender<E>, Self) {
        Self::channel(EventPumpConfig::new(capacity, max_batch))
    }

    /// Active pump configuration.
    pub fn config(&self) -> EventPumpConfig {
        self.config
    }

    /// Lifetime count of events dropped due to non-blocking backpressure.
    pub fn total_dropped(&self) -> u64 {
        self.metrics.total_dropped()
    }

    /// Close the receiving end without dropping buffered items already queued.
    pub fn close(&mut self) {
        self.rx.close();
    }

    /// Await the next event, then greedily drain up to `max_batch` immediately available events.
    ///
    /// Returns `None` once all [`EventSender`]s are dropped and buffered items are exhausted.
    /// Safe to await on GPUI's foreground executor (does not require a Tokio reactor).
    pub async fn recv_batch(&mut self) -> Option<EventBatch<E>> {
        let first = self.rx.recv().await?;
        let mut events = Vec::with_capacity(self.config.max_batch.min(64));
        events.push(first);
        while events.len() < self.config.max_batch {
            match self.rx.try_recv() {
                Ok(next) => events.push(next),
                Err(_) => break,
            }
        }
        let dropped_since_last = self.metrics.take_dropped_since_last();
        Some(EventBatch {
            events,
            dropped_since_last,
        })
    }

    /// Await and drain a batch up to `max_batch`, then coalesce duplicate keyed events keeping
    /// only the latest occurrence of each `Some(key)`.
    pub async fn recv_coalesced_batch<K>(
        &mut self,
        key_fn: impl FnMut(&E) -> Option<K>,
    ) -> Option<EventBatch<E>>
    where
        K: Eq + Hash,
    {
        self.recv_batch()
            .await
            .map(|batch| batch.coalesce_latest_by(key_fn))
    }

    /// Non-blocking drain of up to `max_batch` currently queued events.
    pub fn try_drain_batch(&mut self) -> EventBatch<E> {
        let mut events = Vec::new();
        while events.len() < self.config.max_batch {
            match self.rx.try_recv() {
                Ok(next) => events.push(next),
                Err(_) => break,
            }
        }
        let dropped_since_last = self.metrics.take_dropped_since_last();
        EventBatch {
            events,
            dropped_since_last,
        }
    }

    /// Drive this pump inside a GPUI entity foreground task, invoking `on_batch` for each drained
    /// [`EventBatch<E>`] until all senders disconnect or the entity is released.
    pub fn spawn_on_gpui<V, F>(mut self, cx: &mut Context<V>, mut on_batch: F) -> Task<()>
    where
        E: Send + 'static,
        V: 'static,
        F: FnMut(&mut V, EventBatch<E>, &mut Context<V>) + 'static,
    {
        cx.spawn(async move |this, cx| {
            while let Some(batch) = self.recv_batch().await {
                if this
                    .update(cx, |view, cx| on_batch(view, batch, cx))
                    .is_err()
                {
                    tracing::trace!("event pump stopping: target GPUI entity released");
                    break;
                }
            }
        })
    }

    /// Drive this pump inside a GPUI entity foreground task with per-batch latest-key coalescing.
    pub fn spawn_coalesced_on_gpui<V, K, KeyFn, OnBatch>(
        mut self,
        cx: &mut Context<V>,
        mut key_fn: KeyFn,
        mut on_batch: OnBatch,
    ) -> Task<()>
    where
        E: Send + 'static,
        V: 'static,
        K: Eq + Hash,
        KeyFn: FnMut(&E) -> Option<K> + 'static,
        OnBatch: FnMut(&mut V, EventBatch<E>, &mut Context<V>) + 'static,
    {
        cx.spawn(async move |this, cx| {
            while let Some(batch) = self.recv_coalesced_batch(&mut key_fn).await {
                if this
                    .update(cx, |view, cx| on_batch(view, batch, cx))
                    .is_err()
                {
                    tracing::trace!("coalesced event pump stopping: target GPUI entity released");
                    break;
                }
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_clamps_zero_bounds() {
        let cfg = EventPumpConfig::new(0, 0);
        assert_eq!(cfg.capacity, 1);
        assert_eq!(cfg.max_batch, 1);

        let (tx, pump) = EventPump::<u8>::channel(cfg);
        assert_eq!(tx.capacity(), 1);
        assert_eq!(pump.config(), EventPumpConfig::new(1, 1));
    }
}
