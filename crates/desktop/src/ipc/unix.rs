// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! POSIX Unix Domain Socket single-instance IPC helpers (macOS & Linux).
//!
//! Pure socket-path resolution and wire framing helpers compile on all targets
//! so they are unit-tested on Windows as well as macOS/Linux.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::MAX_IPC_PAYLOAD_BYTES;

/// Conservative limit keeping `sockaddr_un::sun_path` safely within both macOS
/// (104 bytes including NUL) and Linux (108 bytes including NUL).
pub const MAX_UNIX_SOCKET_PATH_BYTES: usize = 96;

fn is_safe_posix_dir(raw: &OsStr) -> Option<PathBuf> {
    if raw.is_empty() {
        return None;
    }
    let text = raw.to_str()?.trim();
    if text.is_empty()
        || !text.starts_with('/')
        || text.chars().any(char::is_control)
        || text.split('/').any(|seg| seg == "..")
    {
        return None;
    }
    let trimmed = text.trim_end_matches('/');
    if trimmed.is_empty() {
        Some(PathBuf::from("/"))
    } else {
        Some(PathBuf::from(trimmed))
    }
}

fn fits_sun_path(path: &Path) -> bool {
    path.as_os_str().len() <= MAX_UNIX_SOCKET_PATH_BYTES
}

/// Parameters controlling Unix domain socket path resolution.
#[derive(Clone, Copy, Debug)]
#[cfg_attr(not(unix), allow(dead_code))]
pub(crate) struct UnixSocketPathQuery<'a> {
    /// Primary socket filename inside `$XDG_RUNTIME_DIR` or `$TMPDIR` (e.g. `"notes.sock"`).
    pub(crate) socket_name: &'a str,
    /// Stem used for per-UID fallback (`"<slug>-<uid>.sock"`).
    pub(crate) slug: &'a str,
    /// Optional `(data_dir, filename)` checked first when short enough for `sun_path`.
    pub(crate) data_dir_override: Option<(&'a Path, &'a str)>,
    pub(crate) xdg_runtime_dir: Option<&'a OsStr>,
    pub(crate) tmpdir: Option<&'a OsStr>,
    pub(crate) uid: Option<u32>,
    pub(crate) fallback_temp: &'a Path,
}

/// Resolves the single-instance Unix domain socket path while rejecting relative
/// paths, `..` traversal segments, control characters, and `sun_path` overflows:
/// 1. `<data_dir>/<data_dir_socket_name>` (if configured and within bounds)
/// 2. `$XDG_RUNTIME_DIR/<socket_name>`
/// 3. `$TMPDIR/<socket_name>`
/// 4. `<fallback_temp>/<slug>-<uid>.sock` (or `/tmp/<slug>-<uid>.sock`)
#[cfg_attr(not(unix), allow(dead_code))]
pub(crate) fn resolve_socket_path_from(query: &UnixSocketPathQuery<'_>) -> PathBuf {
    if let Some((data_dir, file_name)) = query.data_dir_override
        && let Some(dir) = is_safe_posix_dir(data_dir.as_os_str())
    {
        let candidate = dir.join(file_name);
        if fits_sun_path(&candidate) {
            return candidate;
        }
    }

    let env_candidates = [
        query
            .xdg_runtime_dir
            .and_then(is_safe_posix_dir)
            .map(|dir| dir.join(query.socket_name)),
        query
            .tmpdir
            .and_then(is_safe_posix_dir)
            .map(|dir| dir.join(query.socket_name)),
    ];
    for candidate in env_candidates.into_iter().flatten() {
        if fits_sun_path(&candidate) {
            return candidate;
        }
    }

    let fallback_name = match query.uid {
        Some(id) => format!("{}-{id}.sock", query.slug),
        None => query.socket_name.to_string(),
    };
    let candidate = query.fallback_temp.join(&fallback_name);
    if fits_sun_path(&candidate) {
        candidate
    } else {
        PathBuf::from("/tmp").join(fallback_name)
    }
}

/// Validates and trims trailing CR/LF from a raw Unix IPC line frame.
pub fn parse_raw_unix_line(bytes: &[u8]) -> Option<&str> {
    if bytes.is_empty() || bytes.len() > MAX_IPC_PAYLOAD_BYTES || bytes.contains(&0) {
        return None;
    }
    let text = std::str::from_utf8(bytes).ok()?;
    let line = text.trim_end_matches(['\r', '\n']);
    if line.is_empty() || line.chars().any(char::is_control) {
        return None;
    }
    Some(line)
}

#[cfg(unix)]
mod imp {
    use std::fs;
    use std::io::{ErrorKind, Read as _, Write as _};
    use std::net::Shutdown;
    use std::os::unix::fs::{FileTypeExt as _, MetadataExt as _, PermissionsExt as _};
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::path::{Path, PathBuf};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::Duration;

    use super::{UnixSocketPathQuery, parse_raw_unix_line, resolve_socket_path_from};
    use crate::identity::AppIdentity;
    use crate::ipc::{IpcEvent, IpcPayload, MAX_IPC_PAYLOAD_BYTES, enqueue_ipc_event};

    const IPC_IO_TIMEOUT: Duration = Duration::from_secs(2);
    const IPC_ACK: &[u8] = b"OK\n";

    pub(crate) enum UnixClaimResult {
        Proceed(Option<UnixSingleInstanceGuard>),
        AlreadyRunning,
    }

    /// Guard owning the bound Unix domain socket for the lifetime of the primary
    /// process. Wakes the listener thread and removes the socket file on drop.
    pub struct UnixSingleInstanceGuard {
        sock_path: PathBuf,
        stop: Arc<AtomicBool>,
    }

    impl Drop for UnixSingleInstanceGuard {
        fn drop(&mut self) {
            self.stop.store(true, Ordering::Release);
            let _ = UnixStream::connect(&self.sock_path);
            remove_stale_socket_if_safe(&self.sock_path);
        }
    }

    /// The uid this process runs as where the system shows it (`/proc/self`
    /// on Linux), else the owner of the home folder.
    fn current_uid_safe() -> Option<u32> {
        fs::metadata("/proc/self")
            .ok()
            .or_else(|| dirs::home_dir().and_then(|home| fs::metadata(home).ok()))
            .map(|meta| meta.uid())
    }

    /// Whether the file at `sock_path` is a socket (not a link to one) that
    /// this user owns. In a shared folder such as `/tmp`, anyone can make the
    /// path first; a socket that is not ours is never written to.
    fn socket_is_ours(sock_path: &Path) -> bool {
        let Ok(meta) = fs::symlink_metadata(sock_path) else {
            return false;
        };
        meta.file_type().is_socket() && current_uid_safe().is_some_and(|uid| uid == meta.uid())
    }

    fn default_socket_path(identity: &AppIdentity, data_dir: Option<&Path>) -> PathBuf {
        let xdg = std::env::var_os("XDG_RUNTIME_DIR");
        let tmpdir = std::env::var_os("TMPDIR");
        let data_override = data_dir.zip(identity.data_dir_ipc_socket_name);
        let socket_name = identity.ipc_socket_filename();
        resolve_socket_path_from(&UnixSocketPathQuery {
            socket_name: &socket_name,
            slug: identity.slug,
            data_dir_override: data_override,
            xdg_runtime_dir: xdg.as_deref(),
            tmpdir: tmpdir.as_deref(),
            uid: current_uid_safe(),
            fallback_temp: &std::env::temp_dir(),
        })
    }

    enum ForwardOutcome {
        Delivered,
        StaleSocket,
        Missing,
        Transient,
    }

    fn try_forward_to_existing(sock_path: &Path, payload: Option<&IpcPayload>) -> ForwardOutcome {
        let mut stream = match UnixStream::connect(sock_path) {
            Ok(stream) => stream,
            Err(err) => {
                return match err.kind() {
                    ErrorKind::ConnectionRefused => ForwardOutcome::StaleSocket,
                    ErrorKind::NotFound => ForwardOutcome::Missing,
                    _ => ForwardOutcome::Transient,
                };
            }
        };
        let _ = stream.set_write_timeout(Some(IPC_IO_TIMEOUT));
        let _ = stream.set_read_timeout(Some(IPC_IO_TIMEOUT));
        let bytes = payload
            .map(|p| p.unix_line.as_slice())
            .filter(|b| !b.is_empty())
            .unwrap_or(b"ACTIVATE\n");
        if stream.write_all(bytes).is_err() {
            return ForwardOutcome::Transient;
        }
        let _ = stream.flush();
        let _ = stream.shutdown(Shutdown::Write);
        let mut ack = [0u8; 8];
        let _ = stream.read(&mut ack);
        ForwardOutcome::Delivered
    }

    fn remove_stale_socket_if_safe(sock_path: &Path) {
        let Ok(meta) = fs::symlink_metadata(sock_path) else {
            return;
        };
        if !meta.file_type().is_symlink()
            && meta.file_type().is_socket()
            && let Err(err) = fs::remove_file(sock_path)
        {
            tracing::debug!(path = %sock_path.display(), %err, "failed to remove stale IPC socket");
        }
    }

    fn handle_client(mut stream: UnixStream) {
        let _ = stream.set_read_timeout(Some(IPC_IO_TIMEOUT));
        let _ = stream.set_write_timeout(Some(IPC_IO_TIMEOUT));
        let mut buf = Vec::with_capacity(256);
        // Explicit `std::io::Read::by_ref` prevents Rust 1.100 method resolution ambiguity.
        if std::io::Read::by_ref(&mut stream)
            .take((MAX_IPC_PAYLOAD_BYTES + 1) as u64)
            .read_to_end(&mut buf)
            .is_err()
        {
            return;
        }
        if buf.len() > MAX_IPC_PAYLOAD_BYTES {
            return;
        }
        if let Some(line) = parse_raw_unix_line(&buf) {
            let event = if line.eq_ignore_ascii_case("ACTIVATE") {
                IpcEvent::Activate
            } else {
                IpcEvent::UnixLine(line.as_bytes().to_vec())
            };
            enqueue_ipc_event(event);
            let _ = stream.write_all(IPC_ACK);
            let _ = stream.flush();
        }
    }

    pub(crate) fn claim_single_instance(
        identity: &AppIdentity,
        data_dir: Option<&Path>,
        payload: Option<&IpcPayload>,
    ) -> UnixClaimResult {
        let sock_path = default_socket_path(identity, data_dir);
        if let Some(parent) = sock_path.parent()
            && let Err(err) = fs::create_dir_all(parent)
        {
            tracing::warn!(path = %parent.display(), %err, "failed to create Unix IPC parent dir");
        }

        // Bind atomically first (TOCTOU-free); only unlink after `AddrInUse` + `ConnectionRefused`.
        for attempt in 0..5 {
            match UnixListener::bind(&sock_path) {
                Ok(listener) => {
                    if let Err(err) =
                        fs::set_permissions(&sock_path, fs::Permissions::from_mode(0o600))
                    {
                        tracing::warn!(path = %sock_path.display(), %err, "failed to chmod IPC socket 0600");
                    }
                    let stop = Arc::new(AtomicBool::new(false));
                    let thread_stop = Arc::clone(&stop);
                    let thread_name = format!("{}-unix-ipc", identity.slug);
                    if let Err(err) = std::thread::Builder::new().name(thread_name).spawn(move || {
                        for incoming in listener.incoming() {
                            if thread_stop.load(Ordering::Acquire) {
                                break;
                            }
                            match incoming {
                                Ok(stream) => handle_client(stream),
                                Err(err)
                                    if matches!(
                                        err.kind(),
                                        ErrorKind::Interrupted | ErrorKind::WouldBlock
                                    ) =>
                                {
                                    continue;
                                }
                                Err(_) => break,
                            }
                        }
                    }) {
                        tracing::warn!(%err, "failed to spawn Unix IPC listener thread");
                    }
                    return UnixClaimResult::Proceed(Some(UnixSingleInstanceGuard {
                        sock_path,
                        stop,
                    }));
                }
                Err(err) if err.kind() == ErrorKind::AddrInUse => {
                    if !socket_is_ours(&sock_path) {
                        tracing::warn!(
                            path = %sock_path.display(),
                            "the single-instance path is not this user's own socket; \
                             starting without single-instance protection"
                        );
                        break;
                    }
                    match try_forward_to_existing(&sock_path, payload) {
                        ForwardOutcome::Delivered => return UnixClaimResult::AlreadyRunning,
                        ForwardOutcome::StaleSocket => remove_stale_socket_if_safe(&sock_path),
                        ForwardOutcome::Missing => {}
                        ForwardOutcome::Transient => {
                            if attempt < 4 {
                                std::thread::sleep(Duration::from_millis(50));
                            }
                        }
                    }
                }
                Err(_) => break,
            }
        }

        UnixClaimResult::Proceed(None)
    }
}

#[cfg(unix)]
pub(crate) use imp::{UnixClaimResult, UnixSingleInstanceGuard, claim_single_instance};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn socket_path_resolves_priority_and_rejects_unsafe_paths() {
        let fallback = Path::new("/tmp");

        let from_data = resolve_socket_path_from(&UnixSocketPathQuery {
            socket_name: "other.sock",
            slug: "other",
            data_dir_override: Some((Path::new("/tmp/other"), "other-ipc.sock")),
            xdg_runtime_dir: Some(OsStr::new("/run/user/1000")),
            tmpdir: None,
            uid: Some(1000),
            fallback_temp: fallback,
        });
        assert_eq!(from_data, PathBuf::from("/tmp/other/other-ipc.sock"));

        let from_xdg = resolve_socket_path_from(&UnixSocketPathQuery {
            socket_name: "notes.sock",
            slug: "notes",
            data_dir_override: None,
            xdg_runtime_dir: Some(OsStr::new("/run/user/1000")),
            tmpdir: Some(OsStr::new("/var/folders/ab/cd/T")),
            uid: Some(1000),
            fallback_temp: fallback,
        });
        assert_eq!(from_xdg, PathBuf::from("/run/user/1000/notes.sock"));

        let oversized = format!("/run/{}", "a".repeat(120));
        for bad in [
            OsStr::new("relative/runtime"),
            OsStr::new("/run/../etc"),
            OsStr::new("/run/bad\ndir"),
            OsStr::new(&oversized),
        ] {
            let resolved = resolve_socket_path_from(&UnixSocketPathQuery {
                socket_name: "notes.sock",
                slug: "notes",
                data_dir_override: None,
                xdg_runtime_dir: Some(bad),
                tmpdir: Some(bad),
                uid: Some(42),
                fallback_temp: fallback,
            });
            assert_eq!(resolved, PathBuf::from("/tmp/notes-42.sock"));
        }
    }

    #[test]
    fn raw_unix_line_parser_trims_crlf_and_rejects_control_or_nul() {
        assert_eq!(parse_raw_unix_line(b"ACTIVATE\n"), Some("ACTIVATE"));
        assert_eq!(
            parse_raw_unix_line(b"JOIN notes://join/abc\r\n"),
            Some("JOIN notes://join/abc")
        );
        assert!(parse_raw_unix_line(b"").is_none());
        assert!(parse_raw_unix_line(b"\n").is_none());
        assert!(parse_raw_unix_line(b"BAD\0NUL\n").is_none());
        assert!(parse_raw_unix_line(b"BAD\x1bESC\n").is_none());
    }

    #[cfg(unix)]
    mod sockets {
        use std::os::unix::net::UnixListener;
        use std::path::Path;

        use super::super::{UnixClaimResult, claim_single_instance};
        use crate::identity::AppIdentity;
        use crate::ipc::{IpcEvent, IpcPayload, attach_ipc_sender};

        const ID: AppIdentity = AppIdentity {
            app_id: "com.example.ipc.sockets",
            slug: "ipc-sockets",
            display_name: "IPC Sockets",
            short_name: "IPCSockets",
            data_dir_name: "IPCSockets",
            window_class_prefix: "IPCSockets",
            single_instance_mutex: "Local\\NeoDesktopIpcSocketsTest",
            ipc_socket_name: "ipc-sockets.sock",
            data_dir_ipc_socket_name: Some("app.sock"),
            protocol_scheme: None,
            tray_tooltip: "IPC Sockets",
            icon_png_bytes: &[],
            icon_ico_bytes: &[],
        };

        fn claim(dir: &Path, payload: Option<&IpcPayload>) -> UnixClaimResult {
            claim_single_instance(&ID, Some(dir), payload)
        }

        #[test]
        fn a_running_instance_of_ours_gets_the_payload() {
            let dir = tempfile::tempdir().expect("temp dir");
            let (tx, mut rx) = futures::channel::mpsc::unbounded();
            attach_ipc_sender(tx);
            let UnixClaimResult::Proceed(Some(_guard)) = claim(dir.path(), None) else {
                panic!("the first instance holds the socket");
            };
            let payload = IpcPayload::new(1, "JOIN demo://abc").expect("payload");
            assert!(matches!(
                claim(dir.path(), Some(&payload)),
                UnixClaimResult::AlreadyRunning
            ));
            let got = rx.try_recv().expect("an event");
            assert_eq!(got, IpcEvent::UnixLine(b"JOIN demo://abc".to_vec()));
        }

        #[test]
        fn a_socket_that_is_not_ours_is_neither_trusted_nor_written_to() {
            let dir = tempfile::tempdir().expect("temp dir");
            // Someone else's listener, which the expected path only points at.
            let theirs = UnixListener::bind(dir.path().join("theirs.sock")).expect("bind");
            theirs.set_nonblocking(true).expect("nonblocking");
            std::os::unix::fs::symlink(dir.path().join("theirs.sock"), dir.path().join("app.sock"))
                .expect("symlink");
            assert!(
                matches!(claim(dir.path(), None), UnixClaimResult::Proceed(None)),
                "starts on its own instead of exiting as already running"
            );
            assert!(
                matches!(theirs.accept(), Err(err) if err.kind() == std::io::ErrorKind::WouldBlock),
                "nothing was sent to the other socket"
            );
        }
    }
}
