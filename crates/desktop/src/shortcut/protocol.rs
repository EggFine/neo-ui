// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Cross-platform custom URL protocol registration (`<scheme>://` from the app's identity):
//! - Windows: `HKCU\Software\Classes\<scheme>` via `windows = "0.62"` (no UAC).
//! - Linux: `~/.local/share/applications/<slug>.desktop` + `xdg-mime` best-effort.
//! - macOS: detects `.app/Contents/Info.plist` LaunchServices registration.

use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::unix_format::{
    desktop_categories_line, escape_desktop_exec_arg, sanitize_desktop_value,
};
use crate::identity::AppIdentity;

/// Formats `(shell\open\command, DefaultIcon)` registry values for Windows URL protocols.
pub fn format_windows_protocol_command(exe_path: &Path) -> Option<(String, String)> {
    if !exe_path.is_absolute() {
        return None;
    }
    let raw = exe_path.to_str()?;
    let clean = raw
        .strip_prefix(r"\\?\UNC\")
        .map(|unc| format!(r"\\{unc}"))
        .or_else(|| raw.strip_prefix(r"\\?\").map(str::to_string))
        .unwrap_or_else(|| raw.to_string());
    if clean.is_empty() || clean.chars().any(char::is_control) || clean.contains('"') {
        return None;
    }
    Some((format!("\"{clean}\" \"%1\""), format!("\"{clean}\",0")))
}

/// Resolves the per-user FreeDesktop applications directory (`$XDG_DATA_HOME/applications`).
pub fn resolve_linux_applications_dir(
    xdg_data_home: Option<&OsStr>,
    home: Option<&OsStr>,
) -> Option<PathBuf> {
    let safe_dir = |raw: &OsStr| -> Option<PathBuf> {
        let text = raw.to_str()?.trim();
        if text.is_empty()
            || !text.starts_with('/')
            || text.chars().any(char::is_control)
            || text.split('/').any(|s| s == "..")
        {
            return None;
        }
        let trimmed = text.trim_end_matches('/');
        Some(PathBuf::from(if trimmed.is_empty() { "/" } else { trimmed }))
    };
    if let Some(data_home) = xdg_data_home.and_then(safe_dir) {
        return Some(data_home.join("applications"));
    }
    home.and_then(safe_dir)
        .map(|h| h.join(".local").join("share").join("applications"))
}

/// Builds the Linux `~/.local/share/applications/<slug>.desktop` URL scheme handler file,
/// with no `Categories=` key; see [`build_linux_protocol_desktop_entry_with_categories`].
pub fn build_linux_protocol_desktop_entry(
    identity: &AppIdentity,
    exe_path: &Path,
    icon_path: Option<&Path>,
) -> Option<String> {
    build_linux_protocol_desktop_entry_with_categories(identity, exe_path, icon_path, "")
}

/// [`build_linux_protocol_desktop_entry`] with the FreeDesktop menu `categories`
/// (such as `"Office;"`); empty leaves the `Categories=` key out.
pub fn build_linux_protocol_desktop_entry_with_categories(
    identity: &AppIdentity,
    exe_path: &Path,
    icon_path: Option<&Path>,
    categories: &str,
) -> Option<String> {
    let mime_type = identity.protocol_mime_type()?;
    let exe_str = exe_path.to_str()?.trim();
    if exe_str.is_empty()
        || !exe_str.starts_with('/')
        || exe_str == "/"
        || exe_str.chars().any(char::is_control)
        || exe_str.split('/').any(|s| s == "..")
    {
        return None;
    }
    let exec_cmd = escape_desktop_exec_arg(exe_str);
    let icon_val = icon_path
        .and_then(|p| p.to_str())
        .map(sanitize_desktop_value)
        .filter(|s| s.starts_with('/') && !s.split('/').any(|seg| seg == ".."))
        .unwrap_or_else(|| identity.slug.to_string());
    let name = sanitize_desktop_value(identity.display_name);
    let slug = sanitize_desktop_value(identity.slug);
    let categories_line = desktop_categories_line(categories);

    Some(format!(
        "[Desktop Entry]\n\
         Type=Application\n\
         Version=1.0\n\
         Name={name}\n\
         Exec={exec_cmd} %u\n\
         Icon={icon_val}\n\
         Terminal=false\n\
         {categories_line}\
         MimeType={mime_type};\n\
         StartupWMClass={slug}\n"
    ))
}

/// Registers the custom URL protocol scheme configured in `identity.protocol_scheme`
/// for the current user without requiring elevation/root. Returns `Ok(false)` if
/// `skip` is true or no protocol scheme is configured. On Linux the `.desktop`
/// file it writes names no menu category; see
/// [`ensure_url_protocol_registered_with_categories`].
pub fn ensure_url_protocol_registered(
    identity: &AppIdentity,
    skip: bool,
) -> Result<bool, String> {
    ensure_url_protocol_registered_with_categories(identity, skip, "")
}

/// [`ensure_url_protocol_registered`] with the FreeDesktop menu `categories`
/// (such as `"Office;"`) for the `.desktop` file it writes on Linux; other
/// systems ignore them.
pub fn ensure_url_protocol_registered_with_categories(
    identity: &AppIdentity,
    skip: bool,
    categories: &str,
) -> Result<bool, String> {
    if skip {
        return Ok(false);
    }
    let Some(scheme) = identity.protocol_scheme.filter(|s| !s.is_empty()) else {
        return Ok(false);
    };

    #[cfg(windows)]
    {
        let _ = categories;
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        super::win32::register_windows_url_protocol(scheme, identity.display_name, &exe)?;
        Ok(true)
    }

    #[cfg(target_os = "macos")]
    {
        let _ = (scheme, categories);
        let Ok(exe) = std::env::current_exe() else {
            return Ok(false);
        };
        let Some(bundle) = super::unix_format::detect_macos_app_bundle_path(&exe) else {
            return Ok(false);
        };
        Ok(PathBuf::from(bundle)
            .join("Contents")
            .join("Info.plist")
            .is_file())
    }

    #[cfg(target_os = "linux")]
    {
        let _ = scheme;
        use std::fs;
        use std::os::unix::fs::PermissionsExt as _;
        use std::process::{Command, Stdio};

        let exe = std::env::var_os("APPIMAGE")
            .map(PathBuf::from)
            .filter(|p| p.is_file())
            .or_else(|| std::env::current_exe().ok())
            .ok_or_else(|| "Unable to locate current executable".to_string())?;
        let xdg_data = std::env::var_os("XDG_DATA_HOME");
        let home = std::env::var_os("HOME");
        let Some(apps_dir) = resolve_linux_applications_dir(xdg_data.as_deref(), home.as_deref())
        else {
            return Ok(false);
        };
        let Some(content) =
            build_linux_protocol_desktop_entry_with_categories(identity, &exe, None, categories)
        else {
            return Ok(false);
        };
        let filename = identity.protocol_desktop_filename();
        let desktop_file = apps_dir.join(&filename);
        neo_runtime::sys::write_atomic(&desktop_file, content.as_bytes())
            .map_err(|e| e.to_string())?;
        if let Err(err) = fs::set_permissions(&desktop_file, fs::Permissions::from_mode(0o644)) {
            tracing::warn!(path = %desktop_file.display(), %err, "failed to chmod .desktop file");
        }

        if let Some(mime) = identity.protocol_mime_type() {
            let _ = Command::new("xdg-mime")
                .args(["default", &filename, &mime])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
        let _ = Command::new("update-desktop-database")
            .arg(&apps_dir)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        Ok(true)
    }

    #[cfg(not(any(windows, target_os = "macos", target_os = "linux")))]
    {
        let _ = (scheme, categories);
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_ID: AppIdentity = AppIdentity {
        app_id: "com.example.notes",
        slug: "notes",
        display_name: "Example Notes",
        short_name: "Notes",
        data_dir_name: "Notes",
        window_class_prefix: "Notes",
        single_instance_mutex: "Local\\NotesTest",
        ipc_socket_name: "notes.sock",
        data_dir_ipc_socket_name: None,
        protocol_scheme: Some("notes"),
        tray_tooltip: "Notes",
        icon_png_bytes: &[],
        icon_ico_bytes: &[],
    };

    #[test]
    fn protocol_formatters_validate_windows_and_linux_entries() {
        #[cfg(windows)]
        {
            let (cmd, icon) = format_windows_protocol_command(Path::new(r"\\?\C:\Notes\notes.exe"))
                .expect("valid win path");
            assert_eq!(cmd, r#""C:\Notes\notes.exe" "%1""#);
            assert_eq!(icon, r#""C:\Notes\notes.exe",0"#);
        }
        assert!(format_windows_protocol_command(Path::new("relative\\app.exe")).is_none());
        assert!(format_windows_protocol_command(Path::new("C:\\Bad\"Quote\\app.exe")).is_none());

        let desktop = build_linux_protocol_desktop_entry(
            &TEST_ID,
            Path::new("/opt/Example Notes/notes"),
            None,
        )
        .expect("linux desktop entry");
        assert!(desktop.contains("Exec=\"/opt/Example Notes/notes\" %u\n"));
        assert!(desktop.contains("MimeType=x-scheme-handler/notes;\n"));
        assert!(desktop.contains("StartupWMClass=notes\n"));
        assert!(
            build_linux_protocol_desktop_entry(&TEST_ID, Path::new("/opt/../bin/notes"), None)
                .is_none()
        );
        assert_eq!(
            resolve_linux_applications_dir(None, Some(OsStr::new("/home/u"))),
            Some(PathBuf::from("/home/u/.local/share/applications"))
        );
    }

    #[test]
    fn the_protocol_entry_names_only_the_categories_the_app_gives() {
        let exe = Path::new("/opt/notes/notes");
        let plain = build_linux_protocol_desktop_entry(&TEST_ID, exe, None).expect("entry");
        assert!(!plain.contains("Categories="), "{plain}");
        assert!(plain.contains("Terminal=false\nMimeType=x-scheme-handler/notes;\n"));

        let office =
            build_linux_protocol_desktop_entry_with_categories(&TEST_ID, exe, None, " Office;\n")
                .expect("entry");
        assert!(
            office.contains("Terminal=false\nCategories=Office;\nMimeType="),
            "{office}"
        );
    }
}
