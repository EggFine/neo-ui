// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! One key or one shortcut, drawn as a small key cap (`kbd.tsx`).

use gpui_kit::component::ActiveTheme as _;
use gpui_kit::*;
use neo_look::{CAPTION, radius_sm};

/// Formats a shortcut display chord (e.g. `"Ctrl+K"`, `"Alt+←"`, `"Ctrl+Shift+M"`)
/// for the current host platform (`⌘`/`⌥`/`⇧`/`⌃` on macOS).
pub fn format_shortcut_chord(raw: &str) -> SharedString {
    format_shortcut_chord_for(raw, cfg!(target_os = "macos"))
}

/// Pure testable platform formatter for shortcut chords.
pub fn format_shortcut_chord_for(raw: &str, is_macos: bool) -> SharedString {
    if !is_macos {
        return SharedString::from(raw.to_string());
    }
    if matches!(raw, "Ctrl+Tab" | "Ctrl+Shift+Tab") {
        return SharedString::from(raw.replace("Ctrl+", "⌃").replace("Shift+", "⇧"));
    }
    SharedString::from(
        raw.replace("Ctrl+", "⌘")
            .replace("Alt+", "⌥")
            .replace("Shift+", "⇧"),
    )
}

/// `label` with its shortcut after it, the way a tooltip shows it: "Save (Ctrl+S)",
/// "保存（⌘S）". The chord is written as [`format_shortcut_chord`] takes it, and comes
/// out for the host platform; the brackets follow the language.
pub fn with_shortcut(label: impl AsRef<str>, chord: &str) -> SharedString {
    with_shortcut_for(label.as_ref(), chord, cfg!(target_os = "macos"))
}

/// [`with_shortcut`] for a given platform.
pub fn with_shortcut_for(label: &str, chord: &str, is_macos: bool) -> SharedString {
    let keys = format_shortcut_chord_for(chord, is_macos);
    SharedString::from(
        rust_i18n::t!("shortcut.with_label", label = label, keys = keys.as_ref()).into_owned(),
    )
}

/// A key cap saying `keys`: "Ctrl+K", "Esc", "↑".
pub fn kbd(keys: impl Into<SharedString>, cx: &App) -> Div {
    let theme = cx.theme();
    div()
        .flex()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .h(rems(1.25))
        .min_w(rems(1.25))
        .px(rems(0.375))
        .rounded(radius_sm(cx))
        // The edge keeps the cap apart from a field or a tinted panel, whose
        // fill can be the cap's own.
        .border_1()
        .border_color(theme.border)
        .bg(theme.muted)
        .text_size(CAPTION)
        .line_height(relative(1.45))
        .font_weight(FontWeight::MEDIUM)
        .whitespace_nowrap()
        .text_color(theme.muted_foreground)
        .child(keys.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[::core::prelude::v1::test]
    fn format_shortcut_chord_handles_macos_and_non_macos() {
        assert_eq!(format_shortcut_chord_for("Ctrl+K", false).as_ref(), "Ctrl+K");
        assert_eq!(format_shortcut_chord_for("Ctrl+K", true).as_ref(), "⌘K");
        assert_eq!(format_shortcut_chord_for("Ctrl+Shift+M", true).as_ref(), "⌘⇧M");
        assert_eq!(format_shortcut_chord_for("Alt+←", true).as_ref(), "⌥←");
        assert_eq!(format_shortcut_chord_for("Ctrl+Tab", true).as_ref(), "⌃Tab");
        assert_eq!(
            format_shortcut_chord_for("Ctrl+Shift+Tab", true).as_ref(),
            "⌃⇧Tab"
        );
    }

    #[::core::prelude::v1::test]
    fn a_label_with_its_shortcut_follows_the_language_and_the_platform() {
        let locale = crate::test_locale("en");
        assert_eq!(
            with_shortcut_for("Save", "Ctrl+S", false).as_ref(),
            "Save (Ctrl+S)"
        );
        assert_eq!(
            with_shortcut_for("Save", "Ctrl+S", true).as_ref(),
            "Save (⌘S)"
        );
        locale.set("zh-CN");
        assert_eq!(
            with_shortcut_for("保存", "Ctrl+S", false).as_ref(),
            "保存（Ctrl+S）"
        );
        assert_eq!(
            with_shortcut_for("返回", "Esc", true).as_ref(),
            "返回（Esc）"
        );
    }
}
