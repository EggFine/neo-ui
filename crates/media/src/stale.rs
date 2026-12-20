// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Unified thread-safe GPU [`gpui_kit::RenderImage`] drop queue.
//!
//! Evicted or replaced GPU textures cannot be safely released from background
//! threads because GPUI's sprite atlas is owned by the UI [`gpui_kit::Window`].
//! [`StaleImageQueue`] collects evicted [`Arc<RenderImage>`] handles with
//! pointer-identity deduplication and defers handles that are still referenced
//! by an active view (`Arc::strong_count > 1`) until a subsequent frame rather
//! than discarding them (which would permanently leak VRAM) or evicting them
//! mid-frame (which would cause texture re-upload thrashing).

use std::collections::VecDeque;
use std::sync::Arc;

use gpui_kit::{RenderImage, Window};
use parking_lot::Mutex;

/// Default upper bound on deferred [`RenderImage`] handles retained in a queue.
pub const DEFAULT_STALE_QUEUE_CAP: usize = 2048;

static GLOBAL_STALE_QUEUE: StaleImageQueue = StaleImageQueue::new();

/// Thread-safe, pointer-deduplicated GPU [`RenderImage`] drop queue.
#[derive(Debug)]
pub struct StaleImageQueue {
    queue: Mutex<VecDeque<Arc<RenderImage>>>,
    max_deferred: usize,
}

impl Default for StaleImageQueue {
    fn default() -> Self {
        Self::new()
    }
}

impl StaleImageQueue {
    /// Creates an empty queue with the default capacity ([`DEFAULT_STALE_QUEUE_CAP`]).
    pub const fn new() -> Self {
        Self {
            queue: Mutex::new(VecDeque::new()),
            max_deferred: DEFAULT_STALE_QUEUE_CAP,
        }
    }

    /// Creates an empty queue bounded to `max_deferred` handles (clamped to `>= 1`).
    pub fn with_capacity(max_deferred: usize) -> Self {
        let cap = max_deferred.max(1);
        Self {
            queue: Mutex::new(VecDeque::with_capacity(cap.min(256))),
            max_deferred: cap,
        }
    }

    /// Returns the process-wide fallback [`StaleImageQueue`] for static caches and
    /// orphaned views dropped without a live [`Window`].
    pub fn global() -> &'static Self {
        &GLOBAL_STALE_QUEUE
    }

    /// Maximum number of deferred handles retained in this queue.
    pub fn capacity(&self) -> usize {
        self.max_deferred
    }

    /// Number of handles currently queued for GPU release.
    pub fn len(&self) -> usize {
        self.queue.lock().len()
    }

    /// Returns `true` when no handles are waiting for release.
    pub fn is_empty(&self) -> bool {
        self.queue.lock().is_empty()
    }

    /// Returns `true` if `target` is currently queued (checked by `Arc::ptr_eq`).
    pub fn contains(&self, target: &Arc<RenderImage>) -> bool {
        self.queue
            .lock()
            .iter()
            .any(|existing| Arc::ptr_eq(existing, target))
    }

    /// Enqueues a single evicted or replaced [`RenderImage`] for GPU release,
    /// deduplicating by pointer identity and enforcing the configured cap.
    pub fn enqueue(&self, image: Arc<RenderImage>) {
        let mut queue = self.queue.lock();
        push_unique_bounded(&mut queue, image, self.max_deferred);
    }

    /// Enqueues an optional [`RenderImage`] when `Some`.
    pub fn enqueue_opt(&self, image: Option<Arc<RenderImage>>) {
        if let Some(img) = image {
            self.enqueue(img);
        }
    }

    /// Enqueues a batch of evicted [`RenderImage`] handles under a single lock acquisition.
    pub fn enqueue_many<I>(&self, images: I)
    where
        I: IntoIterator<Item = Arc<RenderImage>>,
    {
        let mut iter = images.into_iter().peekable();
        if iter.peek().is_none() {
            return;
        }
        let mut queue = self.queue.lock();
        for img in iter {
            push_unique_bounded(&mut queue, img, self.max_deferred);
        }
    }

    /// Partitions queued handles into those safe to drop now (`Arc::strong_count <= 1`)
    /// and those still held externally (`Arc::strong_count > 1`).
    ///
    /// Shared handles are re-queued (deduplicated and bounded by `capacity`) so they
    /// will be released on a later frame once external owners drop. Any overflow past
    /// `capacity` is returned in the ready list so the deferred queue never grows
    /// without bound.
    pub fn take_ready_for_drop(&self) -> Vec<Arc<RenderImage>> {
        let pending = {
            let mut queue = self.queue.lock();
            if queue.is_empty() {
                return Vec::new();
            }
            std::mem::take(&mut *queue)
        };

        let mut ready = Vec::new();
        let mut deferred = VecDeque::new();
        for image in pending {
            if Arc::strong_count(&image) <= 1 {
                ready.push(image);
            } else {
                deferred.push_back(image);
            }
        }

        while deferred.len() > self.max_deferred {
            if let Some(overflow) = deferred.pop_front() {
                ready.push(overflow);
            }
        }

        if !deferred.is_empty() {
            let mut queue = self.queue.lock();
            for image in deferred {
                if !queue.iter().any(|existing| Arc::ptr_eq(existing, &image)) {
                    if queue.len() >= self.max_deferred
                        && let Some(evicted) = queue.pop_front()
                    {
                        ready.push(evicted);
                    }
                    queue.push_back(image);
                }
            }
        }

        ready
    }

    /// Drains all ready handles (`Arc::strong_count <= 1`) into `drop_fn`,
    /// re-queueing shared handles for a later pass. Returns the number dropped.
    pub fn drain_with(&self, mut drop_fn: impl FnMut(Arc<RenderImage>)) -> usize {
        let ready = self.take_ready_for_drop();
        let count = ready.len();
        for image in ready {
            drop_fn(image);
        }
        count
    }

    /// Releases all ready queued GPU textures on `window` via [`Window::drop_image`],
    /// re-queueing handles with `Arc::strong_count > 1`. Returns the number released.
    pub fn drain_into_window(&self, window: &mut Window) -> usize {
        self.drain_with(|image| {
            if let Err(err) = window.drop_image(image) {
                tracing::debug!("failed to release stale GPU RenderImage: {err:?}");
            }
        })
    }

    /// Removes and returns every queued handle regardless of strong count.
    pub fn drain_all(&self) -> Vec<Arc<RenderImage>> {
        let mut queue = self.queue.lock();
        queue.drain(..).collect()
    }
}

fn push_unique_bounded(
    queue: &mut VecDeque<Arc<RenderImage>>,
    image: Arc<RenderImage>,
    cap: usize,
) {
    if queue.iter().any(|existing| Arc::ptr_eq(existing, &image)) {
        return;
    }
    while queue.len() >= cap {
        queue.pop_front();
    }
    queue.push_back(image);
}

#[cfg(test)]
mod tests {
    use image::{Frame, RgbaImage};

    use super::*;

    fn dummy_image() -> Arc<RenderImage> {
        Arc::new(RenderImage::new(vec![Frame::new(RgbaImage::new(2, 2))]))
    }

    #[test]
    fn enqueue_deduplicates_by_pointer_identity() {
        let queue = StaleImageQueue::with_capacity(16);
        let img = dummy_image();

        queue.enqueue(Arc::clone(&img));
        queue.enqueue(Arc::clone(&img));
        queue.enqueue_many([Arc::clone(&img), Arc::clone(&img)]);

        assert_eq!(queue.len(), 1);
        assert!(queue.contains(&img));
        assert_eq!(Arc::strong_count(&img), 2);
    }

    #[test]
    fn shared_handles_requeue_until_sole_owner_then_release() {
        let queue = StaleImageQueue::with_capacity(16);
        let shared = dummy_image();
        let sole = dummy_image();
        let external_holder = Arc::clone(&shared);

        queue.enqueue_many([shared, sole]);
        assert_eq!(queue.len(), 2);

        // Pass 1: only sole-owner image is ready; shared image stays queued.
        let pass1 = queue.take_ready_for_drop();
        assert_eq!(pass1.len(), 1);
        assert_eq!(Arc::strong_count(&pass1[0]), 1);
        assert_eq!(queue.len(), 1);
        assert!(queue.contains(&external_holder));

        // Pass 2 while still held externally: nothing ready, still queued.
        let pass2 = queue.take_ready_for_drop();
        assert!(pass2.is_empty());
        assert_eq!(queue.len(), 1);

        // Once external owner drops, pass 3 releases the shared image cleanly.
        drop(external_holder);
        let mut dropped = 0usize;
        let released = queue.drain_with(|img| {
            assert_eq!(Arc::strong_count(&img), 1);
            dropped += 1;
        });
        assert_eq!(released, 1);
        assert_eq!(dropped, 1);
        assert!(queue.is_empty());
    }

    #[test]
    fn deferred_queue_enforces_bounded_cap() {
        let queue = StaleImageQueue::with_capacity(2);
        let holders: Vec<Arc<RenderImage>> = (0..5).map(|_| dummy_image()).collect();

        // Enqueueing 5 distinct held images into a cap-2 queue retains only the newest 2.
        queue.enqueue_many(holders.iter().cloned());
        assert_eq!(queue.len(), 2);
        assert!(!queue.contains(&holders[0]));
        assert!(!queue.contains(&holders[2]));
        assert!(queue.contains(&holders[3]));
        assert!(queue.contains(&holders[4]));

        // Taking ready while both remain externally held keeps both deferred within cap.
        assert!(queue.take_ready_for_drop().is_empty());
        assert_eq!(queue.len(), 2);

        // Releasing holders drains both cleanly.
        drop(holders);
        let ready = queue.take_ready_for_drop();
        assert_eq!(ready.len(), 2);
        assert!(queue.is_empty());
    }
}
