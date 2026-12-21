// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Unified cross-platform System Tray host, declarative menu specification,
//! native OS desktop notifications, and Win32 `AppIcon` / `ComGuard` RAII exports.

#[cfg(windows)]
mod win32;

use std::sync::Arc;
#[cfg(windows)]
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use futures::channel::mpsc::{self, UnboundedReceiver};
use parking_lot::Mutex;

#[cfg(windows)]
pub use crate::com::ComGuard;
pub use crate::com::{ComInitDisposition, classify_com_init_hresult};
use crate::identity::AppIdentity;
use crate::ipc::{IpcEvent, attach_ipc_sender};
#[cfg(windows)]
pub use crate::win_icon::{AppIcon, load_app_icon};
pub use crate::win_icon::pick_ico_frame;

/// One item displayed in the native system tray context menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrayMenuEntry {
    /// Clickable command entry; clicking emits [`TrayEvent::MenuAction(id)`].
    Action {
        id: String,
        label: String,
        checked: bool,
        default: bool,
        enabled: bool,
    },
    /// Disabled section header label.
    Header(String),
    /// Visual horizontal menu separator.
    Separator,
}

impl TrayMenuEntry {
    /// Convenience builder for an enabled, unchecked, non-default menu action.
    pub fn action(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::Action {
            id: id.into(),
            label: label.into(),
            checked: false,
            default: false,
            enabled: true,
        }
    }

    /// Convenience builder for the bold default action (e.g. "Open Notes").
    pub fn default_action(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self::Action {
            id: id.into(),
            label: label.into(),
            checked: false,
            default: true,
            enabled: true,
        }
    }

    /// Convenience builder for a checkable toggle action (e.g. "Mini Window").
    pub fn toggle(id: impl Into<String>, label: impl Into<String>, checked: bool) -> Self {
        Self::Action {
            id: id.into(),
            label: label.into(),
            checked,
            default: false,
            enabled: true,
        }
    }
}

/// Complete declarative snapshot of the tray tooltip and context menu entries,
/// built with [`TrayMenuSpec::new`].
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct TrayMenuSpec {
    pub tooltip: String,
    pub entries: Vec<TrayMenuEntry>,
}

impl TrayMenuSpec {
    pub fn new(tooltip: impl Into<String>, entries: Vec<TrayMenuEntry>) -> Self {
        Self {
            tooltip: tooltip.into(),
            entries,
        }
    }
}

/// Events emitted from the system tray icon, menu actions, single-instance IPC,
/// and Explorer taskbar lifecycle broadcasts.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum TrayEvent {
    /// Tray icon was left-clicked / double-clicked, or a secondary instance activated.
    Activated,
    /// User clicked a [`TrayMenuEntry::Action`] with the given action ID.
    MenuAction(String),
    /// Inbound single-instance IPC payload or OS deep-link URL event.
    Ipc(IpcEvent),
    /// Windows Explorer restarted and recreated the taskbar (`TaskbarCreated`).
    TaskbarRecreated,
}

/// Escapes Win32 menu mnemonic prefixes (`&` -> `&&`) so arbitrary display names
/// render verbatim in native popup menus.
pub fn escape_win32_menu_label(label: &str) -> String {
    label.replace('&', "&&")
}

/// Sanitizes and truncates text destined for OS desktop notifications / balloons.
pub fn sanitize_notification_text(raw: &str, max_chars: usize) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    let compact = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out = String::new();
    for (idx, ch) in compact.chars().enumerate() {
        if idx >= max_chars {
            out.push_str("...");
            break;
        }
        out.push(ch);
    }
    out
}

/// Sends a standalone non-blocking OS desktop notification (`notify-send` on Linux,
/// `osascript` on macOS, no-op on Windows where [`TrayHost::notify`] uses `NIF_INFO`).
pub fn send_os_notification(identity: &AppIdentity, title: &str, body: &str) {
    let clean_title = sanitize_notification_text(title, 80);
    let clean_body = sanitize_notification_text(body, 240);
    if clean_title.is_empty() && clean_body.is_empty() {
        return;
    }

    #[cfg(target_os = "linux")]
    {
        let app_arg = format!("--app-name={}", identity.short_name);
        if let Err(err) = std::process::Command::new("notify-send")
            .args([&app_arg, &clean_title, &clean_body])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            tracing::debug!(%err, "notify-send unavailable");
        }
    }

    #[cfg(target_os = "macos")]
    {
        let _ = identity;
        if let Err(err) = std::process::Command::new("osascript")
            .args([
                "-e",
                "on run argv",
                "-e",
                "display notification (item 2 of argv) with title (item 1 of argv)",
                "-e",
                "end run",
                "--",
                &clean_title,
                &clean_body,
            ])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
        {
            tracing::debug!(%err, "osascript notification failed");
        }
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = (identity, clean_title, clean_body);
    }
}

/// Handle to the background System Tray icon (Windows) and single-instance /
/// deep-link event bridge (Windows `WM_COPYDATA` + POSIX Unix IPC / `on_open_urls`).
pub struct TrayHost {
    identity: AppIdentity,
    state: Arc<Mutex<TrayMenuSpec>>,
    #[cfg(windows)]
    msg_hwnd: Arc<AtomicIsize>,
    #[cfg(windows)]
    ready: Arc<AtomicBool>,
    #[cfg(windows)]
    balloon: Arc<Mutex<Option<(String, String)>>>,
}

impl TrayHost {
    /// Inert placeholder for headless / automated runs (`--measure`, `--tour`).
    pub fn inert(identity: AppIdentity) -> (Self, UnboundedReceiver<TrayEvent>) {
        let (_tx, rx) = mpsc::unbounded();
        let state = Arc::new(Mutex::new(TrayMenuSpec::new(
            identity.tray_tooltip,
            Vec::new(),
        )));
        #[cfg(windows)]
        {
            (
                Self {
                    identity,
                    state,
                    msg_hwnd: Arc::new(AtomicIsize::new(0)),
                    ready: Arc::new(AtomicBool::new(false)),
                    balloon: Arc::new(Mutex::new(None)),
                },
                rx,
            )
        }
        #[cfg(not(windows))]
        {
            (Self { identity, state }, rx)
        }
    }

    /// Starts the platform tray host and bridges buffered/future [`IpcEvent`]s
    /// into the returned [`UnboundedReceiver<TrayEvent>`].
    pub fn start(
        identity: AppIdentity,
        initial: TrayMenuSpec,
    ) -> (Self, UnboundedReceiver<TrayEvent>) {
        let (tx, rx) = mpsc::unbounded();
        let (ipc_tx, mut ipc_rx) = mpsc::unbounded::<IpcEvent>();
        attach_ipc_sender(ipc_tx);

        // Bridge early/Unix/open-URL IPC events onto the unified `TrayEvent` stream.
        let bridge_tx = tx.clone();
        let bridge_name = format!("{}-ipc-bridge", identity.slug);
        if let Err(err) = std::thread::Builder::new().name(bridge_name).spawn(move || {
            use futures::StreamExt as _;
            futures::executor::block_on(async move {
                while let Some(ev) = ipc_rx.next().await {
                    let mapped = match ev {
                        IpcEvent::Activate => TrayEvent::Activated,
                        other => TrayEvent::Ipc(other),
                    };
                    if bridge_tx.unbounded_send(mapped).is_err() {
                        break;
                    }
                }
            });
        }) {
            tracing::warn!(%err, "failed to spawn IPC-to-tray bridge thread");
        }

        let state = Arc::new(Mutex::new(initial));

        #[cfg(windows)]
        {
            let balloon = Arc::new(Mutex::new(None));
            let (msg_hwnd, ready) = win32::spawn_tray_thread(
                identity,
                Arc::clone(&state),
                Arc::clone(&balloon),
                tx,
            );
            (
                Self {
                    identity,
                    state,
                    msg_hwnd,
                    ready,
                    balloon,
                },
                rx,
            )
        }

        #[cfg(not(windows))]
        {
            let _ = tx;
            (Self { identity, state }, rx)
        }
    }

    /// Whether a native system tray icon is active and ready to restore the window.
    pub fn is_ready(&self) -> bool {
        #[cfg(windows)]
        {
            self.msg_hwnd.load(Ordering::Acquire) != 0 && self.ready.load(Ordering::Acquire)
        }
        #[cfg(not(windows))]
        {
            false
        }
    }

    /// Replaces the live menu snapshot and refreshes the Win32 tooltip if changed.
    pub fn update_menu(&self, next: TrayMenuSpec) {
        let mut guard = self.state.lock();
        if *guard == next {
            return;
        }
        #[cfg(windows)]
        let tooltip_changed = guard.tooltip != next.tooltip;
        *guard = next;
        drop(guard);

        #[cfg(windows)]
        if tooltip_changed && self.ready.load(Ordering::Acquire) {
            let hwnd = self.msg_hwnd.load(Ordering::Acquire);
            if hwnd != 0 {
                win32::post_refresh_tooltip(hwnd);
            }
        }
    }

    /// Shows a non-blocking OS notification (Win32 tray balloon toast when ready,
    /// otherwise cross-platform [`send_os_notification`]).
    pub fn notify(&self, title: &str, body: &str) {
        #[cfg(windows)]
        {
            let hwnd = self.msg_hwnd.load(Ordering::Acquire);
            if hwnd != 0 && self.ready.load(Ordering::Acquire) {
                let clean_title = sanitize_notification_text(title, 60);
                let clean_body = sanitize_notification_text(body, 240);
                *self.balloon.lock() = Some((clean_title, clean_body));
                win32::post_show_balloon(hwnd);
                return;
            }
        }
        send_os_notification(&self.identity, title, body);
    }
}

#[cfg(windows)]
impl Drop for TrayHost {
    fn drop(&mut self) {
        self.ready.store(false, Ordering::Release);
        let hwnd = self.msg_hwnd.swap(0, Ordering::AcqRel);
        if hwnd != 0 {
            win32::post_quit_tray(hwnd);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_label_escaping_and_notification_sanitization() {
        assert_eq!(escape_win32_menu_label("Play & Craft"), "Play && Craft");
        assert_eq!(escape_win32_menu_label("Plain"), "Plain");

        assert_eq!(
            sanitize_notification_text("Line1\n\tLine2\x07", 40),
            "Line1 Line2"
        );
        assert_eq!(sanitize_notification_text("abcdef", 4), "abcd...");
    }

    #[test]
    fn tray_menu_builders_set_expected_flags() {
        let def = TrayMenuEntry::default_action("open", "Open");
        assert_eq!(
            def,
            TrayMenuEntry::Action {
                id: "open".to_string(),
                label: "Open".to_string(),
                checked: false,
                default: true,
                enabled: true,
            }
        );
        let tog = TrayMenuEntry::toggle("mini", "Mini", true);
        assert_eq!(
            tog,
            TrayMenuEntry::Action {
                id: "mini".to_string(),
                label: "Mini".to_string(),
                checked: true,
                default: false,
                enabled: true,
            }
        );
    }
}
