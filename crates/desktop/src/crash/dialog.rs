// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Native OS fatal error dialog presentation (`MessageBoxW` via `windows = "0.62"`,
//! `osascript` with `on run argv` on macOS, `zenity`/`kdialog` on Linux, `stderr`
//! fallback) and the dialog's text, in the app's language (`common.crash.*`).

use std::path::Path;

const MAX_DIALOG_SUMMARY_CHARS: usize = 420;

pub(crate) fn sanitize_single_line_summary(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c == '\0' || c == '\r' || c == '\n' || c.is_control() {
                ' '
            } else {
                c
            }
        })
        .collect();
    let compact = cleaned.split_whitespace().collect::<Vec<_>>().join(" ");
    if compact.is_empty() {
        "Unknown startup error".to_string()
    } else {
        truncate_chars(&compact, MAX_DIALOG_SUMMARY_CHARS)
    }
}

fn truncate_chars(text: &str, max_chars: usize) -> String {
    let mut out = String::new();
    for (count, ch) in text.chars().enumerate() {
        if count >= max_chars {
            out.push_str("...");
            break;
        }
        out.push(ch);
    }
    out
}

/// When the app stopped: before its first window opened, or once it was running.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrashPhase {
    /// Before [`super::mark_startup_window_opened`]: the app could not start.
    Startup,
    /// After its first window opened: the app stopped while in use.
    Running,
}

impl CrashPhase {
    /// The phase for whether the app's first window has opened.
    pub fn of(window_opened: bool) -> Self {
        if window_opened {
            Self::Running
        } else {
            Self::Startup
        }
    }
}

/// Formats the native error dialog body shown on fatal startup failure, in the
/// current language.
pub fn format_crash_dialog_body(app_name: &str, summary: &str, log_path: &Path) -> String {
    crash_dialog_text(CrashPhase::Startup, app_name, summary, log_path).1
}

/// The crash dialog's `(title, body)` for `phase`, in the current language.
pub fn crash_dialog_text(
    phase: CrashPhase,
    app_name: &str,
    summary: &str,
    log_path: &Path,
) -> (String, String) {
    crash_dialog_text_in(
        &neo_i18n::current_locale(),
        phase,
        app_name,
        summary,
        log_path,
    )
}

/// [`crash_dialog_text`] in `locale`, which the process's own language is not changed to.
pub fn crash_dialog_text_in(
    locale: &str,
    phase: CrashPhase,
    app_name: &str,
    summary: &str,
    log_path: &Path,
) -> (String, String) {
    let app = [("app", app_name)];
    let with_app = |template: String| neo_i18n::substitute(&template, &app);
    let clean_summary = sanitize_single_line_summary(summary);
    let error = neo_i18n::text_owned_for_locale("common.crash.error", locale);
    let log_saved = neo_i18n::text_owned_for_locale("common.crash.log_saved", locale);
    let path = log_path.display();
    match phase {
        CrashPhase::Startup => {
            let title = with_app(neo_i18n::text_owned_for_locale(
                "common.crash.startup_title",
                locale,
            ));
            let intro = with_app(neo_i18n::text_owned_for_locale(
                "common.crash.startup_intro",
                locale,
            ));
            let causes = neo_i18n::text_owned_for_locale("common.crash.common_causes", locale);
            #[cfg(windows)]
            let gpu = neo_i18n::text_owned_for_locale("common.crash.gpu_windows", locale);
            #[cfg(target_os = "macos")]
            let gpu = neo_i18n::text_owned_for_locale("common.crash.gpu_macos", locale);
            #[cfg(all(not(windows), not(target_os = "macos")))]
            let gpu = neo_i18n::text_owned_for_locale("common.crash.gpu_linux", locale);
            let after_update = with_app(neo_i18n::text_owned_for_locale(
                "common.crash.after_update",
                locale,
            ));
            let body = format!(
                "{intro}\n\n{causes}\n1. {gpu}\n2. {after_update}\n\n\
                 {error}\n{clean_summary}\n\n{log_saved}\n{path}"
            );
            (title, body)
        }
        CrashPhase::Running => {
            let title = with_app(neo_i18n::text_owned_for_locale(
                "common.crash.running_title",
                locale,
            ));
            let intro = with_app(neo_i18n::text_owned_for_locale(
                "common.crash.running_intro",
                locale,
            ));
            let open_again = neo_i18n::text_owned_for_locale("common.crash.open_again", locale);
            let body = format!(
                "{intro}\n\n{open_again}\n\n{error}\n{clean_summary}\n\n{log_saved}\n{path}"
            );
            (title, body)
        }
    }
}

fn clean_dialog_text(raw: &str, max_chars: usize) -> String {
    let filtered: String = raw.chars().filter(|&c| c != '\0').take(max_chars).collect();
    if filtered.trim().is_empty() {
        "Application Error".to_string()
    } else {
        filtered
    }
}

/// Builds injection-safe macOS `osascript` arguments using `on run argv`.
pub fn build_osascript_alert_args(title: &str, body: &str) -> Vec<String> {
    vec![
        "-e".to_string(),
        "on run argv".to_string(),
        "-e".to_string(),
        r#"display alert (item 1 of argv) message (item 2 of argv) as critical buttons {"OK"} default button "OK""#
            .to_string(),
        "-e".to_string(),
        "end run".to_string(),
        "--".to_string(),
        clean_dialog_text(title, 200),
        clean_dialog_text(body, 2000),
    ]
}

/// Builds `zenity` CLI arguments (`--no-markup` prevents Pango markup errors on `<`/`&`).
pub fn build_zenity_error_args(title: &str, body: &str) -> Vec<String> {
    vec![
        "--error".to_string(),
        "--no-markup".to_string(),
        format!("--title={}", clean_dialog_text(title, 200)),
        format!("--text={}", clean_dialog_text(body, 2000)),
    ]
}

/// Builds `kdialog` CLI arguments for KDE Plasma environments.
pub fn build_kdialog_error_args(title: &str, body: &str) -> Vec<String> {
    vec![
        "--error".to_string(),
        clean_dialog_text(body, 2000),
        "--title".to_string(),
        clean_dialog_text(title, 200),
    ]
}

/// Displays a native OS fatal error dialog (`MessageBoxW` via `windows = "0.62"` on
/// Windows, `osascript` on macOS, `zenity`/`kdialog` on Linux, with `stderr` fallback).
pub fn show_native_error_dialog(title: &str, body: &str) {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{
            MB_ICONERROR, MB_OK, MB_SETFOREGROUND, MessageBoxW,
        };
        use windows::core::HSTRING;

        fn message_box(title: &str, body: &str) {
            let w_title = HSTRING::from(title);
            let w_body = HSTRING::from(body);
            // SAFETY: Valid NUL-terminated UTF-16 `HSTRING`s outlive the modal `MessageBoxW` call.
            unsafe {
                let _ = MessageBoxW(
                    None,
                    &w_body,
                    &w_title,
                    MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
                );
            }
        }

        let title = clean_dialog_text(title, 200);
        let body = clean_dialog_text(body, 4000);
        // `MessageBoxW` runs a message loop on the thread that calls it until it is
        // closed. Called from a panic on the UI thread, that loop would hand messages
        // to the app's windows while their state is half-changed, and a second panic
        // there aborts before the box is read. So the box gets a thread of its own,
        // and this thread waits for it to close; only if no thread can be started
        // does it show here.
        let (thread_title, thread_body) = (title.clone(), body.clone());
        match std::thread::Builder::new()
            .name("crash-dialog".to_string())
            .spawn(move || message_box(&thread_title, &thread_body))
        {
            Ok(shown) => {
                let _ = shown.join();
            }
            Err(_) => message_box(&title, &body),
        }
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};
        eprintln!("[{title}]\n{body}");
        let _ = Command::new("osascript")
            .args(build_osascript_alert_args(title, body))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }

    #[cfg(target_os = "linux")]
    {
        use std::process::{Command, Stdio};
        eprintln!("[{title}]\n{body}");
        let zenity_ok = Command::new("zenity")
            .args(build_zenity_error_args(title, body))
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        if !zenity_ok {
            let _ = Command::new("kdialog")
                .args(build_kdialog_error_args(title, body))
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }

    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        eprintln!("[{title}]\n{body}");
    }
}
