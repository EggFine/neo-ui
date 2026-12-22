// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Application identity metadata and cross-platform standard directory helpers
//! for an app built on neo-ui.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui_kit::{Image, ImageFormat};

/// Static desktop shell identity describing the desktop application that uses
/// this crate.
///
/// Parameterizing IPC, tray, window icons, URL protocol registration, and crash
/// reporting through `AppIdentity` lets every app share the same desktop
/// integration code: every name the user or the system sees comes from here.
///
/// Built with [`AppIdentity::new`] and its `with_*` setters, which are all
/// `const fn`; the fields stay readable, and a field added later is not a
/// break.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AppIdentity {
    /// Reverse-DNS application identifier (e.g. `"com.example.notes"`).
    pub app_id: &'static str,
    /// Lowercase ASCII slug (e.g. `"notes"`).
    pub slug: &'static str,
    /// Full display name (e.g. `"Example Notes"`).
    pub display_name: &'static str,
    /// Short display name (e.g. `"Notes"`).
    pub short_name: &'static str,
    /// Platform-conventional data folder name (e.g. `"Example Notes"`).
    pub data_dir_name: &'static str,
    /// Win32 message-window class/title prefix (e.g. `"Notes"` -> `"NotesTrayHostClass"`).
    pub window_class_prefix: &'static str,
    /// Windows named mutex identifier (e.g. `"Local\\ExampleNotesSingleInstance"`).
    /// Empty stands for one made from `app_id`: [`Self::single_instance_mutex_name`].
    pub single_instance_mutex: &'static str,
    /// POSIX Unix domain socket filename inside runtime/temp dir (e.g. `"notes.sock"`).
    /// Empty stands for `<slug>.sock`: [`Self::ipc_socket_filename`].
    pub ipc_socket_name: &'static str,
    /// Optional socket filename preferred inside `<data_dir>` on Unix when within `sun_path` bounds.
    pub data_dir_ipc_socket_name: Option<&'static str>,
    /// Optional custom URL protocol scheme without `://` (e.g. `Some("notes")`).
    pub protocol_scheme: Option<&'static str>,
    /// Default system tray tooltip text.
    pub tray_tooltip: &'static str,
    /// Embedded PNG icon bytes (used for GPUI chrome and Linux `.desktop` icon fallback).
    pub icon_png_bytes: &'static [u8],
    /// Embedded multi-size `.ico` bytes (fallback when PE resource ID 1 is absent on Windows).
    pub icon_ico_bytes: &'static [u8],
}

impl AppIdentity {
    /// An identity from the three names every app has: its reverse-DNS
    /// `app_id`, its lowercase ASCII `slug` and the `display_name` people
    /// see. The rest starts from these, and a `with_*` setter changes each:
    ///
    /// - [`Self::short_name`], [`Self::data_dir_name`] and
    ///   [`Self::tray_tooltip`] are `display_name`;
    /// - [`Self::window_class_prefix`] is `app_id`;
    /// - [`Self::single_instance_mutex`] and [`Self::ipc_socket_name`] are
    ///   empty, which stands for names made from the identity
    ///   ([`Self::single_instance_mutex_name`], [`Self::ipc_socket_filename`]);
    /// - there is no socket in the data folder, no URL scheme and no icon.
    ///
    /// ```ignore
    /// const NOTES: AppIdentity = AppIdentity::new("com.example.notes", "notes", "Example Notes")
    ///     .with_short_name("Notes")
    ///     .with_protocol_scheme("notes")
    ///     .with_icons(include_bytes!("../assets/icon.png"), include_bytes!("../assets/icon.ico"));
    /// ```
    pub const fn new(app_id: &'static str, slug: &'static str, display_name: &'static str) -> Self {
        Self {
            app_id,
            slug,
            display_name,
            short_name: display_name,
            data_dir_name: display_name,
            window_class_prefix: app_id,
            single_instance_mutex: "",
            ipc_socket_name: "",
            data_dir_ipc_socket_name: None,
            protocol_scheme: None,
            tray_tooltip: display_name,
            icon_png_bytes: &[],
            icon_ico_bytes: &[],
        }
    }

    /// The short name, such as `"Notes"` for `"Example Notes"`: the crash
    /// dialog's and the tray's.
    pub const fn with_short_name(mut self, short_name: &'static str) -> Self {
        self.short_name = short_name;
        self
    }

    /// The name of the app's data folder on Windows and macOS.
    pub const fn with_data_dir_name(mut self, data_dir_name: &'static str) -> Self {
        self.data_dir_name = data_dir_name;
        self
    }

    /// What the hidden tray and IPC window's class and title start with.
    pub const fn with_window_class_prefix(mut self, prefix: &'static str) -> Self {
        self.window_class_prefix = prefix;
        self
    }

    /// The Windows mutex that keeps one instance, such as
    /// `"Local\\ExampleNotesSingleInstance"`.
    pub const fn with_single_instance_mutex(mut self, mutex: &'static str) -> Self {
        self.single_instance_mutex = mutex;
        self
    }

    /// The Unix socket's file name, such as `"notes.sock"`.
    pub const fn with_ipc_socket_name(mut self, socket_name: &'static str) -> Self {
        self.ipc_socket_name = socket_name;
        self
    }

    /// A socket file name to use inside the data folder first, where its
    /// path is short enough.
    pub const fn with_data_dir_ipc_socket_name(mut self, socket_name: &'static str) -> Self {
        self.data_dir_ipc_socket_name = Some(socket_name);
        self
    }

    /// The URL scheme the app opens, without `://`.
    pub const fn with_protocol_scheme(mut self, scheme: &'static str) -> Self {
        self.protocol_scheme = Some(scheme);
        self
    }

    /// What the tray icon says while the pointer rests on it.
    pub const fn with_tray_tooltip(mut self, tooltip: &'static str) -> Self {
        self.tray_tooltip = tooltip;
        self
    }

    /// The app's icon, as a PNG and as a multi-size `.ico`.
    pub const fn with_icons(mut self, png: &'static [u8], ico: &'static [u8]) -> Self {
        self.icon_png_bytes = png;
        self.icon_ico_bytes = ico;
        self
    }

    /// The Windows mutex that keeps one instance:
    /// [`Self::single_instance_mutex`], or when that is empty
    /// `Local\<app_id>.SingleInstance`.
    pub fn single_instance_mutex_name(&self) -> String {
        if self.single_instance_mutex.is_empty() {
            // A backslash past the namespace would name a path, not a mutex.
            format!("Local\\{}.SingleInstance", self.app_id.replace('\\', "_"))
        } else {
            self.single_instance_mutex.to_string()
        }
    }

    /// The Unix socket's file name: [`Self::ipc_socket_name`], or when that is
    /// empty `<slug>.sock`.
    pub fn ipc_socket_filename(&self) -> String {
        if self.ipc_socket_name.is_empty() {
            format!("{}.sock", self.slug)
        } else {
            self.ipc_socket_name.to_string()
        }
    }

    /// Win32 hidden tray/IPC host window class name.
    pub fn tray_window_class(&self) -> String {
        format!("{}TrayHostClass", self.window_class_prefix)
    }

    /// Win32 hidden tray/IPC host window title.
    pub fn tray_window_title(&self) -> String {
        format!("{}TrayHost", self.window_class_prefix)
    }

    /// FreeDesktop `.desktop` filename for protocol registration (`<slug>.desktop`).
    pub fn protocol_desktop_filename(&self) -> String {
        format!("{}.desktop", self.slug)
    }

    /// FreeDesktop MIME handler type (`x-scheme-handler/<scheme>`), if a scheme is configured.
    pub fn protocol_mime_type(&self) -> Option<String> {
        self.protocol_scheme
            .filter(|s| !s.is_empty())
            .map(|s| format!("x-scheme-handler/{s}"))
    }

    /// Wraps [`Self::icon_png_bytes`] as a GPUI [`Image`] when non-empty.
    pub fn app_icon_image(&self) -> Option<Arc<Image>> {
        if self.icon_png_bytes.is_empty() {
            return None;
        }
        Some(Arc::new(Image::from_bytes(
            ImageFormat::Png,
            self.icon_png_bytes.to_vec(),
        )))
    }
}

/// Resolves the current user's Desktop directory cross-platform using
/// [`dirs::desktop_dir`] (supporting Windows Known Folders / OneDrive redirection,
/// macOS `~/Desktop`, and Linux `XDG_DESKTOP_DIR`), with safe OS fallbacks.
pub fn desktop_dir() -> Option<PathBuf> {
    if let Some(dir) = dirs::desktop_dir()
        && !dir.as_os_str().is_empty()
    {
        return Some(dir);
    }

    #[cfg(windows)]
    if let Some(dir) = windows_known_desktop_dir() {
        return Some(dir);
    }

    dirs::home_dir().map(|home| home.join("Desktop"))
}

/// Resolves the user's Desktop directory if it exists on disk, falling back to
/// `fallback` otherwise (replaces Windows-only `USERPROFILE\Desktop` lookups).
pub fn desktop_dir_or_fallback(fallback: PathBuf) -> PathBuf {
    desktop_dir()
        .filter(|p| p.is_dir())
        .unwrap_or(fallback)
}

/// Resolves the per-user application data directory for `identity`:
/// - Windows: `%APPDATA%\<data_dir_name>`
/// - macOS: `~/Library/Application Support/<data_dir_name>`
/// - Linux/other Unix: `$XDG_DATA_HOME/<slug>` or `~/.local/share/<slug>`
/// - Fallback: `<temp_dir>/<slug>`
pub fn app_data_dir(identity: &AppIdentity) -> PathBuf {
    let leaf = if cfg!(any(windows, target_os = "macos")) {
        identity.data_dir_name
    } else {
        identity.slug
    };
    dirs::data_dir()
        .map(|base| base.join(leaf))
        .unwrap_or_else(|| std::env::temp_dir().join(identity.slug))
}

/// Resolves the per-user runtime or configuration directory for ephemeral IPC
/// sockets, lock files, and runtime state.
///
/// Prefers [`dirs::runtime_dir`] (`$XDG_RUNTIME_DIR` on Linux), then
/// [`dirs::config_dir`] joined with `identity`, falling back to `std::env::temp_dir()`.
pub fn config_runtime_dir(identity: &AppIdentity) -> PathBuf {
    if let Some(runtime) = dirs::runtime_dir() {
        return runtime.join(identity.slug);
    }
    let leaf = if cfg!(any(windows, target_os = "macos")) {
        identity.data_dir_name
    } else {
        identity.slug
    };
    dirs::config_dir()
        .map(|cfg| cfg.join(leaf))
        .unwrap_or_else(|| std::env::temp_dir().join(identity.slug))
}

/// Opens `path` in the native OS file manager (`explorer.exe`, `open`, or `xdg-open`).
pub fn open_directory_in_os(path: &Path) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        let mut cmd = std::process::Command::new("explorer.exe");
        cmd.arg(path);
        neo_runtime::sys::hide_console_window(&mut cmd);
        cmd.spawn()?;
        Ok(())
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open").arg(path).spawn()?;
        Ok(())
    }
    #[cfg(all(not(windows), not(target_os = "macos")))]
    {
        std::process::Command::new("xdg-open").arg(path).spawn()?;
        Ok(())
    }
}

#[cfg(windows)]
fn windows_known_desktop_dir() -> Option<PathBuf> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt as _;

    use windows::Win32::System::Com::CoTaskMemFree;
    use windows::Win32::UI::Shell::{FOLDERID_Desktop, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
    use windows::core::PWSTR;

    struct CoTaskMemGuard(PWSTR);
    impl Drop for CoTaskMemGuard {
        fn drop(&mut self) {
            if !self.0.is_null() {
                // SAFETY: Pointer was allocated by `SHGetKnownFolderPath` via COM task allocator.
                unsafe {
                    CoTaskMemFree(Some(self.0.0.cast()));
                }
            }
        }
    }

    // SAFETY: `FOLDERID_Desktop` is a valid KNOWNFOLDERID constant; returned buffer is freed by guard.
    let raw = unsafe { SHGetKnownFolderPath(&FOLDERID_Desktop, KF_FLAG_DEFAULT, None) }.ok()?;
    let _guard = CoTaskMemGuard(raw);
    if raw.is_null() {
        return None;
    }
    // SAFETY: `SHGetKnownFolderPath` guarantees a NUL-terminated UTF-16 string.
    let slice = unsafe { raw.as_wide() };
    let path = PathBuf::from(OsString::from_wide(slice));
    (!path.as_os_str().is_empty()).then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_IDENTITY: AppIdentity = AppIdentity {
        app_id: "com.example.test",
        slug: "neotest",
        display_name: "NeoTest Launcher",
        short_name: "NeoTest",
        data_dir_name: "NeoTest",
        window_class_prefix: "NeoTest",
        single_instance_mutex: "Local\\NeoTestSingleInstance",
        ipc_socket_name: "neotest.sock",
        data_dir_ipc_socket_name: Some("neotest-ipc.sock"),
        protocol_scheme: Some("neotest"),
        tray_tooltip: "NeoTest",
        icon_png_bytes: &[],
        icon_ico_bytes: &[],
    };

    #[test]
    fn identity_derives_consistent_window_and_protocol_names() {
        assert_eq!(TEST_IDENTITY.tray_window_class(), "NeoTestTrayHostClass");
        assert_eq!(TEST_IDENTITY.tray_window_title(), "NeoTestTrayHost");
        assert_eq!(TEST_IDENTITY.protocol_desktop_filename(), "neotest.desktop");
        assert_eq!(
            TEST_IDENTITY.protocol_mime_type().as_deref(),
            Some("x-scheme-handler/neotest")
        );
        assert!(TEST_IDENTITY.app_icon_image().is_none());
    }

    #[test]
    fn new_and_the_setters_make_the_identity_a_literal_does() {
        const BUILT: AppIdentity =
            AppIdentity::new("com.example.test", "neotest", "NeoTest Launcher")
                .with_short_name("NeoTest")
                .with_data_dir_name("NeoTest")
                .with_window_class_prefix("NeoTest")
                .with_single_instance_mutex("Local\\NeoTestSingleInstance")
                .with_ipc_socket_name("neotest.sock")
                .with_data_dir_ipc_socket_name("neotest-ipc.sock")
                .with_protocol_scheme("neotest")
                .with_tray_tooltip("NeoTest")
                .with_icons(&[], &[]);
        assert_eq!(BUILT, TEST_IDENTITY);
        assert_eq!(
            BUILT.single_instance_mutex_name(),
            "Local\\NeoTestSingleInstance"
        );
        assert_eq!(BUILT.ipc_socket_filename(), "neotest.sock");
    }

    #[test]
    fn a_new_identity_takes_its_other_names_from_the_three() {
        const NOTES: AppIdentity = AppIdentity::new("com.example.notes", "notes", "Example Notes");
        assert_eq!(NOTES.short_name, "Example Notes");
        assert_eq!(NOTES.data_dir_name, "Example Notes");
        assert_eq!(NOTES.tray_tooltip, "Example Notes");
        assert_eq!(NOTES.tray_window_class(), "com.example.notesTrayHostClass");
        assert_eq!(NOTES.data_dir_ipc_socket_name, None);
        assert_eq!(NOTES.protocol_mime_type(), None);
        assert!(NOTES.app_icon_image().is_none());
        // Empty: made from the identity where they are used.
        assert_eq!(
            NOTES.single_instance_mutex_name(),
            "Local\\com.example.notes.SingleInstance"
        );
        assert_eq!(NOTES.ipc_socket_filename(), "notes.sock");
        let odd = AppIdentity::new("odd\\id", "odd", "Odd");
        assert_eq!(
            odd.single_instance_mutex_name(),
            "Local\\odd_id.SingleInstance"
        );
    }

    #[test]
    fn desktop_and_runtime_dirs_resolve_non_empty_paths() {
        let runtime = config_runtime_dir(&TEST_IDENTITY);
        assert!(!runtime.as_os_str().is_empty());
        let data = app_data_dir(&TEST_IDENTITY);
        assert!(!data.as_os_str().is_empty());
        let fallback = std::env::temp_dir();
        let resolved = desktop_dir_or_fallback(fallback.clone());
        assert!(resolved.is_dir() || resolved == fallback);
    }
}
