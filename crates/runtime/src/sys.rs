// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Cross-platform OS, lock-recovery, atomic file I/O, process-window, and filename helpers.
//!
//! Consolidates the scattered `lock_unpoisoned`, `write_atomic`, `CREATE_NO_WINDOW`, and
//! `WINDOWS_RESERVED_NAMES` / filename sanitization copies across NCL and NSL.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
use std::time::Duration;

use uuid::Uuid;

/// Windows `CreateProcessW` flag suppressing console window flashes for background subprocesses.
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Windows `CreateProcessW` flag detaching a subprocess into its own process group.
pub const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;

/// Characters forbidden in Windows NTFS filenames (plus POSIX `/`).
pub const WINDOWS_FORBIDDEN_FILENAME_CHARS: [char; 9] =
    ['<', '>', ':', '"', '/', '\\', '|', '?', '*'];

/// Canonical Windows DOS reserved device names (case-insensitive, with or without extension).
pub const WINDOWS_RESERVED_NAMES: &[&str] = &[
    "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
    "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
];

/// Maximum UTF-8 byte budget for a sanitized single filename component (well below 255 bytes).
pub const MAX_SANITIZED_FILENAME_BYTES: usize = 120;

const ATOMIC_TMP_PREFIX_MAX_BYTES: usize = 64;
const WINDOWS_RENAME_BACKOFF_MS: [u64; 3] = [5, 15, 35];

/// Lock a `std::sync::Mutex`, recovering the inner value if a previous holder panicked.
pub fn lock_unpoisoned<T: ?Sized>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    match mutex.lock() {
        Ok(guard) => guard,
        Err(poisoned) => {
            tracing::warn!("recovering poisoned std::sync::Mutex");
            poisoned.into_inner()
        }
    }
}

/// Acquire a read guard from a `std::sync::RwLock`, recovering if previously poisoned.
pub fn rw_read_unpoisoned<T: ?Sized>(lock: &RwLock<T>) -> RwLockReadGuard<'_, T> {
    match lock.read() {
        Ok(guard) => guard,
        Err(poisoned) => {
            tracing::warn!("recovering poisoned std::sync::RwLock (read)");
            poisoned.into_inner()
        }
    }
}

/// Acquire a write guard from a `std::sync::RwLock`, recovering if previously poisoned.
pub fn rw_write_unpoisoned<T: ?Sized>(lock: &RwLock<T>) -> RwLockWriteGuard<'_, T> {
    match lock.write() {
        Ok(guard) => guard,
        Err(poisoned) => {
            tracing::warn!("recovering poisoned std::sync::RwLock (write)");
            poisoned.into_inner()
        }
    }
}

/// Atomically write `bytes` to `path` via a unique sibling temporary file in the same directory.
///
/// Guarantees:
/// 1. Parent directories are created automatically if missing.
/// 2. Data is written and `sync_all()`ed to disk before replacement.
/// 3. On Windows, transient sharing violations are retried briefly and existing regular files
///    fall back cleanly to remove+rename if atomic overwrite fails.
/// 4. The temporary sibling file is always removed if writing or replacement fails.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let raw_name = path
        .file_name()
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("atomic write target '{}' has no filename", path.display()),
            )
        })?
        .to_string_lossy();

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }

    let tmp_path = build_sibling_tmp_path(path, &raw_name);

    let write_res = (|| -> io::Result<()> {
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&tmp_path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        Ok(())
    })();

    if let Err(err) = write_res {
        cleanup_temp_file(&tmp_path);
        return Err(err);
    }

    if let Err(err) = replace_with_temp(&tmp_path, path) {
        cleanup_temp_file(&tmp_path);
        return Err(err);
    }

    Ok(())
}

/// Convenience wrapper around [`write_atomic`] for UTF-8 strings.
pub fn write_atomic_str(path: &Path, content: &str) -> io::Result<()> {
    write_atomic(path, content.as_bytes())
}

fn build_sibling_tmp_path(target: &Path, raw_name: &str) -> PathBuf {
    let prefix = truncate_utf8_bytes(raw_name, ATOMIC_TMP_PREFIX_MAX_BYTES);
    let safe_prefix = if prefix.is_empty() { "file" } else { prefix };
    let tmp_name = format!(".{safe_prefix}.{}.tmp", Uuid::new_v4().simple());
    target.with_file_name(tmp_name)
}

fn cleanup_temp_file(tmp_path: &Path) {
    if let Err(err) = fs::remove_file(tmp_path)
        && err.kind() != io::ErrorKind::NotFound
    {
        tracing::warn!(
            path = %tmp_path.display(),
            error = %err,
            "failed to remove temporary atomic-write file"
        );
    }
}

fn replace_with_temp(tmp_path: &Path, target: &Path) -> io::Result<()> {
    let mut last_err = match fs::rename(tmp_path, target) {
        Ok(()) => return Ok(()),
        Err(err) => err,
    };

    if cfg!(windows) {
        // Retry briefly for transient Windows antivirus/indexer locks before falling back.
        for delay_ms in WINDOWS_RENAME_BACKOFF_MS {
            if !is_retryable_replace_error(&last_err) {
                break;
            }
            std::thread::sleep(Duration::from_millis(delay_ms));
            match fs::rename(tmp_path, target) {
                Ok(()) => return Ok(()),
                Err(err) => last_err = err,
            }
        }

        // Only attempt remove+rename fallback if `target` is an existing regular file (never a dir).
        if target.is_file() {
            match fs::remove_file(target) {
                Ok(()) => match fs::rename(tmp_path, target) {
                    Ok(()) => return Ok(()),
                    Err(err) => last_err = err,
                },
                Err(remove_err) => {
                    tracing::warn!(
                        path = %target.display(),
                        error = %remove_err,
                        "atomic replace fallback could not remove existing target"
                    );
                }
            }
        }
    }

    Err(last_err)
}

fn is_retryable_replace_error(err: &io::Error) -> bool {
    matches!(
        err.kind(),
        io::ErrorKind::PermissionDenied | io::ErrorKind::AlreadyExists | io::ErrorKind::Other
    )
}

/// Configure a `std::process::Command` to suppress console window creation on Windows
/// (no-op on Unix platforms).
pub fn hide_console_window(cmd: &mut std::process::Command) -> &mut std::process::Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Configure a `tokio::process::Command` to suppress console window creation on Windows
/// (no-op on Unix platforms).
pub fn hide_console_window_tokio(
    cmd: &mut tokio::process::Command,
) -> &mut tokio::process::Command {
    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }
    cmd
}

/// Cross-platform extension trait adding `.hide_console_window()` to process commands.
pub trait HideConsoleWindowExt {
    /// Suppress console window flashes on Windows; no-op on other platforms.
    fn hide_console_window(&mut self) -> &mut Self;
}

impl HideConsoleWindowExt for std::process::Command {
    fn hide_console_window(&mut self) -> &mut Self {
        hide_console_window(self)
    }
}

impl HideConsoleWindowExt for tokio::process::Command {
    fn hide_console_window(&mut self) -> &mut Self {
        hide_console_window_tokio(self)
    }
}

/// Returns `true` if `name` resolves to a Windows reserved DOS device name (`CON`, `PRN`, `AUX`,
/// `NUL`, `COM1`–`COM9`, `LPT1`–`LPT9`, or NTFS superscript `COM¹/²/³`, `LPT¹/²/³`),
/// case-insensitively and including extensions or trailing spaces/dots (e.g. `con.txt`, `NUL .json`).
pub fn is_windows_reserved_name(name: &str) -> bool {
    let trimmed = name.trim_end_matches([' ', '.']);
    if trimmed.is_empty() {
        return false;
    }
    let stem = trimmed
        .split('.')
        .next()
        .unwrap_or(trimmed)
        .trim_end_matches(' ');

    if WINDOWS_RESERVED_NAMES
        .iter()
        .any(|reserved| stem.eq_ignore_ascii_case(reserved))
    {
        return true;
    }

    // NTFS also reserves COM/LPT followed by Unicode superscripts ¹ (U+00B9), ² (U+00B2), ³ (U+00B3).
    if stem.len() > 3
        && let Some((prefix, suffix)) = stem.split_at_checked(3)
        && (prefix.eq_ignore_ascii_case("COM") || prefix.eq_ignore_ascii_case("LPT"))
    {
        return matches!(suffix, "\u{00B9}" | "\u{00B2}" | "\u{00B3}");
    }
    false
}

/// Sanitize an arbitrary string into a safe single cross-platform & Windows NTFS filename.
///
/// Preserves CJK/Unicode text and internal spaces while:
/// - replacing ASCII/Unicode control characters and forbidden path chars (`< > : " / \ | ? *`)
///   with `'_'`,
/// - trimming leading whitespace and Windows-forbidden trailing dots/spaces,
/// - truncating cleanly on a UTF-8 character boundary to [`MAX_SANITIZED_FILENAME_BYTES`],
/// - falling back to `fallback` (or `"unnamed"` if `fallback` itself is unusable) when empty,
///   `.`/`..`, or consisting exclusively of replaced forbidden characters,
/// - guarding Windows reserved DOS device names with a leading `'_'`.
pub fn sanitize_filename(name: &str, fallback: &str) -> String {
    let mut candidate = sanitize_raw_segment(name);
    if is_unusable_candidate(name, &candidate) {
        let fb = sanitize_raw_segment(fallback);
        candidate = if is_unusable_candidate(fallback, &fb) {
            "unnamed".to_string()
        } else {
            fb
        };
    }

    if is_windows_reserved_name(&candidate) {
        candidate.insert(0, '_');
    }

    candidate
}

fn sanitize_raw_segment(raw: &str) -> String {
    let mut cleaned = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_control() || WINDOWS_FORBIDDEN_FILENAME_CHARS.contains(&ch) {
            cleaned.push('_');
        } else {
            cleaned.push(ch);
        }
    }

    let trimmed = cleaned
        .trim_start()
        .trim_end_matches(|c: char| c.is_whitespace() || c == '.');

    truncate_utf8_bytes(trimmed, MAX_SANITIZED_FILENAME_BYTES)
        .trim_end_matches(|c: char| c.is_whitespace() || c == '.')
        .to_string()
}

fn is_unusable_candidate(raw: &str, candidate: &str) -> bool {
    candidate.is_empty()
        || candidate == "."
        || candidate == ".."
        || (!raw.contains('_') && candidate.chars().all(|c| c == '_'))
}

fn truncate_utf8_bytes(s: &str, max_bytes: usize) -> &str {
    if s.len() <= max_bytes {
        return s;
    }
    let mut end = max_bytes;
    while end > 0 && !s.is_char_boundary(end) {
        end -= 1;
    }
    &s[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_sibling_tmp_path_bounds_long_names() {
        let long_name = "中".repeat(60); // 180 UTF-8 bytes
        let target = PathBuf::from("dir").join(&long_name);
        let tmp = build_sibling_tmp_path(&target, &long_name);
        let tmp_name = tmp
            .file_name()
            .and_then(|s| s.to_str())
            .expect("utf-8 tmp name");
        assert!(tmp_name.len() <= 110);
        assert!(tmp_name.ends_with(".tmp"));
        assert_eq!(tmp.parent(), target.parent());
    }
}
