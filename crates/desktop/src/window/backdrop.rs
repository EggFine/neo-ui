// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Pure Windows 11 DWM backdrop resolution, OS build parsing, and caption-style
//! transition rules shared across NCL and NSL.

use std::sync::OnceLock;

use gpui_kit::WindowBackgroundAppearance;

/// First Windows 11 build supporting native Mica (`22000`, Windows 11 21H2).
pub const FIRST_MICA_BUILD: u32 = 22_000;

/// First Windows 11 build exposing `DWMWA_SYSTEMBACKDROP_TYPE` (`22621`, 22H2:
/// Mica, Mica Alt, and Acrylic).
pub const SYSTEM_BACKDROP_MIN_BUILD: u32 = 22_621;

/// `WS_DLGFRAME` (`0x0040_0000`): cleared while native Win11 backdrops are active
/// so DWM does not paint native caption buttons behind GPUI's custom titlebar.
pub const WS_DLGFRAME_FLAG: u32 = 0x0040_0000;

/// `WS_THICKFRAME` (`0x0004_0000`): checked before restoring `WS_DLGFRAME` so
/// borderless fullscreen windows are never altered when disabling backdrops.
pub const WS_THICKFRAME_FLAG: u32 = 0x0004_0000;

pub const DWMSBT_MAINWINDOW_VAL: i32 = 2;
pub const DWMSBT_TRANSIENTWINDOW_VAL: i32 = 3;
pub const DWMSBT_TABBEDWINDOW_VAL: i32 = 4;

/// Native Windows 11 DWM backdrop material requested for a top-level window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NativeWindowBackdrop {
    #[default]
    None,
    Mica,
    MicaAlt,
    Acrylic,
}

impl NativeWindowBackdrop {
    /// Parses a persisted backdrop string (`"mica"`, `"mica_alt"`, `"acrylic"`, or `"none"`).
    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "mica" => Self::Mica,
            "mica_alt" | "mica-alt" | "micaalt" => Self::MicaAlt,
            "acrylic" => Self::Acrylic,
            _ => Self::None,
        }
    }

    /// Canonical persisted identifier.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Mica => "mica",
            Self::MicaAlt => "mica_alt",
            Self::Acrylic => "acrylic",
        }
    }

    pub const fn is_enabled(self) -> bool {
        !matches!(self, Self::None)
    }

    /// Maps this backdrop material to the matching GPUI [`WindowBackgroundAppearance`].
    pub const fn window_background_appearance(self) -> WindowBackgroundAppearance {
        match self {
            Self::None => WindowBackgroundAppearance::Opaque,
            Self::Mica => WindowBackgroundAppearance::MicaBackdrop,
            Self::MicaAlt => WindowBackgroundAppearance::MicaAltBackdrop,
            Self::Acrylic => WindowBackgroundAppearance::Blurred,
        }
    }
}

/// Win32 DWM attribute strategy selected for a given Windows OS build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicaDwmStrategy {
    /// Windows 10 or non-Windows (`build < 22000`): native Mica unsupported.
    Unsupported,
    /// Windows 11 21H2 (`22000..=22620`): legacy `DWMWA_MICA_EFFECT` (`1029`).
    LegacyMicaEffect,
    /// Windows 11 22H2+ (`>= 22621`): documented `DWMWA_SYSTEMBACKDROP_TYPE` (`38`).
    SystemBackdrop,
}

/// Resolved Win32 DWM backdrop attribute operation.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResolvedDwmBackdrop {
    Disable,
    LegacyMica,
    SystemBackdrop(i32),
}

/// Parses the numeric Windows build from `kernel_version` (e.g. `"26100"`,
/// `"10.0.22621.4317"`) or `os_version` (e.g. `"11 (26100)"`).
pub fn windows_build_from(kernel_version: Option<&str>, os_version: Option<&str>) -> Option<u32> {
    let first_build_number = |text: &str| -> Option<u32> {
        let mut current: Option<u32> = None;
        for ch in text.chars() {
            if let Some(digit) = ch.to_digit(10) {
                current = Some(current.unwrap_or(0).saturating_mul(10).saturating_add(digit));
            } else if let Some(val) = current.take()
                && val >= 1000
            {
                return Some(val);
            }
        }
        current.filter(|&val| val >= 1000)
    };
    kernel_version.and_then(first_build_number).or_else(|| {
        let os = os_version?;
        os.split_once('(')
            .and_then(|(_, inside)| first_build_number(inside))
            .or_else(|| first_build_number(os))
    })
}

/// Returns the cached host Windows OS build number, or `None` on non-Windows.
pub fn current_windows_build() -> Option<u32> {
    static BUILD: OnceLock<Option<u32>> = OnceLock::new();
    *BUILD.get_or_init(|| {
        if !cfg!(windows) {
            return None;
        }
        windows_build_from(
            sysinfo::System::kernel_version().as_deref(),
            sysinfo::System::os_version().as_deref(),
        )
    })
}

pub fn mica_supported_for_build(build: Option<u32>) -> bool {
    build.is_some_and(|b| b >= FIRST_MICA_BUILD)
}

pub fn backdrop_22h2_supported_for_build(build: Option<u32>) -> bool {
    build.is_some_and(|b| b >= SYSTEM_BACKDROP_MIN_BUILD)
}

pub fn mica_supported() -> bool {
    mica_supported_for_build(current_windows_build())
}

pub fn backdrop_22h2_supported() -> bool {
    backdrop_22h2_supported_for_build(current_windows_build())
}

/// Selects the Win32 DWM Mica/backdrop API supported on `build`.
pub fn mica_dwm_strategy_for_build(build: Option<u32>) -> MicaDwmStrategy {
    match build {
        Some(b) if b >= SYSTEM_BACKDROP_MIN_BUILD => MicaDwmStrategy::SystemBackdrop,
        Some(b) if b >= FIRST_MICA_BUILD => MicaDwmStrategy::LegacyMicaEffect,
        _ => MicaDwmStrategy::Unsupported,
    }
}

/// Resolves the effective backdrop material after applying OS-build degradation
/// (Win11 21H2 gracefully degrades `MicaAlt`/`Acrylic` to legacy `Mica`).
pub fn resolve_effective_backdrop(
    material: NativeWindowBackdrop,
    build: Option<u32>,
) -> NativeWindowBackdrop {
    match (material, mica_dwm_strategy_for_build(build)) {
        (NativeWindowBackdrop::None, _) | (_, MicaDwmStrategy::Unsupported) => {
            NativeWindowBackdrop::None
        }
        (other, MicaDwmStrategy::SystemBackdrop) => other,
        (
            NativeWindowBackdrop::Mica
            | NativeWindowBackdrop::MicaAlt
            | NativeWindowBackdrop::Acrylic,
            MicaDwmStrategy::LegacyMicaEffect,
        ) => NativeWindowBackdrop::Mica,
    }
}

/// Resolves the concrete Win32 DWM attribute action for `(material, build)`.
pub fn resolve_native_backdrop_action(
    material: NativeWindowBackdrop,
    build: Option<u32>,
) -> ResolvedDwmBackdrop {
    match (material, mica_dwm_strategy_for_build(build)) {
        (NativeWindowBackdrop::None, _) | (_, MicaDwmStrategy::Unsupported) => {
            ResolvedDwmBackdrop::Disable
        }
        (NativeWindowBackdrop::Mica, MicaDwmStrategy::SystemBackdrop) => {
            ResolvedDwmBackdrop::SystemBackdrop(DWMSBT_MAINWINDOW_VAL)
        }
        (NativeWindowBackdrop::MicaAlt, MicaDwmStrategy::SystemBackdrop) => {
            ResolvedDwmBackdrop::SystemBackdrop(DWMSBT_TABBEDWINDOW_VAL)
        }
        (NativeWindowBackdrop::Acrylic, MicaDwmStrategy::SystemBackdrop) => {
            ResolvedDwmBackdrop::SystemBackdrop(DWMSBT_TRANSIENTWINDOW_VAL)
        }
        (
            NativeWindowBackdrop::Mica
            | NativeWindowBackdrop::MicaAlt
            | NativeWindowBackdrop::Acrylic,
            MicaDwmStrategy::LegacyMicaEffect,
        ) => ResolvedDwmBackdrop::LegacyMica,
    }
}

/// Computes the desired `GWL_STYLE` when toggling native Win11 DWM backdrops.
pub const fn style_for_native_backdrop(current_style: u32, enabled: bool) -> u32 {
    if enabled {
        current_style & !WS_DLGFRAME_FLAG
    } else if (current_style & WS_THICKFRAME_FLAG) != 0 {
        current_style | WS_DLGFRAME_FLAG
    } else {
        current_style
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backdrop_resolution_and_style_transitions_are_deterministic() {
        assert_eq!(mica_dwm_strategy_for_build(None), MicaDwmStrategy::Unsupported);
        assert_eq!(mica_dwm_strategy_for_build(Some(19_045)), MicaDwmStrategy::Unsupported);
        assert_eq!(
            mica_dwm_strategy_for_build(Some(22_000)),
            MicaDwmStrategy::LegacyMicaEffect
        );
        assert_eq!(
            mica_dwm_strategy_for_build(Some(22_621)),
            MicaDwmStrategy::SystemBackdrop
        );
        assert_eq!(
            resolve_effective_backdrop(NativeWindowBackdrop::Acrylic, Some(22_000)),
            NativeWindowBackdrop::Mica
        );
        assert_eq!(
            resolve_native_backdrop_action(NativeWindowBackdrop::MicaAlt, Some(26_100)),
            ResolvedDwmBackdrop::SystemBackdrop(DWMSBT_TABBEDWINDOW_VAL)
        );

        let normal: u32 = 0x14CF_0000;
        let glass = style_for_native_backdrop(normal, true);
        assert_eq!(glass & WS_DLGFRAME_FLAG, 0);
        assert_eq!(style_for_native_backdrop(glass, false), normal);

        let fullscreen: u32 = 0x1400_0000;
        assert_eq!(style_for_native_backdrop(fullscreen, false), fullscreen);
    }
}
