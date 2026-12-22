// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! neo-desktop's configuration as an app outside the crate builds and reads
//! it: by constructors and setters, as `#[non_exhaustive]` leaves no literal.

use neo_desktop::AppIdentity;
use neo_desktop::crash::CrashConfig;
use neo_desktop::ipc::{IpcEvent, IpcPayload};
use neo_desktop::shortcut::{DesktopShortcutSpec, MacOsShortcutKind};
use neo_desktop::tray::{TrayEvent, TrayMenuEntry, TrayMenuSpec};
use neo_desktop::window::WindowPlacement;

const NOTES: AppIdentity = AppIdentity::new("com.example.notes", "notes", "Example Notes")
    .with_short_name("Notes")
    .with_protocol_scheme("notes");

#[test]
fn an_app_builds_its_configuration_with_constructors() {
    assert_eq!(NOTES.short_name, "Notes");

    let mut crash = CrashConfig::for_identity(&NOTES, "1.0.0").with_dialog_title("Notes");
    crash.version = "1.0.1".to_string();
    assert_eq!(crash.dialog_title, "Notes");

    let spec = DesktopShortcutSpec::new("notes", "Notes", "/opt/notes/notes")
        .with_macos_kind(MacOsShortcutKind::AppBundle);
    assert_eq!(spec.macos_kind, MacOsShortcutKind::AppBundle);

    let tray = TrayMenuSpec::new("Notes", vec![TrayMenuEntry::action("open", "Open")]);
    assert_eq!(tray.entries.len(), 1);

    let mut placement = WindowPlacement::default();
    placement.width = 900.0;
    assert!(!placement.maximized);
}

#[test]
fn an_ipc_payload_is_read_through_its_getters() {
    let payload = IpcPayload::new(7, "JOIN notes://a").expect("valid");
    assert_eq!(payload.copydata_tag(), 7);
    assert_eq!(payload.copydata_bytes(), b"JOIN notes://a");
    assert_eq!(payload.unix_line(), b"JOIN notes://a\n");
}

#[test]
fn events_are_matched_with_a_wildcard_arm() {
    let said = |event: &TrayEvent| match event {
        TrayEvent::Activated => "activated",
        TrayEvent::Ipc(IpcEvent::OpenUrl(_)) => "url",
        _ => "other",
    };
    assert_eq!(said(&TrayEvent::Activated), "activated");
    assert_eq!(
        said(&TrayEvent::Ipc(IpcEvent::OpenUrl("notes://a".into()))),
        "url"
    );
    assert_eq!(said(&TrayEvent::TaskbarRecreated), "other");
}
