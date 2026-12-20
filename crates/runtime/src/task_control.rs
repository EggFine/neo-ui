// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Cooperative task cancellation, pause/resume, and progress reporting primitives.
//!
//! Unifies NCL's hierarchical cancellation token pattern and NSL's cooperative
//! `TaskControlHandle` pause/resume + progress reporting into one lost-wakeup-free abstraction.

use std::fmt;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Weak};

use parking_lot::Mutex;
use tokio::sync::{Notify, watch};

/// Error returned when a cooperative task observes cancellation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskCancelled;

impl fmt::Display for TaskCancelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Operation cancelled")
    }
}

impl std::error::Error for TaskCancelled {}

/// Current cooperative lifecycle state of a [`TaskControlHandle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TaskState {
    Running,
    Paused,
    Cancelled,
}

/// Snapshot of monotonic progress reported by a task.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TaskProgress {
    pub current: u64,
    pub total: Option<u64>,
}

impl TaskProgress {
    /// Construct a new progress snapshot.
    pub const fn new(current: u64, total: Option<u64>) -> Self {
        Self { current, total }
    }

    /// Fraction complete in `0.0..=1.0`, or `None` if `total` is unknown (`None` or `Some(0)`).
    pub fn fraction(&self) -> Option<f32> {
        let total = self.total?;
        if total == 0 {
            return None;
        }
        let ratio = (self.current as f64 / total as f64).clamp(0.0, 1.0);
        Some(ratio as f32)
    }
}

#[derive(Debug)]
struct CancelNode {
    cancelled: AtomicBool,
    notify: Notify,
    children: Mutex<Vec<Weak<CancelNode>>>,
}

impl CancelNode {
    fn new(cancelled: bool) -> Arc<Self> {
        Arc::new(Self {
            cancelled: AtomicBool::new(cancelled),
            notify: Notify::new(),
            children: Mutex::new(Vec::new()),
        })
    }

    fn cancel_tree(node: &Arc<Self>) {
        // Iteratively cascade cancellation so arbitrarily deep child trees never overflow stack.
        let mut stack = vec![Arc::clone(node)];
        while let Some(curr) = stack.pop() {
            if curr.cancelled.swap(true, Ordering::AcqRel) {
                continue;
            }
            curr.notify.notify_waiters();
            let children = std::mem::take(&mut *curr.children.lock());
            for weak in children {
                if let Some(child) = weak.upgrade() {
                    stack.push(child);
                }
            }
        }
    }
}

/// Hierarchical cooperative cancellation token supporting parent-to-child propagation.
#[derive(Debug, Clone)]
pub struct TaskCancellation {
    node: Arc<CancelNode>,
}

impl Default for TaskCancellation {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskCancellation {
    /// Create a fresh uncancelled root token.
    pub fn new() -> Self {
        Self {
            node: CancelNode::new(false),
        }
    }

    /// Create a child token that cancels automatically when this token (or any ancestor) cancels,
    /// while allowing independent cancellation of the child alone.
    pub fn child(&self) -> Self {
        if self.is_cancelled() {
            return Self {
                node: CancelNode::new(true),
            };
        }
        let child = CancelNode::new(false);
        let mut guard = self.node.children.lock();
        if self.node.cancelled.load(Ordering::Acquire) {
            drop(guard);
            child.cancelled.store(true, Ordering::Release);
            return Self { node: child };
        }
        guard.retain(|weak| weak.strong_count() > 0);
        guard.push(Arc::downgrade(&child));
        Self { node: child }
    }

    /// Trigger cancellation on this token and all derived children.
    pub fn cancel(&self) {
        CancelNode::cancel_tree(&self.node);
    }

    /// Returns `true` if cancellation has been requested.
    pub fn is_cancelled(&self) -> bool {
        self.node.cancelled.load(Ordering::Acquire)
    }

    /// Return `Err(TaskCancelled)` if cancelled, otherwise `Ok(())`.
    pub fn check(&self) -> Result<(), TaskCancelled> {
        if self.is_cancelled() {
            Err(TaskCancelled)
        } else {
            Ok(())
        }
    }

    /// Asynchronously wait until cancellation is triggered (lost-wakeup free).
    pub async fn cancelled(&self) {
        loop {
            if self.is_cancelled() {
                return;
            }
            let notified = self.node.notify.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if self.is_cancelled() {
                return;
            }
            notified.await;
        }
    }
}

#[derive(Debug)]
struct TaskControlInner {
    cancellation: TaskCancellation,
    paused: AtomicBool,
    pause_notify: Notify,
    progress_tx: watch::Sender<TaskProgress>,
}

/// Unified cooperative cancel + pause/resume + progress handle for download and install workers.
#[derive(Debug, Clone)]
pub struct TaskControlHandle {
    inner: Arc<TaskControlInner>,
}

impl Default for TaskControlHandle {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskControlHandle {
    /// Construct a fresh running, unpaused, uncancelled control handle.
    pub fn new() -> Self {
        Self::with_cancellation(TaskCancellation::new())
    }

    /// Construct a control handle linked to an existing [`TaskCancellation`] token.
    pub fn with_cancellation(cancellation: TaskCancellation) -> Self {
        let (progress_tx, _rx) = watch::channel(TaskProgress::default());
        Self {
            inner: Arc::new(TaskControlInner {
                cancellation,
                paused: AtomicBool::new(false),
                pause_notify: Notify::new(),
                progress_tx,
            }),
        }
    }

    /// Derive a child [`TaskCancellation`] that cascades when this handle is cancelled.
    pub fn child_cancellation(&self) -> TaskCancellation {
        self.inner.cancellation.child()
    }

    /// Derive a child [`TaskControlHandle`] whose cancellation cascades from this parent.
    pub fn child_handle(&self) -> Self {
        Self::with_cancellation(self.child_cancellation())
    }

    /// Borrow the underlying [`TaskCancellation`] token.
    pub fn cancellation(&self) -> &TaskCancellation {
        &self.inner.cancellation
    }

    /// Request cancellation, releasing any paused waiters immediately.
    pub fn cancel(&self) {
        self.inner.paused.store(false, Ordering::Release);
        self.inner.cancellation.cancel();
        self.inner.pause_notify.notify_waiters();
    }

    /// Cooperatively pause the task (no-op if already cancelled).
    pub fn pause(&self) {
        self.set_paused(true);
    }

    /// Resume a paused task, waking all suspended waiters.
    pub fn resume(&self) {
        self.set_paused(false);
    }

    /// Set the paused state explicitly. Has no effect if the handle is already cancelled.
    pub fn set_paused(&self, paused: bool) {
        if paused && self.inner.cancellation.is_cancelled() {
            return;
        }
        self.inner.paused.store(paused, Ordering::Release);
        self.inner.pause_notify.notify_waiters();
    }

    /// Returns `true` if cancellation has been requested.
    pub fn is_cancelled(&self) -> bool {
        self.inner.cancellation.is_cancelled()
    }

    /// Returns `true` if currently paused (and not cancelled).
    pub fn is_paused(&self) -> bool {
        !self.is_cancelled() && self.inner.paused.load(Ordering::Acquire)
    }

    /// Return the current [`TaskState`].
    pub fn state(&self) -> TaskState {
        if self.is_cancelled() {
            TaskState::Cancelled
        } else if self.inner.paused.load(Ordering::Acquire) {
            TaskState::Paused
        } else {
            TaskState::Running
        }
    }

    /// Non-blocking cancellation check.
    pub fn check_cancelled(&self) -> Result<(), TaskCancelled> {
        self.inner.cancellation.check()
    }

    /// Suspend while paused; returns `Ok(())` once unpaused or `Err(TaskCancelled)` immediately
    /// on cancellation (including cancellation triggered while paused).
    pub async fn check_cancelled_or_wait(&self) -> Result<(), TaskCancelled> {
        loop {
            if self.is_cancelled() {
                return Err(TaskCancelled);
            }
            if !self.inner.paused.load(Ordering::Acquire) {
                return Ok(());
            }
            let pause_notified = self.inner.pause_notify.notified();
            tokio::pin!(pause_notified);
            pause_notified.as_mut().enable();

            if self.is_cancelled() {
                return Err(TaskCancelled);
            }
            if !self.inner.paused.load(Ordering::Acquire) {
                return Ok(());
            }

            tokio::select! {
                _ = self.inner.cancellation.cancelled() => return Err(TaskCancelled),
                _ = pause_notified => {}
            }
        }
    }

    /// Compatibility helper returning `true` to continue or `false` if cancelled.
    pub async fn wait_if_paused_or_cancelled(&self) -> bool {
        self.check_cancelled_or_wait().await.is_ok()
    }

    /// Report absolute progress (`current` out of optional `total`).
    pub fn report_progress(&self, current: u64, total: Option<u64>) {
        self.inner
            .progress_tx
            .send_replace(TaskProgress::new(current, total));
    }

    /// Increment `current` progress by `delta`, preserving the existing `total`.
    pub fn advance_progress(&self, delta: u64) {
        self.inner.progress_tx.send_modify(|progress| {
            progress.current = progress.current.saturating_add(delta);
        });
    }

    /// Read the latest reported [`TaskProgress`] snapshot.
    pub fn progress(&self) -> TaskProgress {
        *self.inner.progress_tx.borrow()
    }

    /// Subscribe to live [`TaskProgress`] updates via a Tokio watch receiver.
    pub fn subscribe_progress(&self) -> watch::Receiver<TaskProgress> {
        self.inner.progress_tx.subscribe()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn progress_reporting_and_fraction_edge_cases() {
        let handle = TaskControlHandle::new();
        let rx = handle.subscribe_progress();

        assert_eq!(handle.progress(), TaskProgress::new(0, None));
        assert_eq!(handle.progress().fraction(), None);

        handle.report_progress(50, Some(200));
        assert_eq!(handle.progress(), TaskProgress::new(50, Some(200)));
        assert_eq!(handle.progress().fraction(), Some(0.25));
        assert!(rx.has_changed().unwrap_or(false));

        handle.advance_progress(200);
        assert_eq!(handle.progress(), TaskProgress::new(250, Some(200)));
        assert_eq!(handle.progress().fraction(), Some(1.0));

        handle.report_progress(10, Some(0));
        assert_eq!(handle.progress().fraction(), None);
    }

    #[test]
    fn dead_child_tokens_are_pruned_on_new_child() {
        let parent = TaskCancellation::new();
        {
            let _temp_a = parent.child();
            let _temp_b = parent.child();
        }
        let _live = parent.child();
        assert_eq!(parent.node.children.lock().len(), 1);
    }
}
