// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Desktop integration for an app built on neo-ui: single instance and IPC,
//! the tray icon, window effects, window stills, shortcuts and the crash
//! dialog. What an app is called and where it keeps its files come from its
//! [`identity::AppIdentity`].
//!
//! All Windows OS & COM integration uses type-safe `windows = "0.62"` bindings
//! (zero hand-written `extern "system"` Win32 FFI blocks and zero hand-written
//! COM vtables), with deterministic RAII ownership (`AppIcon`, `ComGuard`,
//! `WindowIconTracker`) and parameterized [`identity::AppIdentity`].

mod com;
pub mod crash;
pub mod identity;
pub mod ipc;
pub mod shortcut;
pub mod still;
pub mod tray;
mod win_icon;
pub mod window;

pub use identity::{AppIdentity, app_data_dir, config_runtime_dir, desktop_dir, desktop_dir_or_fallback};
