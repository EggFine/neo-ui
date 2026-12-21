// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Tokio runtime bridge and settled async outcome helpers for GPUI backends.
//!
//! Keeps [`Arc<Runtime>`](tokio::runtime::Runtime) encapsulated behind [`TokioBridge`] so backend
//! globals can hold it as a sibling to their inner state without worker tasks capturing and
//! dropping the last runtime handle from inside a Tokio worker thread.

use std::future::Future;
use std::sync::Arc;

use anyhow::anyhow;
use gpui_kit::{App, AsyncApp, Context, Task, Window};
use tokio::runtime::{Builder, EnterGuard, Handle, Runtime};
use tokio::task::{JoinError, JoinHandle};

/// Outcome of awaiting a spawned Tokio task without panicking on cancellation or worker panics.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Settled<T> {
    /// The future finished normally and produced `T`.
    Completed(T),
    /// The Tokio task was cancelled/aborted before completion.
    Cancelled,
    /// The Tokio task panicked; carries a best-effort diagnostic message.
    Panicked(String),
}

impl<T> Settled<T> {
    /// Returns `true` if the task completed normally.
    pub fn is_completed(&self) -> bool {
        matches!(self, Self::Completed(_))
    }

    /// Returns `true` if the task was cancelled before completing.
    pub fn is_cancelled(&self) -> bool {
        matches!(self, Self::Cancelled)
    }

    /// Returns `true` if the task terminated due to a panic.
    pub fn is_panicked(&self) -> bool {
        matches!(self, Self::Panicked(_))
    }

    /// Extract the completed value, discarding cancellation or panic details.
    pub fn into_option(self) -> Option<T> {
        match self {
            Self::Completed(value) => Some(value),
            Self::Cancelled | Self::Panicked(_) => None,
        }
    }

    /// Map the completed value while preserving `Cancelled` and `Panicked`.
    pub fn map<U>(self, f: impl FnOnce(T) -> U) -> Settled<U> {
        match self {
            Self::Completed(value) => Settled::Completed(f(value)),
            Self::Cancelled => Settled::Cancelled,
            Self::Panicked(msg) => Settled::Panicked(msg),
        }
    }

    /// Convert into `Result<T, E>` by mapping cancellation or panic messages via `map_err`.
    pub fn into_result<E>(self, map_err: impl FnOnce(String) -> E) -> Result<T, E> {
        match self {
            Self::Completed(value) => Ok(value),
            Self::Cancelled => Err(map_err("Background task was cancelled".to_string())),
            Self::Panicked(msg) => Err(map_err(format!("Background task panicked: {msg}"))),
        }
    }

    /// Convert into `Result<T, String>`, for backends that report errors as text.
    pub fn into_string_result(self) -> Result<T, String> {
        self.into_result(|msg| msg)
    }

    /// Convert into `anyhow::Result<T>`, for backends built on `anyhow`.
    pub fn into_anyhow(self) -> anyhow::Result<T> {
        self.into_result(|msg| anyhow!(msg))
    }
}

impl<T, E> Settled<Result<T, E>> {
    /// Flatten a `Settled<Result<T, E>>` into `Result<T, E>` using `map_join_err` for task failure.
    pub fn flatten_with(self, map_join_err: impl FnOnce(String) -> E) -> Result<T, E> {
        match self {
            Self::Completed(inner) => inner,
            Self::Cancelled => Err(map_join_err("Background task was cancelled".to_string())),
            Self::Panicked(msg) => Err(map_join_err(format!("Background task panicked: {msg}"))),
        }
    }
}

/// Await a [`JoinHandle<T>`] and classify normal completion, cancellation, or worker panic.
pub async fn settle<T>(handle: JoinHandle<T>) -> Settled<T> {
    match handle.await {
        Ok(value) => Settled::Completed(value),
        Err(join_err) => classify_join_error(join_err),
    }
}

/// Await a [`JoinHandle<Result<T, E>>`], turning join cancellation/panic into `E`.
pub async fn settle_result<T, E>(
    handle: JoinHandle<Result<T, E>>,
    map_join_err: impl FnOnce(JoinError) -> E,
) -> Result<T, E> {
    match handle.await {
        Ok(result) => result,
        Err(join_err) => Err(map_join_err(join_err)),
    }
}

/// Await a [`JoinHandle<Result<T, String>>`] (drop-in target for NCL `Loaded<T>`).
pub async fn settle_string<T>(handle: JoinHandle<Result<T, String>>) -> Result<T, String> {
    settle_result(handle, |err| err.to_string()).await
}

/// Await a [`JoinHandle<anyhow::Result<T>>`] (drop-in target for NSL `anyhow::Result<T>`).
pub async fn settle_anyhow<T>(handle: JoinHandle<anyhow::Result<T>>) -> anyhow::Result<T> {
    settle_result(handle, |err| anyhow!("Background task failed: {err}")).await
}

fn classify_join_error<T>(err: JoinError) -> Settled<T> {
    if err.is_cancelled() {
        Settled::Cancelled
    } else {
        Settled::Panicked(err.to_string())
    }
}

/// Guard that aborts a Tokio `JoinHandle` if its awaiting GPUI `Task` is dropped early.
struct AbortOnDrop<T>(JoinHandle<T>);

impl<T> AbortOnDrop<T> {
    async fn settle(mut self) -> Settled<T> {
        match (&mut self.0).await {
            Ok(value) => Settled::Completed(value),
            Err(join_err) => classify_join_error(join_err),
        }
    }
}

impl<T> Drop for AbortOnDrop<T> {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Cheaply cloneable bridge hosting a dedicated multi-threaded Tokio [`Runtime`].
///
/// Do not capture [`TokioBridge`] inside futures spawned onto itself; capture [`Handle`] or
/// backend state `Arc`s instead so the last `Arc<Runtime>` is never dropped on a Tokio worker.
#[derive(Clone, Debug)]
pub struct TokioBridge {
    runtime: Arc<Runtime>,
}

impl TokioBridge {
    /// Construct a multi-threaded Tokio runtime with `thread_name` and optional `worker_threads`.
    ///
    /// If `worker_threads` is `Some(0)`, it is safely clamped to `1` rather than panicking.
    /// If `thread_name` is empty/whitespace, the threads keep Tokio's own default name.
    pub fn new_multi_thread(
        thread_name: impl Into<String>,
        worker_threads: Option<usize>,
    ) -> std::io::Result<Self> {
        let name = thread_name.into();
        let mut builder = Builder::new_multi_thread();
        builder.enable_all();
        if !name.trim().is_empty() {
            builder.thread_name(name);
        }
        if let Some(count) = worker_threads {
            builder.worker_threads(count.max(1));
        }

        let runtime = builder.build()?;
        Ok(Self {
            runtime: Arc::new(runtime),
        })
    }

    /// Construct a multi-threaded Tokio runtime using Tokio's default worker thread count.
    pub fn new_default(thread_name: impl Into<String>) -> std::io::Result<Self> {
        Self::new_multi_thread(thread_name, None)
    }

    /// Wrap an existing [`Arc<Runtime>`].
    pub fn from_runtime(runtime: Arc<Runtime>) -> Self {
        Self { runtime }
    }

    /// Borrow the underlying [`Arc<Runtime>`].
    pub fn runtime(&self) -> &Arc<Runtime> {
        &self.runtime
    }

    /// Borrow the runtime [`Handle`] for spawning without holding ownership of the runtime.
    pub fn handle(&self) -> &Handle {
        self.runtime.handle()
    }

    /// Clone an owned [`Handle`] safe to move into background tasks.
    pub fn handle_owned(&self) -> Handle {
        self.runtime.handle().clone()
    }

    /// Enter the runtime context synchronously on the current thread.
    pub fn enter(&self) -> EnterGuard<'_> {
        self.runtime.enter()
    }

    /// Spawn an async future onto this Tokio runtime.
    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + Send + 'static,
        F::Output: Send + 'static,
    {
        self.runtime.spawn(future)
    }

    /// Run a blocking CPU or filesystem closure on Tokio's blocking thread pool.
    pub fn spawn_blocking<F, R>(&self, work: F) -> JoinHandle<R>
    where
        F: FnOnce() -> R + Send + 'static,
        R: Send + 'static,
    {
        self.runtime.spawn_blocking(work)
    }

    /// Run a future to completion on this Tokio runtime from a non-Tokio thread.
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        self.runtime.block_on(future)
    }

    /// Spawn a Tokio future and deliver its [`Settled<T>`] outcome onto a GPUI entity foreground
    /// task (`Context<V>::spawn`).
    ///
    /// Dropping the returned [`Task`] aborts the underlying Tokio task so superseded UI requests
    /// never leak work; releasing the target entity skips the callback without panicking.
    pub fn spawn_on_gpui<V, F, T, OnDone>(
        &self,
        cx: &mut Context<V>,
        future: F,
        on_done: OnDone,
    ) -> Task<()>
    where
        V: 'static,
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
        OnDone: FnOnce(&mut V, Settled<T>, &mut Context<V>) + 'static,
    {
        let guarded = AbortOnDrop(self.runtime.spawn(future));
        cx.spawn(async move |this, cx| {
            let outcome = guarded.settle().await;
            if this
                .update(cx, |view, cx| on_done(view, outcome, cx))
                .is_err()
            {
                tracing::trace!("spawn_on_gpui target entity released before task settled");
            }
        })
    }

    /// Spawn a Tokio future and deliver its [`Settled<T>`] outcome onto a GPUI window-scoped
    /// foreground task (`Context<V>::spawn_in`).
    pub fn spawn_on_gpui_in<V, F, T, OnDone>(
        &self,
        window: &mut Window,
        cx: &mut Context<V>,
        future: F,
        on_done: OnDone,
    ) -> Task<()>
    where
        V: 'static,
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
        OnDone: FnOnce(&mut V, Settled<T>, &mut Window, &mut Context<V>) + 'static,
    {
        let guarded = AbortOnDrop(self.runtime.spawn(future));
        cx.spawn_in(window, async move |this, cx| {
            let outcome = guarded.settle().await;
            if this
                .update_in(cx, |view, window, cx| on_done(view, outcome, window, cx))
                .is_err()
            {
                tracing::trace!("spawn_on_gpui_in target entity/window released before task settled");
            }
        })
    }

    /// Run a blocking closure on Tokio's blocking pool and deliver its [`Settled<T>`] outcome
    /// onto a GPUI entity foreground task.
    pub fn spawn_blocking_on_gpui<V, F, T, OnDone>(
        &self,
        cx: &mut Context<V>,
        work: F,
        on_done: OnDone,
    ) -> Task<()>
    where
        V: 'static,
        F: FnOnce() -> T + Send + 'static,
        T: Send + 'static,
        OnDone: FnOnce(&mut V, Settled<T>, &mut Context<V>) + 'static,
    {
        let guarded = AbortOnDrop(self.runtime.spawn_blocking(work));
        cx.spawn(async move |this, cx| {
            let outcome = guarded.settle().await;
            if this
                .update(cx, |view, cx| on_done(view, outcome, cx))
                .is_err()
            {
                tracing::trace!("spawn_blocking_on_gpui target entity released before task settled");
            }
        })
    }

    /// Spawn a Tokio future and await its [`Settled<T>`] outcome on GPUI's foreground app executor.
    pub fn spawn_on_app<F, T, OnDone>(&self, cx: &App, future: F, on_done: OnDone) -> Task<()>
    where
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
        OnDone: FnOnce(Settled<T>, &mut AsyncApp) + 'static,
    {
        let guarded = AbortOnDrop(self.runtime.spawn(future));
        cx.spawn(async move |cx| {
            let outcome = guarded.settle().await;
            on_done(outcome, cx);
        })
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use tokio::sync::oneshot;

    use super::*;

    #[test]
    fn workers_without_a_name_keep_tokio_s_own() {
        let worker_name = |runtime: &Runtime| {
            runtime.block_on(async {
                let handle =
                    tokio::spawn(async { std::thread::current().name().map(str::to_string) });
                handle.await.expect("worker ran")
            })
        };
        let plain = Builder::new_multi_thread()
            .worker_threads(1)
            .build()
            .expect("build runtime");
        let tokio_default = worker_name(&plain);
        assert!(tokio_default.is_some());

        let unnamed = TokioBridge::new_multi_thread("  ", Some(1)).expect("build bridge");
        assert_eq!(worker_name(unnamed.runtime()), tokio_default);
        let named = TokioBridge::new_multi_thread("notes-io", Some(1)).expect("build bridge");
        assert_eq!(worker_name(named.runtime()).as_deref(), Some("notes-io"));
    }

    #[test]
    fn abort_on_drop_cancels_in_flight_tokio_future() {
        let bridge = TokioBridge::new_multi_thread("abort-drop-test", Some(1))
            .expect("build bridge");
        let (started_tx, started_rx) = oneshot::channel::<()>();
        let (dropped_tx, dropped_rx) = oneshot::channel::<()>();

        struct NotifyOnDrop(Option<oneshot::Sender<()>>);
        impl Drop for NotifyOnDrop {
            fn drop(&mut self) {
                if let Some(tx) = self.0.take() {
                    let _ = tx.send(());
                }
            }
        }

        bridge.block_on(async {
            let handle = bridge.spawn(async move {
                let _guard = NotifyOnDrop(Some(dropped_tx));
                let _ = started_tx.send(());
                tokio::time::sleep(Duration::from_secs(60)).await;
            });
            started_rx.await.expect("worker started");

            let mut fut = Box::pin(AbortOnDrop(handle).settle());
            let _ = tokio::time::timeout(Duration::from_millis(5), &mut fut).await;
            drop(fut);

            tokio::time::timeout(Duration::from_secs(2), dropped_rx)
                .await
                .expect("abort drop timed out")
                .expect("worker drop signal");
        });
    }

    #[test]
    fn settled_combinators_preserve_variants() {
        let ok: Settled<Result<u32, &str>> = Settled::Completed(Ok(5));
        assert_eq!(ok.flatten_with(|_| "join"), Ok(5));
        let inner_err: Settled<Result<u32, &str>> = Settled::Completed(Err("domain"));
        assert_eq!(inner_err.flatten_with(|_| "join"), Err("domain"));
        let cancelled: Settled<Result<u32, &str>> = Settled::Cancelled;
        assert_eq!(cancelled.flatten_with(|_| "join"), Err("join"));
        assert_eq!(Settled::Completed(3u32).map(|v| v * 10), Settled::Completed(30));
    }
}
