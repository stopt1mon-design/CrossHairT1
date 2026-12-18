// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! La mira en pantalla, la bandeja del sistema, los atajos, "ocultar al apuntar" y el guardado de los ajustes.
//!
//! La mira es una ventana transparente, siempre encima y que deja pasar los clics (docs/ANTICHEAT.md): no toca
//! el juego, no instala ganchos y no lee la pantalla.

use std::cell::RefCell;
use std::time::SystemTime;

use windows_sys::Win32::Foundation::{BOOL, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    CreateCompatibleDC, CreateDIBSection, DeleteDC, DeleteObject, EnumDisplayMonitors, GetDC, GetMonitorInfoW,
    ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HDC, HGDIOBJ, HMONITOR, MONITORINFO,
};
use windows_sys::Win32::System::Registry::{
    RegCloseKey, RegDeleteValueW, RegOpenKeyExW, RegQueryValueExW, RegSetValueExW, HKEY, HKEY_CURRENT_USER, KEY_READ,
    KEY_SET_VALUE, REG_SZ,
};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, RegisterHotKey, UnregisterHotKey, MOD_NOREPEAT, VK_CONTROL, VK_LBUTTON, VK_LWIN,
    VK_MBUTTON, VK_MENU, VK_RBUTTON, VK_RWIN, VK_SHIFT, VK_XBUTTON1, VK_XBUTTON2,
};
use windows_sys::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_INFO, NIF_MESSAGE, NIF_TIP, NIIF_INFO, NIM_ADD, NIM_DELETE, NIM_MODIFY,
    NOTIFYICONDATAW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::sys::{config_path, wide};
use super::{image, panels, update};
use crate::config::{
    decode_ini_bytes, encode_ini_bytes, parse_settings, serialize_settings, Settings, MOD_ALT, MOD_CONTROL, MOD_SHIFT,
    MOD_WIN, PROFILE_COUNT,
};
use crate::i18n::{set_english, tr};

pub const OVERLAY_CLASS: &str = "CrosshairT1Overlay";
const RUN_KEY: &str = "Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const RUN_VALUE: &str = "CrosshairT1";
const TRAY_MSG: u32 = WM_APP + 1;
/// Enviado por una segunda instancia para que se abra la configuración.
pub const SHOW_SETTINGS_MSG: u32 = WM_APP + 2;
/// El actualizador terminó (wParam 1 = versión nueva instalada).
const UPDATE_MSG: u32 = WM_APP + 3;
const TIMER_WATCH: usize = 1;
const TIMER_SAVE: usize = 2;
const TIMER_AIM: usize = 3;
const TIMER_UPDATE: usize = 4;
const HOTKEY_TOGGLE: i32 = 1;
const HOTKEY_NEXT_PROFILE: i32 = 2;
const CMD_TOGGLE: usize = 100;
const CMD_SETTINGS: usize = 101;
const CMD_EXIT: usize = 102;
const CMD_TERMS: usize = 103;

pub struct App {
    pub overlay: HWND,
    pub settings: Settings,
    saved_time: Option<SystemTime>,
    save_pending: bool,
    hotkeys_suspended: bool,
    /// Oculta mientras se apunta.
    aim_hidden: bool,
    aim_down: bool,
    /// Ventana delante cuando se ocultó en modo alternar.
    aim_window: HWND,
    /// Dónde está ahora la mira en la pantalla.
    placed: RECT,
    pub icon_small: HICON,
    pub icon_large: HICON,
}

thread_local! {
    static APP: RefCell<Option<App>> = const { RefCell::new(None) };
}

/// Acceso al estado de la app. `None` si no existe todavía o si ya se está usando más arriba en la pila
/// (Windows puede llamar a las ventanas desde dentro de otra llamada): así nunca hay dos accesos a la vez.
pub fn with<T>(f: impl FnOnce(&mut App) -> T) -> Option<T> {
    APP.with(|a| a.try_borrow_mut().ok().and_then(|mut a| a.as_mut().map(f)))
}

pub fn overlay() -> HWND {
    with(|a| a.overlay).unwrap_or(std::ptr::null_mut())
}

pub fn icons() -> (HICON, HICON) {
    with(|a| (a.icon_small, a.icon_large)).unwrap_or((std::ptr::null_mut(), std::ptr::null_mut()))
}

fn rect_eq(a: &RECT, b: &RECT) -> bool {
    a.left == b.left && a.top == b.top && a.right == b.right && a.bottom == b.bottom
}

// ---------- Idioma, ajustes y archivo ----------

pub fn apply_language(s: &Settings) {
    let english = match s.language {
        1 => false,
        2 => true,
        // 0x0A = LANG_SPANISH
        _ => (unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() } & 0x3FF) != 0x0A,
    };
    set_english(english);
}

fn config_time() -> Option<SystemTime> {
    image::modified(&config_path())
}

/// Lee crosshair.ini. El segundo valor es false si el archivo no existía.
pub fn load_settings() -> (Settings, bool) {
    match std::fs::read(config_path()) {
        Ok(bytes) => (parse_settings(&decode_ini_bytes(&bytes)), true),
        Err(_) => (Settings::default(), false),
    }
}

/// Guarda en UTF-16 con BOM (así Windows lee bien las tildes). Se escribe en un temporal y se reemplaza.
pub fn write_settings(s: &Settings) {
    let path = config_path();
    let tmp = path.with_extension("ini.tmp");
    if std::fs::write(&tmp, encode_ini_bytes(&serialize_settings(s))).is_ok() && std::fs::rename(&tmp, &path).is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
}

fn schedule_save() {
    let hwnd = with(|a| {
        a.save_pending = true;
        a.overlay
    });
    if let Some(h) = hwnd {
        unsafe { SetTimer(h, TIMER_SAVE, 400, None) };
    }
}

pub fn save_now() {
    let Some((hwnd, data)) = with(|a| {
        let data = a.save_pending.then(|| a.settings.clone());
        a.save_pending = false;
        (a.overlay, data)
    }) else {
        return;
    };
    unsafe { KillTimer(hwnd, TIMER_SAVE) };
    if let Some(s) = data {
        write_settings(&s);
        let t = config_time();
        with(|a| a.saved_time = t);
    }
}

// ---------- Monitores y posición ----------

unsafe extern "system" fn collect_monitor(mon: HMONITOR, _: HDC, _: *mut RECT, param: LPARAM) -> BOOL {
    let list = &mut *(param as *mut Vec<(bool, RECT)>);
    let mut mi: MONITORINFO = std::mem::zeroed();
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(mon, &mut mi) != 0 {
        list.push((mi.dwFlags & 1 != 0, mi.rcMonitor)); // MONITORINFOF_PRIMARY
    }
    1
}

/// Monitores: la principal va primero; el resto, de izquierda a derecha.
pub fn monitors() -> Vec<RECT> {
    let mut found: Vec<(bool, RECT)> = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(collect_monitor),
            &mut found as *mut _ as LPARAM,
        )
    };
    found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.left.cmp(&b.1.left)).then(a.1.top.cmp(&b.1.top)));
    let mut list: Vec<RECT> = found.into_iter().map(|m| m.1).collect();
    if list.is_empty() {
        list.push(RECT {
            left: 0,
            top: 0,
            right: unsafe { GetSystemMetrics(SM_CXSCREEN) },
            bottom: unsafe { GetSystemMetrics(SM_CYSCREEN) },
        });
    }
    list
}

pub fn target_monitor(s: &Settings) -> RECT {
    let list = monitors();
    list[(s.monitor.max(0) as usize).min(list.len() - 1)]
}

pub fn screen_height(s: &Settings) -> i32 {
    let r = target_monitor(s);
    r.bottom - r.top
}

/// Rectángulo de la mira en la pantalla: centro exacto del monitor en píxeles físicos (el proceso es
/// consciente del DPI) más el desplazamiento.
fn target_rect(s: &Settings, half: i32, side: i32) -> RECT {
    let mon = target_monitor(s);
    let cx = mon.left + (mon.right - mon.left) / 2 + s.offset_x;
    let cy = mon.top + (mon.bottom - mon.top) / 2 + s.offset_y;
    RECT { left: cx - half, top: cy - half, right: cx - half + side, bottom: cy - half + side }
}

fn should_show(a: &App) -> bool {
    a.settings.visible && !a.aim_hidden
}

/// Dibuja la mira y la coloca en el centro de la pantalla.
pub fn update_overlay() {
    let Some((overlay, crosshair, s, show)) =
        with(|a| (a.overlay, a.settings.current().clone(), a.settings.clone(), should_show(a)))
    else {
        return;
    };
    let canvas = image::render_for_screen(&crosshair);
    let r = target_rect(&s, canvas.half, canvas.side);
    unsafe {
        let mut bi: BITMAPINFO = std::mem::zeroed();
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = canvas.side;
        bi.bmiHeader.biHeight = -canvas.side;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB;
        let mut bits = std::ptr::null_mut();
        let screen = GetDC(std::ptr::null_mut());
        let mem = CreateCompatibleDC(screen);
        let dib = CreateDIBSection(screen, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if !dib.is_null() && !bits.is_null() {
            std::ptr::copy_nonoverlapping(canvas.px.as_ptr(), bits as *mut u32, canvas.px.len());
            let old = SelectObject(mem, dib as HGDIOBJ);
            let dst = POINT { x: r.left, y: r.top };
            let size = SIZE { cx: canvas.side, cy: canvas.side };
            let src = POINT { x: 0, y: 0 };
            let blend = windows_sys::Win32::Graphics::Gdi::BLENDFUNCTION {
                BlendOp: 0, // AC_SRC_OVER
                BlendFlags: 0,
                SourceConstantAlpha: 255,
                AlphaFormat: 1, // AC_SRC_ALPHA
            };
            UpdateLayeredWindow(overlay, screen, &dst, &size, mem, &src, 0, &blend, ULW_ALPHA);
            SelectObject(mem, old);
            DeleteObject(dib as HGDIOBJ);
        }
        DeleteDC(mem);
        ReleaseDC(std::ptr::null_mut(), screen);
        if show {
            SetWindowPos(overlay, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
        }
    }
    with(|a| a.placed = r);
}

/// Cada medio segundo: si cambió la resolución, la escala o el monitor, recoloca la mira.
fn verify_placement() {
    let Some((overlay, show, placed, crosshair, s)) =
        with(|a| (a.overlay, should_show(a), a.placed, a.settings.current().clone(), a.settings.clone()))
    else {
        return;
    };
    if !show {
        return;
    }
    let mut now = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { GetWindowRect(overlay, &mut now) };
    let canvas = image::render_for_screen(&crosshair);
    let want = target_rect(&s, canvas.half, canvas.side);
    if !rect_eq(&now, &want) || !rect_eq(&now, &placed) {
        update_overlay();
    } else {
        // Algunos juegos en ventana sin bordes se ponen por encima; se reafirma.
        unsafe { SetWindowPos(overlay, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
    }
}

// ---------- Ocultar al apuntar ----------
//
// Solo si el usuario activa la opción: se consulta si está pulsado UN botón del ratón, el que el usuario elige
// para apuntar (nada más: ni teclado, ni posición, ni el juego) para ocultar la mira. Es la misma consulta
// pública de Windows (GetAsyncKeyState) que usa cualquier programa; no se instalan ganchos de entrada, no se lee
// la memoria del juego y no se toca su proceso.

fn set_aim_hidden(hidden: bool) {
    let Some((changed, visible, overlay)) = with(|a| {
        let changed = a.aim_hidden != hidden;
        a.aim_hidden = hidden;
        (changed, a.settings.visible, a.overlay)
    }) else {
        return;
    };
    if !changed || !visible {
        return;
    }
    if hidden {
        unsafe { ShowWindow(overlay, SW_HIDE) };
    } else {
        update_overlay();
    }
}

fn aim_virtual_key(button: i32) -> i32 {
    (match button {
        1 => VK_MBUTTON,
        2 => VK_XBUTTON1,
        3 => VK_XBUTTON2,
        // GetAsyncKeyState mira los botones físicos: con los botones intercambiados (zurdos) el clic derecho de
        // los juegos es el botón físico izquierdo.
        _ => {
            if unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0 {
                VK_LBUTTON
            } else {
                VK_RBUTTON
            }
        }
    }) as i32
}

fn poll_aim_button() {
    // Con una ventana de Crosshair T1 delante, los clics son para la propia app.
    let front = unsafe { GetForegroundWindow() };
    let mut pid = 0u32;
    unsafe { GetWindowThreadProcessId(front, &mut pid) };
    let Some((mode, button, was_down, hidden, aim_window)) =
        with(|a| (a.settings.hide_on_aim, a.settings.aim_button, a.aim_down, a.aim_hidden, a.aim_window))
    else {
        return;
    };
    let down = pid != unsafe { GetCurrentProcessId() }
        && (unsafe { GetAsyncKeyState(aim_virtual_key(button)) } as u16 & 0x8000) != 0;
    let pressed = down && !was_down;
    with(|a| a.aim_down = down);
    if mode == 1 {
        set_aim_hidden(down);
    } else if pressed {
        set_aim_hidden(!hidden);
        with(|a| a.aim_window = front);
    } else if hidden && front != aim_window {
        // En modo alternar, si cambias de ventana (Alt+Tab) la mira vuelve en lugar de quedarse oculta.
        set_aim_hidden(false);
    }
}

fn sync_aim_timer() {
    let Some((overlay, mode)) = with(|a| (a.overlay, a.settings.hide_on_aim)) else { return };
    if mode != 0 {
        unsafe { SetTimer(overlay, TIMER_AIM, 10, None) };
    } else {
        unsafe { KillTimer(overlay, TIMER_AIM) };
        with(|a| a.aim_down = false);
        set_aim_hidden(false);
    }
}

// ---------- Atajos ----------

pub fn modifiers_down() -> u32 {
    let down = |vk: u16| unsafe { GetKeyState(vk as i32) } < 0;
    let mut m = 0;
    if down(VK_CONTROL) {
        m |= MOD_CONTROL;
    }
    if down(VK_MENU) {
        m |= MOD_ALT;
    }
    if down(VK_SHIFT) {
        m |= MOD_SHIFT;
    }
    if down(VK_LWIN) || down(VK_RWIN) {
        m |= MOD_WIN;
    }
    m
}

fn register_hotkeys() {
    sync_aim_timer();
    let Some((overlay, suspended, toggle, next)) =
        with(|a| (a.overlay, a.hotkeys_suspended, a.settings.toggle_key, a.settings.next_profile_key))
    else {
        return;
    };
    unsafe {
        UnregisterHotKey(overlay, HOTKEY_TOGGLE);
        UnregisterHotKey(overlay, HOTKEY_NEXT_PROFILE);
        if suspended {
            return;
        }
        if toggle.vk != 0 {
            RegisterHotKey(overlay, HOTKEY_TOGGLE, toggle.mods | MOD_NOREPEAT, toggle.vk);
        }
        if next.vk != 0 {
            RegisterHotKey(overlay, HOTKEY_NEXT_PROFILE, next.mods | MOD_NOREPEAT, next.vk);
        }
    }
}

pub fn suspend_hotkeys(suspend: bool) {
    with(|a| a.hotkeys_suspended = suspend);
    register_hotkeys();
}

// ---------- Servicios para la interfaz ----------

/// La interfaz cambió los ajustes: se redibuja la mira, se actualizan los atajos y se guarda en un momento.
pub fn changed() {
    if let Some(s) = with(|a| a.settings.clone()) {
        apply_language(&s);
    }
    update_overlay();
    register_hotkeys();
    schedule_save();
}

pub fn set_visible(visible: bool) {
    let Some((show, overlay, was)) = with(|a| {
        if visible {
            a.aim_hidden = false;
        }
        let was = a.settings.visible;
        a.settings.visible = visible;
        (should_show(a), a.overlay, was)
    }) else {
        return;
    };
    if was != visible {
        schedule_save();
    }
    if show {
        update_overlay();
    } else {
        unsafe { ShowWindow(overlay, SW_HIDE) };
    }
}

pub fn autostart() -> bool {
    let key = wide(RUN_KEY);
    let value = wide(RUN_VALUE);
    unsafe {
        let mut h: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, key.as_ptr(), 0, KEY_READ, &mut h) != 0 {
            return false;
        }
        let exists = RegQueryValueExW(
            h,
            value.as_ptr(),
            std::ptr::null(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            std::ptr::null_mut(),
        ) == 0;
        RegCloseKey(h);
        exists
    }
}

pub fn set_autostart(enabled: bool) {
    let key = wide(RUN_KEY);
    let value = wide(RUN_VALUE);
    unsafe {
        let mut h: HKEY = std::ptr::null_mut();
        if RegOpenKeyExW(HKEY_CURRENT_USER, key.as_ptr(), 0, KEY_SET_VALUE, &mut h) != 0 {
            return;
        }
        if enabled {
            let cmd = wide(&format!("\"{}\"", super::sys::exe_path().display()));
            RegSetValueExW(h, value.as_ptr(), 0, REG_SZ, cmd.as_ptr() as *const u8, (cmd.len() * 2) as u32);
        } else {
            RegDeleteValueW(h, value.as_ptr());
        }
        RegCloseKey(h);
    }
}

pub fn check_updates_now() {
    let ok = with(|a| a.settings.updates == 1).unwrap_or(false);
    if !ok || !update::supported() {
        return;
    }
    if update::start_check() {
        with(|a| {
            a.settings.updates_last_check =
                SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
        });
        schedule_save(); // guarda la hora de la comprobación
    }
}

fn maybe_check_updates() {
    let now = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0);
    let last = with(|a| a.settings.updates_last_check).unwrap_or(now);
    if now - last >= update::CHECK_EVERY_SECONDS || last > now {
        check_updates_now();
    }
}

pub fn exit() {
    unsafe { DestroyWindow(overlay()) };
}

// ---------- Bandeja del sistema ----------

fn tray_data(a: &App) -> NOTIFYICONDATAW {
    let mut n: NOTIFYICONDATAW = unsafe { std::mem::zeroed() };
    n.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
    n.hWnd = a.overlay;
    n.uID = 1;
    n
}

fn copy_into(dst: &mut [u16], text: &str) {
    let w: Vec<u16> = text.encode_utf16().take(dst.len() - 1).collect();
    dst[..w.len()].copy_from_slice(&w);
    dst[w.len()] = 0;
}

fn add_tray_icon() {
    if let Some(mut n) = with(|a| {
        let mut n = tray_data(a);
        n.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
        n.uCallbackMessage = TRAY_MSG;
        n.hIcon = a.icon_small;
        n
    }) {
        copy_into(&mut n.szTip, crate::config::APP_TITLE);
        unsafe { Shell_NotifyIconW(NIM_ADD, &n) };
    }
}

fn show_tray_menu() {
    let Some((overlay, visible)) = with(|a| (a.overlay, a.settings.visible)) else { return };
    unsafe {
        let menu = CreatePopupMenu();
        let items = [
            (
                CMD_TOGGLE,
                if visible { tr("Ocultar mira", "Hide crosshair") } else { tr("Mostrar mira", "Show crosshair") },
            ),
            (CMD_SETTINGS, tr("Configuración", "Settings")),
            (CMD_TERMS, tr("Términos y privacidad", "Terms and privacy")),
        ];
        for (id, text) in items {
            let w = wide(text);
            AppendMenuW(menu, MF_STRING, id, w.as_ptr());
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        let exit = wide(tr("Salir", "Exit"));
        AppendMenuW(menu, MF_STRING, CMD_EXIT, exit.as_ptr());
        let mut pt = POINT { x: 0, y: 0 };
        GetCursorPos(&mut pt);
        SetForegroundWindow(overlay);
        TrackPopupMenu(menu, TPM_RIGHTBUTTON, pt.x, pt.y, 0, overlay, std::ptr::null());
        PostMessageW(overlay, WM_NULL, 0, 0);
        DestroyMenu(menu);
    }
}

fn toggle_visible() {
    let visible = with(|a| a.settings.visible).unwrap_or(true);
    set_visible(!visible);
    panels::refresh();
}

unsafe extern "system" fn overlay_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    thread_local! {
        static TASKBAR_CREATED: u32 = unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) };
    }
    match msg {
        WM_HOTKEY => {
            if wp as i32 == HOTKEY_TOGGLE {
                toggle_visible();
            } else if wp as i32 == HOTKEY_NEXT_PROFILE {
                with(|a| a.settings.active = (a.settings.active + 1) % PROFILE_COUNT);
                changed();
                panels::refresh();
            }
            0
        }
        WM_TIMER => {
            match wp {
                TIMER_AIM => poll_aim_button(),
                TIMER_UPDATE => maybe_check_updates(),
                TIMER_SAVE => save_now(),
                TIMER_WATCH => {
                    verify_placement();
                    // El archivo se editó a mano: se recarga.
                    let t = config_time();
                    let reload = with(|a| !a.save_pending && t != a.saved_time).unwrap_or(false);
                    if reload {
                        let (fresh, _) = load_settings();
                        apply_language(&fresh);
                        let visible = fresh.visible;
                        with(|a| {
                            a.saved_time = t;
                            a.settings = fresh;
                        });
                        register_hotkeys();
                        set_visible(visible);
                        update_overlay();
                        panels::refresh();
                    }
                }
                _ => {}
            }
            0
        }
        WM_DISPLAYCHANGE | WM_DPICHANGED => {
            update_overlay();
            panels::refresh();
            0
        }
        TRAY_MSG => {
            match (lp & 0xFFFF) as u32 {
                WM_LBUTTONUP => panels::toggle_mini(),
                WM_LBUTTONDBLCLK => panels::show_settings(),
                WM_RBUTTONUP | WM_CONTEXTMENU => show_tray_menu(),
                _ => {}
            }
            0
        }
        SHOW_SETTINGS_MSG => {
            panels::show_settings();
            0
        }
        UPDATE_MSG => {
            if wp == 1 {
                // Aviso en la bandeja: la versión nueva ya está en su sitio y se usará en el próximo inicio.
                let enabled = with(|a| a.settings.updates == 1).unwrap_or(false);
                if let Some(mut n) = with(|a| tray_data(a)) {
                    n.uFlags = NIF_INFO;
                    n.dwInfoFlags = NIIF_INFO;
                    copy_into(&mut n.szInfoTitle, tr("Crosshair T1 actualizada", "Crosshair T1 updated"));
                    copy_into(&mut n.szInfo, &update::status(enabled));
                    Shell_NotifyIconW(NIM_MODIFY, &n);
                }
            }
            panels::refresh();
            0
        }
        WM_COMMAND => {
            match wp & 0xFFFF {
                CMD_TOGGLE => toggle_visible(),
                CMD_SETTINGS => panels::show_settings(),
                CMD_TERMS => panels::show_terms(),
                CMD_EXIT => exit(),
                _ => {}
            }
            0
        }
        WM_QUERYENDSESSION => {
            save_now();
            1
        }
        WM_DESTROY => {
            save_now();
            if let Some(n) = with(|a| tray_data(a)) {
                Shell_NotifyIconW(NIM_DELETE, &n);
            }
            UnregisterHotKey(hwnd, HOTKEY_TOGGLE);
            UnregisterHotKey(hwnd, HOTKEY_NEXT_PROFILE);
            KillTimer(hwnd, TIMER_AIM);
            KillTimer(hwnd, TIMER_UPDATE);
            PostQuitMessage(0);
            0
        }
        _ => {
            if msg == TASKBAR_CREATED.with(|m| *m) {
                // El Explorador se reinició.
                add_tray_icon();
                return 0;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
    }
}

fn load_icon(instance: HWND, size: i32) -> HICON {
    unsafe {
        let icon = LoadImageW(instance, 1 as _, IMAGE_ICON, size, size, 0) as HICON;
        if icon.is_null() {
            LoadIconW(std::ptr::null_mut(), IDI_APPLICATION)
        } else {
            icon
        }
    }
}

fn enable_dpi_awareness() {
    use windows_sys::Win32::UI::HiDpi::{SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2};
    // Coordenadas en píxeles físicos en cada monitor (el manifiesto ya lo pide; esto es por si acaso).
    unsafe {
        if SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) == 0 {
            SetProcessDPIAware();
        }
    }
}

/// Arranca la app. Devuelve el código de salida.
pub fn run() -> i32 {
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::System::Threading::CreateMutexW;

    let _ = std::env::set_current_dir(super::sys::exe_dir());
    let mutex_name = wide("Local\\CrosshairT1_SingleInstance");
    let mutex = unsafe { CreateMutexW(std::ptr::null(), 1, mutex_name.as_ptr()) };
    if unsafe { windows_sys::Win32::Foundation::GetLastError() } == 183 {
        // ERROR_ALREADY_EXISTS: ya está abierta; se muestra su ventana de configuración.
        let class = wide(OVERLAY_CLASS);
        let other = unsafe { FindWindowW(class.as_ptr(), std::ptr::null()) };
        if !other.is_null() {
            let mut pid = 0u32;
            unsafe {
                GetWindowThreadProcessId(other, &mut pid);
                AllowSetForegroundWindow(pid);
                PostMessageW(other, SHOW_SETTINGS_MSG, 0, 0);
            }
        }
        return 0;
    }

    enable_dpi_awareness();
    image::startup();
    let instance = unsafe { GetModuleHandleW(std::ptr::null()) } as HWND;
    let (settings, existed) = load_settings();
    apply_language(&settings);
    let small = load_icon(instance, unsafe { GetSystemMetrics(SM_CXSMICON) });
    let large = load_icon(instance, unsafe { GetSystemMetrics(SM_CXICON) });
    APP.with(|a| {
        *a.borrow_mut() = Some(App {
            overlay: std::ptr::null_mut(),
            settings,
            saved_time: None,
            save_pending: false,
            hotkeys_suspended: false,
            aim_hidden: false,
            aim_down: false,
            aim_window: std::ptr::null_mut(),
            placed: RECT { left: 0, top: 0, right: 0, bottom: 0 },
            icon_small: small,
            icon_large: large,
        })
    });
    panels::init(instance);

    // Sin aceptar los términos no se crea nada ni se muestra la mira.
    if !panels::consent_ensure() {
        unsafe { windows_sys::Win32::Foundation::CloseHandle(mutex) };
        return 0;
    }
    let t = config_time();
    with(|a| a.saved_time = t);

    let class = wide(OVERLAY_CLASS);
    let wc = WNDCLASSEXW {
        cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
        style: 0,
        lpfnWndProc: Some(overlay_proc),
        cbClsExtra: 0,
        cbWndExtra: 0,
        hInstance: instance,
        hIcon: large,
        hCursor: unsafe { LoadCursorW(std::ptr::null_mut(), IDC_ARROW) },
        hbrBackground: std::ptr::null_mut(),
        lpszMenuName: std::ptr::null(),
        lpszClassName: class.as_ptr(),
        hIconSm: small,
    };
    unsafe { RegisterClassExW(&wc) };
    let title = wide(crate::config::APP_TITLE);
    // Transparente, siempre encima, deja pasar los clics y no aparece en la barra de tareas ni en Alt+Tab.
    let overlay = unsafe {
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            1,
            1,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        )
    };
    if overlay.is_null() {
        return 1;
    }
    with(|a| a.overlay = overlay);
    register_hotkeys();
    add_tray_icon();
    let visible = with(|a| a.settings.visible).unwrap_or(true);
    set_visible(visible);
    unsafe { SetTimer(overlay, TIMER_WATCH, 500, None) };

    // Actualizaciones: se pregunta una sola vez y no se conecta nada hasta que el usuario dice que sí.
    update::init(overlay, UPDATE_MSG);
    if update::supported() {
        if with(|a| a.settings.updates).unwrap_or(0) == 0 {
            let text = wide(tr(
                "¿Quieres que Crosshair T1 se actualice sola?\n\nSi dices que sí, una vez al día consultará en \
                 GitHub si hay una versión nueva oficial, la descargará, comprobará su huella SHA-256 y la usará la \
                 próxima vez que abras la app. No se envía ningún dato tuyo.\n\nSi dices que no, la app nunca se \
                 conectará a internet. Puedes cambiarlo cuando quieras en Configuración > General.",
                "Do you want Crosshair T1 to update itself?\n\nIf you say yes, once a day it will check GitHub for \
                 a new official version, download it, verify its SHA-256 checksum and use it the next time you open \
                 the app. None of your data is sent.\n\nIf you say no, the app will never go online. You can change \
                 this at any time in Settings > General.",
            ));
            let answer = unsafe {
                MessageBoxW(
                    std::ptr::null_mut(),
                    text.as_ptr(),
                    title.as_ptr(),
                    MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND,
                )
            };
            with(|a| {
                a.settings.updates = if answer == IDYES { 1 } else { 2 };
                a.save_pending = true;
            });
            save_now();
        }
        unsafe { SetTimer(overlay, TIMER_UPDATE, 60 * 60 * 1000, None) };
        maybe_check_updates();
    }
    if !existed {
        // Primera vez: se crea el archivo y se abre la configuración para que se vea la app.
        with(|a| a.save_pending = true);
        save_now();
        panels::show_settings();
    }

    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    panels::shutdown();
    image::shutdown();
    unsafe { windows_sys::Win32::Foundation::CloseHandle(mutex) };
    0
}
