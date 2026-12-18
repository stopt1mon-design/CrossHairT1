// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Dibujo de las ventanas: formas con antialiasing (tiny-skia) en un DIB de Windows y texto con la fuente
//! del sistema (GDI, Segoe UI Variable o Segoe UI). Todo en un búfer y se copia de una vez: sin parpadeos.
//!
//! Las medidas se dan en DIP (píxeles a 96 ppp) y se escalan con el DPI de cada monitor.
//! El DIB es BGRA: tiny-skia lo trata como RGBA, así que los colores sólidos se le pasan con R y B cambiados
//! y las imágenes (que ya son BGRA, como la mira) se copian tal cual.

use std::collections::HashMap;
use std::rc::Rc;

use tiny_skia::{
    Color, FillRule, FilterQuality, GradientStop, LineCap, LinearGradient, Mask, Paint, Path, PathBuilder, Pixmap,
    PixmapMut, PixmapPaint, Point, Rect, SpreadMode, Stroke, Transform,
};
use windows_sys::Win32::Foundation::{HWND, RECT, SIZE};
use windows_sys::Win32::Graphics::Gdi::{
    BitBlt, CreateCompatibleDC, CreateDIBSection, CreateFontW, DeleteDC, DeleteObject, DrawTextW,
    GetTextExtentPoint32W, GetTextFaceW, IntersectClipRect, RestoreDC, SaveDC, SelectObject, SetBkMode, SetTextColor,
    BITMAPINFO, BITMAPINFOHEADER, BI_RGB, CLEARTYPE_QUALITY, DEFAULT_CHARSET, DIB_RGB_COLORS, DT_CALCRECT, DT_CENTER,
    DT_END_ELLIPSIS, DT_LEFT, DT_NOPREFIX, DT_SINGLELINE, DT_VCENTER, DT_WORDBREAK, HBITMAP, HDC, HFONT, HGDIOBJ,
    OUT_DEFAULT_PRECIS, SRCCOPY, TRANSPARENT,
};

use super::sys::wide;

/// Color RGBA normal (sin premultiplicar).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Col(pub u8, pub u8, pub u8, pub u8);

impl Col {
    pub const fn rgb(r: u8, g: u8, b: u8) -> Col {
        Col(r, g, b, 255)
    }
    pub const fn with_alpha(self, a: u8) -> Col {
        Col(self.0, self.1, self.2, a)
    }
    /// Para tiny-skia sobre el DIB BGRA: R y B cambiados.
    fn skia(self) -> Color {
        Color::from_rgba8(self.2, self.1, self.0, self.3)
    }
    fn colorref(self) -> u32 {
        self.0 as u32 | (self.1 as u32) << 8 | (self.2 as u32) << 16
    }
    pub fn mix(self, other: Col, t: f32) -> Col {
        let m = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Col(m(self.0, other.0), m(self.1, other.1), m(self.2, other.2), m(self.3, other.3))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct R {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl R {
    pub const fn new(x: f32, y: f32, w: f32, h: f32) -> R {
        R { x, y, w, h }
    }
    pub fn contains(&self, px: f32, py: f32) -> bool {
        px >= self.x && py >= self.y && px < self.x + self.w && py < self.y + self.h
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn inset(&self, d: f32) -> R {
        R::new(self.x + d, self.y + d, (self.w - 2.0 * d).max(0.0), (self.h - 2.0 * d).max(0.0))
    }
    pub fn intersect(&self, o: &R) -> R {
        let x = self.x.max(o.x);
        let y = self.y.max(o.y);
        R::new(x, y, (self.right().min(o.right()) - x).max(0.0), (self.bottom().min(o.bottom()) - y).max(0.0))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Align {
    Left,
    Center,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Weight {
    Regular,
    Semibold,
    Bold,
}

impl Weight {
    fn gdi(self) -> i32 {
        match self {
            Weight::Regular => 400,
            Weight::Semibold => 600,
            Weight::Bold => 700,
        }
    }
}

pub struct Text {
    pub text: String,
    pub rect: R,
    pub size: f32,
    pub weight: Weight,
    pub color: Col,
    pub align: Align,
    pub wrap: bool,
}

enum Cmd {
    FillPath(Path, Col),
    StrokePath(Path, Col, f32),
    Gradient(R, f32, Col, Col),
    Image {
        pix: Rc<Pixmap>,
        x: f32,
        y: f32,
        scale: f32,
        smooth: bool,
        opacity: f32,
    },
    Text(Text),
    Clip(Option<R>),
    /// Sitio reservado para el fondo de una tarjeta, que se conoce al terminar su contenido.
    Slot,
}

fn round_rect_path(r: R, rad: f32) -> Option<Path> {
    let rad = rad.min(r.w / 2.0).min(r.h / 2.0).max(0.0);
    if r.w <= 0.0 || r.h <= 0.0 {
        return None;
    }
    if rad < 0.5 {
        return Some(PathBuilder::from_rect(Rect::from_xywh(r.x, r.y, r.w, r.h)?));
    }
    let k = rad * 0.447_715; // 1 - 0.5523 (curva de Bézier para un cuarto de círculo)
    let (x0, y0, x1, y1) = (r.x, r.y, r.right(), r.bottom());
    let mut pb = PathBuilder::new();
    pb.move_to(x0 + rad, y0);
    pb.line_to(x1 - rad, y0);
    pb.cubic_to(x1 - k, y0, x1, y0 + k, x1, y0 + rad);
    pb.line_to(x1, y1 - rad);
    pb.cubic_to(x1, y1 - k, x1 - k, y1, x1 - rad, y1);
    pb.line_to(x0 + rad, y1);
    pb.cubic_to(x0 + k, y1, x0, y1 - k, x0, y1 - rad);
    pb.line_to(x0, y0 + rad);
    pb.cubic_to(x0, y0 + k, x0 + k, y0, x0 + rad, y0);
    pb.close();
    pb.finish()
}

/// Lista de lo que se dibuja en un fotograma, en DIP. Se pinta al final con [`Gfx::present`].
pub struct Frame {
    cmds: Vec<Cmd>,
    pub scale: f32,
}

impl Frame {
    pub fn new(scale: f32) -> Frame {
        Frame { cmds: Vec::with_capacity(512), scale }
    }

    fn s(&self, r: R) -> R {
        let s = self.scale;
        R::new(r.x * s, r.y * s, r.w * s, r.h * s)
    }

    pub fn fill_rect(&mut self, r: R, c: Col) {
        self.fill_round(r, 0.0, c);
    }

    pub fn fill_round(&mut self, r: R, rad: f32, c: Col) {
        if let Some(p) = round_rect_path(self.s(r), rad * self.scale) {
            self.cmds.push(Cmd::FillPath(p, c));
        }
    }

    pub fn stroke_round(&mut self, r: R, rad: f32, c: Col, width: f32) {
        let w = width * self.scale;
        let mut sr = self.s(r);
        sr = R::new(sr.x + w / 2.0, sr.y + w / 2.0, sr.w - w, sr.h - w);
        if let Some(p) = round_rect_path(sr, rad * self.scale - w / 2.0) {
            self.cmds.push(Cmd::StrokePath(p, c, w));
        }
    }

    pub fn fill_circle(&mut self, cx: f32, cy: f32, rad: f32, c: Col) {
        let s = self.scale;
        if let Some(p) = PathBuilder::from_circle(cx * s, cy * s, rad * s) {
            self.cmds.push(Cmd::FillPath(p, c));
        }
    }

    pub fn stroke_circle(&mut self, cx: f32, cy: f32, rad: f32, c: Col, width: f32) {
        let s = self.scale;
        if let Some(p) = PathBuilder::from_circle(cx * s, cy * s, rad * s) {
            self.cmds.push(Cmd::StrokePath(p, c, width * s));
        }
    }

    /// Polilínea (iconos): puntos en DIP.
    pub fn polyline(&mut self, pts: &[(f32, f32)], c: Col, width: f32, closed: bool) {
        let s = self.scale;
        let mut pb = PathBuilder::new();
        for (i, &(x, y)) in pts.iter().enumerate() {
            if i == 0 {
                pb.move_to(x * s, y * s);
            } else {
                pb.line_to(x * s, y * s);
            }
        }
        if closed {
            pb.close();
        }
        if let Some(p) = pb.finish() {
            self.cmds.push(Cmd::StrokePath(p, c, width * s));
        }
    }

    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Col, width: f32) {
        self.polyline(&[(x0, y0), (x1, y1)], c, width, false);
    }

    pub fn vgradient(&mut self, r: R, rad: f32, top: Col, bottom: Col) {
        self.cmds.push(Cmd::Gradient(self.s(r), rad * self.scale, top, bottom));
    }

    /// Imagen BGRA premultiplicada. `scale`: píxeles de pantalla por píxel de imagen (no DIP).
    pub fn image_px(&mut self, pix: Rc<Pixmap>, x: f32, y: f32, scale: f32, smooth: bool) {
        self.cmds.push(Cmd::Image { pix, x: x * self.scale, y: y * self.scale, scale, smooth, opacity: 1.0 });
    }

    /// Imagen ya preparada al tamaño de la ventana en píxeles, en (0, 0).
    pub fn backdrop(&mut self, pix: Rc<Pixmap>) {
        self.cmds.push(Cmd::Image { pix, x: 0.0, y: 0.0, scale: 1.0, smooth: false, opacity: 1.0 });
    }

    pub fn text(&mut self, text: impl Into<String>, rect: R, size: f32, weight: Weight, color: Col, align: Align) {
        self.cmds.push(Cmd::Text(Text { text: text.into(), rect, size, weight, color, align, wrap: false }));
    }

    pub fn text_wrap(&mut self, text: impl Into<String>, rect: R, size: f32, color: Col) {
        self.cmds.push(Cmd::Text(Text {
            text: text.into(),
            rect,
            size,
            weight: Weight::Regular,
            color,
            align: Align::Left,
            wrap: true,
        }));
    }

    pub fn clip(&mut self, r: Option<R>) {
        self.cmds.push(Cmd::Clip(r));
    }

    pub fn slot(&mut self) -> usize {
        self.cmds.push(Cmd::Slot);
        self.cmds.len() - 1
    }

    /// Rellena un sitio reservado con una tarjeta (fondo y borde).
    pub fn fill_slot(&mut self, slot: usize, r: R, rad: f32, fill: Col, border: Col) {
        let sr = self.s(r);
        let mut cmds = Vec::new();
        if let Some(p) = round_rect_path(sr, rad * self.scale) {
            cmds.push(Cmd::FillPath(p, fill));
        }
        let w = self.scale.max(1.0).floor();
        let br = R::new(sr.x + w / 2.0, sr.y + w / 2.0, sr.w - w, sr.h - w);
        if let Some(p) = round_rect_path(br, rad * self.scale - w / 2.0) {
            cmds.push(Cmd::StrokePath(p, border, w));
        }
        // El sitio es un único comando: se cambia por el relleno y el borde va justo después.
        let mut it = cmds.into_iter();
        if let Some(first) = it.next() {
            self.cmds[slot] = first;
        }
        for (i, c) in it.enumerate() {
            self.cmds.insert(slot + 1 + i, c);
        }
    }
}

struct Dib {
    bitmap: HBITMAP,
    bits: *mut u8,
    w: i32,
    h: i32,
}

/// Recursos de dibujo de una ventana: DIB, DC en memoria y fuentes.
pub struct Gfx {
    dc: HDC,
    dib: Option<Dib>,
    fonts: HashMap<(i32, Weight), HFONT>,
    face: Vec<u16>,
}

impl Gfx {
    pub fn new() -> Gfx {
        let dc = unsafe { CreateCompatibleDC(std::ptr::null_mut()) };
        let mut g = Gfx { dc, dib: None, fonts: HashMap::new(), face: wide("Segoe UI") };
        // Windows 11 trae Segoe UI Variable, más moderna; en Windows 10 se usa Segoe UI.
        let variable = wide("Segoe UI Variable Text");
        let font = g.make_font(&variable, 14, Weight::Regular);
        let mut got = [0u16; 64];
        unsafe {
            let old = SelectObject(dc, font as HGDIOBJ);
            GetTextFaceW(dc, got.len() as i32, got.as_mut_ptr());
            SelectObject(dc, old);
            DeleteObject(font as HGDIOBJ);
        }
        if got[..variable.len() - 1] == variable[..variable.len() - 1] {
            g.face = variable;
        }
        g
    }

    fn make_font(&self, face: &[u16], px: i32, weight: Weight) -> HFONT {
        unsafe {
            CreateFontW(
                -px,
                0,
                0,
                0,
                weight.gdi(),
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

    fn font(&mut self, px: i32, weight: Weight) -> HFONT {
        if let Some(&f) = self.fonts.get(&(px, weight)) {
            return f;
        }
        let f = self.make_font(&self.face.clone(), px, weight);
        self.fonts.insert((px, weight), f);
        f
    }

    /// Ancho de un texto en DIP.
    pub fn text_width(&mut self, text: &str, size: f32, weight: Weight, scale: f32) -> f32 {
        let font = self.font((size * scale).round() as i32, weight);
        let w: Vec<u16> = text.encode_utf16().collect();
        let mut sz = SIZE { cx: 0, cy: 0 };
        unsafe {
            let old = SelectObject(self.dc, font as HGDIOBJ);
            GetTextExtentPoint32W(self.dc, w.as_ptr(), w.len() as i32, &mut sz);
            SelectObject(self.dc, old);
        }
        sz.cx as f32 / scale
    }

    /// Alto en DIP de un texto con saltos de línea automáticos en un ancho dado.
    pub fn text_height(&mut self, text: &str, width: f32, size: f32, scale: f32) -> f32 {
        let font = self.font((size * scale).round() as i32, Weight::Regular);
        let mut w: Vec<u16> = text.encode_utf16().collect();
        let mut rc = RECT { left: 0, top: 0, right: (width * scale) as i32, bottom: 0 };
        unsafe {
            let old = SelectObject(self.dc, font as HGDIOBJ);
            DrawTextW(self.dc, w.as_mut_ptr(), w.len() as i32, &mut rc, DT_CALCRECT | DT_WORDBREAK | DT_NOPREFIX);
            SelectObject(self.dc, old);
        }
        rc.bottom as f32 / scale
    }

    fn ensure_dib(&mut self, w: i32, h: i32) -> Option<&mut Dib> {
        let w = w.max(1);
        let h = h.max(1);
        if self.dib.as_ref().is_some_and(|d| d.w == w && d.h == h) {
            return self.dib.as_mut();
        }
        if let Some(old) = self.dib.take() {
            unsafe { DeleteObject(old.bitmap as HGDIOBJ) };
        }
        let mut bi: BITMAPINFO = unsafe { std::mem::zeroed() };
        bi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
        bi.bmiHeader.biWidth = w;
        bi.bmiHeader.biHeight = -h;
        bi.bmiHeader.biPlanes = 1;
        bi.bmiHeader.biBitCount = 32;
        bi.bmiHeader.biCompression = BI_RGB;
        let mut bits = std::ptr::null_mut();
        let bitmap = unsafe { CreateDIBSection(self.dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0) };
        if bitmap.is_null() || bits.is_null() {
            return None;
        }
        unsafe { SelectObject(self.dc, bitmap as HGDIOBJ) };
        self.dib = Some(Dib { bitmap, bits: bits as *mut u8, w, h });
        self.dib.as_mut()
    }

    /// Pinta el fotograma en el búfer y lo copia a la ventana (dentro de WM_PAINT).
    pub fn present(&mut self, frame: Frame, target: HDC, w: i32, h: i32, background: Col) {
        let scale = frame.scale;
        let Some(dib) = self.ensure_dib(w, h) else { return };
        let (dw, dh) = (dib.w, dib.h);
        // SAFETY: el DIB es nuestro, de dw × dh píxeles de 4 bytes, y vive hasta que se cambie de tamaño.
        let data = unsafe { std::slice::from_raw_parts_mut(dib.bits, (dw * dh * 4) as usize) };
        let Some(mut pm) = PixmapMut::from_bytes(data, dw as u32, dh as u32) else { return };
        pm.fill(background.skia());

        let mut clip: Option<Mask> = None;
        let mut clip_rect: Option<R> = None;
        let mut texts: Vec<(Text, Option<R>)> = Vec::new();
        let mut paint = Paint { anti_alias: true, ..Paint::default() };
        for cmd in frame.cmds {
            match cmd {
                Cmd::FillPath(path, c) => {
                    paint.set_color(c.skia());
                    pm.fill_path(&path, &paint, FillRule::Winding, Transform::identity(), clip.as_ref());
                }
                Cmd::StrokePath(path, c, width) => {
                    paint.set_color(c.skia());
                    let stroke = Stroke { width, line_cap: LineCap::Round, ..Stroke::default() };
                    pm.stroke_path(&path, &paint, &stroke, Transform::identity(), clip.as_ref());
                }
                Cmd::Gradient(r, rad, top, bottom) => {
                    if let (Some(path), Some(shader)) = (
                        round_rect_path(r, rad),
                        LinearGradient::new(
                            Point::from_xy(0.0, r.y),
                            Point::from_xy(0.0, r.bottom()),
                            vec![GradientStop::new(0.0, top.skia()), GradientStop::new(1.0, bottom.skia())],
                            SpreadMode::Pad,
                            Transform::identity(),
                        ),
                    ) {
                        let p = Paint { shader, anti_alias: true, ..Paint::default() };
                        pm.fill_path(&path, &p, FillRule::Winding, Transform::identity(), clip.as_ref());
                    }
                }
                Cmd::Image { pix, x, y, scale: k, smooth, opacity } => {
                    let pp = PixmapPaint {
                        opacity,
                        quality: if smooth { FilterQuality::Bicubic } else { FilterQuality::Nearest },
                        ..PixmapPaint::default()
                    };
                    let t = Transform::from_row(k, 0.0, 0.0, k, x.round(), y.round());
                    pm.draw_pixmap(0, 0, pix.as_ref().as_ref(), &pp, t, clip.as_ref());
                }
                Cmd::Text(t) => texts.push((t, clip_rect)),
                Cmd::Clip(r) => {
                    clip_rect = r;
                    clip = r.and_then(|r| {
                        let mut m = Mask::new(dw as u32, dh as u32)?;
                        let path = PathBuilder::from_rect(Rect::from_xywh(
                            r.x * scale,
                            r.y * scale,
                            r.w * scale,
                            r.h * scale,
                        )?);
                        m.fill_path(&path, FillRule::Winding, false, Transform::identity());
                        Some(m)
                    });
                }
                Cmd::Slot => {}
            }
        }

        // Texto encima de todo, con ClearType.
        unsafe { SetBkMode(self.dc, TRANSPARENT as i32) };
        for (t, clip_r) in texts {
            let px = (t.size * scale).round() as i32;
            let font = self.font(px, t.weight);
            let mut w: Vec<u16> = t.text.encode_utf16().collect();
            let mut rc = RECT {
                left: (t.rect.x * scale).round() as i32,
                top: (t.rect.y * scale).round() as i32,
                right: (t.rect.right() * scale).round() as i32,
                bottom: (t.rect.bottom() * scale).round() as i32,
            };
            let mut flags = DT_NOPREFIX
                | match t.align {
                    Align::Left => DT_LEFT,
                    Align::Center => DT_CENTER,
                };
            flags |= if t.wrap { DT_WORDBREAK } else { DT_SINGLELINE | DT_VCENTER | DT_END_ELLIPSIS };
            unsafe {
                let saved = SaveDC(self.dc);
                if let Some(c) = clip_r {
                    IntersectClipRect(
                        self.dc,
                        (c.x * scale) as i32,
                        (c.y * scale) as i32,
                        (c.right() * scale).ceil() as i32,
                        (c.bottom() * scale).ceil() as i32,
                    );
                }
                SelectObject(self.dc, font as HGDIOBJ);
                SetTextColor(self.dc, t.color.colorref());
                DrawTextW(self.dc, w.as_mut_ptr(), w.len() as i32, &mut rc, flags);
                RestoreDC(self.dc, saved);
            }
        }
        unsafe { BitBlt(target, 0, 0, dw, dh, self.dc, 0, 0, SRCCOPY) };
    }

    pub fn release(&mut self) {
        unsafe {
            for (_, f) in self.fonts.drain() {
                DeleteObject(f as HGDIOBJ);
            }
            if let Some(d) = self.dib.take() {
                DeleteObject(d.bitmap as HGDIOBJ);
            }
        }
    }
}

impl Drop for Gfx {
    fn drop(&mut self) {
        self.release();
        unsafe { DeleteDC(self.dc) };
    }
}

/// Lienzo de la mira (BGRA premultiplicado en u32) como imagen para dibujar.
pub fn canvas_pixmap(c: &crate::crosshair::Canvas) -> Option<Pixmap> {
    let bytes: Vec<u8> = c.px.iter().flat_map(|p| p.to_le_bytes()).collect();
    Pixmap::from_vec(bytes, tiny_skia::IntSize::from_wh(c.side as u32, c.side as u32)?)
}

/// Pixmap vacío del tamaño dado para dibujar en él con colores [`Col`].
pub struct Canvas2 {
    pub pix: Pixmap,
}

impl Canvas2 {
    pub fn new(w: u32, h: u32, bg: Col) -> Option<Canvas2> {
        let mut pix = Pixmap::new(w.max(1), h.max(1))?;
        pix.fill(bg.skia());
        Some(Canvas2 { pix })
    }
    pub fn stroke_oval(&mut self, r: R, c: Col, width: f32) {
        if let Some(rect) = Rect::from_xywh(r.x, r.y, r.w, r.h) {
            let mut pb = PathBuilder::new();
            pb.push_oval(rect);
            if let Some(p) = pb.finish() {
                self.stroke(&p, c, width);
            }
        }
    }
    pub fn line(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, c: Col, width: f32) {
        let mut pb = PathBuilder::new();
        pb.move_to(x0, y0);
        pb.line_to(x1, y1);
        if let Some(p) = pb.finish() {
            self.stroke(&p, c, width);
        }
    }
    fn stroke(&mut self, p: &Path, c: Col, width: f32) {
        let paint = Paint { anti_alias: true, shader: tiny_skia::Shader::SolidColor(c.skia()), ..Paint::default() };
        let stroke = Stroke { width, line_cap: LineCap::Round, ..Stroke::default() };
        self.pix.stroke_path(p, &paint, &stroke, Transform::identity(), None);
    }
    /// Copia una imagen escalada para cubrir todo el lienzo sin deformarse (se recorta lo que sobra, centrado).
    pub fn cover(&mut self, src: &Pixmap) {
        let (w, h) = (self.pix.width() as f32, self.pix.height() as f32);
        let (iw, ih) = (src.width() as f32, src.height() as f32);
        let k = (w / iw).max(h / ih);
        let t = Transform::from_row(k, 0.0, 0.0, k, (w - iw * k) / 2.0, (h - ih * k) / 2.0);
        let pp = PixmapPaint { quality: FilterQuality::Bicubic, ..PixmapPaint::default() };
        self.pix.draw_pixmap(0, 0, src.as_ref(), &pp, t, None);
    }
}

pub fn window_px(hwnd: HWND) -> (i32, i32) {
    let mut rc = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetClientRect(hwnd, &mut rc) };
    (rc.right - rc.left, rc.bottom - rc.top)
}
