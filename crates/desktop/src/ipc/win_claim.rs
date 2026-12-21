// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! What the Windows single-instance claim decides, kept apart from the Win32
//! calls so that it is tested on every platform.
//!
//! An app may run elevated ("Run as administrator") while a later launch of it
//! does not. Windows then keeps the two apart in two ways:
//! - The elevated instance's mutex grants a process without its rights no
//!   access, so `CreateMutexW` fails with `ERROR_ACCESS_DENIED` instead of
//!   opening it. That still says another instance runs: the launch hands over
//!   and exits rather than starting a second instance.
//! - User Interface Privilege Isolation drops the window messages a process
//!   with fewer rights sends. The host window lets through only those that
//!   carry nothing ([`messages_from_less_privileged`]): activation, so the
//!   running instance comes to the front, and the taskbar's restart notice, so
//!   its tray icon comes back. `WM_COPYDATA` stays filtered: an elevated
//!   instance takes no deep link or other payload from a process with fewer
//!   rights, which could otherwise feed it input.

use super::WM_DESKTOP_ACTIVATE;

/// `ERROR_ACCESS_DENIED` (`winerror.h`).
pub(crate) const ERROR_ACCESS_DENIED: u32 = 5;
/// `ERROR_ALREADY_EXISTS` (`winerror.h`).
pub(crate) const ERROR_ALREADY_EXISTS: u32 = 183;

/// What creating the single-instance mutex says about other instances.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MutexClaim {
    /// The mutex is new: this launch is the first instance and keeps it.
    First,
    /// The mutex was already there: another instance runs, so hand over.
    AnotherRuns,
    /// Windows said nothing about other instances: start without
    /// single-instance protection.
    Unknown,
}

/// Reads `CreateMutexW`'s outcome: `Ok(last_error)` when it gave a handle,
/// with the thread's last error just after; `Err(error)` with the Win32 error
/// it failed with.
pub(crate) fn classify_mutex_create(outcome: Result<u32, u32>) -> MutexClaim {
    match outcome {
        Ok(ERROR_ALREADY_EXISTS) => MutexClaim::AnotherRuns,
        Ok(_) => MutexClaim::First,
        // The name exists but this process may not open it: an instance with
        // more rights (elevated) holds it.
        Err(ERROR_ACCESS_DENIED) => MutexClaim::AnotherRuns,
        Err(_) => MutexClaim::Unknown,
    }
}

/// The Win32 error an `HRESULT` made by `HRESULT_FROM_WIN32` carries, or the
/// `HRESULT`'s own bits when it carries none.
pub(crate) fn win32_error_of(hresult: i32) -> u32 {
    let bits = hresult.cast_unsigned();
    if bits & 0xFFFF_0000 == 0x8007_0000 {
        bits & 0xFFFF
    } else {
        bits
    }
}

/// The messages the host window takes from a process with fewer rights than
/// its own: activation and the taskbar's `TaskbarCreated` (`taskbar_created`,
/// 0 when it could not be registered). Neither carries data.
pub(crate) fn messages_from_less_privileged(taskbar_created: u32) -> Vec<u32> {
    [WM_DESKTOP_ACTIVATE, taskbar_created]
        .into_iter()
        .filter(|&message| message != 0)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mutex_this_launch_may_not_open_means_another_instance_runs() {
        assert_eq!(classify_mutex_create(Ok(0)), MutexClaim::First);
        assert_eq!(
            classify_mutex_create(Ok(ERROR_ALREADY_EXISTS)),
            MutexClaim::AnotherRuns
        );
        // An elevated first instance: a launch without its rights is refused
        // the mutex, and must not start a second instance.
        assert_eq!(
            classify_mutex_create(Err(ERROR_ACCESS_DENIED)),
            MutexClaim::AnotherRuns
        );
        // ERROR_INVALID_HANDLE: the name is taken by an object of another kind.
        assert_eq!(classify_mutex_create(Err(6)), MutexClaim::Unknown);
        assert_eq!(classify_mutex_create(Err(0)), MutexClaim::Unknown);
    }

    #[test]
    fn the_win32_error_comes_out_of_its_hresult() {
        assert_eq!(
            win32_error_of(0x8007_0005_u32.cast_signed()),
            ERROR_ACCESS_DENIED
        );
        assert_eq!(
            win32_error_of(0x8007_00B7_u32.cast_signed()),
            ERROR_ALREADY_EXISTS
        );
        assert_eq!(win32_error_of(0), 0);
        // E_FAIL is not made from a Win32 error.
        assert_eq!(win32_error_of(0x8000_4005_u32.cast_signed()), 0x8000_4005);
    }

    #[test]
    fn only_messages_without_data_cross_from_less_privileged_launches() {
        const WM_COPYDATA: u32 = 0x004A;
        let allowed = messages_from_less_privileged(0xC0DE);
        assert_eq!(allowed, vec![WM_DESKTOP_ACTIVATE, 0xC0DE]);
        assert!(!allowed.contains(&WM_COPYDATA));
        assert_eq!(messages_from_less_privileged(0), vec![WM_DESKTOP_ACTIVATE]);
    }
}
