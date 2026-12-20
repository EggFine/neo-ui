// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Type-safe Win32 `HICON` ownership (`AppIcon`) and multi-size `.ico` frame selection.
//!
//! Eliminates the Win32 `DestroyIcon` ownership hazard:
//! - [`AppIcon::Owned`] handles (`CreateIconFromResourceEx` or non-shared `LoadImageW`)
//!   are deterministically destroyed on `Drop` unless transferred via [`AppIcon::into_raw`].
//! - [`AppIcon::Shared`] handles (`LR_SHARED` module resources or system `IDI_APPLICATION`)
//!   are NEVER passed to `DestroyIcon`.

/// Selects the best-matching image frame from a Windows `.ico` container for
/// `target_side`: exact match first, otherwise the smallest frame `>= target_side`,
/// otherwise the largest available frame.
pub fn pick_ico_frame(ico: &[u8], target_side: u32) -> Option<&[u8]> {
    if ico.len() < 6 {
        return None;
    }
    let reserved = u16::from_le_bytes([ico[0], ico[1]]);
    let img_type = u16::from_le_bytes([ico[2], ico[3]]);
    let count = usize::from(u16::from_le_bytes([ico[4], ico[5]]));
    let header_end = 6usize.checked_add(count.checked_mul(16)?)?;
    if reserved != 0 || img_type != 1 || count == 0 || ico.len() < header_end {
        return None;
    }

    let mut best: Option<(u32, &[u8])> = None;
    for idx in 0..count {
        let off = 6 + idx * 16;
        let w = if ico[off] == 0 {
            256
        } else {
            u32::from(ico[off])
        };
        let h = if ico[off + 1] == 0 {
            256
        } else {
            u32::from(ico[off + 1])
        };
        let side = w.max(h);
        let bytes_in_res =
            u32::from_le_bytes([ico[off + 8], ico[off + 9], ico[off + 10], ico[off + 11]])
                as usize;
        let img_offset = u32::from_le_bytes([
            ico[off + 12],
            ico[off + 13],
            ico[off + 14],
            ico[off + 15],
        ]) as usize;
        let Some(end) = img_offset.checked_add(bytes_in_res) else {
            continue;
        };
        let Some(slice) = ico.get(img_offset..end) else {
            continue;
        };
        if side == target_side {
            return Some(slice);
        }
        best = Some(match best {
            None => (side, slice),
            Some((prev_side, prev_slice)) => {
                let take_cur = match (side >= target_side, prev_side >= target_side) {
                    (true, false) => true,
                    (false, true) => false,
                    (true, true) => side < prev_side,
                    (false, false) => side > prev_side,
                };
                if take_cur {
                    (side, slice)
                } else {
                    (prev_side, prev_slice)
                }
            }
        });
    }
    best.map(|(_, slice)| slice)
}

#[cfg(windows)]
mod win32 {
    use windows::Win32::Foundation::HINSTANCE;
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::WindowsAndMessaging::{
        CreateIconFromResourceEx, DestroyIcon, HICON, IDI_APPLICATION, IMAGE_ICON,
        LR_DEFAULTCOLOR, LR_SHARED, LoadIconW, LoadImageW,
    };
    use windows::core::PCWSTR;

    use super::pick_ico_frame;

    const APP_ICON_RESOURCE_ID: usize = 1;
    const ICON_RESOURCE_VERSION: u32 = 0x0003_0000;

    /// Strong-typed Win32 `HICON` handle with deterministic RAII ownership semantics.
    #[derive(Debug, PartialEq, Eq)]
    pub enum AppIcon {
        /// Exclusively owned icon handle; freed via `DestroyIcon` on `Drop`.
        Owned(HICON),
        /// System-shared or `LR_SHARED` module resource icon; NEVER destroyed.
        Shared(HICON),
    }

    impl AppIcon {
        /// Returns the underlying Win32 `HICON` handle without transferring ownership.
        pub const fn handle(&self) -> HICON {
            match *self {
                Self::Owned(h) | Self::Shared(h) => h,
            }
        }

        /// Returns the raw integer representation of the `HICON` (for `LPARAM` / tracking).
        pub fn raw(&self) -> isize {
            self.handle().0 as isize
        }

        /// Whether this icon is uniquely owned and will be destroyed on drop.
        pub const fn is_owned(&self) -> bool {
            matches!(self, Self::Owned(_))
        }

        /// Transfers ownership of the `HICON` out of this guard without calling `DestroyIcon`.
        pub fn into_raw(self) -> HICON {
            let handle = self.handle();
            std::mem::forget(self);
            handle
        }
    }

    impl Drop for AppIcon {
        fn drop(&mut self) {
            if let Self::Owned(handle) = *self
                && !handle.is_invalid()
            {
                // SAFETY: `AppIcon::Owned` exclusively owns a non-shared Win32 `HICON`.
                let _ = unsafe { DestroyIcon(handle) };
            }
        }
    }

    /// Loads the application icon at `(width, height)` physical pixels:
    /// 1. Embedded PE resource ID `1` via `LoadImageW` (`Shared` if `prefer_shared`, else `Owned`),
    /// 2. Best-matching frame from `ico_fallback` via `CreateIconFromResourceEx` (always `Owned`),
    /// 3. System fallback `IDI_APPLICATION` via `LoadIconW` (always `Shared`).
    pub fn load_app_icon(
        ico_fallback: &[u8],
        width: i32,
        height: i32,
        prefer_shared: bool,
    ) -> Option<AppIcon> {
        let w = width.max(16);
        let h = height.max(16);
        let flags = if prefer_shared {
            LR_DEFAULTCOLOR | LR_SHARED
        } else {
            LR_DEFAULTCOLOR
        };

        // SAFETY: `GetModuleHandleW(None)` retrieves the current executable HMODULE without
        // incrementing any refcount; integer resource ID `1` is passed via `MAKEINTRESOURCEW`
        // convention (`PCWSTR(1 as *const u16)`).
        if let Ok(module) = unsafe { GetModuleHandleW(None) }
            && !module.is_invalid()
        {
            let hinst = HINSTANCE(module.0);
            let res_id = PCWSTR(APP_ICON_RESOURCE_ID as *const u16);
            // SAFETY: Valid executable module handle and integer resource ID 1.
            if let Ok(handle) = unsafe { LoadImageW(Some(hinst), res_id, IMAGE_ICON, w, h, flags) }
                && !handle.is_invalid()
            {
                let hicon = HICON(handle.0);
                return Some(if prefer_shared {
                    AppIcon::Shared(hicon)
                } else {
                    AppIcon::Owned(hicon)
                });
            }
        }

        if let Some(frame) = pick_ico_frame(ico_fallback, w.max(h) as u32) {
            // SAFETY: `frame` is a valid slice from `ico_fallback`; Win32 copies/decodes
            // synchronously and returns a freshly allocated, uniquely owned `HICON`.
            if let Ok(hicon) = unsafe {
                CreateIconFromResourceEx(frame, true, ICON_RESOURCE_VERSION, w, h, LR_DEFAULTCOLOR)
            } && !hicon.is_invalid()
            {
                return Some(AppIcon::Owned(hicon));
            }
        }

        // SAFETY: `LoadIconW(None, IDI_APPLICATION)` returns a system-shared stock icon handle.
        unsafe { LoadIconW(None, IDI_APPLICATION) }
            .ok()
            .filter(|h| !h.is_invalid())
            .map(AppIcon::Shared)
    }
}

#[cfg(windows)]
pub use win32::{AppIcon, load_app_icon};

#[cfg(test)]
mod tests {
    use super::*;

    fn fake_ico(entries: &[(u8, &[u8])]) -> Vec<u8> {
        let count = entries.len() as u16;
        let mut out = Vec::new();
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&count.to_le_bytes());
        let mut offset = (6 + entries.len() * 16) as u32;
        for (dim, data) in entries {
            out.push(*dim);
            out.push(*dim);
            out.push(0);
            out.push(0);
            out.extend_from_slice(&1u16.to_le_bytes());
            out.extend_from_slice(&32u16.to_le_bytes());
            out.extend_from_slice(&(data.len() as u32).to_le_bytes());
            out.extend_from_slice(&offset.to_le_bytes());
            offset += data.len() as u32;
        }
        for (_, data) in entries {
            out.extend_from_slice(data);
        }
        out
    }

    #[test]
    fn pick_ico_frame_selects_exact_smallest_larger_or_largest_fallback() {
        let ico = fake_ico(&[(16, b"f16"), (32, b"f32"), (0, b"f256")]);
        assert_eq!(pick_ico_frame(&ico, 16), Some(b"f16".as_slice()));
        assert_eq!(pick_ico_frame(&ico, 24), Some(b"f32".as_slice()));
        assert_eq!(pick_ico_frame(&ico, 256), Some(b"f256".as_slice()));
        assert_eq!(pick_ico_frame(&ico, 512), Some(b"f256".as_slice()));
        assert!(pick_ico_frame(&[], 32).is_none());
    }

    #[cfg(windows)]
    #[test]
    fn load_app_icon_returns_typed_shared_fallback_when_ico_empty() {
        let icon = load_app_icon(&[], 32, 32, false).expect("IDI_APPLICATION fallback");
        assert!(!icon.is_owned(), "IDI_APPLICATION fallback must be Shared");
        assert_ne!(icon.raw(), 0);
        drop(icon);
    }
}
