// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Imágenes del disco (PNG, BMP, JPG, GIF) con GDI+, que viene con Windows: la forma "imagen" de la mira y el
//! fondo propio de la ventana. Las imágenes solo se leen del disco local.

use std::cell::RefCell;
use std::path::Path;
use std::rc::Rc;
use std::time::SystemTime;

use tiny_skia::{FilterQuality, IntSize, Pixmap, PixmapPaint, Transform};
use windows_sys::Win32::Graphics::GdiPlus::{
    BitmapData, GdipBitmapLockBits, GdipBitmapUnlockBits, GdipCreateBitmapFromFile, GdipDisposeImage,
    GdipGetImageHeight, GdipGetImageWidth, GdiplusShutdown, GdiplusStartup, GdiplusStartupInput, GpBitmap, GpImage,
    ImageLockModeRead, Rect,
};

use super::sys::{resolve_app_path, wide_os};
use crate::crosshair::{render, Canvas, Crosshair, Shape};

const PIXEL_FORMAT_32BPP_PARGB: i32 = 0x000E_200B;
/// La mira no pasa de 1025 × 1025 píxeles.
const MAX_SIDE: f32 = 1025.0;

thread_local! {
    static TOKEN: RefCell<usize> = const { RefCell::new(0) };
    static CROSSHAIR: RefCell<Cached> = RefCell::new(Cached::default());
}

pub fn startup() {
    let input = GdiplusStartupInput {
        GdiplusVersion: 1,
        DebugEventCallback: 0,
        SuppressBackgroundThread: 0,
        SuppressExternalCodecs: 0,
    };
    let mut token = 0usize;
    unsafe { GdiplusStartup(&mut token, &input, std::ptr::null_mut()) };
    TOKEN.with(|t| *t.borrow_mut() = token);
}

pub fn shutdown() {
    CROSSHAIR.with(|c| *c.borrow_mut() = Cached::default());
    TOKEN.with(|t| {
        let token = std::mem::take(&mut *t.borrow_mut());
        if token != 0 {
            unsafe { GdiplusShutdown(token) };
        }
    });
}

pub fn modified(path: &Path) -> Option<SystemTime> {
    std::fs::metadata(path).and_then(|m| m.modified()).ok()
}

/// Lee una imagen del disco como BGRA premultiplicado. `None` si no existe o no es una imagen.
pub fn load(path: &Path) -> Option<Pixmap> {
    let w = wide_os(path.as_os_str());
    unsafe {
        let mut bmp: *mut GpBitmap = std::ptr::null_mut();
        if GdipCreateBitmapFromFile(w.as_ptr(), &mut bmp) != 0 || bmp.is_null() {
            return None;
        }
        let img = bmp as *mut GpImage;
        let (mut iw, mut ih) = (0u32, 0u32);
        GdipGetImageWidth(img, &mut iw);
        GdipGetImageHeight(img, &mut ih);
        let mut out = None;
        if iw > 0 && ih > 0 && iw <= 16384 && ih <= 16384 {
            let rect = Rect { X: 0, Y: 0, Width: iw as i32, Height: ih as i32 };
            let mut data: BitmapData = std::mem::zeroed();
            if GdipBitmapLockBits(bmp, &rect, ImageLockModeRead as u32, PIXEL_FORMAT_32BPP_PARGB, &mut data) == 0 {
                let mut bytes = Vec::with_capacity((iw * ih * 4) as usize);
                for y in 0..ih as isize {
                    let row = (data.Scan0 as *const u8).offset(y * data.Stride as isize);
                    bytes.extend_from_slice(std::slice::from_raw_parts(row, iw as usize * 4));
                }
                GdipBitmapUnlockBits(bmp, &mut data);
                out = IntSize::from_wh(iw, ih).and_then(|size| Pixmap::from_vec(bytes, size));
            }
        }
        GdipDisposeImage(img);
        out
    }
}

/// Última imagen de mira cargada: se vuelve a leer solo si cambia la ruta o la fecha del archivo.
#[derive(Default)]
struct Cached {
    path: String,
    time: Option<SystemTime>,
    image: Option<Rc<Pixmap>>,
    // Último resultado: la mira se vuelve a dibujar cada medio segundo y así no se reescala la imagen.
    scale: i32,
    alpha: i32,
    canvas: Option<Canvas>,
}

fn crosshair_image(raw: &str) -> Option<Rc<Pixmap>> {
    if raw.is_empty() {
        return None;
    }
    let path = resolve_app_path(raw);
    let time = modified(&path);
    CROSSHAIR.with(|c| {
        let mut c = c.borrow_mut();
        if c.path == raw && c.time == time && c.image.is_some() {
            return c.image.clone();
        }
        *c = Cached { path: raw.to_string(), time, ..Cached::default() };
        time?;
        c.image = load(&path).map(Rc::new);
        c.image.clone()
    })
}

pub fn usable(path: &str) -> bool {
    crosshair_image(path).is_some()
}

/// Dibuja la mira como en pantalla, incluida la forma "imagen" (si la imagen no se puede leer, un punto).
pub fn render_for_screen(c: &Crosshair) -> Canvas {
    let src = if c.shape == Shape::Image { crosshair_image(&c.image_path) } else { None };
    let Some(src) = src else { return render(c) };
    if let Some(hit) = CROSSHAIR.with(|k| {
        let k = k.borrow();
        (k.scale == c.image_scale && k.alpha == c.alpha).then(|| k.canvas.clone()).flatten()
    }) {
        return hit;
    }
    let scale = c.image_scale.clamp(10, 400) as f32 / 100.0;
    let (mut w, mut h) = (src.width() as f32 * scale, src.height() as f32 * scale);
    let fit = ((MAX_SIDE - 2.0) / w.max(h)).min(1.0);
    w = (w * fit).round().max(1.0);
    h = (h * fit).round().max(1.0);

    // Lado impar: el centro de la imagen cae en el centro de un píxel, como en el resto de formas.
    let half = (w.max(h) / 2.0).ceil() as i32 + 1;
    let side = half * 2 + 1;
    let center = half as f32 + 0.5;
    let mut out = Canvas { side, half, center, px: vec![0; (side * side) as usize] };
    if let Some(mut pix) = Pixmap::new(side as u32, side as u32) {
        let pp = PixmapPaint {
            quality: if scale >= 2.0 { FilterQuality::Nearest } else { FilterQuality::Bicubic },
            opacity: c.alpha.clamp(0, 255) as f32 / 255.0,
            ..PixmapPaint::default()
        };
        let (kx, ky) = (w / src.width() as f32, h / src.height() as f32);
        let t = Transform::from_row(kx, 0.0, 0.0, ky, center - w / 2.0, center - h / 2.0);
        pix.draw_pixmap(0, 0, src.as_ref().as_ref(), &pp, t, None);
        for (dst, p) in out.px.iter_mut().zip(pix.data().chunks_exact(4)) {
            *dst = u32::from_le_bytes([p[0], p[1], p[2], p[3]]);
        }
    }
    CROSSHAIR.with(|k| {
        let mut k = k.borrow_mut();
        k.scale = c.image_scale;
        k.alpha = c.alpha;
        k.canvas = Some(out.clone());
    });
    out
}
