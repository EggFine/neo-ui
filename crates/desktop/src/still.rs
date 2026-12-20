// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Snapshot of a GPUI window's current client area as a BGRA8 [`DynamicTexture`]
//! for smooth circular theme-reveal transitions across NCL and NSL.
//!
//! When a native Windows 11 DWM backdrop (`Mica`, `Mica Alt`, or `Acrylic`) is
//! active, `PrintWindow` reads only GPUI's DirectComposition swapchain
//! (premultiplied BGRA over transparent black) and misses the DWM backdrop behind
//! it. In that case we capture the live DWM-composited desktop client rectangle
//! via `BitBlt` whenever the window is foreground, visible, unminimized, and
//! completely on-screen; otherwise we fall back to `PrintWindow` and composite
//! premultiplied BGRA over `fallback_bg` so translucent chrome never flashes black.

use gpui_kit::{DynamicTexture, Hsla, Rgba, Window};

/// Physical-pixel screen rectangle (`origin` + `size`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ScreenRect {
    pub x: i32,
    pub y: i32,
    pub width: i32,
    pub height: i32,
}

/// Converts a GPUI [`Hsla`] color into non-linear sRGB `[r, g, b]` bytes.
pub fn hsla_to_srgb_rgb(color: Hsla) -> [u8; 3] {
    let rgba = Rgba::from(color);
    let channel = |v: f32| {
        if !v.is_finite() {
            return 0;
        }
        (v.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    [channel(rgba.r), channel(rgba.g), channel(rgba.b)]
}

/// Checks whether `client` in virtual-screen physical pixels lies completely
/// inside `virtual_screen`.
pub fn client_rect_fits_virtual_screen(client: ScreenRect, virtual_screen: ScreenRect) -> bool {
    if client.width <= 0
        || client.height <= 0
        || virtual_screen.width <= 0
        || virtual_screen.height <= 0
    {
        return false;
    }
    let (Some(client_right), Some(client_bottom), Some(virt_right), Some(virt_bottom)) = (
        client.x.checked_add(client.width),
        client.y.checked_add(client.height),
        virtual_screen.x.checked_add(virtual_screen.width),
        virtual_screen.y.checked_add(virtual_screen.height),
    ) else {
        return false;
    };
    client.x >= virtual_screen.x
        && client.y >= virtual_screen.y
        && client_right <= virt_right
        && client_bottom <= virt_bottom
}

/// Marks a DWM-composited desktop `BitBlt` BGRA buffer opaque (`alpha = 0xff`).
pub fn finalize_composited_bgra(pixels: &mut [u8]) {
    for pixel in pixels.as_chunks_mut::<4>().0 {
        pixel[3] = 0xff;
    }
}

/// Alpha-composites premultiplied BGRA pixels over an opaque sRGB `bg_rgb`
/// (`[r, g, b]`) and marks every pixel opaque (`alpha = 0xff`).
pub fn composite_premultiplied_bgra_over_rgb(pixels: &mut [u8], bg_rgb: [u8; 3]) {
    let [bg_r, bg_g, bg_b] = bg_rgb;
    let (bg_b, bg_g, bg_r) = (u16::from(bg_b), u16::from(bg_g), u16::from(bg_r));
    for pixel in pixels.as_chunks_mut::<4>().0 {
        let a = u16::from(pixel[3]);
        if a == 255 {
            continue;
        }
        let inv_a = 255 - a;
        pixel[0] = (u16::from(pixel[0]) + (bg_b * inv_a + 127) / 255).min(255) as u8;
        pixel[1] = (u16::from(pixel[1]) + (bg_g * inv_a + 127) / 255).min(255) as u8;
        pixel[2] = (u16::from(pixel[2]) + (bg_r * inv_a + 127) / 255).min(255) as u8;
        pixel[3] = 0xff;
    }
}

/// Finalizes pixels produced by `PrintWindow(PW_CLIENTONLY | PW_RENDERFULLCONTENT)`:
/// - If DirectComposition populated alpha (any `a > 0`) or the buffer is all
///   transparent, composites premultiplied BGRA over `fallback_bg_rgb`.
/// - If legacy GDI produced XRGB pixels (all `a == 0` with non-zero RGB), only
///   sets `alpha = 0xff` so RGB values are preserved verbatim.
pub fn finalize_print_window_bgra(pixels: &mut [u8], fallback_bg_rgb: [u8; 3]) {
    let mut any_non_zero_alpha = false;
    let mut any_non_zero_rgb = false;
    for pixel in pixels.as_chunks::<4>().0 {
        if pixel[3] != 0 {
            any_non_zero_alpha = true;
            break;
        }
        if (pixel[0] | pixel[1] | pixel[2]) != 0 {
            any_non_zero_rgb = true;
        }
    }
    if any_non_zero_alpha || !any_non_zero_rgb {
        composite_premultiplied_bgra_over_rgb(pixels, fallback_bg_rgb);
    } else {
        finalize_composited_bgra(pixels);
    }
}

/// Captures the window's current client area as a GPUI [`DynamicTexture`], or
/// returns `None` when unavailable (e.g. non-Windows or minimized).
pub fn of_window(
    window: &mut Window,
    prefer_composited: bool,
    fallback_bg: Hsla,
) -> Option<DynamicTexture> {
    #[cfg(windows)]
    {
        win32::capture(window, prefer_composited, fallback_bg)
    }
    #[cfg(not(windows))]
    {
        let _ = (window, prefer_composited, fallback_bg);
        None
    }
}

#[cfg(windows)]
mod win32 {
    use std::ffi::c_void;
    use std::mem::size_of;

    use gpui_kit::{DevicePixels, DynamicTexture, Hsla, Window, size};
    use raw_window_handle::RawWindowHandle;
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BitBlt, ClientToScreen, CreateCompatibleDC,
        CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, HBITMAP, HDC, HGDIOBJ,
        MONITOR_DEFAULTTONULL, MonitorFromPoint, ReleaseDC, SRCCOPY, SelectObject,
    };
    use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PW_CLIENTONLY, PrintWindow};
    use windows::Win32::UI::WindowsAndMessaging::{
        GetClientRect, GetForegroundWindow, GetSystemMetrics, IsIconic, IsWindowVisible,
        SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN,
    };

    use super::{
        ScreenRect, client_rect_fits_virtual_screen, finalize_composited_bgra,
        finalize_print_window_bgra, hsla_to_srgb_rgb,
    };

    /// `PW_CLIENTONLY | PW_RENDERFULLCONTENT` (`0x1 | 0x2`): client area with GPU composition.
    const PRINT_CLIENT_FULL_CONTENT: PRINT_WINDOW_FLAGS =
        PRINT_WINDOW_FLAGS(PW_CLIENTONLY.0 | 0x2);

    struct CompatDcGuard(HDC);
    impl Drop for CompatDcGuard {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                // SAFETY: `self.0` was created by `CreateCompatibleDC`.
                let _ = unsafe { DeleteDC(self.0) };
            }
        }
    }

    struct BitmapGuard(HBITMAP);
    impl Drop for BitmapGuard {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                // SAFETY: `self.0` was created by `CreateDIBSection` and deselected before drop.
                let _ = unsafe { DeleteObject(HGDIOBJ(self.0.0)) };
            }
        }
    }

    struct ScreenDcGuard(HDC);
    impl Drop for ScreenDcGuard {
        fn drop(&mut self) {
            if !self.0.is_invalid() {
                // SAFETY: `self.0` was obtained from `GetDC(None)`.
                let _ = unsafe { ReleaseDC(None, self.0) };
            }
        }
    }

    fn try_capture_composited_screen(hwnd: HWND, memdc: HDC, width: i32, height: i32) -> bool {
        // SAFETY: Read-only Win32 window state queries on our live `hwnd`.
        let eligible = unsafe {
            GetForegroundWindow() == hwnd
                && IsWindowVisible(hwnd).as_bool()
                && !IsIconic(hwnd).as_bool()
        };
        if !eligible {
            return false;
        }

        let mut origin = POINT::default();
        // SAFETY: Valid `POINT` out-pointer for `ClientToScreen`.
        if !unsafe { ClientToScreen(hwnd, &raw mut origin).as_bool() } {
            return false;
        }
        let client = ScreenRect {
            x: origin.x,
            y: origin.y,
            width,
            height,
        };
        // SAFETY: Virtual desktop metrics queries.
        let virtual_screen = unsafe {
            ScreenRect {
                x: GetSystemMetrics(SM_XVIRTUALSCREEN),
                y: GetSystemMetrics(SM_YVIRTUALSCREEN),
                width: GetSystemMetrics(SM_CXVIRTUALSCREEN),
                height: GetSystemMetrics(SM_CYVIRTUALSCREEN),
            }
        };
        if !client_rect_fits_virtual_screen(client, virtual_screen) {
            return false;
        }

        // Verify all 4 corners lie on real monitors (guards L-shaped multi-monitor dead zones).
        let x1 = origin.x.saturating_add(width).saturating_sub(1);
        let y1 = origin.y.saturating_add(height).saturating_sub(1);
        let corners = [
            POINT {
                x: origin.x,
                y: origin.y,
            },
            POINT { x: x1, y: origin.y },
            POINT { x: origin.x, y: y1 },
            POINT { x: x1, y: y1 },
        ];
        if corners.iter().any(|&pt| {
            // SAFETY: Pure display-topology hit-test.
            unsafe { MonitorFromPoint(pt, MONITOR_DEFAULTTONULL) }.is_invalid()
        }) {
            return false;
        }

        // SAFETY: Acquires desktop screen DC released deterministically by `ScreenDcGuard`.
        let screen_dc = ScreenDcGuard(unsafe { GetDC(None) });
        if screen_dc.0.is_invalid() {
            return false;
        }
        // SAFETY: Both `memdc` and `screen_dc.0` are valid DCs sized for `(width, height)`.
        unsafe { BitBlt(memdc, 0, 0, width, height, Some(screen_dc.0), origin.x, origin.y, SRCCOPY) }
            .is_ok()
    }

    pub(super) fn capture(
        window: &mut Window,
        prefer_composited: bool,
        fallback_bg: Hsla,
    ) -> Option<DynamicTexture> {
        let handle = raw_window_handle::HasWindowHandle::window_handle(window).ok()?;
        let RawWindowHandle::Win32(native) = handle.as_raw() else {
            return None;
        };
        let hwnd = HWND(native.hwnd.get() as *mut _);
        let fallback_rgb = hsla_to_srgb_rgb(fallback_bg);

        let mut area = RECT::default();
        // SAFETY: `hwnd` is a live GPUI window and `area` is a valid writable `RECT`.
        if unsafe { GetClientRect(hwnd, &raw mut area) }.is_err() {
            return None;
        }
        let width = area.right - area.left;
        let height = area.bottom - area.top;
        if width <= 0 || height <= 0 {
            return None;
        }
        let length = usize::try_from(width)
            .ok()
            .and_then(|w| usize::try_from(height).ok().and_then(|h| w.checked_mul(h)))
            .and_then(|px_count| px_count.checked_mul(4))?;

        let bmi = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // Negative height produces top-down BGRA rows matching GPUI's layout.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };

        // SAFETY: Creates a memory DC freed deterministically by `CompatDcGuard`.
        let memdc = CompatDcGuard(unsafe { CreateCompatibleDC(None) });
        if memdc.0.is_invalid() {
            return None;
        }

        let mut bits: *mut c_void = std::ptr::null_mut();
        // SAFETY: Allocates a 32-bpp top-down DIB section sized `(width, height)` (`length` bytes).
        let bitmap = BitmapGuard(
            unsafe {
                CreateDIBSection(
                    Some(memdc.0),
                    &raw const bmi,
                    DIB_RGB_COLORS,
                    &raw mut bits,
                    None,
                    0,
                )
            }
            .ok()?,
        );
        if bitmap.0.is_invalid() || bits.is_null() {
            return None;
        }

        // SAFETY: Selects our DIB into `memdc` and restores `prev_obj` before `bitmap` drops.
        let prev_obj = unsafe { SelectObject(memdc.0, HGDIOBJ(bitmap.0.0)) };

        let composited =
            prefer_composited && try_capture_composited_screen(hwnd, memdc.0, width, height);
        let captured = if composited {
            true
        } else {
            if prefer_composited {
                // SAFETY: `bits` points to `length` writable bytes owned by live `bitmap`.
                unsafe { std::slice::from_raw_parts_mut(bits.cast::<u8>(), length) }.fill(0);
            }
            // SAFETY: Renders `hwnd`'s client area into `memdc`.
            unsafe { PrintWindow(hwnd, memdc.0, PRINT_CLIENT_FULL_CONTENT).as_bool() }
        };

        let mut pixels = if captured {
            // SAFETY: `bits` remains valid for `length` bytes while `bitmap` is still selected.
            unsafe { std::slice::from_raw_parts(bits.cast::<u8>(), length) }.to_vec()
        } else {
            Vec::new()
        };

        // SAFETY: Deselects `bitmap` from `memdc` before `BitmapGuard` / `CompatDcGuard` drop.
        unsafe {
            let _ = SelectObject(memdc.0, prev_obj);
        }
        drop(bitmap);
        drop(memdc);

        if !captured {
            return None;
        }
        if composited {
            finalize_composited_bgra(&mut pixels);
        } else {
            finalize_print_window_bgra(&mut pixels, fallback_rgb);
        }

        let stride = u32::try_from(width).ok()?.checked_mul(4)?;
        window
            .create_dynamic_texture(
                size(DevicePixels(width), DevicePixels(height)),
                &pixels,
                stride,
            )
            .ok()
    }
}

#[cfg(test)]
mod tests {
    use gpui_kit::rgb;

    use super::*;

    #[test]
    fn premultiplied_bgra_composites_translucent_mica_without_black_flash() {
        let light_sidebar: Hsla = rgb(0xf0f4f5).into();
        let bg_rgb = hsla_to_srgb_rgb(light_sidebar);
        assert_eq!(bg_rgb, [0xf0, 0xf4, 0xf5]);

        let premul_b = ((u16::from(bg_rgb[2]) * 71 + 127) / 255) as u8;
        let premul_g = ((u16::from(bg_rgb[1]) * 71 + 127) / 255) as u8;
        let premul_r = ((u16::from(bg_rgb[0]) * 71 + 127) / 255) as u8;
        let mut pixels = vec![
            0, 0, 0, 0,
            premul_b, premul_g, premul_r, 71,
            10, 12, 14, 128,
            0x22, 0x44, 0x66, 0xff,
        ];

        finalize_print_window_bgra(&mut pixels, bg_rgb);
        assert_eq!(&pixels[0..4], &[0xf5, 0xf4, 0xf0, 0xff]);
        assert!((i16::from(pixels[4]) - i16::from(bg_rgb[2])).abs() <= 1);
        assert!((i16::from(pixels[5]) - i16::from(bg_rgb[1])).abs() <= 1);
        assert!((i16::from(pixels[6]) - i16::from(bg_rgb[0])).abs() <= 1);
        assert_eq!(pixels[7], 0xff);
        assert!(pixels[8] > 120 && pixels[9] > 120 && pixels[10] > 120);
        assert_eq!(&pixels[12..16], &[0x22, 0x44, 0x66, 0xff]);
    }

    #[test]
    fn print_window_finalizer_preserves_legacy_xrgb_and_fills_empty_buffers() {
        let bg_rgb = [0xee, 0xdd, 0xcc];

        let mut xrgb = vec![0x10, 0x20, 0x30, 0x00, 0x40, 0x50, 0x60, 0x00];
        finalize_print_window_bgra(&mut xrgb, bg_rgb);
        assert_eq!(xrgb, vec![0x10, 0x20, 0x30, 0xff, 0x40, 0x50, 0x60, 0xff]);

        let mut empty = vec![0u8; 8];
        finalize_print_window_bgra(&mut empty, bg_rgb);
        assert_eq!(empty, vec![0xcc, 0xdd, 0xee, 0xff, 0xcc, 0xdd, 0xee, 0xff]);

        let mut composited = vec![0x12, 0x34, 0x56, 0x00, 0xab, 0xcd, 0xef, 0x7f];
        finalize_composited_bgra(&mut composited);
        assert_eq!(
            composited,
            vec![0x12, 0x34, 0x56, 0xff, 0xab, 0xcd, 0xef, 0xff]
        );
    }

    #[test]
    fn virtual_screen_bounds_guard_handles_multi_monitor_and_overflows() {
        let dual = ScreenRect {
            x: -1920,
            y: 0,
            width: 3840,
            height: 1080,
        };
        assert!(client_rect_fits_virtual_screen(
            ScreenRect {
                x: -1800,
                y: 80,
                width: 1280,
                height: 820,
            },
            dual,
        ));
        assert!(!client_rect_fits_virtual_screen(
            ScreenRect {
                x: i32::MAX,
                y: 0,
                width: 100,
                height: 100,
            },
            dual,
        ));
        assert!(!client_rect_fits_virtual_screen(
            ScreenRect {
                x: 0,
                y: 0,
                width: 0,
                height: 100,
            },
            dual,
        ));
    }
}
