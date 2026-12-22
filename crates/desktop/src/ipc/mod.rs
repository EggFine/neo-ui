// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Cross-platform single-instance lock & IPC forwarding:
//! - Windows: named mutex (`CreateMutexW`) + hidden tray/IPC host `WM_COPYDATA`
//!   delivery using type-safe `windows = "0.62"` bindings.
//! - macOS / Linux: POSIX Unix Domain Socket (`UnixListener` / `UnixStream`)
//!   with explicit `std::io::Read::by_ref` (Rust 1.100 disambiguation), atomic
//!   binding, `0o600` permissions, and safe stale-socket recovery.

pub mod unix;
#[cfg(windows)]
mod win32;
#[cfg(any(windows, test))]
pub(crate) mod win_claim;

use std::collections::VecDeque;
use std::path::Path;
use std::sync::OnceLock;

use futures::channel::mpsc::UnboundedSender;
use parking_lot::Mutex;

use crate::identity::AppIdentity;

/// Hard upper bound on a single IPC payload frame (16 KiB).
pub const MAX_IPC_PAYLOAD_BYTES: usize = 16 * 1024;

/// Custom Win32 message posted to the primary instance's tray/IPC host window
/// to bring the running application to the foreground (`WM_APP + 1`).
pub const WM_DESKTOP_ACTIVATE: u32 = 0x8000 + 1;

const MAX_PENDING_IPC_EVENTS: usize = 32;

/// Validated outbound single-instance IPC payload forwarded from a secondary
/// process to the already-running primary process.
///
/// Made only by [`IpcPayload::activate`], [`IpcPayload::new`] and
/// [`IpcPayload::with_unix_line`], which check what it carries; read it back
/// with [`Self::copydata_tag`], [`Self::copydata_bytes`] and
/// [`Self::unix_line`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IpcPayload {
    /// Win32 `COPYDATASTRUCT::dwData` magic tag (`0` means plain activation).
    copydata_tag: usize,
    /// Raw UTF-8 payload bytes delivered via Win32 `WM_COPYDATA`.
    copydata_bytes: Vec<u8>,
    /// Newline-terminated UTF-8 command frame delivered via POSIX Unix socket.
    unix_line: Vec<u8>,
}

impl IpcPayload {
    /// Builds a plain window-activation payload (`ACTIVATE\n`).
    pub fn activate() -> Self {
        Self {
            copydata_tag: 0,
            copydata_bytes: Vec::new(),
            unix_line: b"ACTIVATE\n".to_vec(),
        }
    }

    /// Builds a payload carrying identical UTF-8 `bytes` for Windows
    /// `WM_COPYDATA` (tagged with `copydata_tag`) and Unix sockets (with
    /// trailing `\n` appended if absent).
    ///
    /// Returns `None` if `bytes` is empty, exceeds [`MAX_IPC_PAYLOAD_BYTES`],
    /// contains NUL bytes, is not valid UTF-8, or holds a control character
    /// before its end (a line break or tab inside it, say): the receiving
    /// socket would drop such a line, so it is refused here instead. A
    /// Windows payload that needs them can still give its Unix line apart,
    /// with [`Self::with_unix_line`].
    pub fn new(copydata_tag: usize, bytes: impl Into<Vec<u8>>) -> Option<Self> {
        let raw = bytes.into();
        validate_ipc_frame_bytes(&raw)?;
        let mut unix_line = raw.clone();
        if !unix_line.ends_with(b"\n") {
            unix_line.push(b'\n');
        }
        if unix_line.len() > MAX_IPC_PAYLOAD_BYTES {
            return None;
        }
        unix::parse_raw_unix_line(&unix_line)?;
        Some(Self {
            copydata_tag,
            copydata_bytes: raw,
            unix_line,
        })
    }

    /// Builds a payload with distinct Windows `WM_COPYDATA` bytes and Unix
    /// domain socket wire line (preserving app-specific wire protocols such as
    /// a `JOIN <uri>\n` line or a JSON line).
    pub fn with_unix_line(
        copydata_tag: usize,
        copydata_bytes: Vec<u8>,
        mut unix_line: Vec<u8>,
    ) -> Option<Self> {
        validate_ipc_frame_bytes(&copydata_bytes)?;
        if !unix_line.ends_with(b"\n") {
            unix_line.push(b'\n');
        }
        // What the receiving socket accepts, so that a line sent is not
        // dropped there while this side reports it delivered.
        unix::parse_raw_unix_line(&unix_line)?;
        Some(Self {
            copydata_tag,
            copydata_bytes,
            unix_line,
        })
    }

    /// The Win32 `COPYDATASTRUCT::dwData` tag (`0` for plain activation).
    pub fn copydata_tag(&self) -> usize {
        self.copydata_tag
    }

    /// The UTF-8 bytes delivered with Win32 `WM_COPYDATA`.
    pub fn copydata_bytes(&self) -> &[u8] {
        &self.copydata_bytes
    }

    /// The line sent over the Unix socket, ending in `\n`.
    pub fn unix_line(&self) -> &[u8] {
        &self.unix_line
    }
}

/// Validates a raw IPC byte slice: non-empty, within [`MAX_IPC_PAYLOAD_BYTES`],
/// NUL-free, and valid UTF-8.
pub fn validate_ipc_frame_bytes(bytes: &[u8]) -> Option<&str> {
    if bytes.is_empty() || bytes.len() > MAX_IPC_PAYLOAD_BYTES || bytes.contains(&0) {
        return None;
    }
    std::str::from_utf8(bytes).ok()
}

/// Inbound IPC event delivered from a secondary instance (or OS deep-link URL
/// handler) to the primary desktop shell.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum IpcEvent {
    /// Bring the primary window to the foreground.
    Activate,
    /// Raw Windows `WM_COPYDATA` frame authenticated by `tag`.
    CopyData { tag: usize, bytes: Vec<u8> },
    /// Raw newline-stripped UTF-8 line received over the POSIX Unix socket.
    UnixLine(Vec<u8>),
    /// Raw URL delivered by OS open-URL callbacks (e.g. macOS `on_open_urls`).
    OpenUrl(String),
}

/// Outcome of checking single-instance ownership at startup.
pub enum SingleInstanceOutcome {
    /// Proceed with launching; keep the optional [`SingleInstanceGuard`] alive
    /// for the entire lifetime of the process.
    Proceed(Option<SingleInstanceGuard>),
    /// Another instance was already running and has been notified.
    AlreadyRunning,
}

/// Process-lifetime OS guard holding the single-instance lock (Win32 named
/// mutex on Windows; Unix domain socket listener on macOS/Linux).
pub struct SingleInstanceGuard {
    #[cfg(windows)]
    _win_mutex: win32::WinMutexGuard,
    #[cfg(unix)]
    _unix: unix::UnixSingleInstanceGuard,
    #[cfg(not(any(windows, unix)))]
    _marker: (),
}

/// Claims single-instance ownership for `identity`.
///
/// - When `skip` is `true` (e.g. `--data`, `--measure`, `--tour` sandboxes),
///   immediately returns [`SingleInstanceOutcome::Proceed(None)`].
/// - If another instance is already running, forwards `payload` (or plain
///   activation when `None`) and returns [`SingleInstanceOutcome::AlreadyRunning`].
pub fn claim_single_instance(
    identity: &AppIdentity,
    skip: bool,
    data_dir: Option<&Path>,
    payload: Option<&IpcPayload>,
) -> SingleInstanceOutcome {
    if skip {
        return SingleInstanceOutcome::Proceed(None);
    }
    #[cfg(windows)]
    {
        let _ = data_dir;
        match win32::claim_single_instance(identity, payload) {
            win32::WinClaimResult::Proceed(guard) => SingleInstanceOutcome::Proceed(
                guard.map(|_win_mutex| SingleInstanceGuard { _win_mutex }),
            ),
            win32::WinClaimResult::AlreadyRunning => SingleInstanceOutcome::AlreadyRunning,
        }
    }
    #[cfg(unix)]
    {
        match unix::claim_single_instance(identity, data_dir, payload) {
            unix::UnixClaimResult::Proceed(guard) => SingleInstanceOutcome::Proceed(
                guard.map(|u| SingleInstanceGuard { _unix: u }),
            ),
            unix::UnixClaimResult::AlreadyRunning => SingleInstanceOutcome::AlreadyRunning,
        }
    }
    #[cfg(not(any(windows, unix)))]
    {
        let _ = (identity, data_dir, payload);
        SingleInstanceOutcome::Proceed(Some(SingleInstanceGuard { _marker: () }))
    }
}

#[derive(Default)]
struct IpcDispatchQueue {
    sender: Option<UnboundedSender<IpcEvent>>,
    pending: VecDeque<IpcEvent>,
}

fn ipc_dispatch_queue() -> &'static Mutex<IpcDispatchQueue> {
    static QUEUE: OnceLock<Mutex<IpcDispatchQueue>> = OnceLock::new();
    QUEUE.get_or_init(|| Mutex::new(IpcDispatchQueue::default()))
}

/// Enqueues an inbound [`IpcEvent`], forwarding immediately if a UI receiver is
/// attached or buffering up to 32 events during early startup.
pub fn enqueue_ipc_event(event: IpcEvent) {
    let mut queue = ipc_dispatch_queue().lock();
    if let Some(sender) = &queue.sender {
        if sender.unbounded_send(event.clone()).is_ok() {
            return;
        }
        queue.sender = None;
    }
    if queue.pending.len() >= MAX_PENDING_IPC_EVENTS {
        queue.pending.pop_front();
    }
    queue.pending.push_back(event);
}

/// Enqueues OS-delivered deep-link URLs (e.g. from `gpui_kit::Application::on_open_urls`).
pub fn dispatch_open_urls(urls: &[String]) {
    for raw in urls {
        let trimmed = raw.trim();
        if !trimmed.is_empty()
            && trimmed.len() <= MAX_IPC_PAYLOAD_BYTES
            && !trimmed.chars().any(char::is_control)
        {
            enqueue_ipc_event(IpcEvent::OpenUrl(trimmed.to_string()));
        }
    }
}

/// Attaches the active shell IPC receiver and immediately flushes any buffered
/// startup events.
pub fn attach_ipc_sender(tx: UnboundedSender<IpcEvent>) {
    let mut queue = ipc_dispatch_queue().lock();
    while let Some(event) = queue.pending.pop_front() {
        if tx.unbounded_send(event).is_err() {
            return;
        }
    }
    queue.sender = Some(tx);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_payload_validates_utf8_nul_and_size_bounds() {
        let act = IpcPayload::activate();
        assert_eq!(act.copydata_tag(), 0);
        assert_eq!(act.unix_line(), b"ACTIVATE\n");

        let ok = IpcPayload::new(0x4E43_4A4E, b"notes://join/abc".to_vec()).expect("valid");
        assert_eq!(ok.copydata_bytes(), b"notes://join/abc");
        assert_eq!(ok.unix_line(), b"notes://join/abc\n");

        assert!(IpcPayload::new(1, Vec::new()).is_none());
        assert!(IpcPayload::new(1, b"bad\0nul".to_vec()).is_none());
        assert!(IpcPayload::new(1, vec![0xFF, 0xFE]).is_none());
        assert!(IpcPayload::new(1, vec![b'a'; MAX_IPC_PAYLOAD_BYTES + 1]).is_none());
    }

    #[test]
    fn a_payload_the_receiving_socket_would_drop_is_refused_when_made() {
        for line in ["JOIN a\nb", "JOIN a\tb", "JOIN \x1b[31m", "\n"] {
            assert!(IpcPayload::new(1, line).is_none(), "{line:?}");
            assert!(
                IpcPayload::with_unix_line(1, b"ok".to_vec(), line.as_bytes().to_vec()).is_none(),
                "{line:?}"
            );
            if let Some(payload) = IpcPayload::new(1, line) {
                assert!(unix::parse_raw_unix_line(payload.unix_line()).is_some());
            }
        }
        // Windows bytes may still hold a line break when the Unix line is given apart.
        let apart =
            IpcPayload::with_unix_line(1, b"a\nb".to_vec(), b"JOIN ab".to_vec()).expect("valid");
        assert_eq!(apart.unix_line(), b"JOIN ab\n");
    }

    #[test]
    fn skip_single_instance_proceeds_without_guard() {
        const ID: AppIdentity = AppIdentity {
            app_id: "com.example.ipc.test",
            slug: "ipc-test",
            display_name: "IPC Test",
            short_name: "IPCTest",
            data_dir_name: "IPCTest",
            window_class_prefix: "IPCTest",
            single_instance_mutex: "Local\\NeoDesktopIpcSkipTest",
            ipc_socket_name: "ipc-test.sock",
            data_dir_ipc_socket_name: None,
            protocol_scheme: None,
            tray_tooltip: "IPC Test",
            icon_png_bytes: &[],
            icon_ico_bytes: &[],
        };
        assert!(matches!(
            claim_single_instance(&ID, true, None, None),
            SingleInstanceOutcome::Proceed(None)
        ));
    }
}
