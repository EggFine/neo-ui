// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Windows single-instance named mutex & `WM_COPYDATA` wakeup delivery built
//! exclusively on type-safe `windows = "0.62"` bindings.

use std::time::Duration;

use windows::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND, LPARAM, WPARAM,
};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::Threading::CreateMutexW;
use windows::Win32::UI::WindowsAndMessaging::{
    ASFW_ANY, AllowSetForegroundWindow, FindWindowW, IsIconic, PostMessageW, SMTO_ABORTIFHUNG,
    SW_RESTORE, SendMessageTimeoutW, SetForegroundWindow, ShowWindow, WM_COPYDATA,
};
use windows::core::{HSTRING, PCWSTR};

use super::{IpcPayload, WM_DESKTOP_ACTIVATE};
use crate::identity::AppIdentity;

pub(crate) enum WinClaimResult {
    Proceed(Option<WinMutexGuard>),
    AlreadyRunning,
}

/// RAII wrapper closing the Win32 named mutex handle on drop.
pub(crate) struct WinMutexGuard(HANDLE);

// SAFETY: A Win32 kernel mutex `HANDLE` is an opaque process-scoped kernel object
// safe to close from whichever thread drops the process-lifetime guard.
unsafe impl Send for WinMutexGuard {}

impl Drop for WinMutexGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: `self.0` was created by `CreateMutexW` and owned exclusively here.
            let _ = unsafe { CloseHandle(self.0) };
            self.0 = HANDLE::default();
        }
    }
}

pub(crate) fn claim_single_instance(
    identity: &AppIdentity,
    payload: Option<&IpcPayload>,
) -> WinClaimResult {
    let mutex_name = HSTRING::from(identity.single_instance_mutex);
    // SAFETY: `mutex_name` is a valid NUL-terminated UTF-16 `HSTRING`.
    let Ok(handle) = (unsafe { CreateMutexW(None, false, &mutex_name) }) else {
        return WinClaimResult::Proceed(None);
    };
    if handle.is_invalid() {
        return WinClaimResult::Proceed(None);
    }

    // SAFETY: `GetLastError()` reads the calling thread's last-error slot immediately after `CreateMutexW`.
    let already_exists = unsafe { GetLastError() } == ERROR_ALREADY_EXISTS;
    if !already_exists {
        return WinClaimResult::Proceed(Some(WinMutexGuard(handle)));
    }

    // Another instance owns the mutex: wake its hidden tray/IPC window (and fallback main window).
    forward_to_existing_instance(identity, payload);

    // SAFETY: We hold a duplicate handle to the existing mutex; close it before exiting.
    let _ = unsafe { CloseHandle(handle) };
    WinClaimResult::AlreadyRunning
}

fn forward_to_existing_instance(identity: &AppIdentity, payload: Option<&IpcPayload>) {
    // SAFETY: `ASFW_ANY` permits the primary process to take foreground focus when restored.
    let _ = unsafe { AllowSetForegroundWindow(ASFW_ANY) };

    let cls = HSTRING::from(identity.tray_window_class());
    let title = HSTRING::from(identity.tray_window_title());

    // Retry briefly in case the primary instance is still spinning up its tray/IPC window.
    let mut host_hwnd = HWND::default();
    for attempt in 0..10 {
        // SAFETY: Valid UTF-16 class and title strings for `FindWindowW`.
        if let Ok(found) = unsafe { FindWindowW(&cls, &title) }
            && !found.is_invalid()
        {
            host_hwnd = found;
            break;
        }
        if attempt < 9 {
            std::thread::sleep(Duration::from_millis(50));
        }
    }

    if !host_hwnd.is_invalid() {
        let mut sent_copydata = false;
        if let Some(p) = payload
            && p.copydata_tag != 0
            && !p.copydata_bytes.is_empty()
            && let Ok(cb_data) = u32::try_from(p.copydata_bytes.len())
        {
            let cds = COPYDATASTRUCT {
                dwData: p.copydata_tag,
                cbData: cb_data,
                lpData: p.copydata_bytes.as_ptr().cast_mut().cast(),
            };
            let mut result: usize = 0;
            // SAFETY: `cds` and `p.copydata_bytes` stay alive for the synchronous
            // duration of `SendMessageTimeoutW(..., WM_COPYDATA, ...)`.
            let delivered = unsafe {
                SendMessageTimeoutW(
                    host_hwnd,
                    WM_COPYDATA,
                    WPARAM(0),
                    LPARAM((&raw const cds) as isize),
                    SMTO_ABORTIFHUNG,
                    2_000,
                    Some(&raw mut result),
                )
            };
            sent_copydata = delivered.0 != 0 && result != 0;
        }

        if !sent_copydata {
            // SAFETY: Posting custom `WM_DESKTOP_ACTIVATE` to the live IPC host HWND.
            let _ = unsafe { PostMessageW(Some(host_hwnd), WM_DESKTOP_ACTIVATE, WPARAM(0), LPARAM(0)) };
        }
        return;
    }

    // Fallback: locate top-level window by short title if tray host wasn't started.
    let short_title = HSTRING::from(identity.short_name);
    // SAFETY: Valid UTF-16 title string; null class matches any class.
    if let Ok(existing) = unsafe { FindWindowW(PCWSTR::null(), &short_title) }
        && !existing.is_invalid()
    {
        // SAFETY: Restores and focuses the located primary application window.
        unsafe {
            if IsIconic(existing).as_bool() {
                let _ = ShowWindow(existing, SW_RESTORE);
            }
            let _ = SetForegroundWindow(existing);
        }
    }
}
