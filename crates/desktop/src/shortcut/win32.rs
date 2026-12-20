// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Type-safe Windows `.lnk` desktop shortcut writer (`IShellLinkW` + `IPersistFile`)
//! and `HKCU\Software\Classes\<scheme>` URL protocol registration built exclusively
//! on `windows = "0.62"` — ZERO hand-written COM vtables, ZERO raw `extern "system"`
//! blocks, and ZERO PowerShell/VBScript subprocesses.

use std::path::{Path, PathBuf};

use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IPersistFile};
use windows::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, KEY_WRITE, REG_OPTION_NON_VOLATILE, REG_SZ, RegCloseKey,
    RegCreateKeyExW, RegSetValueExW,
};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};
use windows::core::{HSTRING, Interface as _, PCWSTR};

use super::format_windows_protocol_command;
use crate::com::ComGuard;

/// Parameters required to create a Windows `.lnk` shell shortcut.
pub(super) struct WinLnkSpec<'a> {
    pub lnk_path: &'a Path,
    pub target_exe: &'a Path,
    pub arguments: &'a str,
    pub working_dir: Option<&'a Path>,
    pub description: &'a str,
    pub icon_location: &'a Path,
    pub icon_index: i32,
}

/// Strips `\\?\` / `\\?\UNC\` extended-length prefixes before passing paths to
/// Windows Shell COM APIs (`IShellLinkW`), which reject verbatim prefixes.
pub(super) fn strip_extended_prefix(path: &Path) -> PathBuf {
    if let Some(s) = path.to_str() {
        if let Some(unc) = s.strip_prefix(r"\\?\UNC\") {
            return PathBuf::from(format!(r"\\{unc}"));
        }
        if let Some(rest) = s.strip_prefix(r"\\?\") {
            return PathBuf::from(rest);
        }
    }
    path.to_path_buf()
}

/// Creates a `.lnk` shortcut file via `windows = "0.62"` `IShellLinkW` and `IPersistFile`.
pub(super) fn write_lnk_shortcut(spec: &WinLnkSpec<'_>) -> Result<(), String> {
    let _com = ComGuard::init_sta()?;

    // SAFETY: COM STA is active on this thread via `_com`; `ShellLink` implements `IShellLinkW`.
    let link: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }
        .map_err(|e| format!("CoCreateInstance(IShellLinkW) failed: {e}"))?;

    let w_target = HSTRING::from(spec.target_exe.as_os_str());
    let w_args = HSTRING::from(spec.arguments);
    let w_desc = HSTRING::from(spec.description);
    let w_icon = HSTRING::from(spec.icon_location.as_os_str());
    let w_lnk = HSTRING::from(spec.lnk_path.as_os_str());

    // SAFETY: `link` is a live `IShellLinkW` and every `HSTRING` is NUL-terminated UTF-16.
    unsafe {
        link.SetPath(&w_target)
            .map_err(|e| format!("IShellLinkW::SetPath failed: {e}"))?;
        link.SetArguments(&w_args)
            .map_err(|e| format!("IShellLinkW::SetArguments failed: {e}"))?;
        link.SetDescription(&w_desc)
            .map_err(|e| format!("IShellLinkW::SetDescription failed: {e}"))?;
        if let Some(dir) = spec.working_dir {
            let w_dir = HSTRING::from(dir.as_os_str());
            link.SetWorkingDirectory(&w_dir)
                .map_err(|e| format!("IShellLinkW::SetWorkingDirectory failed: {e}"))?;
        }
        link.SetIconLocation(&w_icon, spec.icon_index)
            .map_err(|e| format!("IShellLinkW::SetIconLocation failed: {e}"))?;
    }

    let persist: IPersistFile = link
        .cast()
        .map_err(|e| format!("QueryInterface(IPersistFile) failed: {e}"))?;

    // SAFETY: `persist` is a live `IPersistFile` and `w_lnk` is NUL-terminated UTF-16.
    unsafe {
        persist
            .Save(&w_lnk, true)
            .map_err(|e| format!("IPersistFile::Save failed: {e}"))?;
    }

    // Explicitly drop COM objects before `_com` drops (`CoUninitialize`).
    drop(persist);
    drop(link);
    Ok(())
}

struct RegKeyGuard(HKEY);

impl Drop for RegKeyGuard {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: `self.0` was opened by `RegCreateKeyExW` and is closed once here.
            let _ = unsafe { RegCloseKey(self.0) };
        }
    }
}

fn set_hkcu_sz_values(subkey: &str, values: &[(Option<&str>, &str)]) -> Result<(), String> {
    let w_subkey = HSTRING::from(subkey);
    let mut hkey = HKEY::default();
    // SAFETY: Writes strictly to per-user `HKEY_CURRENT_USER` without requiring elevation.
    let status = unsafe {
        RegCreateKeyExW(
            HKEY_CURRENT_USER,
            &w_subkey,
            None,
            PCWSTR::null(),
            REG_OPTION_NON_VOLATILE,
            KEY_WRITE,
            None,
            &raw mut hkey,
            None,
        )
    };
    if status != ERROR_SUCCESS || hkey.is_invalid() {
        return Err(format!("RegCreateKeyExW({subkey}) failed: {status:?}"));
    }
    let guard = RegKeyGuard(hkey);

    for (name, value) in values {
        let w_name = name.map(HSTRING::from);
        let name_pcwstr = w_name
            .as_ref()
            .map_or(PCWSTR::null(), |h| PCWSTR(h.as_ptr()));
        let wide_val: Vec<u16> = value.encode_utf16().chain(std::iter::once(0)).collect();
        // SAFETY: `wide_val` is a contiguous UTF-16 buffer; converting to `&[u8]` preserves alignment/bounds.
        let bytes = unsafe {
            std::slice::from_raw_parts(
                wide_val.as_ptr().cast::<u8>(),
                wide_val.len().saturating_mul(std::mem::size_of::<u16>()),
            )
        };
        // SAFETY: `guard.0` is an open writable registry key and `bytes` is NUL-terminated UTF-16.
        let rc = unsafe { RegSetValueExW(guard.0, name_pcwstr, None, REG_SZ, Some(bytes)) };
        if rc != ERROR_SUCCESS {
            return Err(format!("RegSetValueExW({subkey}) failed: {rc:?}"));
        }
    }

    Ok(())
}

/// Registers `HKCU\Software\Classes\<scheme>` without UAC elevation.
pub(super) fn register_windows_url_protocol(
    scheme: &str,
    display_name: &str,
    exe_path: &Path,
) -> Result<(), String> {
    if scheme.is_empty()
        || !scheme
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'+' | b'.'))
    {
        return Err("Invalid URL protocol scheme".to_string());
    }
    let (command, default_icon) = format_windows_protocol_command(exe_path)
        .ok_or_else(|| "Invalid executable path for protocol registration".to_string())?;
    let root_subkey = format!(r"Software\Classes\{scheme}");
    let icon_subkey = format!(r"Software\Classes\{scheme}\DefaultIcon");
    let cmd_subkey = format!(r"Software\Classes\{scheme}\shell\open\command");
    let proto_label = format!("URL:{display_name} Protocol");

    set_hkcu_sz_values(&root_subkey, &[(None, &proto_label), (Some("URL Protocol"), "")])?;
    set_hkcu_sz_values(&icon_subkey, &[(None, &default_icon)])?;
    set_hkcu_sz_values(&cmd_subkey, &[(None, &command)])?;
    Ok(())
}

#[cfg(test)]
pub(super) struct ReadBackLnk {
    pub target_path: String,
    pub arguments: String,
    pub description: String,
    pub icon_path: String,
    pub icon_index: i32,
}

#[cfg(test)]
pub(super) fn read_lnk_shortcut(lnk_path: &Path) -> Result<ReadBackLnk, String> {
    use windows::Win32::System::Com::STGM_READ;
    use windows::Win32::UI::Shell::SLGP_RAWPATH;

    let _com = ComGuard::init_sta()?;
    // SAFETY: COM STA is initialized by `_com`; `ShellLink` implements `IShellLinkW`.
    let link: IShellLinkW = unsafe { CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER) }
        .map_err(|e| format!("CoCreateInstance failed: {e}"))?;
    let persist: IPersistFile = link
        .cast()
        .map_err(|e| format!("QueryInterface failed: {e}"))?;
    let w_lnk = HSTRING::from(lnk_path.as_os_str());
    // SAFETY: `persist` is a live `IPersistFile` and `w_lnk` is NUL-terminated UTF-16.
    unsafe {
        persist
            .Load(&w_lnk, STGM_READ)
            .map_err(|e| format!("IPersistFile::Load failed: {e}"))?;
    }

    let read_utf16 = |buf: &[u16]| -> String {
        let len = buf.iter().position(|&u| u == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..len])
    };

    let mut path_buf = vec![0u16; 1024];
    let mut args_buf = vec![0u16; 1024];
    let mut desc_buf = vec![0u16; 1024];
    let mut icon_buf = vec![0u16; 1024];
    let mut icon_index: i32 = -1;

    // SAFETY: `link` is loaded and all UTF-16 buffers have non-zero writable capacity.
    unsafe {
        link.GetPath(&mut path_buf, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32)
            .map_err(|e| format!("GetPath failed: {e}"))?;
        link.GetArguments(&mut args_buf)
            .map_err(|e| format!("GetArguments failed: {e}"))?;
        link.GetDescription(&mut desc_buf)
            .map_err(|e| format!("GetDescription failed: {e}"))?;
        link.GetIconLocation(&mut icon_buf, &raw mut icon_index)
            .map_err(|e| format!("GetIconLocation failed: {e}"))?;
    }

    drop(persist);
    drop(link);

    Ok(ReadBackLnk {
        target_path: read_utf16(&path_buf),
        arguments: read_utf16(&args_buf),
        description: read_utf16(&desc_buf),
        icon_path: read_utf16(&icon_buf),
        icon_index,
    })
}
