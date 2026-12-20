// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Windows mixed-DPI window placement & monitor work-area clamping built on
//! type-safe `windows = "0.62"` bindings.

use std::mem::size_of;

use gpui_kit::Window;
use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    ClientToScreen, GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFO,
    MonitorFromPoint, MonitorFromWindow,
};
use windows::Win32::UI::HiDpi::{
    AdjustWindowRectExForDpi, GetDpiForMonitor, GetDpiForWindow, MDT_EFFECTIVE_DPI,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetWindowLongPtrW, GetWindowRect, IsIconic, IsZoomed, SW_MAXIMIZE,
    SW_RESTORE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SetWindowPos, ShowWindow,
    WINDOW_EX_STYLE, WINDOW_STYLE,
};

use super::win32::hwnd_of;
use super::{
    PhysicalRect, WindowBorders, WindowPlacement, clamp_physical_rect_to_work_area,
    dpi_scale_factor, inflate_client_rect, scale_logical_coord, scale_logical_dim,
};

pub(super) fn window_dpi(window: &Window) -> Option<u32> {
    let hwnd = hwnd_of(window)?;
    // SAFETY: `hwnd` is a live window handle owned by this process.
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    (dpi > 0).then_some(dpi)
}

fn monitor_dpi_and_work_area(hmon: HMONITOR) -> (Option<u32>, Option<PhysicalRect>) {
    if hmon.is_invalid() {
        return (None, None);
    }
    let mut dpi_x: u32 = 0;
    let mut dpi_y: u32 = 0;
    // SAFETY: `hmon` is a valid monitor handle returned by `MonitorFromPoint`/`MonitorFromWindow`.
    let dpi = if unsafe { GetDpiForMonitor(hmon, MDT_EFFECTIVE_DPI, &raw mut dpi_x, &raw mut dpi_y) }
        .is_ok()
        && dpi_x > 0
    {
        Some(dpi_x)
    } else {
        None
    };

    let mut mi = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `mi` has valid `cbSize` and `hmon` is a live monitor handle.
    let work = if unsafe { GetMonitorInfoW(hmon, &raw mut mi).as_bool() }
        && mi.rcWork.right > mi.rcWork.left
        && mi.rcWork.bottom > mi.rcWork.top
    {
        Some(PhysicalRect {
            left: mi.rcWork.left,
            top: mi.rcWork.top,
            right: mi.rcWork.right,
            bottom: mi.rcWork.bottom,
        })
    } else {
        None
    };
    (dpi, work)
}

fn window_borders_for_dpi(hwnd: HWND, target_dpi: u32) -> WindowBorders {
    // SAFETY: Queries style flags and client/window rects on our own live `hwnd`.
    let (style, ex_style, custom_top) = unsafe {
        let s = WINDOW_STYLE(GetWindowLongPtrW(hwnd, GWL_STYLE) as u32);
        let ex = WINDOW_EX_STYLE(GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32);
        let mut wr = RECT::default();
        let mut client_origin = POINT::default();
        let ct = GetWindowRect(hwnd, &raw mut wr).is_ok()
            && ClientToScreen(hwnd, &raw mut client_origin).as_bool()
            && (client_origin.y - wr.top).abs() <= 1;
        (s, ex, ct)
    };
    let mut adj = RECT::default();
    // SAFETY: `adj` is a valid writable `RECT`.
    if unsafe { AdjustWindowRectExForDpi(&raw mut adj, style, false, ex_style, target_dpi) }.is_ok()
    {
        WindowBorders {
            left: (-adj.left).max(0),
            top: if custom_top { 0 } else { (-adj.top).max(0) },
            right: adj.right.max(0),
            bottom: adj.bottom.max(0),
        }
    } else {
        WindowBorders::default()
    }
}

pub(super) fn apply_window_placement(window: &mut Window, placement: WindowPlacement) -> bool {
    let Some(hwnd) = hwnd_of(window) else {
        return false;
    };

    // SAFETY: Restores minimized/maximized state before positioning our own top-level `hwnd`.
    let current_dpi = unsafe {
        if IsIconic(hwnd).as_bool() || IsZoomed(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        let d = GetDpiForWindow(hwnd);
        if d == 0 { 96 } else { d }
    };

    let origin_dpi = placement
        .saved_dpi
        .filter(|&d| (48..=768).contains(&d))
        .unwrap_or(current_dpi);
    let origin_scale = dpi_scale_factor(origin_dpi);
    let phys_client_pos = placement.x.zip(placement.y).and_then(|(lx, ly)| {
        scale_logical_coord(lx, origin_scale).zip(scale_logical_coord(ly, origin_scale))
    });

    // SAFETY: Queries monitor handle for the target position or current window.
    let target_hmon = unsafe {
        match phys_client_pos {
            Some((px_x, px_y)) => {
                MonitorFromPoint(POINT { x: px_x, y: px_y }, MONITOR_DEFAULTTONEAREST)
            }
            None => MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST),
        }
    };
    let (mon_dpi, mon_work) = monitor_dpi_and_work_area(target_hmon);
    let target_dpi = mon_dpi.unwrap_or(origin_dpi);

    let place_with_dpi = |dpi: u32, base_pos: Option<(i32, i32)>, work: Option<PhysicalRect>| {
        let scale = dpi_scale_factor(dpi);
        let client_w = scale_logical_dim(placement.width, scale, 1280);
        let client_h = scale_logical_dim(placement.height, scale, 820);
        let borders = window_borders_for_dpi(hwnd, dpi);
        let (outer_pos, outer_w, outer_h) =
            inflate_client_rect(base_pos, (client_w, client_h), borders);
        let (final_pos, final_w, final_h) = match work {
            Some(w) => {
                let min_w = scale_logical_dim(placement.min_width, scale, 380);
                let min_h = scale_logical_dim(placement.min_height, scale, 560);
                clamp_physical_rect_to_work_area(outer_pos, (outer_w, outer_h), (min_w, min_h), w)
            }
            None => (outer_pos, outer_w, outer_h),
        };
        // SAFETY: Applies clamped physical geometry to our own live `hwnd`.
        unsafe {
            match final_pos {
                Some((ox, oy)) => {
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        ox,
                        oy,
                        final_w,
                        final_h,
                        SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
                None => {
                    let _ = SetWindowPos(
                        hwnd,
                        None,
                        0,
                        0,
                        final_w,
                        final_h,
                        SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
                    );
                }
            }
        }
    };

    place_with_dpi(target_dpi, phys_client_pos, mon_work);

    // SAFETY: Queries post-move DPI on our own live `hwnd`.
    let actual_dpi = unsafe { GetDpiForWindow(hwnd) };
    if actual_dpi != 0 && actual_dpi != target_dpi {
        // SAFETY: Queries monitor and client origin after mixed-DPI switch.
        let (actual_hmon, cur_client) = unsafe {
            let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
            let mut pt = POINT::default();
            let pos = ClientToScreen(hwnd, &raw mut pt)
                .as_bool()
                .then_some((pt.x, pt.y));
            (hmon, pos)
        };
        let (_, actual_work) = monitor_dpi_and_work_area(actual_hmon);
        place_with_dpi(
            actual_dpi,
            cur_client.or(phys_client_pos),
            actual_work.or(mon_work),
        );
    }

    if placement.maximized {
        // SAFETY: Maximizes our own live `hwnd`.
        unsafe {
            let _ = ShowWindow(hwnd, SW_MAXIMIZE);
        }
    }
    true
}
