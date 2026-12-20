// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Shared GPUI–Tokio runtime bridge and concurrency primitives for NeoCraft (`NCL`) and
//! NeoServer (`NSL`).
//!
//! This crate consolidates the runtime plumbing that both `neocraft-backend` and
//! `neocraft-server-backend` rely on:
//! - [`bridge`]: [`TokioBridge`] (`Arc<Runtime>` management + GPUI foreground dispatch) and
//!   [`Settled`] / [`settle`] / [`settle_result`] / [`settle_string`] / [`settle_anyhow`].
//! - [`task_control`]: Cooperative hierarchical [`TaskCancellation`] and pause/resume/progress
//!   [`TaskControlHandle`].
//! - [`event_pump`]: Bounded, backpressure-aware, coalescing [`EventPump`] for GPUI delivery.
//! - [`seq`]: Monotonic [`SeqGuard`], [`AtomicSeqGuard`], and [`KeyedSeqGuard`] request guards.
//! - [`sys`]: Poison-recovering `std::sync` lock helpers, Windows-safe [`write_atomic`],
//!   `CREATE_NO_WINDOW` command helpers, and Windows-safe [`sanitize_filename`].

#![forbid(unsafe_code)]

pub mod bridge;
pub mod event_pump;
pub mod seq;
pub mod sys;
pub mod task_control;

pub use bridge::{
    Settled, TokioBridge, settle, settle_anyhow, settle_result, settle_string,
};
pub use event_pump::{
    EventBatch, EventPump, EventPumpConfig, EventSender, PushError,
};
pub use seq::{AtomicSeqGuard, KeyedSeqGuard, SeqGuard, SeqToken};
pub use sys::{
    CREATE_NEW_PROCESS_GROUP, CREATE_NO_WINDOW, HideConsoleWindowExt,
    MAX_SANITIZED_FILENAME_BYTES, WINDOWS_FORBIDDEN_FILENAME_CHARS, WINDOWS_RESERVED_NAMES,
    hide_console_window, hide_console_window_tokio, is_windows_reserved_name, lock_unpoisoned,
    rw_read_unpoisoned, rw_write_unpoisoned, sanitize_filename, write_atomic, write_atomic_str,
};
pub use task_control::{
    TaskCancellation, TaskCancelled, TaskControlHandle, TaskProgress, TaskState,
};
