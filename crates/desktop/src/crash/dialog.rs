// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Native OS fatal error dialog presentation (`MessageBoxW` via `windows = "0.62"`,
//! `osascript` with `on run argv` on macOS, `zenity`/`kdialog` on Linux, `stderr`
//! fallback) and bilingual dialog text formatting.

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

/// Formats the bilingual native error dialog body shown on fatal startup failure.
pub fn format_crash_dialog_body(app_name: &str, summary: &str, log_path: &Path) -> String {
    let clean_summary = sanitize_single_line_summary(summary);
    let path_str = log_path.display();
    #[cfg(windows)]
    let gpu_hint = "1. 请更新显卡驱动，并确认系统支持 DirectX 11（避免纯软件渲染或过旧驱动）。\n\
                    Update your GPU driver and ensure DirectX 11 is available.";
    #[cfg(target_os = "macos")]
    let gpu_hint = "1. 请确认系统为 macOS 13 或更高版本，并支持 Metal 图形加速。\n\
                    Ensure your Mac is running macOS 13+ with Metal graphics support.";
    #[cfg(all(not(windows), not(target_os = "macos")))]
    let gpu_hint = "1. 请更新显卡驱动，并确认系统支持 Vulkan（Wayland 或 X11 图形环境正常）。\n\
                    Update your GPU driver and ensure Vulkan is available under Wayland or X11.";
    format!(
        "{app_name} 在启动或窗口初始化过程中遇到异常，无法继续运行。\n\
         {app_name} encountered a fatal error during startup or window initialization.\n\n\
         常见排查建议 / Common causes:\n\
         {gpu_hint}\n\
         2. 若在版本更新后出现此问题，请检查安全软件拦截或重新下载最新版本。\n\
            If this occurred after an update, check security exclusions or re-download {app_name}.\n\n\
         错误摘要 / Error:\n\
         {clean_summary}\n\n\
         详细崩溃日志已保存至 / Crash log saved to:\n\
         {path_str}"
    )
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

        let w_title = HSTRING::from(clean_dialog_text(title, 200));
        let w_body = HSTRING::from(clean_dialog_text(body, 4000));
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
