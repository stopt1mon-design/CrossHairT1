// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Ventanas de la app: la de configuración, la mini ventana junto a la bandeja y la de términos.
//! Cada ventana se describe en `pages.rs`; aquí se crean, se pintan y reciben el ratón y el teclado.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use tiny_skia::Pixmap;
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, RECT, WPARAM};
use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
use windows_sys::Win32::Graphics::Gdi::{
    BeginPaint, CreateFontW, CreateSolidBrush, DeleteObject, EndPaint, GetMonitorInfoW, InvalidateRect,
    MonitorFromPoint, ScreenToClient, SetBkColor, SetTextColor, CLEARTYPE_QUALITY, DEFAULT_CHARSET, HBRUSH, HDC, HFONT,
    HGDIOBJ, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, OUT_DEFAULT_PRECIS, PAINTSTRUCT,
};
use windows_sys::Win32::UI::Controls::{
    SetWindowTheme, EM_LIMITTEXT, EM_SCROLLCARET, EM_SETMARGINS, EM_SETSEL, WM_MOUSELEAVE,
};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForWindow};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetFocus, ReleaseCapture, SetCapture, SetFocus, TrackMouseEvent, TME_LEAVE, TRACKMOUSEEVENT,
};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::gfx::{window_px, Col, Gfx};
use super::sys::{copy_text, paste_text, pick_image, wide};
use super::ui::{theme, Action, Ev, Ui, UiState};
use super::{app, pages};
use crate::config::{parse_color_hex, TERMS_VERSION};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Main = 0,
    Mini = 1,
    Consent = 2,
}

const CLASSES: [&str; 3] = ["CrosshairT1Settings", "CrosshairT1Mini", "CrosshairT1Terms"];
pub const MAIN_SIZE: (f32, f32) = (960.0, 640.0);
pub const MINI_WIDTH: f32 = 320.0;
pub const CONSENT_SIZE: (f32, f32) = (720.0, 660.0);

/// Datos de cada ventana que no son ajustes de la mira.
#[derive(Default)]
pub struct PanelData {
    pub page: usize,
    pub zoom: usize,
    pub preview_bg: usize,
    pub scroll: [f32; 8],
    pub content_h: f32,
    pub code: String,
    pub status: String,
    pub status_ok: bool,
    pub quick_status: String,
    pub height: f32,
    pub backdrop: Option<(BackdropKey, Option<Rc<Pixmap>>)>,
    pub backdrop_failed: bool,
    // Ventana de términos.
    pub ask_to_accept: bool,
    pub accepted: bool,
    pub checked: bool,
    pub english: bool,
    pub privacy_tab: bool,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct BackdropKey {
    pub mode: i32,
    pub w: i32,
    pub h: i32,
    pub path: String,
    pub time: Option<std::time::SystemTime>,
}

struct EditBox {
    key: &'static str,
    hwnd: HWND,
    last: String,
}

pub struct Panel {
    pub hwnd: HWND,
    pub scale: f32,
    gfx: Gfx,
    ui: UiState,
    pub data: PanelData,
    edits: Vec<EditBox>,
    edit_font: HFONT,
    doc_font: HFONT,
    tracking: bool,
}

thread_local! {
    static PANELS: [RefCell<Option<Panel>>; 3] = const { [RefCell::new(None), RefCell::new(None), RefCell::new(None)] };
    static INSTANCE: Cell<HWND> = const { Cell::new(std::ptr::null_mut()) };
    static FIELD_BRUSH: Cell<HBRUSH> = const { Cell::new(std::ptr::null_mut()) };
    static DOC_BRUSH: Cell<HBRUSH> = const { Cell::new(std::ptr::null_mut()) };
    /// Se están cambiando los textos de los cuadros desde el código (no es el usuario escribiendo).
    static UPDATING_EDITS: Cell<bool> = const { Cell::new(false) };
    static MINI_HIDDEN_AT: Cell<u32> = const { Cell::new(0) };
}

fn with_panel<T>(kind: Kind, f: impl FnOnce(&mut Panel) -> T) -> Option<T> {
    PANELS.with(|p| p[kind as usize].try_borrow_mut().ok().and_then(|mut p| p.as_mut().map(f)))
}

fn kind_of(hwnd: HWND) -> Option<Kind> {
    [Kind::Main, Kind::Mini, Kind::Consent].into_iter().find(|&k| with_panel(k, |p| p.hwnd == hwnd).unwrap_or(false))
}

fn colorref(c: Col) -> u32 {
    c.0 as u32 | (c.1 as u32) << 8 | (c.2 as u32) << 16
}

pub fn init(instance: HWND) {
    INSTANCE.with(|i| i.set(instance));
    FIELD_BRUSH.with(|b| b.set(unsafe { CreateSolidBrush(colorref(theme::FIELD)) }));
    DOC_BRUSH.with(|b| b.set(unsafe { CreateSolidBrush(colorref(theme::CARD)) }));
    let (small, large) = app::icons();
    for (i, name) in CLASSES.iter().enumerate() {
        let class = wide(name);
        let wc = WNDCLASSEXW {
            cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
            style: CS_DBLCLKS | if i == Kind::Mini as usize { CS_DROPSHADOW } else { 0 },
            lpfnWndProc: Some(panel_proc),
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
    }
}

pub fn shutdown() {
    for k in [Kind::Main, Kind::Mini, Kind::Consent] {
        let hwnd = with_panel(k, |p| p.hwnd);
        if let Some(h) = hwnd {
            unsafe { DestroyWindow(h) };
        }
        PANELS.with(|p| {
            if let Ok(mut p) = p[k as usize].try_borrow_mut() {
                if let Some(panel) = p.take() {
                    unsafe {
                        DeleteObject(panel.edit_font as HGDIOBJ);
                        DeleteObject(panel.doc_font as HGDIOBJ);
                    }
                }
            }
        });
    }
}

fn dpi_scale(hwnd: HWND) -> f32 {
    let dpi = unsafe { GetDpiForWindow(hwnd) };
    if dpi == 0 {
        1.0
    } else {
        dpi as f32 / 96.0
    }
}

fn style_window(hwnd: HWND, rounded: bool) {
    unsafe {
        let dark: i32 = 1;
        DwmSetWindowAttribute(hwnd, 20, &dark as *const i32 as *const _, 4); // DWMWA_USE_IMMERSIVE_DARK_MODE
        let caption = colorref(theme::SIDEBAR);
        DwmSetWindowAttribute(hwnd, 35, &caption as *const u32 as *const _, 4); // DWMWA_CAPTION_COLOR
        if rounded {
            let corner: i32 = 2; // DWMWCP_ROUND
            DwmSetWindowAttribute(hwnd, 33, &corner as *const i32 as *const _, 4);
        }
    }
}

fn make_font(px: i32) -> HFONT {
    let face = wide("Segoe UI");
    unsafe {
        CreateFontW(
            -px,
            0,
            0,
            0,
            400,
            0,
            0,
            0,
            DEFAULT_CHARSET as u32,
            OUT_DEFAULT_PRECIS as u32,
            0,
            CLEARTYPE_QUALITY as u32,
            0,
            face.as_ptr(),
        )
    }
}

fn create_panel(kind: Kind, style: u32, ex_style: u32) -> HWND {
    let class = wide(CLASSES[kind as usize]);
    let title = wide(crate::config::APP_TITLE);
    let instance = INSTANCE.with(|i| i.get());
    let hwnd = unsafe {
        CreateWindowExW(
            ex_style,
            class.as_ptr(),
            title.as_ptr(),
            style,
            0,
            0,
            100,
            100,
            std::ptr::null_mut(),
            std::ptr::null_mut(),
            instance,
            std::ptr::null(),
        )
    };
    if hwnd.is_null() {
        return hwnd;
    }
    let (small, large) = app::icons();
    unsafe {
        SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, small as isize);
        SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, large as isize);
    }
    style_window(hwnd, kind == Kind::Mini);
    let panel = Panel {
        hwnd,
        scale: dpi_scale(hwnd),
        gfx: Gfx::new(),
        ui: UiState { mouse: (-1.0, -1.0), hot_part: -1, ..UiState::default() },
        data: PanelData::default(),
        edits: Vec::new(),
        edit_font: std::ptr::null_mut(),
        doc_font: std::ptr::null_mut(),
        tracking: false,
    };
    PANELS.with(|p| *p[kind as usize].borrow_mut() = Some(panel));
    hwnd
}

fn is_visible(kind: Kind) -> bool {
    with_panel(kind, |p| unsafe { IsWindowVisible(p.hwnd) } != 0).unwrap_or(false)
}

/// Repinta las ventanas abiertas (los ajustes cambiaron desde fuera de ellas).
pub fn refresh() {
    for k in [Kind::Main, Kind::Mini] {
        if let Some(h) = with_panel(k, |p| p.hwnd) {
            unsafe { InvalidateRect(h, std::ptr::null(), 0) };
        }
    }
}

fn invalidate(kind: Kind) {
    if let Some(h) = with_panel(kind, |p| p.hwnd) {
        unsafe { InvalidateRect(h, std::ptr::null(), 0) };
    }
}

// ---------- Un fotograma ----------

struct PassResult {
    actions: Vec<Action>,
    changed: Option<bool>,
    repaint: bool,
    hot_changed: bool,
    edits: Vec<super::ui::EditReq>,
}

/// Construye la ventana con un evento. Con `Ev::Paint` y un `hdc`, además la pinta.
fn pass(kind: Kind, ev: Ev, hdc: Option<HDC>) -> Option<PassResult> {
    with_panel(kind, |panel| {
        app::with(|a| {
            let (w, h) = window_px(panel.hwnd);
            let scale = panel.scale;
            let mut ui = Ui::new(&mut panel.gfx, &mut panel.ui, &mut a.settings, scale, ev);
            match kind {
                Kind::Main => pages::build_main(&mut ui, &mut panel.data, w, h),
                Kind::Mini => pages::build_mini(&mut ui, &mut panel.data),
                Kind::Consent => pages::build_consent(&mut ui, &mut panel.data),
            }
            let hovered = ui.hovered;
            let part = ui.hovered_part;
            let res = PassResult {
                actions: std::mem::take(&mut ui.actions),
                changed: ui.changed,
                repaint: ui.repaint,
                hot_changed: false,
                edits: std::mem::take(&mut ui.edits),
            };
            let frame = std::mem::replace(&mut ui.f, super::gfx::Frame::new(scale));
            drop(ui);
            let mut res = res;
            if ev == Ev::Up {
                panel.ui.active = None;
            }
            if hovered != panel.ui.hot || part != panel.ui.hot_part {
                panel.ui.hot = hovered;
                panel.ui.hot_part = part;
                res.hot_changed = true;
            }
            if let Some(dc) = hdc {
                let bg = if kind == Kind::Mini { theme::SIDEBAR } else { theme::BG };
                panel.gfx.present(frame, dc, w, h, bg);
            }
            res
        })
    })
    .flatten()
}

/// Evento de ratón o teclado: se construye la ventana, se aplican los cambios y se hacen las acciones.
fn dispatch(kind: Kind, ev: Ev) {
    let Some(res) = pass(kind, ev, None) else { return };
    if res.changed.is_some() {
        app::changed();
        refresh();
    }
    if res.repaint || res.hot_changed {
        invalidate(kind);
    }
    for a in res.actions {
        perform(kind, a);
    }
}

fn perform(kind: Kind, action: Action) {
    let hwnd = with_panel(kind, |p| p.hwnd).unwrap_or(std::ptr::null_mut());
    match action {
        Action::OpenSettings => show_settings(),
        Action::Exit => app::exit(),
        Action::ChooseCrosshairImage => {
            let file = pick_image(hwnd);
            if !file.is_empty() {
                app::with(|a| {
                    let c = a.settings.current_mut();
                    c.image_path = file;
                    c.shape = crate::crosshair::Shape::Image;
                });
                app::changed();
                refresh();
            }
        }
        Action::ChooseBackgroundImage => {
            let file = pick_image(hwnd);
            if !file.is_empty() {
                app::with(|a| a.settings.background_path = file);
                app::changed();
                refresh();
            }
        }
        Action::CopyText(t) => copy_text(hwnd, &t),
        Action::PasteCode => {
            let text = paste_text(hwnd);
            with_panel(kind, |p| p.data.code = text);
            dispatch(kind, Ev::Key(pages::IMPORT_KEY));
        }
        Action::SetVisible(v) => {
            app::set_visible(v);
            refresh();
        }
        Action::SetAutostart(v) => {
            app::set_autostart(v);
            refresh();
        }
        Action::OpenStartupSettings => open_url("ms-settings:startupapps"),
        Action::ShowTerms => show_terms(),
        Action::CheckUpdates => {
            app::check_updates_now();
            refresh();
        }
        Action::SuspendHotkeys(s) => app::suspend_hotkeys(s),
        Action::ConsentAccept | Action::ConsentDecline | Action::Close => {
            with_panel(kind, |p| {
                p.data.accepted = action == Action::ConsentAccept;
                p.data.done = true;
            });
            hide(kind);
        }
    }
}

fn open_url(url: &str) {
    let op = wide("open");
    let target = wide(url);
    unsafe { ShellExecuteW(std::ptr::null_mut(), op.as_ptr(), target.as_ptr(), std::ptr::null(), std::ptr::null(), 1) };
}

fn hide(kind: Kind) {
    if let Some(h) = with_panel(kind, |p| {
        if p.ui.capture.take().is_some() {
            app::suspend_hotkeys(false);
        }
        p.hwnd
    }) {
        unsafe { ShowWindow(h, SW_HIDE) };
        if kind == Kind::Mini {
            MINI_HIDDEN_AT.with(|t| t.set(unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount() }));
        }
    }
}

// ---------- Cuadros de texto nativos ----------

const EDIT_BASE_ID: usize = 1000;

fn sync_edits(kind: Kind, reqs: Vec<super::ui::EditReq>) {
    let Some((hwnd, scale)) = with_panel(kind, |p| (p.hwnd, p.scale)) else { return };
    let instance = INSTANCE.with(|i| i.get());
    UPDATING_EDITS.with(|u| u.set(true));
    // Quita los que ya no están en la pantalla.
    let stale: Vec<HWND> = with_panel(kind, |p| {
        let (keep, gone): (Vec<EditBox>, Vec<EditBox>) =
            p.edits.drain(..).partition(|e| reqs.iter().any(|r| r.key == e.key));
        p.edits = keep;
        gone.into_iter().map(|e| e.hwnd).collect()
    })
    .unwrap_or_default();
    for h in stale {
        unsafe { DestroyWindow(h) };
    }
    for (i, req) in reqs.iter().enumerate() {
        let doc = req.key == "doc";
        let existing =
            with_panel(kind, |p| p.edits.iter().find(|e| e.key == req.key).map(|e| (e.hwnd, e.last.clone()))).flatten();
        let (edit, last) = match existing {
            Some(e) => e,
            None => {
                let class = wide("EDIT");
                let style = WS_CHILD
                    | WS_VISIBLE
                    | if doc {
                        (ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL) as u32 | WS_VSCROLL | WS_TABSTOP
                    } else {
                        ES_AUTOHSCROLL as u32 | WS_TABSTOP
                    };
                let h = unsafe {
                    CreateWindowExW(
                        0,
                        class.as_ptr(),
                        std::ptr::null(),
                        style,
                        0,
                        0,
                        10,
                        10,
                        hwnd,
                        (EDIT_BASE_ID + i) as _,
                        instance,
                        std::ptr::null(),
                    )
                };
                let font = with_panel(kind, |p| {
                    if p.edit_font.is_null() {
                        p.edit_font = make_font((13.0 * p.scale).round() as i32);
                        p.doc_font = make_font((13.5 * p.scale).round() as i32);
                    }
                    if doc {
                        p.doc_font
                    } else {
                        p.edit_font
                    }
                })
                .unwrap_or(std::ptr::null_mut());
                unsafe {
                    // Barras de desplazamiento oscuras, como el resto de la ventana (Windows 10 1809 o posterior).
                    let theme = wide("DarkMode_Explorer");
                    SetWindowTheme(h, theme.as_ptr(), std::ptr::null());
                    SendMessageW(h, WM_SETFONT, font as usize, 0);
                    SendMessageW(h, EM_LIMITTEXT, req.max, 0);
                    if doc {
                        let m = (6.0 * scale) as isize;
                        SendMessageW(h, EM_SETMARGINS, 3, m | (m << 16));
                    }
                }
                with_panel(kind, |p| p.edits.push(EditBox { key: req.key, hwnd: h, last: String::new() }));
                (h, String::new())
            }
        };
        let r = req.rect;
        unsafe {
            MoveWindow(
                edit,
                (r.x * scale).round() as i32,
                (r.y * scale).round() as i32,
                (r.w * scale).round() as i32,
                (r.h * scale).round() as i32,
                1,
            );
        }
        let focused = unsafe { GetFocus() } == edit;
        if (!focused || doc) && req.text != last {
            let w = wide(&req.text);
            unsafe {
                SetWindowTextW(edit, w.as_ptr());
                if doc {
                    SendMessageW(edit, EM_SETSEL, 0, 0);
                    SendMessageW(edit, EM_SCROLLCARET, 0, 0);
                }
            }
            with_panel(kind, |p| {
                if let Some(e) = p.edits.iter_mut().find(|e| e.key == req.key) {
                    e.last = req.text.clone();
                }
            });
        }
    }
    UPDATING_EDITS.with(|u| u.set(false));
}

fn on_edit_changed(kind: Kind, ctrl: HWND) {
    if UPDATING_EDITS.with(|u| u.get()) {
        return;
    }
    let Some(key) = with_panel(kind, |p| p.edits.iter().find(|e| e.hwnd == ctrl).map(|e| e.key)).flatten() else {
        return;
    };
    let mut buf = [0u16; 128];
    let n = unsafe { GetWindowTextW(ctrl, buf.as_mut_ptr(), buf.len() as i32) };
    let text = String::from_utf16_lossy(&buf[..n.max(0) as usize]);
    with_panel(kind, |p| {
        if let Some(e) = p.edits.iter_mut().find(|e| e.hwnd == ctrl) {
            e.last = text.clone();
        }
    });
    match key {
        "code" => {
            with_panel(kind, |p| p.data.code = text);
        }
        "color" | "outline" => {
            if let Some(c) = parse_color_hex(&text) {
                app::with(|a| {
                    let cur = a.settings.current_mut();
                    if key == "color" {
                        cur.color = c;
                    } else {
                        cur.outline_color = c;
                    }
                });
                app::changed();
                refresh();
            }
        }
        _ => {}
    }
}

// ---------- Procedimiento de las ventanas ----------

unsafe extern "system" fn panel_proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    let Some(kind) = kind_of(hwnd) else { return DefWindowProcW(hwnd, msg, wp, lp) };
    let mouse = |lp: LPARAM| -> (f32, f32) {
        let (x, y) = super::sys::point_from_lparam(lp);
        let s = with_panel(kind, |p| p.scale).unwrap_or(1.0);
        (x as f32 / s, y as f32 / s)
    };
    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let res = pass(kind, Ev::Paint, Some(hdc));
            EndPaint(hwnd, &ps);
            if let Some(res) = res {
                sync_edits(kind, res.edits);
            }
            0
        }
        WM_ERASEBKGND => 1,
        WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
            let m = mouse(lp);
            with_panel(kind, |p| p.ui.mouse = m);
            SetFocus(hwnd);
            SetCapture(hwnd);
            dispatch(kind, Ev::Down);
            0
        }
        WM_LBUTTONUP => {
            let m = mouse(lp);
            with_panel(kind, |p| p.ui.mouse = m);
            ReleaseCapture();
            dispatch(kind, Ev::Up);
            0
        }
        WM_MOUSEMOVE => {
            let m = mouse(lp);
            let track = with_panel(kind, |p| {
                p.ui.mouse = m;
                !std::mem::replace(&mut p.tracking, true)
            })
            .unwrap_or(false);
            if track {
                let mut tme = TRACKMOUSEEVENT {
                    cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                    dwFlags: TME_LEAVE,
                    hwndTrack: hwnd,
                    dwHoverTime: 0,
                };
                TrackMouseEvent(&mut tme);
            }
            dispatch(kind, Ev::Move);
            0
        }
        WM_MOUSELEAVE => {
            let was = with_panel(kind, |p| {
                p.tracking = false;
                if p.ui.active.is_none() {
                    p.ui.mouse = (-1.0, -1.0);
                }
                p.ui.hot.take().is_some()
            })
            .unwrap_or(false);
            if was {
                invalidate(kind);
            }
            0
        }
        WM_MOUSEWHEEL => {
            let mut pt = POINT { x: (lp & 0xFFFF) as i16 as i32, y: ((lp >> 16) & 0xFFFF) as i16 as i32 };
            ScreenToClient(hwnd, &mut pt);
            let s = with_panel(kind, |p| p.scale).unwrap_or(1.0);
            with_panel(kind, |p| p.ui.mouse = (pt.x as f32 / s, pt.y as f32 / s));
            let delta = ((wp >> 16) & 0xFFFF) as u16 as i16 as f32 / 120.0;
            dispatch(kind, Ev::Wheel(delta));
            0
        }
        WM_SETCURSOR => {
            if (lp & 0xFFFF) as u32 == HTCLIENT && with_panel(kind, |p| p.ui.hot.is_some()).unwrap_or(false) {
                SetCursor(LoadCursorW(std::ptr::null_mut(), IDC_HAND));
                return 1;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_KEYDOWN | WM_SYSKEYDOWN => {
            let capturing = with_panel(kind, |p| p.ui.capture.is_some()).unwrap_or(false);
            let vk = wp as u32;
            if !capturing && vk == 0x1B {
                // Esc
                match kind {
                    Kind::Mini => hide(kind),
                    Kind::Consent => {}
                    Kind::Main => {}
                }
                return 0;
            }
            dispatch(kind, Ev::Key(vk));
            if capturing || msg == WM_KEYDOWN {
                return 0;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_SYSCHAR | WM_SYSKEYUP => {
            if with_panel(kind, |p| p.ui.capture.is_some()).unwrap_or(false) {
                return 0;
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_KILLFOCUS => {
            if with_panel(kind, |p| p.ui.capture.take().is_some()).unwrap_or(false) {
                app::suspend_hotkeys(false);
                invalidate(kind);
            }
            0
        }
        WM_COMMAND => {
            let code = super::sys::hiword(wp);
            if code == EN_CHANGE {
                on_edit_changed(kind, lp as HWND);
            }
            0
        }
        WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
            let dc = wp as HDC;
            let doc =
                with_panel(kind, |p| p.edits.iter().any(|e| e.key == "doc" && e.hwnd == lp as HWND)).unwrap_or(false);
            SetTextColor(dc, colorref(theme::TEXT));
            SetBkColor(dc, colorref(if doc { theme::CARD } else { theme::FIELD }));
            (if doc { DOC_BRUSH.with(|b| b.get()) } else { FIELD_BRUSH.with(|b| b.get()) }) as LRESULT
        }
        WM_ACTIVATE => {
            if kind == Kind::Mini && (wp & 0xFFFF) as u32 == WA_INACTIVE {
                hide(kind);
            }
            DefWindowProcW(hwnd, msg, wp, lp)
        }
        WM_DPICHANGED => {
            let s = super::sys::hiword(wp) as f32 / 96.0;
            let fonts = with_panel(kind, |p| {
                p.scale = s;
                let f = (p.edit_font, p.doc_font);
                p.edit_font = std::ptr::null_mut();
                p.doc_font = std::ptr::null_mut();
                p.gfx.release();
                f
            });
            // Los cuadros de texto se vuelven a crear con la letra del tamaño nuevo.
            sync_edits(kind, Vec::new());
            if let Some((a, b)) = fonts {
                DeleteObject(a as HGDIOBJ);
                DeleteObject(b as HGDIOBJ);
            }
            if kind != Kind::Mini {
                let r = &*(lp as *const RECT);
                SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOZORDER | SWP_NOACTIVATE,
                );
            }
            invalidate(kind);
            0
        }
        WM_CLOSE => {
            if kind == Kind::Consent {
                perform(kind, Action::ConsentDecline);
            } else {
                hide(kind);
            }
            0
        }
        _ => DefWindowProcW(hwnd, msg, wp, lp),
    }
}

// ---------- Abrir las ventanas ----------

fn work_area_at_cursor(primary: bool) -> RECT {
    let mut pt = POINT { x: 0, y: 0 };
    let mut mi: MONITORINFO = unsafe { std::mem::zeroed() };
    mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    unsafe {
        GetCursorPos(&mut pt);
        let mon = MonitorFromPoint(pt, if primary { MONITOR_DEFAULTTOPRIMARY } else { MONITOR_DEFAULTTONEAREST });
        GetMonitorInfoW(mon, &mut mi);
    }
    mi.rcWork
}

/// Coloca y dimensiona una ventana con borde de Windows para que su interior mida `size` DIP.
fn place_framed(hwnd: HWND, size: (f32, f32), style: u32, left: bool) {
    let work = work_area_at_cursor(true);
    unsafe {
        // Primero se mueve al monitor para conocer su escala.
        SetWindowPos(
            hwnd,
            std::ptr::null_mut(),
            work.left + 10,
            work.top + 10,
            100,
            100,
            SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
    let dpi = unsafe { GetDpiForWindow(hwnd) }.max(96);
    let s = dpi as f32 / 96.0;
    with_panel(kind_of(hwnd).unwrap_or(Kind::Main), |p| p.scale = s);
    let mut r = RECT { left: 0, top: 0, right: (size.0 * s).round() as i32, bottom: (size.1 * s).round() as i32 };
    unsafe { AdjustWindowRectExForDpi(&mut r, style, 0, 0, dpi) };
    let (ww, wh) = (r.right - r.left, (r.bottom - r.top).min(work.bottom - work.top));
    // A la izquierda, para que la mira del centro de la pantalla siga a la vista.
    let x = if left { work.left + (24.0 * s) as i32 } else { work.left + (work.right - work.left - ww) / 2 };
    let y = work.top + ((work.bottom - work.top - wh) / 2).max(0);
    unsafe { SetWindowPos(hwnd, std::ptr::null_mut(), x, y, ww, wh, SWP_NOZORDER | SWP_NOACTIVATE) };
}

const MAIN_STYLE: u32 = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;

pub fn show_settings() {
    hide(Kind::Mini);
    let existing = with_panel(Kind::Main, |p| p.hwnd);
    let hwnd = match existing {
        Some(h) => h,
        None => {
            let h = create_panel(Kind::Main, MAIN_STYLE, 0);
            if h.is_null() {
                return;
            }
            place_framed(h, MAIN_SIZE, MAIN_STYLE, true);
            h
        }
    };
    unsafe {
        ShowWindow(hwnd, if IsIconic(hwnd) != 0 { SW_RESTORE } else { SW_SHOW });
        SetForegroundWindow(hwnd);
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

pub fn toggle_mini() {
    if with_panel(Kind::Mini, |_| ()).is_none() {
        create_panel(Kind::Mini, WS_POPUP | WS_CLIPCHILDREN, WS_EX_TOOLWINDOW | WS_EX_TOPMOST);
    }
    if is_visible(Kind::Mini) {
        hide(Kind::Mini);
        return;
    }
    // Si el clic en la bandeja acaba de cerrarla (al perder el foco), no se vuelve a abrir.
    let now = unsafe { windows_sys::Win32::System::SystemInformation::GetTickCount() };
    if now.wrapping_sub(MINI_HIDDEN_AT.with(|t| t.get())) < 300 {
        return;
    }
    let Some(hwnd) = with_panel(Kind::Mini, |p| p.hwnd) else { return };
    let work = work_area_at_cursor(false);
    unsafe { SetWindowPos(hwnd, HWND_TOPMOST, work.right - 2, work.bottom - 2, 1, 1, SWP_NOACTIVATE) };
    let s = dpi_scale(hwnd);
    let height = with_panel(Kind::Mini, |p| {
        p.scale = s;
        p.data.height
    })
    .unwrap_or(0.0);
    let height = if height > 0.0 { height } else { pages::MINI_HEIGHT };
    let w = (MINI_WIDTH * s).round() as i32;
    let h = (height * s).round() as i32;
    let margin = (12.0 * s) as i32;
    unsafe {
        SetWindowPos(hwnd, HWND_TOPMOST, work.right - w - margin, work.bottom - h - margin, w, h, SWP_NOACTIVATE);
        ShowWindow(hwnd, SW_SHOW);
        SetForegroundWindow(hwnd);
        InvalidateRect(hwnd, std::ptr::null(), 0);
    }
}

fn open_consent(ask: bool) -> HWND {
    if let Some(h) = with_panel(Kind::Consent, |p| p.hwnd) {
        with_panel(Kind::Consent, |p| {
            p.data.ask_to_accept = ask;
            p.data.done = false;
            p.data.checked = false;
        });
        unsafe {
            ShowWindow(h, SW_SHOW);
            SetForegroundWindow(h);
            InvalidateRect(h, std::ptr::null(), 0);
        }
        return h;
    }
    let h = create_panel(Kind::Consent, MAIN_STYLE, 0);
    if h.is_null() {
        return h;
    }
    with_panel(Kind::Consent, |p| {
        p.data.ask_to_accept = ask;
        p.data.english = crate::i18n::is_english();
    });
    place_framed(h, CONSENT_SIZE, MAIN_STYLE, false);
    unsafe {
        ShowWindow(h, SW_SHOW);
        SetForegroundWindow(h);
    }
    h
}

/// Pide aceptar los términos si no están aceptados. false si el usuario los rechaza.
pub fn consent_ensure() -> bool {
    let accepted = app::with(|a| a.settings.terms_accepted).unwrap_or(0);
    if accepted >= TERMS_VERSION {
        return true;
    }
    let h = open_consent(true);
    if h.is_null() {
        return false;
    }
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while !with_panel(Kind::Consent, |p| p.data.done).unwrap_or(true) {
        if unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } <= 0 {
            break;
        }
        unsafe {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    let ok = with_panel(Kind::Consent, |p| p.data.accepted).unwrap_or(false);
    if ok {
        let s = app::with(|a| {
            a.settings.terms_accepted = TERMS_VERSION;
            a.settings.clone()
        });
        if let Some(s) = s {
            app::write_settings(&s);
        }
    }
    ok
}

/// Solo para leerlos (menú de la bandeja y General).
pub fn show_terms() {
    open_consent(false);
}
