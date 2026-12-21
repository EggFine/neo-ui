// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Cross-platform Unix/Linux/macOS desktop shortcut formatters & `.app` bundle
//! generator (compiled on all targets so every formatter is unit-tested on
//! Windows, macOS, and Linux).

use std::fs;
use std::path::{Path, PathBuf};

use neo_runtime::sys::write_atomic;

use super::DesktopShortcutSpec;

/// Sanitizes an INI value placed inside a FreeDesktop `.desktop` entry line.
pub fn sanitize_desktop_value(raw: &str) -> String {
    raw.chars()
        .filter(|ch| !ch.is_control())
        .collect::<String>()
        .trim()
        .to_string()
}

/// Escapes one argument for a FreeDesktop `.desktop` `Exec=` key according to
/// the Desktop Entry Specification's two-pass unescaping rules.
pub fn escape_desktop_exec_arg(arg: &str) -> String {
    let cleaned = sanitize_desktop_value(arg).replace('%', "%%");
    let needs_quotes = cleaned.is_empty()
        || cleaned.chars().any(|ch| {
            ch.is_whitespace()
                || matches!(
                    ch,
                    '"' | '\''
                        | '\\'
                        | '`'
                        | '$'
                        | ';'
                        | '&'
                        | '|'
                        | '<'
                        | '>'
                        | '('
                        | ')'
                        | '*'
                        | '?'
                        | '#'
                        | '~'
                        | '='
                )
        });
    if !needs_quotes {
        return cleaned;
    }
    let mut out = String::with_capacity(cleaned.len() + 2);
    out.push('"');
    for ch in cleaned.chars() {
        match ch {
            '\\' => out.push_str(r"\\\\"),
            '"' => out.push_str(r#"\\""#),
            '$' => out.push_str(r"\\$"),
            '`' => out.push_str(r"\\`"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

/// Escapes one token for POSIX `/bin/sh` single-quoted execution.
pub fn escape_posix_single_quoted(arg: &str) -> String {
    let clean: String = arg.chars().filter(|&c| c != '\0').collect();
    format!("'{}'", clean.replace('\'', "'\\''"))
}

/// The `Categories=` line of a `.desktop` file for `categories` (such as
/// `"Office;"`), or nothing when it is empty: the file then claims no menu
/// category rather than a wrong one.
pub(crate) fn desktop_categories_line(categories: &str) -> String {
    let value = sanitize_desktop_value(categories);
    if value.is_empty() {
        String::new()
    } else {
        format!("Categories={value}\n")
    }
}

/// Formats a FreeDesktop `.desktop` shortcut entry for `spec`.
pub fn format_linux_desktop_entry(
    spec: &DesktopShortcutSpec,
    icon_path: Option<&Path>,
) -> Option<String> {
    let exe_str = spec.exe_path.to_str()?;
    if exe_str.is_empty() || exe_str.chars().any(char::is_control) {
        return None;
    }
    let name = sanitize_desktop_value(&spec.display_name);
    let title = if name.is_empty() {
        sanitize_desktop_value(&spec.fallback_stem)
    } else {
        name
    };
    let comment = sanitize_desktop_value(&spec.description);
    let mut exec_tokens = vec![escape_desktop_exec_arg(exe_str)];
    for arg in &spec.args {
        exec_tokens.push(escape_desktop_exec_arg(arg));
    }
    let exec_line = exec_tokens.join(" ");
    let categories_line = desktop_categories_line(&spec.categories);

    let mut content = format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.0\n\
         Name={title}\n\
         Comment={comment}\n\
         Exec={exec_line}\n\
         Terminal=false\n\
         {categories_line}"
    );
    if let Some(icon) = icon_path.and_then(|p| p.to_str()) {
        let safe_icon = sanitize_desktop_value(icon);
        if !safe_icon.is_empty() {
            content.push_str(&format!("Icon={safe_icon}\n"));
        }
    }
    Some(content)
}

/// Formats a macOS `.command` shell script launching `exe_path` with `args`.
pub fn format_macos_command_script(exe_path: &Path, args: &[String]) -> Option<String> {
    let exe_str = exe_path.to_str()?;
    if exe_str.is_empty() || exe_str.chars().any(char::is_control) {
        return None;
    }
    let mut cmd = escape_posix_single_quoted(exe_str);
    for arg in args {
        cmd.push(' ');
        cmd.push_str(&escape_posix_single_quoted(arg));
    }
    Some(format!("#!/bin/sh\nexec {cmd} >/dev/null 2>&1 &\n"))
}

fn escape_plist_xml(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_control() {
            continue;
        }
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            other => out.push(other),
        }
    }
    out
}

/// Formats a minimal macOS `Info.plist` for a desktop `.app` launcher bundle.
pub fn format_macos_app_bundle_plist(
    bundle_id: &str,
    display_name: &str,
    executable_name: &str,
) -> String {
    let safe_id = escape_plist_xml(bundle_id);
    let safe_name = escape_plist_xml(display_name);
    let safe_exec = escape_plist_xml(executable_name);
    format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n\
         <dict>\n\
         \t<key>CFBundleDevelopmentRegion</key>\n\
         \t<string>en</string>\n\
         \t<key>CFBundleDisplayName</key>\n\
         \t<string>{safe_name}</string>\n\
         \t<key>CFBundleExecutable</key>\n\
         \t<string>{safe_exec}</string>\n\
         \t<key>CFBundleIdentifier</key>\n\
         \t<string>{safe_id}</string>\n\
         \t<key>CFBundleName</key>\n\
         \t<string>{safe_name}</string>\n\
         \t<key>CFBundlePackageType</key>\n\
         \t<string>APPL</string>\n\
         \t<key>CFBundleVersion</key>\n\
         \t<string>1.0</string>\n\
         </dict>\n\
         </plist>\n"
    )
}

/// Writes a standalone macOS `.app` launcher bundle into `bundle_dir`
/// (`<Name>.app/Contents/Info.plist` and `<Name>.app/Contents/MacOS/launcher`).
pub fn write_macos_app_bundle(
    bundle_dir: &Path,
    bundle_id: &str,
    display_name: &str,
    exe_path: &Path,
    args: &[String],
) -> Result<PathBuf, String> {
    let script = format_macos_command_script(exe_path, args)
        .ok_or_else(|| "Invalid executable path for macOS .app launcher".to_string())?;
    let contents = bundle_dir.join("Contents");
    let macos_dir = contents.join("MacOS");
    fs::create_dir_all(&macos_dir).map_err(|e| e.to_string())?;

    let plist = format_macos_app_bundle_plist(bundle_id, display_name, "launcher");
    write_atomic(&contents.join("Info.plist"), plist.as_bytes()).map_err(|e| e.to_string())?;

    let launcher_bin = macos_dir.join("launcher");
    write_atomic(&launcher_bin, script.as_bytes()).map_err(|e| e.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        fs::set_permissions(&launcher_bin, fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;
    }
    Ok(bundle_dir.to_path_buf())
}

/// Formats a macOS `.inetloc` XML property list pointing at `<scheme>://<path>`.
pub fn format_macos_inetloc_plist(scheme: &str, path_segment: &str) -> Option<String> {
    if scheme.is_empty()
        || !scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'+' | b'.'))
    {
        return None;
    }
    let trimmed = path_segment.trim();
    if trimmed.is_empty() || trimmed.chars().any(char::is_control) {
        return None;
    }
    let encoded = urlencoding::encode(trimmed);
    Some(format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <!DOCTYPE plist PUBLIC \"-//Apple//DTD PLIST 1.0//EN\" \"http://www.apple.com/DTDs/PropertyList-1.0.dtd\">\n\
         <plist version=\"1.0\">\n\
         <dict>\n\
         \t<key>URL</key>\n\
         \t<string>{scheme}://{encoded}</string>\n\
         </dict>\n\
         </plist>\n"
    ))
}

/// Detects whether `exe_path` resides inside a macOS `.app` bundle and returns the bundle root.
pub fn detect_macos_app_bundle_path(exe_path: &Path) -> Option<String> {
    let raw = exe_path.to_str()?.trim().trim_end_matches('/');
    if !raw.starts_with('/') || raw.chars().any(char::is_control) {
        return None;
    }
    let parts: Vec<&str> = raw.split('/').collect();
    if parts.len() < 5 {
        return None;
    }
    let [.., bundle_dir, contents_dir, macos_dir, binary] = parts.as_slice() else {
        return None;
    };
    if binary.is_empty()
        || *macos_dir != "MacOS"
        || *contents_dir != "Contents"
        || bundle_dir.len() <= 4
        || !bundle_dir.to_ascii_lowercase().ends_with(".app")
    {
        return None;
    }
    let bundle_end = parts.len().saturating_sub(3);
    let bundle = parts.get(..bundle_end)?.join("/");
    bundle.starts_with('/').then_some(bundle)
}
