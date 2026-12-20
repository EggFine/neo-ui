// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Windows implementation of DWM dark mode / rounded corners / Win11 backdrop
//! materials, `WM_SETICON` owned icon tracking, `ITaskbarList3` taskbar progress,
//! and show/hide/restore helpers — 100% type-safe `windows = "0.62"`.

use std::mem::size_of;
use std::sync::OnceLock;

use gpui_kit::Window;
use parking_lot::Mutex;
use raw_window_handle::RawWindowHandle;
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DWM_SYSTEMBACKDROP_TYPE, DWM_WINDOW_CORNER_PREFERENCE, DWMWA_SYSTEMBACKDROP_TYPE,
    DWMWA_USE_IMMERSIVE_DARK_MODE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWINDOWATTRIBUTE,
    DWMSBT_AUTO, DWMWCP_DEFAULT, DWMWCP_ROUND, DwmExtendFrameIntoClientArea,
    DwmSetWindowAttribute,
};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance};
use windows::Win32::UI::Controls::MARGINS;
use windows::Win32::UI::HiDpi::{GetDpiForWindow, GetSystemMetricsForDpi};
use windows::Win32::UI::Shell::{
    ITaskbarList3, TBPF_ERROR, TBPF_INDETERMINATE, TBPF_NOPROGRESS, TBPF_NORMAL, TBPF_PAUSED,
    TaskbarList,
};
use windows::Win32::UI::WindowsAndMessaging::{
    DestroyIcon, GWL_STYLE, GetWindowLongPtrW, HICON, ICON_BIG, ICON_SMALL, IsIconic, IsWindow,
    IsWindowVisible, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON, SW_HIDE, SW_RESTORE, SW_SHOW,
    SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SendMessageW,
    SetForegroundWindow, SetWindowLongPtrW, SetWindowPos, ShowWindow, WM_SETICON,
};

use super::{
    MicaDwmStrategy, NativeWindowBackdrop, ResolvedDwmBackdrop, TaskbarState, WindowIconTracker,
    current_windows_build, mica_dwm_strategy_for_build, resolve_native_backdrop_action,
    style_for_native_backdrop,
};
use crate::com::ComGuard;
use crate::win_icon::{AppIcon, load_app_icon};

/// Undocumented Windows 11 21H2 (`22000..=22620`) Mica DWM attribute ID (`1029`).
const DWMWA_MICA_EFFECT: DWMWINDOWATTRIBUTE = DWMWINDOWATTRIBUTE(1029);

/// Extracts the Win32 `HWND` from a GPUI [`Window`].
pub(super) fn hwnd_of(window: &Window) -> Option<HWND> {
    let handle = raw_window_handle::HasWindowHandle::window_handle(window).ok()?;
    match handle.as_raw() {
        RawWindowHandle::Win32(win32) => Some(HWND(win32.hwnd.get() as *mut _)),
        _ => None,
    }
}

/// Owned `ITaskbarList3` COM interface paired with its [`ComGuard`].
///
/// Field declaration order is load-bearing: Rust drops struct fields top-to-bottom,
/// so `taskbar` (`IUnknown::Release`) ALWAYS drops strictly before `_com`
/// (`CoUninitialize`).
pub(super) struct TaskbarList3Handle {
    taskbar: ITaskbarList3,
    _com: ComGuard,
}

impl TaskbarList3Handle {
    pub(super) fn new() -> Option<Self> {
        let com = ComGuard::init_sta().ok()?;
        // SAFETY: COM STA is initialized on this thread by `com`; `TaskbarList` is a
        // standard Windows Shell CLSID implementing `ITaskbarList3`.
        let taskbar: ITaskbarList3 =
            unsafe { CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER) }.ok()?;
        // SAFETY: Required initialization call on `ITaskbarList` before setting progress.
        unsafe { taskbar.HrInit() }.ok()?;
        Some(Self { taskbar, _com: com })
    }

    pub(super) fn set_progress(&self, hwnd: HWND, state: TaskbarState) {
        // SAFETY: `self.taskbar` was initialized via `HrInit()` and `hwnd` is a live GPUI window.
        unsafe {
            match state {
                TaskbarState::None => {
                    let _ = self.taskbar.SetProgressState(hwnd, TBPF_NOPROGRESS);
                }
                TaskbarState::Indeterminate => {
                    let _ = self.taskbar.SetProgressState(hwnd, TBPF_INDETERMINATE);
                }
                TaskbarState::Normal(pct) => {
                    let _ = self.taskbar.SetProgressState(hwnd, TBPF_NORMAL);
                    let _ = self
                        .taskbar
                        .SetProgressValue(hwnd, u64::from(pct.min(100)), 100);
                }
                TaskbarState::Paused(pct) => {
                    let _ = self.taskbar.SetProgressState(hwnd, TBPF_PAUSED);
                    let _ = self
                        .taskbar
                        .SetProgressValue(hwnd, u64::from(pct.min(100)), 100);
                }
                TaskbarState::Error(pct) => {
                    let _ = self.taskbar.SetProgressState(hwnd, TBPF_ERROR);
                    let _ = self
                        .taskbar
                        .SetProgressValue(hwnd, u64::from(pct.min(100)), 100);
                }
            }
        }
    }
}

pub(super) fn hide_to_tray(window: &Window) -> bool {
    let Some(hwnd) = hwnd_of(window) else {
        return false;
    };
    // SAFETY: `hwnd` is a valid top-level GPUI window handle.
    unsafe {
        let _ = ShowWindow(hwnd, SW_HIDE);
    }
    true
}

pub(super) fn is_iconic(window: &Window) -> Option<bool> {
    let hwnd = hwnd_of(window)?;
    // SAFETY: `hwnd` is a valid live window handle from GPUI.
    Some(unsafe { IsIconic(hwnd).as_bool() })
}

pub(super) fn is_window_visible(window: &Window) -> bool {
    let Some(hwnd) = hwnd_of(window) else {
        return true;
    };
    // SAFETY: `hwnd` is a valid live window handle from GPUI.
    unsafe { IsWindowVisible(hwnd).as_bool() && !IsIconic(hwnd).as_bool() }
}

pub(super) fn restore_and_focus(window: &Window) {
    let Some(hwnd) = hwnd_of(window) else {
        return;
    };
    // SAFETY: `hwnd` is a valid top-level window owned by this process.
    unsafe {
        if !IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_SHOW);
        }
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let _ = SetForegroundWindow(hwnd);
    }
}

pub(super) fn sync_dwm_dark_mode(window: &Window, dark: bool) {
    let Some(hwnd) = hwnd_of(window) else {
        return;
    };
    set_immersive_dark_mode(hwnd, dark);
}

fn set_immersive_dark_mode(hwnd: HWND, dark: bool) {
    let value: i32 = i32::from(dark);
    // SAFETY: `value` is a 4-byte `BOOL`-compatible `i32` matching `DWMWA_USE_IMMERSIVE_DARK_MODE`.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&raw const value).cast(),
            size_of::<i32>() as u32,
        )
    };
}

fn set_dwm_corner_preference(hwnd: HWND, pref: DWM_WINDOW_CORNER_PREFERENCE) {
    // SAFETY: `pref` matches the exact `DWM_WINDOW_CORNER_PREFERENCE` ABI layout.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_WINDOW_CORNER_PREFERENCE,
            (&raw const pref).cast(),
            size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32,
        )
    };
}

fn set_dwm_system_backdrop(hwnd: HWND, backdrop: DWM_SYSTEMBACKDROP_TYPE) {
    // SAFETY: `backdrop` matches `DWM_SYSTEMBACKDROP_TYPE` ABI layout.
    let _ = unsafe {
        DwmSetWindowAttribute(
            hwnd,
            DWMWA_SYSTEMBACKDROP_TYPE,
            (&raw const backdrop).cast(),
            size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
        )
    };
}

pub(super) fn sync_window_backdrop(window: &Window, material: NativeWindowBackdrop, dark: bool) {
    let Some(hwnd) = hwnd_of(window) else {
        return;
    };
    set_immersive_dark_mode(hwnd, dark);

    let build = current_windows_build();
    let strategy = mica_dwm_strategy_for_build(build);
    if strategy == MicaDwmStrategy::Unsupported {
        return;
    }

    let action = resolve_native_backdrop_action(material, build);
    let enabling = action != ResolvedDwmBackdrop::Disable;

    // SAFETY: `hwnd` is a valid top-level window owned by this process.
    let current_style = unsafe { GetWindowLongPtrW(hwnd, GWL_STYLE) } as u32;
    let desired_style = style_for_native_backdrop(current_style, enabling);
    let style_changed = desired_style != current_style;
    if style_changed {
        // SAFETY: Updates only `WS_DLGFRAME` on our own top-level window.
        unsafe {
            SetWindowLongPtrW(hwnd, GWL_STYLE, desired_style as isize);
        }
    }

    let sheet_of_glass = MARGINS {
        cxLeftWidth: -1,
        cxRightWidth: -1,
        cyTopHeight: -1,
        cyBottomHeight: -1,
    };

    match action {
        ResolvedDwmBackdrop::SystemBackdrop(backdrop_val) => {
            set_dwm_corner_preference(hwnd, DWMWCP_ROUND);
            // SAFETY: Extends DWM glass sheet into client area for Win11 backdrop composition.
            let _ = unsafe { DwmExtendFrameIntoClientArea(hwnd, &raw const sheet_of_glass) };
            set_dwm_system_backdrop(hwnd, DWM_SYSTEMBACKDROP_TYPE(backdrop_val));
        }
        ResolvedDwmBackdrop::LegacyMica => {
            set_dwm_corner_preference(hwnd, DWMWCP_ROUND);
            // SAFETY: Extends DWM glass sheet into client area for Win11 21H2 Mica.
            let _ = unsafe { DwmExtendFrameIntoClientArea(hwnd, &raw const sheet_of_glass) };
            let enable_mica: i32 = 1;
            // SAFETY: `DWMWA_MICA_EFFECT` (1029) expects a 4-byte `BOOL`-compatible `i32`.
            let _ = unsafe {
                DwmSetWindowAttribute(
                    hwnd,
                    DWMWA_MICA_EFFECT,
                    (&raw const enable_mica).cast(),
                    size_of::<i32>() as u32,
                )
            };
        }
        ResolvedDwmBackdrop::Disable => {
            match strategy {
                MicaDwmStrategy::SystemBackdrop => set_dwm_system_backdrop(hwnd, DWMSBT_AUTO),
                MicaDwmStrategy::LegacyMicaEffect => {
                    let disable_mica: i32 = 0;
                    // SAFETY: Disables Win11 21H2 legacy Mica attribute.
                    let _ = unsafe {
                        DwmSetWindowAttribute(
                            hwnd,
                            DWMWA_MICA_EFFECT,
                            (&raw const disable_mica).cast(),
                            size_of::<i32>() as u32,
                        )
                    };
                }
                MicaDwmStrategy::Unsupported => {}
            }
            let zero_margins = MARGINS::default();
            // SAFETY: Restores standard opaque frame margins.
            let _ = unsafe { DwmExtendFrameIntoClientArea(hwnd, &raw const zero_margins) };
            set_dwm_corner_preference(hwnd, DWMWCP_DEFAULT);
        }
    }

    if style_changed {
        // SAFETY: Flushes non-client frame cache after `GWL_STYLE` update.
        let _ = unsafe {
            SetWindowPos(
                hwnd,
                None,
                0,
                0,
                0,
                0,
                SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED,
            )
        };
    }
}

fn owned_window_icons() -> &'static Mutex<WindowIconTracker> {
    static TRACKER: OnceLock<Mutex<WindowIconTracker>> = OnceLock::new();
    TRACKER.get_or_init(|| Mutex::new(WindowIconTracker::default()))
}

fn set_window_icon_slot(hwnd: HWND, slot: u32, icon: AppIcon) {
    let owned = icon.is_owned();
    let handle = icon.into_raw();
    let raw = handle.0 as isize;
    // SAFETY: Installs `handle` on `hwnd`'s icon slot via synchronous `WM_SETICON`.
    unsafe {
        SendMessageW(
            hwnd,
            WM_SETICON,
            Some(WPARAM(slot as usize)),
            Some(LPARAM(raw)),
        );
    }
    let to_destroy = owned_window_icons()
        .lock()
        .record_set(hwnd.0 as isize, slot as usize, raw, owned);
    if let Some(old_raw) = to_destroy {
        let old_hicon = HICON(old_raw as *mut _);
        // SAFETY: `old_hicon` was previously tracked as an exclusively owned `AppIcon::Owned`
        // installed on `(hwnd, slot)` and has now been replaced.
        let _ = unsafe { DestroyIcon(old_hicon) };
    }
}

pub(super) fn apply_window_icon(window: &Window, ico_fallback: &[u8]) {
    let Some(hwnd) = hwnd_of(window) else {
        return;
    };
    // SAFETY: Queries active DPI and DPI-matched icon dimensions for `hwnd`.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    let eff_dpi = if dpi == 0 { 96 } else { dpi };
    // SAFETY: `GetSystemMetricsForDpi` is pure and safe for any positive DPI.
    let (big_w, big_h, sm_w, sm_h) = unsafe {
        (
            GetSystemMetricsForDpi(SM_CXICON, eff_dpi).max(32),
            GetSystemMetricsForDpi(SM_CYICON, eff_dpi).max(32),
            GetSystemMetricsForDpi(SM_CXSMICON, eff_dpi).max(16),
            GetSystemMetricsForDpi(SM_CYSMICON, eff_dpi).max(16),
        )
    };

    if let Some(big_icon) = load_app_icon(ico_fallback, big_w, big_h, true) {
        set_window_icon_slot(hwnd, ICON_BIG, big_icon);
    }
    if let Some(small_icon) = load_app_icon(ico_fallback, sm_w, sm_h, true) {
        set_window_icon_slot(hwnd, ICON_SMALL, small_icon);
    }
}

pub(super) fn release_window_icons(window: &Window) {
    let Some(hwnd) = hwnd_of(window) else {
        return;
    };
    let owned = owned_window_icons().lock().take_window(hwnd.0 as isize);
    for (slot, raw) in owned {
        if raw != 0 {
            let hicon = HICON(raw as *mut _);
            // SAFETY: Clears slot while window still exists, then frees tracked owned `HICON`.
            unsafe {
                if IsWindow(Some(hwnd)).as_bool() {
                    SendMessageW(hwnd, WM_SETICON, Some(WPARAM(slot)), Some(LPARAM(0)));
                }
                let _ = DestroyIcon(hicon);
            }
        }
    }
}
