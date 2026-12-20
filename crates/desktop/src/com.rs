// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Deterministic Win32 COM STA initialization guard (`ComGuard`) and
//! cross-platform `HRESULT` pairing classifier.
//!
//! Enforces Win32's exact COM lifetime rule: `CoUninitialize()` is invoked on
//! `Drop` **strictly** when `CoInitializeEx` returned `S_OK` or `S_FALSE` —
//! never on `RPC_E_CHANGED_MODE` or failure codes.

/// Classification of the `HRESULT` returned by `CoInitializeEx`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ComInitDisposition {
    /// `S_OK` (`0x0000_0000`) or `S_FALSE` (`0x0000_0001`): the thread's COM
    /// initialization count was incremented and MUST be balanced by `CoUninitialize`.
    InitializedNeedsUninit,
    /// `RPC_E_CHANGED_MODE` (`0x8001_0106`): COM is already initialized in another
    /// apartment on this thread; COM calls remain valid, and we MUST NOT call
    /// `CoUninitialize`.
    AlreadyInitializedDifferentMode,
    /// COM initialization failed; MUST NOT call `CoUninitialize`.
    Failed(i32),
}

/// Classifies a raw `HRESULT` returned by `CoInitializeEx` according to Win32
/// `CoUninitialize` pairing rules.
pub const fn classify_com_init_hresult(hr: i32) -> ComInitDisposition {
    const S_OK: i32 = 0x0000_0000;
    const S_FALSE: i32 = 0x0000_0001;
    const RPC_E_CHANGED_MODE: i32 = 0x8001_0106u32 as i32;
    match hr {
        S_OK | S_FALSE => ComInitDisposition::InitializedNeedsUninit,
        RPC_E_CHANGED_MODE => ComInitDisposition::AlreadyInitializedDifferentMode,
        other => ComInitDisposition::Failed(other),
    }
}

/// RAII guard for single-threaded apartment (`COINIT_APARTMENTTHREADED`) COM
/// initialization via type-safe `windows = "0.62"`.
///
/// When embedded alongside COM interface handles (such as `ITaskbarList3`),
/// ALWAYS declare COM interface fields **before** `ComGuard` so Rust drops the
/// COM objects (invoking `IUnknown::Release`) before `CoUninitialize()` runs.
#[cfg(windows)]
pub struct ComGuard {
    should_uninit: bool,
}

#[cfg(windows)]
impl ComGuard {
    /// Initializes COM in STA mode on the calling thread.
    pub fn init_sta() -> Result<Self, String> {
        use windows::Win32::System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx};

        // SAFETY: `CoInitializeEx` initializes COM on the calling thread using a
        // null reserved pointer as required by Win32 documentation.
        let hr = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        match classify_com_init_hresult(hr.0) {
            ComInitDisposition::InitializedNeedsUninit => Ok(Self {
                should_uninit: true,
            }),
            ComInitDisposition::AlreadyInitializedDifferentMode => Ok(Self {
                should_uninit: false,
            }),
            ComInitDisposition::Failed(code) => Err(format!(
                "CoInitializeEx failed (HRESULT 0x{:08X})",
                code as u32
            )),
        }
    }

    /// Returns `true` if dropping this guard will invoke `CoUninitialize`.
    pub const fn will_uninitialize(&self) -> bool {
        self.should_uninit
    }
}

#[cfg(windows)]
impl Drop for ComGuard {
    fn drop(&mut self) {
        if self.should_uninit {
            // SAFETY: Paired 1:1 with a `CoInitializeEx` call on this thread that
            // returned `S_OK` or `S_FALSE`.
            unsafe {
                windows::Win32::System::Com::CoUninitialize();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classify_com_init_hresult_pairs_couninitialize_strictly_with_s_ok_and_s_false() {
        assert_eq!(
            classify_com_init_hresult(0x0000_0000),
            ComInitDisposition::InitializedNeedsUninit
        );
        assert_eq!(
            classify_com_init_hresult(0x0000_0001),
            ComInitDisposition::InitializedNeedsUninit
        );
        assert_eq!(
            classify_com_init_hresult(0x8001_0106u32 as i32),
            ComInitDisposition::AlreadyInitializedDifferentMode
        );
        let e_outofmemory = 0x8007_000Eu32 as i32;
        assert_eq!(
            classify_com_init_hresult(e_outofmemory),
            ComInitDisposition::Failed(e_outofmemory)
        );
    }

    #[cfg(windows)]
    #[test]
    fn com_guard_init_and_drop_is_balanced() {
        let guard = ComGuard::init_sta().expect("COM init");
        drop(guard);
    }
}
