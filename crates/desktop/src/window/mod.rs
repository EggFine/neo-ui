// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Unified native window chrome, DWM dark mode / rounded corners / Win11
//! backdrop material (`Mica`, `Mica Alt`, `Acrylic`), `WindowIconTracker`
//! (`WM_SETICON` ownership tracking), `ITaskbarList3` taskbar progress,
//! mixed-DPI window placement, and focus/visibility helpers.

mod backdrop;
#[cfg(windows)]
mod win32;
#[cfg(windows)]
mod win32_placement;

use std::collections::HashMap;

use gpui_kit::{Window, px, size};

pub use backdrop::{
    DWMSBT_MAINWINDOW_VAL, DWMSBT_TABBEDWINDOW_VAL, DWMSBT_TRANSIENTWINDOW_VAL, FIRST_MICA_BUILD,
    MicaDwmStrategy, NativeWindowBackdrop, ResolvedDwmBackdrop, SYSTEM_BACKDROP_MIN_BUILD,
    WS_DLGFRAME_FLAG, WS_THICKFRAME_FLAG, backdrop_22h2_supported,
    backdrop_22h2_supported_for_build, current_windows_build, mica_dwm_strategy_for_build,
    mica_supported, mica_supported_for_build, resolve_effective_backdrop,
    resolve_native_backdrop_action, style_for_native_backdrop, windows_build_from,
};
use crate::identity::AppIdentity;

/// Physical outer-border insets around a Win32 client area.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WindowBorders {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Physical monitor work-area rectangle (`rcWork`), supporting negative coordinates.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhysicalRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Target window placement parameters in logical client pixels.
///
/// Start from [`WindowPlacement::default`] and set the fields that differ.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub struct WindowPlacement {
    pub x: Option<f32>,
    pub y: Option<f32>,
    pub width: f32,
    pub height: f32,
    pub maximized: bool,
    pub saved_dpi: Option<u32>,
    pub min_width: f32,
    pub min_height: f32,
}

impl Default for WindowPlacement {
    fn default() -> Self {
        Self {
            x: None,
            y: None,
            width: 1280.0,
            height: 820.0,
            maximized: false,
            saved_dpi: None,
            min_width: 380.0,
            min_height: 560.0,
        }
    }
}

/// Computes a safe DPI scale factor (`[0.5, 8.0]`) from a Win32 DPI value.
pub fn dpi_scale_factor(dpi: u32) -> f32 {
    if dpi == 0 {
        1.0
    } else {
        (dpi as f32 / 96.0).clamp(0.5, 8.0)
    }
}

/// Safely converts a logical window dimension into physical pixels (`[100, 32767]`).
pub fn scale_logical_dim(logical: f32, scale: f32, fallback: i32) -> i32 {
    if !logical.is_finite() || !scale.is_finite() || logical <= 0.0 || scale <= 0.0 {
        return fallback.clamp(100, 32_767);
    }
    (logical * scale).round().clamp(100.0, 32_767.0) as i32
}

/// Safely converts a logical coordinate into physical pixels, rejecting non-finite
/// or out-of-range coordinates.
pub fn scale_logical_coord(logical: f32, scale: f32) -> Option<i32> {
    if !logical.is_finite() || !scale.is_finite() || scale <= 0.0 {
        return None;
    }
    let scaled = (logical * scale).round();
    if !(-65_536.0..=65_536.0).contains(&scaled) {
        return None;
    }
    Some(scaled as i32)
}

/// Inflates a physical client rectangle into the outer window rectangle for `SetWindowPos`.
pub fn inflate_client_rect(
    client_pos: Option<(i32, i32)>,
    client_size: (i32, i32),
    borders: WindowBorders,
) -> (Option<(i32, i32)>, i32, i32) {
    let outer_w = client_size
        .0
        .saturating_add(borders.left.max(0))
        .saturating_add(borders.right.max(0))
        .clamp(100, 32_767);
    let outer_h = client_size
        .1
        .saturating_add(borders.top.max(0))
        .saturating_add(borders.bottom.max(0))
        .clamp(100, 32_767);
    let outer_pos = client_pos.map(|(cx, cy)| {
        (
            cx.saturating_sub(borders.left.max(0)),
            cy.saturating_sub(borders.top.max(0)),
        )
    });
    (outer_pos, outer_w, outer_h)
}

/// Clamps an outer physical window rectangle cleanly inside `work` so mixed-DPI
/// transitions or disconnected monitors never place the titlebar off-screen.
pub fn clamp_physical_rect_to_work_area(
    outer_pos: Option<(i32, i32)>,
    outer_size: (i32, i32),
    min_size: (i32, i32),
    work: PhysicalRect,
) -> (Option<(i32, i32)>, i32, i32) {
    let work_w = work.right.saturating_sub(work.left);
    let work_h = work.bottom.saturating_sub(work.top);
    if work_w <= 0 || work_h <= 0 {
        return (
            outer_pos,
            outer_size.0.clamp(100, 32_767),
            outer_size.1.clamp(100, 32_767),
        );
    }

    let max_w = work_w.min(32_767);
    let max_h = work_h.min(32_767);
    let floor_w = min_size.0.clamp(100, max_w.max(100)).min(max_w);
    let floor_h = min_size.1.clamp(100, max_h.max(100)).min(max_h);
    let clamped_w = outer_size.0.clamp(floor_w, max_w);
    let clamped_h = outer_size.1.clamp(floor_h, max_h);

    let clamped_pos = outer_pos.map(|(ox, oy)| {
        let max_x = work.right.saturating_sub(clamped_w).max(work.left);
        let max_y = work.bottom.saturating_sub(clamped_h).max(work.top);
        (ox.clamp(work.left, max_x), oy.clamp(work.top, max_y))
    });
    (clamped_pos, clamped_w, clamped_h)
}

/// Tracks uniquely owned Win32 `HICON` handles installed via `WM_SETICON` so
/// replaced owned icons are freed while shared/foreign handles are NEVER passed
/// to `DestroyIcon`.
#[derive(Default)]
pub struct WindowIconTracker {
    owned: HashMap<(isize, usize), isize>,
}

impl WindowIconTracker {
    /// Records a `WM_SETICON` update for `(hwnd, slot)` and returns any
    /// previously tracked owned `HICON` raw value that must now be destroyed.
    pub fn record_set(
        &mut self,
        hwnd: isize,
        slot: usize,
        new_raw: isize,
        new_is_owned: bool,
    ) -> Option<isize> {
        let prev_owned = if new_is_owned && new_raw != 0 {
            self.owned.insert((hwnd, slot), new_raw)
        } else {
            self.owned.remove(&(hwnd, slot))
        };
        prev_owned.filter(|&old| old != 0 && old != new_raw)
    }

    /// Removes and returns all tracked owned `(slot, hicon_raw)` entries for `hwnd`.
    pub fn take_window(&mut self, hwnd: isize) -> Vec<(usize, isize)> {
        let slots: Vec<usize> = self
            .owned
            .keys()
            .filter_map(|&(h, slot)| (h == hwnd).then_some(slot))
            .collect();
        let mut out = Vec::with_capacity(slots.len());
        for slot in slots {
            if let Some(icon) = self.owned.remove(&(hwnd, slot)) {
                out.push((slot, icon));
            }
        }
        out
    }
}

/// Cross-platform taskbar progress bar state (`ITaskbarList3` on Windows).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TaskbarState {
    #[default]
    None,
    Indeterminate,
    Normal(u8),
    Paused(u8),
    Error(u8),
}

/// Pure reducer mapping active task counts and average progress into [`TaskbarState`].
pub fn compute_taskbar_state(
    enabled: bool,
    running_count: usize,
    paused_count: usize,
    failed_recent: bool,
    avg_progress_pct: Option<u8>,
) -> TaskbarState {
    if !enabled {
        return TaskbarState::None;
    }
    if running_count > 0 {
        match avg_progress_pct {
            Some(0) | None => TaskbarState::Indeterminate,
            Some(pct) => TaskbarState::Normal(pct.clamp(1, 100)),
        }
    } else if paused_count > 0 {
        TaskbarState::Paused(avg_progress_pct.unwrap_or(50).clamp(1, 100))
    } else if failed_recent {
        TaskbarState::Error(100)
    } else {
        TaskbarState::None
    }
}

/// Cached COM wrapper for updating the Windows taskbar button progress bar via
/// type-safe `windows = "0.62"` `ITaskbarList3` (graceful no-op on macOS/Linux).
#[derive(Default)]
pub struct TaskbarProgress {
    last: TaskbarState,
    #[cfg(windows)]
    handle: Option<win32::TaskbarList3Handle>,
    #[cfg(windows)]
    tried_init: bool,
}

impl TaskbarProgress {
    pub fn new() -> Self {
        Self::default()
    }

    /// Releases the cached `ITaskbarList3` handle (and its paired `ComGuard`)
    /// so it re-initializes on the next [`Self::sync`] (e.g. after Explorer restarts).
    pub fn reset(&mut self) {
        self.last = TaskbarState::None;
        #[cfg(windows)]
        {
            self.handle = None;
            self.tried_init = false;
        }
    }

    /// Synchronizes `state` onto the native taskbar button if it changed.
    pub fn sync(&mut self, window: &Window, state: TaskbarState) {
        if self.last == state {
            return;
        }
        self.last = state;
        #[cfg(windows)]
        {
            let Some(hwnd) = win32::hwnd_of(window) else {
                return;
            };
            if !self.tried_init {
                self.tried_init = true;
                self.handle = win32::TaskbarList3Handle::new();
            }
            if let Some(handle) = &self.handle {
                handle.set_progress(hwnd, state);
            }
        }
        #[cfg(not(windows))]
        let _ = window;
    }
}

/// Hides the window from the taskbar into the system tray (`SW_HIDE` on Windows).
pub fn hide_to_tray(window: &Window) -> bool {
    #[cfg(windows)]
    {
        win32::hide_to_tray(window)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        false
    }
}

/// Returns `true` when the native window is currently minimized (`IsIconic` on Windows).
pub fn is_minimized(window: &Window) -> bool {
    #[cfg(windows)]
    {
        if let Some(iconic) = win32::is_iconic(window) {
            return iconic;
        }
    }
    let vp = window.viewport_size();
    vp.width <= px(0.) || vp.height <= px(0.)
}

/// Returns `true` when the native window is currently visible (not hidden or minimized).
pub fn is_window_visible(window: &Window) -> bool {
    #[cfg(windows)]
    {
        win32::is_window_visible(window)
    }
    #[cfg(not(windows))]
    {
        !is_minimized(window)
    }
}

/// Restores a hidden or minimized window and brings it to the foreground.
pub fn restore_and_focus(window: &Window) {
    #[cfg(windows)]
    {
        win32::restore_and_focus(window);
    }
    window.activate_window();
}

/// Applies DPI-matched `ICON_BIG` and `ICON_SMALL` icons for `identity`, freeing
/// any previously owned icon handles via [`WindowIconTracker`].
pub fn apply_window_icon(window: &Window, identity: &AppIdentity) {
    #[cfg(windows)]
    {
        win32::apply_window_icon(window, identity.icon_ico_bytes);
    }
    #[cfg(not(windows))]
    {
        let _ = (window, identity);
    }
}

/// Releases any owned native window icon handles previously applied to `window`.
pub fn release_window_icons(window: &Window) {
    #[cfg(windows)]
    {
        win32::release_window_icons(window);
    }
    #[cfg(not(windows))]
    {
        let _ = window;
    }
}

/// Synchronizes `DWMWA_USE_IMMERSIVE_DARK_MODE` on Windows.
pub fn sync_dwm_dark_mode(window: &Window, dark: bool) {
    #[cfg(windows)]
    {
        win32::sync_dwm_dark_mode(window, dark);
    }
    #[cfg(not(windows))]
    {
        let _ = (window, dark);
    }
}

/// Synchronizes Windows 11 DWM backdrop (`Mica` / `Mica Alt` / `Acrylic`),
/// glass frame margins, Win11 rounded corners, and `WS_DLGFRAME` suppression.
pub fn sync_window_backdrop(window: &Window, material: NativeWindowBackdrop, dark: bool) {
    #[cfg(windows)]
    {
        win32::sync_window_backdrop(window, material, dark);
    }
    #[cfg(not(windows))]
    {
        let _ = (window, material, dark);
    }
}

/// Returns the current Win32 DPI for `window` (`96` = 100%, `144` = 150%), if available.
pub fn window_dpi(window: &Window) -> Option<u32> {
    #[cfg(windows)]
    {
        win32_placement::window_dpi(window)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        None
    }
}

/// Moves and resizes the native window cleanly across single and mixed-DPI displays.
pub fn apply_window_placement(window: &mut Window, placement: WindowPlacement) {
    #[cfg(windows)]
    if win32_placement::apply_window_placement(window, placement) {
        return;
    }
    let safe_w = if placement.width.is_finite() {
        placement.width.clamp(100.0, 16_384.0)
    } else {
        1280.0
    };
    let safe_h = if placement.height.is_finite() {
        placement.height.clamp(100.0, 16_384.0)
    } else {
        820.0
    };
    window.resize(size(px(safe_w), px(safe_h)));
    if placement.maximized {
        window.zoom_window();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn window_icon_tracker_only_frees_replaced_owned_icons() {
        let mut tracker = WindowIconTracker::default();
        let hwnd = 0x1001;
        assert_eq!(tracker.record_set(hwnd, 1, 0xA1, false), None);
        assert_eq!(tracker.record_set(hwnd, 1, 0xB1, true), None);
        assert_eq!(tracker.record_set(hwnd, 1, 0xB2, true), Some(0xB1));
        assert_eq!(tracker.record_set(hwnd, 1, 0xB2, true), None);
        assert_eq!(tracker.record_set(hwnd, 1, 0xA2, false), Some(0xB2));
        assert_eq!(tracker.record_set(hwnd, 0, 0xC1, true), None);
        assert_eq!(tracker.take_window(hwnd), vec![(0, 0xC1)]);
        assert!(tracker.take_window(hwnd).is_empty());
    }

    #[test]
    fn taskbar_state_reducer_and_dpi_math_handle_boundaries() {
        assert_eq!(
            compute_taskbar_state(false, 2, 0, false, Some(50)),
            TaskbarState::None
        );
        assert_eq!(
            compute_taskbar_state(true, 1, 0, false, Some(0)),
            TaskbarState::Indeterminate
        );
        assert_eq!(
            compute_taskbar_state(true, 2, 0, false, Some(68)),
            TaskbarState::Normal(68)
        );
        assert_eq!(
            compute_taskbar_state(true, 0, 1, false, Some(40)),
            TaskbarState::Paused(40)
        );
        assert_eq!(
            compute_taskbar_state(true, 0, 0, true, None),
            TaskbarState::Error(100)
        );

        let left_work = PhysicalRect {
            left: -1920,
            top: 0,
            right: 0,
            bottom: 1040,
        };
        let (pos, w, h) = clamp_physical_rect_to_work_area(
            Some((-2400, -120)),
            (1280, 820),
            (380, 560),
            left_work,
        );
        assert_eq!(pos, Some((-1920, 0)));
        assert_eq!((w, h), (1280, 820));
        assert_eq!(windows_build_from(Some("10.0.26100.1"), None), Some(26100));
    }
}
