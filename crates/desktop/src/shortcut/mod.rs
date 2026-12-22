// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Unified cross-platform desktop shortcut creator and custom URL protocol
//! registration:
//! - Windows: `.lnk` via safe `windows = "0.62"` `IShellLinkW` + `IPersistFile`
//!   + multi-size `.ico` via `image::codecs::ico::IcoEncoder` + `HKCU` protocol registry.
//! - Linux: FreeDesktop `.desktop` launcher (`0o755`) with spec-compliant
//!   two-pass `Exec=` escaping + `x-scheme-handler/<scheme>` registration.
//! - macOS: `.command` executable launcher script OR standalone `.app` bundle
//!   (`Contents/Info.plist` + `Contents/MacOS/launcher`) + `.inetloc` plist helper.

pub mod ico;
mod protocol;
mod unix_format;
#[cfg(windows)]
mod win32;

use std::fs;
use std::path::{Path, PathBuf};

use neo_runtime::sys::{is_windows_reserved_name, write_atomic};
use serde::{Deserialize, Serialize};

pub use ico::{
    MAX_SOURCE_ICON_DIMENSION, SHORTCUT_ICO_SIZES, encode_rgba_to_ico, encode_rgba_to_png_256,
    load_image_file_as_rgba,
};
pub use protocol::{
    build_linux_protocol_desktop_entry, build_linux_protocol_desktop_entry_with_categories,
    ensure_url_protocol_registered, ensure_url_protocol_registered_with_categories,
    format_windows_protocol_command, resolve_linux_applications_dir,
};
pub use unix_format::{
    detect_macos_app_bundle_path, escape_desktop_exec_arg, escape_posix_single_quoted,
    format_linux_desktop_entry, format_macos_app_bundle_plist, format_macos_command_script,
    format_macos_inetloc_plist, sanitize_desktop_value, write_macos_app_bundle,
};
use crate::identity::desktop_dir;

const MAX_SHORTCUT_STEM_CHARS: usize = 120;

/// macOS desktop launcher artifact format.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum MacOsShortcutKind {
    /// Executable `<Name>.command` shell script (`0o755`).
    #[default]
    CommandScript,
    /// Minimal `<Name>.app` bundle containing `Contents/Info.plist` + `Contents/MacOS/launcher`.
    AppBundle,
}

/// Complete specification for creating a cross-platform desktop shortcut.
///
/// Built with [`DesktopShortcutSpec::new`] and its `with_*` setters.
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct DesktopShortcutSpec {
    /// Stable unique identifier used to name cached icon files (e.g. instance or server ID).
    pub id: String,
    /// User-visible shortcut display name (also used as the filename stem after sanitization).
    pub display_name: String,
    /// Shortcut description / FreeDesktop `Comment=`.
    pub description: String,
    /// Target executable path launched by the shortcut.
    pub exe_path: PathBuf,
    /// Command-line arguments passed to `exe_path` (e.g. `["--launch=<id>"]` or `["--open=<id>"]`).
    pub args: Vec<String>,
    /// Optional working directory (defaults to `exe_path.parent()`).
    pub working_dir: Option<PathBuf>,
    /// FreeDesktop `Categories=` value (such as `"Office;"`); empty leaves the key out.
    pub categories: String,
    /// Optional raw RGBA8 icon pixels `(width, height, bytes)` encoded to `.ico` / `.png`.
    pub icon_rgba: Option<(u32, u32, Vec<u8>)>,
    /// Optional existing icon file path (`.ico` on Windows or `.png` on Linux) used if `icon_rgba` is `None`.
    pub icon_path_override: Option<PathBuf>,
    /// Cache directory under which `shortcut-icons/<stem>.{ico,png}` files are stored.
    pub icon_cache_dir: Option<PathBuf>,
    /// Fallback filename stem when `display_name` sanitizes to empty.
    pub fallback_stem: String,
    /// Bundle ID prefix used when `macos_kind == MacOsShortcutKind::AppBundle`.
    pub macos_bundle_id_prefix: String,
    /// Output format on macOS (`.command` or `.app` bundle).
    pub macos_kind: MacOsShortcutKind,
}

impl DesktopShortcutSpec {
    /// A shortcut called `display_name` that starts `exe_path`, with `id` naming
    /// its cached icon. It has no description, arguments, categories or icon,
    /// starts in the executable's folder, falls back to the name `"Shortcut"`
    /// when `display_name` leaves nothing for a file name, and is a `.command`
    /// script on macOS; a `with_*` setter changes each.
    pub fn new(
        id: impl Into<String>,
        display_name: impl Into<String>,
        exe_path: impl Into<PathBuf>,
    ) -> Self {
        Self {
            id: id.into(),
            display_name: display_name.into(),
            description: String::new(),
            exe_path: exe_path.into(),
            args: Vec::new(),
            working_dir: None,
            categories: String::new(),
            icon_rgba: None,
            icon_path_override: None,
            icon_cache_dir: None,
            fallback_stem: "Shortcut".to_string(),
            macos_bundle_id_prefix: String::new(),
            macos_kind: MacOsShortcutKind::CommandScript,
        }
    }

    /// The shortcut's description: its tooltip, and `Comment=` on Linux.
    pub fn with_description(mut self, description: impl Into<String>) -> Self {
        self.description = description.into();
        self
    }

    /// The arguments the executable is started with.
    pub fn with_args(mut self, args: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.args = args.into_iter().map(Into::into).collect();
        self
    }

    /// The folder it starts in, in place of the executable's.
    pub fn with_working_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.working_dir = Some(dir.into());
        self
    }

    /// FreeDesktop `Categories=`, such as `"Office;"`.
    pub fn with_categories(mut self, categories: impl Into<String>) -> Self {
        self.categories = categories.into();
        self
    }

    /// Its icon, as raw RGBA8 pixels `width` by `height`, written into the
    /// [cache folder](Self::with_icon_cache_dir), which it then needs.
    pub fn with_icon_rgba(mut self, width: u32, height: u32, rgba: Vec<u8>) -> Self {
        self.icon_rgba = Some((width, height, rgba));
        self
    }

    /// An icon file that is there already (`.ico` on Windows, `.png` on
    /// Linux), for when it has no [pixels](Self::with_icon_rgba).
    pub fn with_icon_path_override(mut self, path: impl Into<PathBuf>) -> Self {
        self.icon_path_override = Some(path.into());
        self
    }

    /// The folder its icon is cached in, under `shortcut-icons`.
    pub fn with_icon_cache_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.icon_cache_dir = Some(dir.into());
        self
    }

    /// The file name it takes when `display_name` leaves nothing for one.
    pub fn with_fallback_stem(mut self, stem: impl Into<String>) -> Self {
        self.fallback_stem = stem.into();
        self
    }

    /// What its bundle id starts with when it is an
    /// [app bundle](MacOsShortcutKind::AppBundle) on macOS.
    pub fn with_macos_bundle_id_prefix(mut self, prefix: impl Into<String>) -> Self {
        self.macos_bundle_id_prefix = prefix.into();
        self
    }

    /// What it is on macOS: a `.command` script or a `.app` bundle.
    pub fn with_macos_kind(mut self, kind: MacOsShortcutKind) -> Self {
        self.macos_kind = kind;
        self
    }
}

/// Result returned after creating a desktop shortcut.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct DesktopShortcutReport {
    /// Absolute path to the created shortcut (`.lnk`, `.desktop`, `.command`, or `.app`).
    pub shortcut_path: PathBuf,
    /// Absolute path to the cached `.ico` / `.png` icon file, if written or referenced.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon_path: Option<PathBuf>,
}

/// Sanitizes an arbitrary display name into a safe cross-platform desktop
/// shortcut filename stem, preserving Unicode/CJK and internal spaces while
/// neutralizing forbidden path characters and Windows reserved device names.
pub fn sanitize_shortcut_filename(name: &str, fallback: &str) -> String {
    let mut cleaned = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_control() {
            continue;
        }
        match ch {
            '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => cleaned.push('_'),
            other => cleaned.push(other),
        }
    }

    let mut trimmed = cleaned
        .trim()
        .trim_end_matches(|c: char| c == '.' || c.is_whitespace())
        .trim_start()
        .to_string();

    if trimmed.chars().count() > MAX_SHORTCUT_STEM_CHARS {
        trimmed = trimmed
            .chars()
            .take(MAX_SHORTCUT_STEM_CHARS)
            .collect::<String>()
            .trim_end_matches(|c: char| c == '.' || c.is_whitespace())
            .to_string();
    }

    if trimmed.is_empty() || trimmed.chars().all(|c| c == '.' || c == '_') {
        return fallback.to_string();
    }

    if is_windows_reserved_name(&trimmed) {
        return format!("_{trimmed}");
    }

    trimmed
}

/// Sanitizes an arbitrary ID into a collision-resistant single-segment cache filename stem.
pub fn sanitize_icon_cache_stem(id: &str) -> String {
    let mut safe = String::with_capacity(id.len());
    let mut mutated = false;
    for ch in id.chars() {
        if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
            safe.push(ch);
        } else {
            safe.push('_');
            mutated = true;
        }
    }
    if safe.len() > 64 {
        safe.truncate(64);
        mutated = true;
    }
    let trimmed = safe.trim_matches('_');
    if trimmed.is_empty() || is_windows_reserved_name(trimmed) || mutated {
        let hash = fnv1a_64(id.as_bytes());
        let prefix: String = trimmed.chars().take(40).collect();
        if prefix.is_empty() || is_windows_reserved_name(&prefix) {
            format!("item_{hash:016x}")
        } else {
            format!("{prefix}_{hash:016x}")
        }
    } else {
        trimmed.to_string()
    }
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    const OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let mut h = OFFSET_BASIS;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(PRIME);
    }
    h
}

/// Formats one Windows CRT command-line argument so `std::env::args()` always
/// recovers the exact argument even with spaces, quotes, or trailing backslashes.
pub fn format_windows_arg(arg: &str) -> String {
    if !arg.is_empty() && !arg.chars().any(|c| c.is_whitespace() || c == '"') {
        return arg.to_string();
    }
    let mut quoted = String::with_capacity(arg.len() + 4);
    quoted.push('"');
    let mut backslashes = 0usize;
    for ch in arg.chars() {
        if ch == '\\' {
            backslashes += 1;
        } else if ch == '"' {
            for _ in 0..(backslashes * 2 + 1) {
                quoted.push('\\');
            }
            quoted.push('"');
            backslashes = 0;
        } else {
            for _ in 0..backslashes {
                quoted.push('\\');
            }
            backslashes = 0;
            quoted.push(ch);
        }
    }
    for _ in 0..(backslashes * 2) {
        quoted.push('\\');
    }
    quoted.push('"');
    quoted
}

/// Formats a list of arguments as a single Windows command-line string.
pub fn format_windows_args(args: &[String]) -> String {
    args.iter()
        .map(|a| format_windows_arg(a))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Creates a desktop shortcut in the current user's Desktop directory
/// (resolved via [`crate::identity::desktop_dir`]).
pub fn create_desktop_shortcut(spec: &DesktopShortcutSpec) -> Result<DesktopShortcutReport, String> {
    let dest =
        desktop_dir().ok_or_else(|| "Could not determine user Desktop directory".to_string())?;
    create_desktop_shortcut_in_dir(&dest, spec)
}

/// Creates a desktop shortcut inside `desktop_dir` according to `spec`.
pub fn create_desktop_shortcut_in_dir(
    desktop_dir: &Path,
    spec: &DesktopShortcutSpec,
) -> Result<DesktopShortcutReport, String> {
    if spec.id.trim().is_empty() || spec.id.contains('\0') {
        return Err("Invalid shortcut identifier".to_string());
    }

    let safe_name = sanitize_shortcut_filename(&spec.display_name, &spec.fallback_stem);
    let icon_stem = sanitize_icon_cache_stem(&spec.id);
    let icon_dir = spec
        .icon_cache_dir
        .as_deref()
        .map(|base| base.join("shortcut-icons"));

    #[cfg(windows)]
    {
        let icon_path = if let Some((w, h, ref rgba)) = spec.icon_rgba {
            let cache_dir = icon_dir
                .as_deref()
                .ok_or_else(|| "icon_cache_dir is required when icon_rgba is provided".to_string())?;
            let ico_bytes = encode_rgba_to_ico(w, h, rgba)?;
            let ico_path = cache_dir.join(format!("{icon_stem}.ico"));
            write_atomic(&ico_path, &ico_bytes).map_err(|e| e.to_string())?;
            Some(ico_path)
        } else {
            spec.icon_path_override.clone().filter(|p| p.is_file())
        };

        fs::create_dir_all(desktop_dir).map_err(|e| e.to_string())?;
        let lnk_path = desktop_dir.join(format!("{safe_name}.lnk"));
        let clean_lnk = win32::strip_extended_prefix(&lnk_path);
        let clean_exe = win32::strip_extended_prefix(&spec.exe_path);
        let clean_work = spec
            .working_dir
            .as_deref()
            .map(win32::strip_extended_prefix)
            .or_else(|| clean_exe.parent().map(Path::to_path_buf));
        let clean_icon = icon_path
            .as_deref()
            .map(win32::strip_extended_prefix)
            .unwrap_or_else(|| clean_exe.clone());
        let args = format_windows_args(&spec.args);
        let description: String = spec
            .description
            .chars()
            .filter(|c| !c.is_control())
            .take(250)
            .collect();

        win32::write_lnk_shortcut(&win32::WinLnkSpec {
            lnk_path: &clean_lnk,
            target_exe: &clean_exe,
            arguments: &args,
            working_dir: clean_work.as_deref(),
            description: &description,
            icon_location: &clean_icon,
            icon_index: 0,
        })?;

        Ok(DesktopShortcutReport {
            shortcut_path: clean_lnk,
            icon_path,
        })
    }

    #[cfg(all(unix, not(target_os = "macos")))]
    {
        use std::os::unix::fs::PermissionsExt as _;

        let icon_path = if let Some((w, h, ref rgba)) = spec.icon_rgba {
            let cache_dir = icon_dir
                .as_deref()
                .ok_or_else(|| "icon_cache_dir is required when icon_rgba is provided".to_string())?;
            let png_bytes = encode_rgba_to_png_256(w, h, rgba)?;
            let png_path = cache_dir.join(format!("{icon_stem}.png"));
            write_atomic(&png_path, &png_bytes).map_err(|e| e.to_string())?;
            Some(png_path)
        } else {
            spec.icon_path_override.clone().filter(|p| p.is_file())
        };

        fs::create_dir_all(desktop_dir).map_err(|e| e.to_string())?;
        let desktop_file = desktop_dir.join(format!("{safe_name}.desktop"));
        let content = format_linux_desktop_entry(spec, icon_path.as_deref())
            .ok_or_else(|| "Invalid executable path for Linux .desktop shortcut".to_string())?;
        write_atomic(&desktop_file, content.as_bytes()).map_err(|e| e.to_string())?;
        fs::set_permissions(&desktop_file, fs::Permissions::from_mode(0o755))
            .map_err(|e| e.to_string())?;

        Ok(DesktopShortcutReport {
            shortcut_path: desktop_file,
            icon_path,
        })
    }

    #[cfg(target_os = "macos")]
    {
        use std::os::unix::fs::PermissionsExt as _;

        let icon_path = if let Some((w, h, ref rgba)) = spec.icon_rgba {
            let cache_dir = icon_dir
                .as_deref()
                .ok_or_else(|| "icon_cache_dir is required when icon_rgba is provided".to_string())?;
            let ico_bytes = encode_rgba_to_ico(w, h, rgba)?;
            let ico_path = cache_dir.join(format!("{icon_stem}.ico"));
            write_atomic(&ico_path, &ico_bytes).map_err(|e| e.to_string())?;
            Some(ico_path)
        } else {
            spec.icon_path_override.clone().filter(|p| p.is_file())
        };

        fs::create_dir_all(desktop_dir).map_err(|e| e.to_string())?;
        let shortcut_path = match spec.macos_kind {
            MacOsShortcutKind::CommandScript => {
                let command_file = desktop_dir.join(format!("{safe_name}.command"));
                let script = format_macos_command_script(&spec.exe_path, &spec.args)
                    .ok_or_else(|| "Invalid executable path for macOS shortcut".to_string())?;
                write_atomic(&command_file, script.as_bytes()).map_err(|e| e.to_string())?;
                fs::set_permissions(&command_file, fs::Permissions::from_mode(0o755))
                    .map_err(|e| e.to_string())?;
                command_file
            }
            MacOsShortcutKind::AppBundle => {
                let bundle_dir = desktop_dir.join(format!("{safe_name}.app"));
                let bundle_id = format!("{}.{icon_stem}", spec.macos_bundle_id_prefix);
                write_macos_app_bundle(
                    &bundle_dir,
                    &bundle_id,
                    &spec.display_name,
                    &spec.exe_path,
                    &spec.args,
                )?
            }
        };

        Ok(DesktopShortcutReport {
            shortcut_path,
            icon_path,
        })
    }

    #[cfg(not(any(windows, unix)))]
    {
        let _ = (safe_name, icon_stem, icon_dir, desktop_dir);
        Err("Desktop shortcuts are not supported on this operating system".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sanitize_shortcut_filename_handles_cjk_reserved_and_forbidden_chars() {
        assert_eq!(
            sanitize_shortcut_filename("我的笔记 2.1 草稿", "Shortcut"),
            "我的笔记 2.1 草稿"
        );
        assert_eq!(sanitize_shortcut_filename("CON", "Shortcut"), "_CON");
        assert_eq!(
            sanitize_shortcut_filename("lpt9.lnk", "Shortcut"),
            "_lpt9.lnk"
        );
        assert_eq!(sanitize_shortcut_filename(":::...", "Shortcut"), "Shortcut");
    }

    #[test]
    fn linux_and_macos_shortcut_formatters_escape_safely() {
        assert_eq!(
            escape_desktop_exec_arg("--launch=100% \"Pro\" $HOME `id` a\\b"),
            r#""--launch=100%% \\"Pro\\" \\$HOME \\`id\\` a\\\\b""#
        );
        let mac = format_macos_command_script(
            Path::new("/Applications/Notes.app/Contents/MacOS/notes"),
            &["--launch=my'pack".to_string()],
        )
        .expect("macos script");
        assert!(mac.contains("'--launch=my'\\''pack'"));

        let plist = format_macos_app_bundle_plist("com.example.app", "Pack <A&B>", "launcher");
        assert!(plist.contains("<string>Pack &lt;A&amp;B&gt;</string>"));

        let inetloc = format_macos_inetloc_plist("notes", "open/lobby 1").expect("inetloc");
        assert!(inetloc.contains("notes://open%2Flobby%201"));

        let tmp = tempfile::tempdir().expect("tempdir");
        let bundle = write_macos_app_bundle(
            &tmp.path().join("MyPack.app"),
            "com.example.mypack",
            "MyPack",
            Path::new("/usr/local/bin/notes"),
            &["--launch=mypack".to_string()],
        )
        .expect("write app bundle");
        assert!(bundle.join("Contents/Info.plist").is_file());
        assert!(bundle.join("Contents/MacOS/launcher").is_file());
    }

    #[test]
    fn a_linux_shortcut_names_only_the_categories_it_is_given() {
        let mut spec = DesktopShortcutSpec {
            id: "doc-1".to_string(),
            display_name: "Report".to_string(),
            description: "Open Report".to_string(),
            exe_path: PathBuf::from("/usr/bin/notes"),
            args: vec!["--open=doc-1".to_string()],
            working_dir: None,
            categories: String::new(),
            icon_rgba: None,
            icon_path_override: None,
            icon_cache_dir: None,
            fallback_stem: "Shortcut".to_string(),
            macos_bundle_id_prefix: "com.example.shortcut".to_string(),
            macos_kind: MacOsShortcutKind::CommandScript,
        };
        let plain = format_linux_desktop_entry(&spec, None).expect("entry");
        assert!(!plain.contains("Categories="), "{plain}");
        assert!(plain.ends_with("Terminal=false\n"), "{plain}");

        spec.categories = "Office;".to_string();
        let office = format_linux_desktop_entry(&spec, None).expect("entry");
        assert!(
            office.ends_with("Terminal=false\nCategories=Office;\n"),
            "{office}"
        );
    }

    #[test]
    fn new_and_the_setters_make_the_spec_a_literal_does() {
        let literal = DesktopShortcutSpec {
            id: "doc-1".to_string(),
            display_name: "Report".to_string(),
            description: "Open Report".to_string(),
            exe_path: PathBuf::from("/usr/bin/notes"),
            args: vec!["--open=doc-1".to_string()],
            working_dir: Some(PathBuf::from("/srv/docs")),
            categories: "Office;".to_string(),
            icon_rgba: Some((1, 1, vec![0, 0, 0, 255])),
            icon_path_override: Some(PathBuf::from("/srv/docs/report.png")),
            icon_cache_dir: Some(PathBuf::from("/srv/cache")),
            fallback_stem: "Document".to_string(),
            macos_bundle_id_prefix: "com.example.shortcut".to_string(),
            macos_kind: MacOsShortcutKind::AppBundle,
        };
        let built = DesktopShortcutSpec::new("doc-1", "Report", "/usr/bin/notes")
            .with_description("Open Report")
            .with_args(["--open=doc-1"])
            .with_working_dir("/srv/docs")
            .with_categories("Office;")
            .with_icon_rgba(1, 1, vec![0, 0, 0, 255])
            .with_icon_path_override("/srv/docs/report.png")
            .with_icon_cache_dir("/srv/cache")
            .with_fallback_stem("Document")
            .with_macos_bundle_id_prefix("com.example.shortcut")
            .with_macos_kind(MacOsShortcutKind::AppBundle);
        assert_eq!(format!("{built:?}"), format!("{literal:?}"));

        let plain = DesktopShortcutSpec::new("doc-1", "", "/usr/bin/notes");
        assert!(plain.args.is_empty() && plain.working_dir.is_none());
        assert!(plain.icon_rgba.is_none() && plain.icon_cache_dir.is_none());
        assert_eq!(plain.macos_kind, MacOsShortcutKind::CommandScript);
        // An empty name still makes a file name.
        assert_eq!(
            sanitize_shortcut_filename(&plain.display_name, &plain.fallback_stem),
            "Shortcut"
        );
        let entry = format_linux_desktop_entry(&plain, None).expect("entry");
        assert!(entry.contains("Name=Shortcut\n") && entry.contains("Exec=/usr/bin/notes\n"));
    }

    #[cfg(windows)]
    #[test]
    fn windows_com_shortcut_roundtrip_via_windows_062_with_cjk_and_ico() {
        let tmp = tempfile::tempdir().expect("tempdir");
        let desktop = tmp.path().join("Desktop");
        let cache = tmp.path().join("cache");
        let exe = std::env::current_exe().expect("current_exe");
        let rgba: Vec<u8> = [0x17u8, 0xDD, 0x62, 0xFF].repeat(16);

        let spec = DesktopShortcutSpec {
            id: "inst-cjk-1".to_string(),
            display_name: "我的笔记 2.1 (草稿)".to_string(),
            description: "Open 我的笔记 2.1 (草稿) with Notes".to_string(),
            exe_path: exe.clone(),
            args: vec!["--launch=inst-cjk-1".to_string()],
            working_dir: None,
            categories: "Office;".to_string(),
            icon_rgba: Some((4, 4, rgba)),
            icon_path_override: None,
            icon_cache_dir: Some(cache),
            fallback_stem: "Shortcut".to_string(),
            macos_bundle_id_prefix: "com.example.shortcut".to_string(),
            macos_kind: MacOsShortcutKind::CommandScript,
        };

        let report = create_desktop_shortcut_in_dir(&desktop, &spec).expect("create shortcut");
        assert!(report.shortcut_path.is_file());
        let icon_path = report.icon_path.expect("ico generated");
        assert!(icon_path.is_file());

        let loaded = win32::read_lnk_shortcut(&report.shortcut_path).expect("read .lnk");
        assert_eq!(loaded.arguments, "--launch=inst-cjk-1");
        assert_eq!(loaded.description, spec.description);
        assert_eq!(loaded.icon_index, 0);
        assert!(
            loaded
                .icon_path
                .eq_ignore_ascii_case(&win32::strip_extended_prefix(&icon_path).to_string_lossy())
        );
        assert!(
            loaded
                .target_path
                .eq_ignore_ascii_case(&win32::strip_extended_prefix(&exe).to_string_lossy())
        );
    }
}
