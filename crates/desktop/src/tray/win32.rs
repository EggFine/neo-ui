// SPDX-License-Identifier: GPL-3.0-only
// Copyright (C) 2026 EggFine. Part of neo-ui: https://github.com/EggFine/neo-ui
// Licensed under GPL-3.0; see LICENSE.

//! Win32 notification-area System Tray host, declarative popup menu, balloon
//! notifications, and `WM_COPYDATA` IPC receiver built exclusively with
//! type-safe `windows = "0.62"` bindings.
//!
//! Lifetime guarantees:
//! - `GWLP_USERDATA` is cleared strictly inside `WM_NCDESTROY` while `HWND` is valid.
//! - `TrayContext::icon` holds `Option<AppIcon>`, deterministically destroying
//!   `AppIcon::Owned` and NEVER destroying `AppIcon::Shared`.
//! - Window class unregistration runs cleanly on thread exit, forgetting class
//!   icons only when `UnregisterClassW` fails because another window holds it.

use std::mem::size_of;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use futures::channel::mpsc::UnboundedSender;
use parking_lot::Mutex;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Shell::{
    NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows::Win32::UI::WindowsAndMessaging::{
    AppendMenuW, ChangeWindowMessageFilterEx, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
    DestroyMenu, DestroyWindow, DispatchMessageW, GWLP_USERDATA, GetCursorPos, GetMessageW,
    GetSystemMetrics, GetWindowLongPtrW, IsWindow, MF_CHECKED, MF_DISABLED, MF_GRAYED,
    MF_SEPARATOR, MF_STRING, MSG, MSGFLT_ALLOW, PostMessageW, PostQuitMessage, RegisterClassExW,
    RegisterWindowMessageW, SM_CXSMICON, SM_CYSMICON, SetForegroundWindow, SetMenuDefaultItem,
    SetWindowLongPtrW, TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON, TrackPopupMenu,
    TranslateMessage, UnregisterClassW, WINDOW_EX_STYLE, WINDOW_STYLE, WM_APP, WM_CLOSE,
    WM_CONTEXTMENU, WM_COPYDATA, WM_DESTROY, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NCDESTROY, WM_NULL,
    WM_RBUTTONUP, WNDCLASSEXW,
};
use windows::core::{HSTRING, PCWSTR};

use super::{TrayEvent, TrayMenuEntry, TrayMenuSpec, escape_win32_menu_label};
use crate::identity::AppIdentity;
use crate::ipc::win_claim::messages_from_less_privileged;
use crate::ipc::{IpcEvent, MAX_IPC_PAYLOAD_BYTES, WM_DESKTOP_ACTIVATE};
use crate::win_icon::{AppIcon, load_app_icon};

const WM_DESKTOP_TRAY: u32 = WM_APP + 2;
const WM_DESKTOP_TOOLTIP: u32 = WM_APP + 3;
const WM_DESKTOP_BALLOON: u32 = WM_APP + 4;
const CMD_ID_BASE: usize = 1000;

struct TrayContext {
    state: Arc<Mutex<TrayMenuSpec>>,
    balloon: Arc<Mutex<Option<(String, String)>>>,
    tx: UnboundedSender<TrayEvent>,
    icon: Option<AppIcon>,
    ready: Arc<AtomicBool>,
    destroyed: Arc<AtomicBool>,
    taskbar_created_msg: u32,
}

fn fill_utf16_buf(buf: &mut [u16], text: &str) {
    buf.fill(0);
    let max_units = buf.len().saturating_sub(1);
    for (slot, unit) in buf.iter_mut().take(max_units).zip(text.encode_utf16()) {
        *slot = unit;
    }
}

fn new_notify_icon_data(hwnd: HWND) -> NOTIFYICONDATAW {
    NOTIFYICONDATAW {
        cbSize: size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: 1,
        ..Default::default()
    }
}

fn add_tray_icon(hwnd: HWND, icon: Option<&AppIcon>, tip: &str) -> bool {
    let mut nid = new_notify_icon_data(hwnd);
    nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
    nid.uCallbackMessage = WM_DESKTOP_TRAY;
    if let Some(app_icon) = icon {
        nid.hIcon = app_icon.handle();
    }
    fill_utf16_buf(&mut nid.szTip, tip);
    // SAFETY: `nid` has valid `cbSize` and NUL-terminated UTF-16 `szTip`.
    unsafe { Shell_NotifyIconW(NIM_ADD, &raw const nid).as_bool() }
}

fn update_tray_tooltip(hwnd: HWND, tip: &str) {
    let mut nid = new_notify_icon_data(hwnd);
    nid.uFlags = NIF_TIP;
    fill_utf16_buf(&mut nid.szTip, tip);
    // SAFETY: `nid` has valid `cbSize` and NUL-terminated UTF-16 `szTip`.
    let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &raw const nid) };
}

fn show_tray_balloon(hwnd: HWND, title: &str, body: &str) {
    let mut nid = new_notify_icon_data(hwnd);
    nid.uFlags = NIF_INFO;
    nid.dwInfoFlags = NIIF_INFO;
    fill_utf16_buf(&mut nid.szInfoTitle, title);
    fill_utf16_buf(&mut nid.szInfo, body);
    // SAFETY: `nid` has valid `cbSize` and NUL-terminated UTF-16 info buffers.
    let _ = unsafe { Shell_NotifyIconW(NIM_MODIFY, &raw const nid) };
}

fn remove_tray_icon(hwnd: HWND) {
    let nid = new_notify_icon_data(hwnd);
    // SAFETY: `nid` identifies this window's tray icon (`uID = 1`).
    let _ = unsafe { Shell_NotifyIconW(NIM_DELETE, &raw const nid) };
}

fn build_and_show_tray_menu(hwnd: HWND, ctx: &TrayContext) {
    let snapshot = ctx.state.lock().clone();
    // SAFETY: Creates an empty Win32 popup menu destroyed before returning.
    let Ok(menu) = (unsafe { CreatePopupMenu() }) else {
        return;
    };

    let mut action_ids: Vec<String> = Vec::new();
    let mut default_cmd: Option<u32> = None;

    for entry in &snapshot.entries {
        match entry {
            TrayMenuEntry::Separator => {
                // SAFETY: Valid `HMENU` handle.
                let _ = unsafe { AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null()) };
            }
            TrayMenuEntry::Header(label) => {
                let escaped = HSTRING::from(escape_win32_menu_label(label));
                // SAFETY: Valid `HMENU` and NUL-terminated UTF-16 string.
                let _ =
                    unsafe { AppendMenuW(menu, MF_STRING | MF_GRAYED | MF_DISABLED, 0, &escaped) };
            }
            TrayMenuEntry::Action {
                id,
                label,
                checked,
                default,
                enabled,
            } => {
                let cmd_id = CMD_ID_BASE + action_ids.len();
                action_ids.push(id.clone());
                let mut flags = MF_STRING;
                if *checked {
                    flags |= MF_CHECKED;
                }
                if !*enabled {
                    flags |= MF_GRAYED | MF_DISABLED;
                }
                let escaped = HSTRING::from(escape_win32_menu_label(label));
                // SAFETY: Valid `HMENU` and NUL-terminated UTF-16 label.
                let _ = unsafe { AppendMenuW(menu, flags, cmd_id, &escaped) };
                if *default
                    && let Ok(cmd_u32) = u32::try_from(cmd_id)
                {
                    default_cmd = Some(cmd_u32);
                }
            }
        }
    }

    if let Some(cmd_u32) = default_cmd {
        // SAFETY: `cmd_u32` was appended above to `menu`.
        let _ = unsafe { SetMenuDefaultItem(menu, cmd_u32, 0) };
    }

    let mut pt = POINT::default();
    // SAFETY: Valid `POINT` out-pointer and live tray host `HWND`.
    unsafe {
        let _ = GetCursorPos(&raw mut pt);
        let _ = SetForegroundWindow(hwnd);
    }

    // SAFETY: Displays modal popup menu owned by `hwnd` and returns chosen command ID.
    let chosen = unsafe {
        TrackPopupMenu(
            menu,
            TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON,
            pt.x,
            pt.y,
            Some(0),
            hwnd,
            None,
        )
    };
    // SAFETY: Required `WM_NULL` post after `TrackPopupMenu`, then destroy `menu`.
    unsafe {
        let _ = PostMessageW(Some(hwnd), WM_NULL, WPARAM(0), LPARAM(0));
        let _ = DestroyMenu(menu);
    }

    let chosen_id = chosen.0 as usize;
    if chosen_id >= CMD_ID_BASE
        && let Some(action_id) = action_ids.get(chosen_id - CMD_ID_BASE)
    {
        let _ = ctx.tx.unbounded_send(TrayEvent::MenuAction(action_id.clone()));
    }
}

fn handle_copydata(l_param: LPARAM, ctx: &TrayContext) -> LRESULT {
    if l_param.0 == 0 {
        return LRESULT(0);
    }
    // SAFETY: Windows guarantees `l_param` points to a valid `COPYDATASTRUCT`
    // for the synchronous duration of `WM_COPYDATA`.
    let cds = unsafe { &*(l_param.0 as *const COPYDATASTRUCT) };
    let len = cds.cbData as usize;
    if cds.lpData.is_null() || len == 0 || len > MAX_IPC_PAYLOAD_BYTES {
        return LRESULT(0);
    }
    // SAFETY: `cds.lpData` is non-null and valid for `len` bytes during `WM_COPYDATA`.
    let bytes = unsafe { std::slice::from_raw_parts(cds.lpData.cast::<u8>(), len) };
    let _ = ctx.tx.unbounded_send(TrayEvent::Ipc(IpcEvent::CopyData {
        tag: cds.dwData,
        bytes: bytes.to_vec(),
    }));
    LRESULT(1)
}

unsafe extern "system" fn tray_wnd_proc(
    hwnd: HWND,
    msg: u32,
    w_param: WPARAM,
    l_param: LPARAM,
) -> LRESULT {
    // SAFETY: Reads our own `GWLP_USERDATA` slot on this thread's hidden tray window.
    let ptr = unsafe { GetWindowLongPtrW(hwnd, GWLP_USERDATA) } as *const TrayContext;
    if !ptr.is_null() {
        // SAFETY: `ctx` is heap-pinned for the entire lifetime of `hwnd` and cleared in `WM_NCDESTROY`.
        let ctx = unsafe { &*ptr };
        if ctx.taskbar_created_msg != 0 && msg == ctx.taskbar_created_msg {
            let tip = ctx.state.lock().tooltip.clone();
            let added = add_tray_icon(hwnd, ctx.icon.as_ref(), &tip);
            ctx.ready.store(added, Ordering::Release);
            let _ = ctx.tx.unbounded_send(TrayEvent::TaskbarRecreated);
            return LRESULT(0);
        }

        match msg {
            WM_COPYDATA => return handle_copydata(l_param, ctx),
            WM_DESKTOP_ACTIVATE => {
                let _ = ctx.tx.unbounded_send(TrayEvent::Activated);
                return LRESULT(0);
            }
            WM_DESKTOP_TOOLTIP => {
                if ctx.ready.load(Ordering::Acquire) {
                    let tip = ctx.state.lock().tooltip.clone();
                    update_tray_tooltip(hwnd, &tip);
                }
                return LRESULT(0);
            }
            WM_DESKTOP_BALLOON => {
                if let Some((title, body)) = ctx.balloon.lock().take() {
                    show_tray_balloon(hwnd, &title, &body);
                }
                return LRESULT(0);
            }
            WM_DESKTOP_TRAY => {
                let event = (l_param.0 as u32) & 0xFFFF;
                if event == WM_LBUTTONUP || event == WM_LBUTTONDBLCLK {
                    let _ = ctx.tx.unbounded_send(TrayEvent::Activated);
                    return LRESULT(0);
                }
                if event == WM_RBUTTONUP || event == WM_CONTEXTMENU {
                    build_and_show_tray_menu(hwnd, ctx);
                    return LRESULT(0);
                }
            }
            WM_CLOSE => {
                ctx.ready.store(false, Ordering::Release);
                remove_tray_icon(hwnd);
                // SAFETY: Destroying our own tray message window on shutdown request.
                let _ = unsafe { DestroyWindow(hwnd) };
                return LRESULT(0);
            }
            WM_DESTROY => {
                ctx.ready.store(false, Ordering::Release);
                // SAFETY: Terminates this dedicated tray thread's message loop.
                unsafe { PostQuitMessage(0) };
                return LRESULT(0);
            }
            WM_NCDESTROY => {
                ctx.ready.store(false, Ordering::Release);
                ctx.destroyed.store(true, Ordering::Release);
                // SAFETY: Clear `GWLP_USERDATA` strictly inside `WM_NCDESTROY` while
                // `hwnd` is still valid, never after `DestroyWindow` returns.
                unsafe {
                    SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                }
                return LRESULT(0);
            }
            _ => {}
        }
    } else if msg == WM_DESTROY {
        // SAFETY: Ensures message loop exits cleanly even if `WM_DESTROY` arrives without userdata.
        unsafe { PostQuitMessage(0) };
        return LRESULT(0);
    }

    // SAFETY: Standard Win32 default message processing.
    unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) }
}

pub(super) fn spawn_tray_thread(
    identity: AppIdentity,
    state: Arc<Mutex<TrayMenuSpec>>,
    balloon: Arc<Mutex<Option<(String, String)>>>,
    tx: UnboundedSender<TrayEvent>,
) -> (Arc<AtomicIsize>, Arc<AtomicBool>) {
    let shared_hwnd = Arc::new(AtomicIsize::new(0));
    let shared_ready = Arc::new(AtomicBool::new(false));
    let thread_hwnd = Arc::clone(&shared_hwnd);
    let thread_ready = Arc::clone(&shared_ready);

    let thread_name = format!("{}-win-tray", identity.slug);
    if let Err(err) = std::thread::Builder::new().name(thread_name).spawn(move || {
        run_tray_message_loop(identity, state, balloon, tx, thread_hwnd, thread_ready);
    }) {
        tracing::warn!(%err, "failed to spawn Windows tray thread");
    }
    (shared_hwnd, shared_ready)
}

fn run_tray_message_loop(
    identity: AppIdentity,
    state: Arc<Mutex<TrayMenuSpec>>,
    balloon: Arc<Mutex<Option<(String, String)>>>,
    tx: UnboundedSender<TrayEvent>,
    thread_hwnd: Arc<AtomicIsize>,
    thread_ready: Arc<AtomicBool>,
) {
    // SAFETY: Retrieves current process executable handle without changing refcount.
    let h_instance = unsafe { GetModuleHandleW(None) }
        .map(|m| HINSTANCE(m.0))
        .unwrap_or_default();

    let cls = HSTRING::from(identity.tray_window_class());
    let title = HSTRING::from(identity.tray_window_title());
    let cls_icon = load_app_icon(identity.icon_ico_bytes, 32, 32, true);
    let cls_icon_sm = load_app_icon(identity.icon_ico_bytes, 16, 16, true);

    let wc = WNDCLASSEXW {
        cbSize: size_of::<WNDCLASSEXW>() as u32,
        lpfnWndProc: Some(tray_wnd_proc),
        hInstance: h_instance,
        hIcon: cls_icon.as_ref().map_or_default(AppIcon::handle),
        lpszClassName: PCWSTR(cls.as_ptr()),
        hIconSm: cls_icon_sm.as_ref().map_or_default(AppIcon::handle),
        ..Default::default()
    };

    // SAFETY: `wc` has valid `cbSize`, valid `tray_wnd_proc`, and NUL-terminated class name.
    let class_registered = unsafe { RegisterClassExW(&raw const wc) } != 0;

    // SAFETY: Creates our hidden top-level message window on this dedicated thread.
    let hwnd = unsafe {
        CreateWindowExW(
            WINDOW_EX_STYLE(0),
            &cls,
            &title,
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            Some(h_instance),
            None,
        )
    };
    let Ok(hwnd) = hwnd else {
        cleanup_window_class(class_registered, &cls, h_instance, cls_icon, cls_icon_sm);
        return;
    };
    if hwnd.is_invalid() {
        cleanup_window_class(class_registered, &cls, h_instance, cls_icon, cls_icon_sm);
        return;
    }

    let taskbar_msg_name = HSTRING::from("TaskbarCreated");
    // SAFETY: Valid UTF-16 broadcast message name.
    let taskbar_created_msg = unsafe { RegisterWindowMessageW(&taskbar_msg_name) };
    // When this instance runs elevated, let a launch without its rights still bring it
    // forward, and Explorer still announce a new taskbar; `WM_COPYDATA` stays filtered.
    for message in messages_from_less_privileged(taskbar_created_msg) {
        // SAFETY: `hwnd` is our own live window; this only lets `message` reach it.
        let allowed = unsafe { ChangeWindowMessageFilterEx(hwnd, message, MSGFLT_ALLOW, None) };
        if let Err(err) = allowed {
            tracing::debug!(%err, msg = message, "could not let a message through the UIPI filter");
        }
    }

    // SAFETY: `GetSystemMetrics` queries DPI-scaled tray small icon dimensions.
    let (sm_w, sm_h) = unsafe {
        (
            GetSystemMetrics(SM_CXSMICON).max(16),
            GetSystemMetrics(SM_CYSMICON).max(16),
        )
    };
    let icon = load_app_icon(identity.icon_ico_bytes, sm_w, sm_h, false);
    let initial_tip = state.lock().tooltip.clone();
    let destroyed = Arc::new(AtomicBool::new(false));
    let ctx = Box::new(TrayContext {
        state,
        balloon,
        tx,
        icon,
        ready: Arc::clone(&thread_ready),
        destroyed: Arc::clone(&destroyed),
        taskbar_created_msg,
    });

    // SAFETY: `ctx` remains boxed and stationary on this thread until after `hwnd` is destroyed.
    unsafe {
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, (&raw const *ctx) as isize);
    }

    let added = add_tray_icon(hwnd, ctx.icon.as_ref(), &initial_tip);
    thread_ready.store(added, Ordering::Release);
    thread_hwnd.store(hwnd.0 as isize, Ordering::Release);

    let mut msg = MSG::default();
    // SAFETY: Standard Win32 message pump for this thread.
    while unsafe { GetMessageW(&raw mut msg, None, 0, 0).0 > 0 } {
        // SAFETY: Dispatches retrieved message to `tray_wnd_proc`.
        unsafe {
            let _ = TranslateMessage(&raw const msg);
            DispatchMessageW(&raw const msg);
        }
    }

    thread_ready.store(false, Ordering::Release);
    // If loop exited before `WM_CLOSE` destroyed `hwnd`, destroy it now so `WM_NCDESTROY`
    // clears `GWLP_USERDATA` while `hwnd` is still valid.
    // SAFETY: `hwnd` was created on this thread and checked with `IsWindow`.
    if !destroyed.load(Ordering::Acquire) && unsafe { IsWindow(Some(hwnd)).as_bool() } {
        remove_tray_icon(hwnd);
        // SAFETY: Destroying our own still-valid window on this thread.
        let _ = unsafe { DestroyWindow(hwnd) };
    }

    // `ctx` drops `Option<AppIcon>`, deterministically freeing `Owned` and preserving `Shared`.
    drop(ctx);

    cleanup_window_class(class_registered, &cls, h_instance, cls_icon, cls_icon_sm);
}

fn cleanup_window_class(
    class_registered: bool,
    cls: &HSTRING,
    h_instance: HINSTANCE,
    cls_icon: Option<AppIcon>,
    cls_icon_sm: Option<AppIcon>,
) {
    if class_registered {
        // SAFETY: Unregisters the class registered on this thread once its window is destroyed.
        let unregistered = unsafe { UnregisterClassW(cls, Some(h_instance)) }.is_ok();
        if !unregistered {
            // Another window still references this class; do not destroy its icons out from under it.
            std::mem::forget((cls_icon, cls_icon_sm));
        }
    }
}

pub(super) fn post_refresh_tooltip(raw_hwnd: isize) {
    let hwnd = HWND(raw_hwnd as *mut _);
    // SAFETY: Posts custom tooltip refresh message to our tray host window.
    let _ = unsafe { PostMessageW(Some(hwnd), WM_DESKTOP_TOOLTIP, WPARAM(0), LPARAM(0)) };
}

pub(super) fn post_show_balloon(raw_hwnd: isize) {
    let hwnd = HWND(raw_hwnd as *mut _);
    // SAFETY: Posts custom balloon notification message to our tray host window.
    let _ = unsafe { PostMessageW(Some(hwnd), WM_DESKTOP_BALLOON, WPARAM(0), LPARAM(0)) };
}

pub(super) fn post_quit_tray(raw_hwnd: isize) {
    let hwnd = HWND(raw_hwnd as *mut _);
    // SAFETY: Posts `WM_CLOSE` so the tray thread deletes its icon and exits cleanly.
    let _ = unsafe { PostMessageW(Some(hwnd), WM_CLOSE, WPARAM(0), LPARAM(0)) };
}
