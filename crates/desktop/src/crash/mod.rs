// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Cross-platform fatal startup crash dialog, startup panic hook, rotating
//! `crash-startup.log` writer, and Desktop crash-report save helper (using
//! `dirs::desktop_dir()` instead of Windows-only `USERPROFILE\Desktop`).

mod dialog;

use std::backtrace::Backtrace;
use std::ffi::OsStr;
use std::fs::{self, OpenOptions};
use std::io::Write as _;
use std::panic::PanicHookInfo;
use std::path::{Component, Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::ThreadId;

use parking_lot::Mutex;

pub use dialog::{
    CrashPhase, build_kdialog_error_args, build_osascript_alert_args, build_zenity_error_args,
    crash_dialog_text, crash_dialog_text_in, format_crash_dialog_body, show_native_error_dialog,
};
use dialog::sanitize_single_line_summary;
use crate::identity::{AppIdentity, desktop_dir_or_fallback};

/// Standard startup crash log filename.
pub const CRASH_LOG_FILENAME: &str = "crash-startup.log";
const MAX_EXISTING_LOG_BYTES: u64 = 256 * 1024;

static MAIN_THREAD_ID: OnceLock<ThreadId> = OnceLock::new();
static ACTIVE_CONFIG: OnceLock<Mutex<CrashConfig>> = OnceLock::new();
static WINDOW_OPENED: AtomicBool = AtomicBool::new(false);
static DIALOG_SUPPRESSED: AtomicBool = AtomicBool::new(false);
static DIALOG_SHOWN: AtomicBool = AtomicBool::new(false);

/// Branded configuration driving startup panic/error logging and native dialogs.
///
/// Built with [`CrashConfig::for_identity`] and its `with_*` setters; a field
/// can also be set on the value it returns.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CrashConfig {
    pub short_name: String,
    pub full_name: String,
    pub version: String,
    /// Title of the dialog for a failure before the first window opened. Empty
    /// (as [`CrashConfig::for_identity`] leaves it) uses the localized
    /// `common.crash.startup_title`. A crash after startup always gets the
    /// localized `common.crash.running_title`.
    pub dialog_title: String,
    pub log_path: PathBuf,
}

impl CrashConfig {
    /// Builds a default [`CrashConfig`] for `identity` and `version`.
    pub fn for_identity(identity: &AppIdentity, version: impl Into<String>) -> Self {
        Self {
            short_name: identity.short_name.to_string(),
            full_name: identity.display_name.to_string(),
            version: version.into(),
            dialog_title: String::new(),
            log_path: default_crash_log_path(identity),
        }
    }

    /// The title of the dialog for a failure before the first window
    /// opened, in place of the localized one.
    pub fn with_dialog_title(mut self, title: impl Into<String>) -> Self {
        self.dialog_title = title.into();
        self
    }

    /// Where the startup crash log is written, in place of
    /// `crash-startup.log` in the app's data folder.
    pub fn with_log_path(mut self, log_path: impl Into<PathBuf>) -> Self {
        self.log_path = log_path.into();
        self
    }

    /// The dialog's `(title, body)` for a crash in `phase`, in `locale`.
    fn dialog_text(&self, phase: CrashPhase, summary: &str, locale: &str) -> (String, String) {
        let (title, body) =
            crash_dialog_text_in(locale, phase, &self.short_name, summary, &self.log_path);
        if phase == CrashPhase::Startup && !self.dialog_title.trim().is_empty() {
            (self.dialog_title.clone(), body)
        } else {
            (title, body)
        }
    }
}

/// Structured fields rendered into a single `crash-startup.log` entry.
#[derive(Clone, Copy, Debug)]
pub struct CrashLogEntry<'a> {
    pub timestamp_utc: &'a str,
    pub brand_full_name: &'a str,
    pub version: &'a str,
    pub kind: &'a str,
    pub message: &'a str,
    pub location: Option<&'a str>,
    pub backtrace: &'a str,
}

/// Marks that the primary desktop window opened successfully.
pub fn mark_startup_window_opened() {
    WINDOW_OPENED.store(true, Ordering::Release);
}

/// Suppresses blocking native crash dialogs during automated runs (`--measure` / `--tour`),
/// while still persisting `crash-startup.log`.
pub fn set_crash_dialog_suppressed(suppressed: bool) {
    DIALOG_SUPPRESSED.store(suppressed, Ordering::Release);
}

/// Updates the active startup crash log file path (e.g. when `--data=<dir>` is parsed).
pub fn update_crash_log_path(log_path: PathBuf) {
    if let Some(lock) = ACTIVE_CONFIG.get() {
        lock.lock().log_path = log_path;
    }
}

/// Installs the global panic hook recording startup and main-thread panics to
/// `config.log_path` and presenting a native OS error dialog.
pub fn install_startup_panic_hook(config: CrashConfig) {
    let _ = MAIN_THREAD_ID.set(std::thread::current().id());
    if let Some(existing) = ACTIVE_CONFIG.get() {
        *existing.lock() = config;
    } else {
        let _ = ACTIVE_CONFIG.set(Mutex::new(config));
    }

    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = extract_panic_message(info);
        let location = info
            .location()
            .map(|loc| format!("{}:{}:{}", loc.file(), loc.line(), loc.column()));
        let backtrace = Backtrace::force_capture().to_string();
        let timestamp = chrono::Utc::now().to_rfc3339();

        let cfg = ACTIVE_CONFIG.get().map(|lock| lock.lock().clone());
        if let Some(cfg) = cfg {
            let phase = CrashPhase::of(WINDOW_OPENED.load(Ordering::Acquire));
            let entry = format_crash_log_entry(&CrashLogEntry {
                timestamp_utc: &timestamp,
                brand_full_name: &cfg.full_name,
                version: &cfg.version,
                kind: match phase {
                    CrashPhase::Startup => "STARTUP_PANIC",
                    CrashPhase::Running => "PANIC",
                },
                message: &message,
                location: location.as_deref(),
                backtrace: &backtrace,
            });
            if let Err(err) = write_crash_log_to(&cfg.log_path, &entry) {
                eprintln!(
                    "{}: failed to write startup crash log {}: {err}",
                    cfg.short_name,
                    cfg.log_path.display()
                );
            }

            let is_main_thread = MAIN_THREAD_ID
                .get()
                .is_some_and(|id| *id == std::thread::current().id());
            let during_startup = phase == CrashPhase::Startup;
            if (during_startup || is_main_thread)
                && !DIALOG_SUPPRESSED.load(Ordering::Acquire)
                && !DIALOG_SHOWN.swap(true, Ordering::AcqRel)
            {
                let summary = match location {
                    Some(loc) => format!("{message} ({loc})"),
                    None => message,
                };
                // The text is read from the dictionary here, not when the hook is
                // installed, so it is in the language the app shows by now.
                let locale = neo_i18n::current_locale();
                let (title, body) = cfg.dialog_text(phase, &summary, &locale);
                show_native_error_dialog(&title, &body);
            }
        }

        previous(info);
    }));
}

/// Records a fatal startup error (e.g. `open_window` failure) to `config.log_path`
/// and presents a native OS error dialog unless suppressed.
pub fn report_startup_error(config: &CrashConfig, err: &str) {
    let backtrace = Backtrace::force_capture().to_string();
    let timestamp = chrono::Utc::now().to_rfc3339();
    let clean_err = sanitize_single_line_summary(err);
    let entry = format_crash_log_entry(&CrashLogEntry {
        timestamp_utc: &timestamp,
        brand_full_name: &config.full_name,
        version: &config.version,
        kind: "STARTUP_ERROR",
        message: &clean_err,
        location: None,
        backtrace: &backtrace,
    });
    if let Err(write_err) = write_crash_log_to(&config.log_path, &entry) {
        eprintln!(
            "{}: failed to write startup crash log {}: {write_err}",
            config.short_name,
            config.log_path.display()
        );
    }
    eprintln!(
        "{}: fatal startup error ({clean_err}); crash log: {}",
        config.short_name,
        config.log_path.display()
    );

    if !DIALOG_SUPPRESSED.load(Ordering::Acquire) && !DIALOG_SHOWN.swap(true, Ordering::AcqRel) {
        let locale = neo_i18n::current_locale();
        let (title, body) = config.dialog_text(CrashPhase::Startup, &clean_err, &locale);
        show_native_error_dialog(&title, &body);
    }
}

/// Returns the user's cross-platform Desktop directory (via `dirs::desktop_dir()`)
/// if present on disk, or `fallback_dir` otherwise — replacing Windows-only
/// `USERPROFILE\Desktop` lookups when saving crash/diagnostic reports.
pub fn default_crash_report_save_dir(fallback_dir: PathBuf) -> PathBuf {
    desktop_dir_or_fallback(fallback_dir)
}

/// Saves a crash report payload to the user's Desktop directory (falling back to
/// `fallback_dir` if Desktop does not exist), returning the written path.
pub fn save_crash_report_to_desktop(
    file_name: &str,
    contents: &[u8],
    fallback_dir: &Path,
) -> std::io::Result<PathBuf> {
    let safe_name = neo_runtime::sys::sanitize_filename(file_name, "crash-report.txt");
    let dir = default_crash_report_save_dir(fallback_dir.to_path_buf());
    fs::create_dir_all(&dir)?;
    let target = dir.join(safe_name);
    neo_runtime::sys::write_atomic(&target, contents)?;
    Ok(target)
}

fn is_safe_base_dir(raw: &OsStr) -> Option<PathBuf> {
    if raw.is_empty() {
        return None;
    }
    let text = raw.to_string_lossy();
    let trimmed = text.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return None;
    }
    let path = PathBuf::from(trimmed);
    if !path.is_absolute() || path.components().any(|c| matches!(c, Component::ParentDir)) {
        return None;
    }
    Some(path)
}

/// Resolves the startup crash log file path safely from OS environment directories,
/// rejecting relative paths, `..` traversal, and control characters.
pub fn resolve_crash_log_path_from(
    identity: &AppIdentity,
    appdata: Option<&OsStr>,
    xdg_data: Option<&OsStr>,
    home: Option<&OsStr>,
    fallback_temp: &Path,
) -> PathBuf {
    #[cfg(windows)]
    {
        let _ = (xdg_data, home);
        let base = appdata
            .and_then(is_safe_base_dir)
            .unwrap_or_else(|| fallback_temp.to_path_buf());
        base.join(identity.data_dir_name)
            .join("logs")
            .join(CRASH_LOG_FILENAME)
    }
    #[cfg(target_os = "macos")]
    {
        let _ = appdata;
        let base = home
            .and_then(is_safe_base_dir)
            .map(|h| {
                h.join("Library")
                    .join("Application Support")
                    .join(identity.data_dir_name)
            })
            .or_else(|| {
                xdg_data
                    .and_then(is_safe_base_dir)
                    .map(|d| d.join(identity.slug))
            })
            .unwrap_or_else(|| fallback_temp.join(identity.slug));
        base.join("logs").join(CRASH_LOG_FILENAME)
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        let _ = appdata;
        let base = xdg_data
            .and_then(is_safe_base_dir)
            .or_else(|| {
                home.and_then(is_safe_base_dir)
                    .map(|h| h.join(".local").join("share"))
            })
            .unwrap_or_else(|| fallback_temp.to_path_buf());
        base.join(identity.slug)
            .join("logs")
            .join(CRASH_LOG_FILENAME)
    }
}

/// Startup crash log path inside an explicit data folder (`--data=<dir>`):
/// `<data_dir>/logs/crash-startup.log`, the same layout as the default data directory.
pub fn crash_log_path_in(data_dir: &Path) -> PathBuf {
    data_dir.join("logs").join(CRASH_LOG_FILENAME)
}

/// Resolves the default startup crash log path for `identity`.
pub fn default_crash_log_path(identity: &AppIdentity) -> PathBuf {
    let appdata = std::env::var_os("APPDATA");
    let xdg = std::env::var_os("XDG_DATA_HOME");
    let home = std::env::var_os("HOME");
    resolve_crash_log_path_from(
        identity,
        appdata.as_deref(),
        xdg.as_deref(),
        home.as_deref(),
        &std::env::temp_dir(),
    )
}

fn extract_panic_message(info: &PanicHookInfo<'_>) -> String {
    if let Some(s) = info.payload().downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = info.payload().downcast_ref::<String>() {
        s.clone()
    } else {
        "Non-string panic payload".to_string()
    }
}

/// Formats one structured entry for `crash-startup.log`.
pub fn format_crash_log_entry(entry: &CrashLogEntry<'_>) -> String {
    let clean_msg = entry.message.replace('\0', "");
    let clean_bt = entry.backtrace.replace('\0', "");
    let loc_line = entry.location.unwrap_or("unknown");
    format!(
        "============================================================\n\
         Timestamp: {}\n\
         Kind: {}\n\
         Version: {} {}\n\
         Platform: {} ({})\n\
         Location: {loc_line}\n\
         Message: {clean_msg}\n\
         Backtrace:\n\
         {clean_bt}\n",
        entry.timestamp_utc,
        entry.kind,
        entry.brand_full_name,
        entry.version,
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

/// Safely creates parent directories and writes (or rotates above 256 KiB) a crash log entry.
pub fn write_crash_log_to(path: &Path, entry: &str) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let existing_len = fs::metadata(path).map(|m| m.len()).unwrap_or(0);
    let mut file = if existing_len > MAX_EXISTING_LOG_BYTES {
        OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(path)?
    } else {
        OpenOptions::new().create(true).append(true).open(path)?
    };
    file.write_all(entry.as_bytes())?;
    file.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: AppIdentity = AppIdentity {
        app_id: "com.example.notes",
        slug: "notes",
        display_name: "Example Notes",
        short_name: "Notes",
        data_dir_name: "Example Notes",
        window_class_prefix: "ExampleNotes",
        single_instance_mutex: "Local\\ExampleNotesSingleInstance",
        ipc_socket_name: "notes.sock",
        data_dir_ipc_socket_name: None,
        protocol_scheme: Some("notes"),
        tray_tooltip: "Notes",
        icon_png_bytes: &[],
        icon_ico_bytes: &[],
    };

    #[test]
    fn crash_log_formatting_and_rotation_work_cleanly() {
        let entry = format_crash_log_entry(&CrashLogEntry {
            timestamp_utc: "2026-11-20T04:00:00Z",
            brand_full_name: "Example Notes",
            version: "0.1.1",
            kind: "STARTUP_PANIC",
            message: "GPU lost\0tail",
            location: Some("main.rs:10:5"),
            backtrace: "0: main\n",
        });
        assert!(entry.contains("Version: Example Notes 0.1.1"));
        assert!(entry.contains("Message: GPU losttail"));
        assert!(!entry.contains('\0'));

        let tmp = tempfile::tempdir().expect("tempdir");
        let log_file = tmp.path().join("logs").join(CRASH_LOG_FILENAME);
        write_crash_log_to(&log_file, "first\n").expect("write 1");
        write_crash_log_to(&log_file, "second\n").expect("write 2");
        let combined = fs::read_to_string(&log_file).expect("read");
        assert!(combined.contains("first") && combined.contains("second"));

        fs::write(&log_file, "x".repeat(MAX_EXISTING_LOG_BYTES as usize + 16)).expect("oversize");
        write_crash_log_to(&log_file, "fresh\n").expect("rotate");
        assert_eq!(fs::read_to_string(&log_file).expect("read rotated"), "fresh\n");
    }

    #[test]
    fn crash_log_path_in_data_dir_lands_in_its_logs_folder() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let path = crash_log_path_in(tmp.path());
        assert_eq!(path, tmp.path().join("logs").join(CRASH_LOG_FILENAME));

        write_crash_log_to(&path, "boom\n").expect("write");
        assert_eq!(fs::read_to_string(&path).expect("read"), "boom\n");
    }

    #[test]
    fn crash_path_resolution_rejects_traversal_and_dialog_args_are_safe() {
        let fallback = std::env::temp_dir();
        for bad in [
            OsStr::new("relative/path"),
            OsStr::new("/tmp/../etc"),
            OsStr::new("C:\\Users\\Bad\nPath"),
            OsStr::new(""),
        ] {
            let resolved =
                resolve_crash_log_path_from(&ID, Some(bad), Some(bad), Some(bad), &fallback);
            assert!(resolved.starts_with(&fallback));
            assert_eq!(
                resolved.file_name().and_then(|n| n.to_str()),
                Some(CRASH_LOG_FILENAME)
            );
        }

        let z = build_zenity_error_args("T\0", "<bad>&x");
        assert_eq!(z[0], "--error");
        assert_eq!(z[1], "--no-markup");
        assert_eq!(z[3], "--text=<bad>&x");

        let osascript = build_osascript_alert_args("Fail \"1\"", "$(id)");
        assert!(osascript.iter().any(|a| a == "on run argv"));
        assert!(osascript.iter().any(|a| a == "--"));
    }

    #[test]
    fn the_dialog_says_whether_the_app_could_not_start_or_stopped_later() {
        assert_eq!(CrashPhase::of(false), CrashPhase::Startup);
        assert_eq!(CrashPhase::of(true), CrashPhase::Running);

        let cfg = CrashConfig {
            short_name: "Notes".to_string(),
            full_name: "Example Notes".to_string(),
            version: "1.0.0".to_string(),
            dialog_title: String::new(),
            log_path: PathBuf::from("/data/notes/logs").join(CRASH_LOG_FILENAME),
        };
        let (title, body) = cfg.dialog_text(CrashPhase::Startup, "GPU lost", "en");
        assert_eq!(title, "Notes could not start");
        assert!(
            body.starts_with("Notes hit an error while starting"),
            "{body}"
        );
        assert!(
            body.contains("\n1. ") && body.contains("GPU lost"),
            "{body}"
        );
        assert!(
            body.ends_with(&cfg.log_path.display().to_string()),
            "{body}"
        );

        let (title, body) = cfg.dialog_text(CrashPhase::Running, "GPU lost", "en");
        assert_eq!(title, "Notes stopped unexpectedly");
        assert!(
            body.starts_with("Notes hit an error it cannot recover from"),
            "{body}"
        );
        assert!(
            !body.contains("\n1. ") && body.contains("GPU lost"),
            "{body}"
        );

        let (title, body) = cfg.dialog_text(CrashPhase::Startup, "GPU lost", "zh-CN");
        assert_eq!(title, "Notes 启动失败");
        assert!(body.starts_with("Notes 在启动或打开窗口时出错"), "{body}");
        let (title, body) = cfg.dialog_text(CrashPhase::Running, "GPU lost", "zh-CN");
        assert_eq!(title, "Notes 意外退出");
        assert!(
            !title.contains("启动") && !body.contains("启动失败"),
            "{body}"
        );
    }

    #[test]
    fn an_app_s_own_title_names_only_a_failed_start() {
        let default = CrashConfig::for_identity(&ID, "1.0.0");
        assert_eq!(default.dialog_title, "");
        assert_eq!(
            default.dialog_text(CrashPhase::Startup, "boom", "en").0,
            format!("{} could not start", ID.short_name)
        );

        let own = CrashConfig {
            dialog_title: "Did not open".to_string(),
            ..default
        };
        assert_eq!(
            own.dialog_text(CrashPhase::Startup, "boom", "en").0,
            "Did not open"
        );
        assert_eq!(
            own.dialog_text(CrashPhase::Running, "boom", "en").0,
            format!("{} stopped unexpectedly", ID.short_name)
        );
    }

    #[test]
    fn the_setters_set_the_title_and_the_log_and_keep_the_rest() {
        let made = CrashConfig::for_identity(&ID, "1.0.0");
        let config = made
            .clone()
            .with_dialog_title("Did not open")
            .with_log_path("/var/tmp/notes/crash.log");
        assert_eq!(
            config.dialog_text(CrashPhase::Startup, "boom", "en").0,
            "Did not open"
        );
        assert_eq!(config.log_path, PathBuf::from("/var/tmp/notes/crash.log"));
        assert_eq!(
            CrashConfig {
                dialog_title: String::new(),
                log_path: made.log_path.clone(),
                ..config
            },
            made
        );
    }
}
