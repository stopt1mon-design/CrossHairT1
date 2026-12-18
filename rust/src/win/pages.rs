// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Lo que se ve en cada ventana: barra lateral, páginas con tarjetas, vista previa, mini ventana y términos.

use std::cell::RefCell;
use std::rc::Rc;

use tiny_skia::Pixmap;

use super::app;
use super::gfx::{canvas_pixmap, Align, Canvas2, Col, Weight, R};
use super::image;
use super::panels::{BackdropKey, PanelData, CONSENT_SIZE, MAIN_SIZE, MINI_WIDTH};
use super::sys::{file_name, is_packaged, resolve_app_path};
use super::ui::{draw_icon, draw_logo, theme::*, Action, Ev, Icon, Ui};
use super::update;
use crate::config::{color_hex, hotkey_text, presets, Settings, APP_TITLE, PROFILE_COUNT};
use crate::crosshair::{decode_cs2, decode_t1, encode_cs2, encode_t1, from_cs2, to_cs2, Rgb, Shape};
use crate::i18n::tr;
use crate::legal;
use crate::update_core::VERSION;

/// Tecla falsa con la que "Pegar e importar" pide importar el código recién pegado.
pub const IMPORT_KEY: u32 = 0xFFFF_0001;
pub const MINI_HEIGHT: f32 = 478.0;

const SIDEBAR_W: f32 = 224.0;
const COL_X: f32 = 252.0;
const COL_W: f32 = 392.0;
const PREVIEW_X: f32 = 672.0;
const PREVIEW_W: f32 = 264.0;
const TOP: f32 = 96.0;

const MAIN_SWATCHES: [Rgb; 10] = [
    Rgb::new(250, 50, 50),
    Rgb::new(50, 250, 50),
    Rgb::new(250, 250, 50),
    Rgb::new(50, 50, 250),
    Rgb::new(50, 250, 250),
    Rgb::new(255, 255, 255),
    Rgb::new(255, 0, 255),
    Rgb::new(255, 140, 0),
    Rgb::new(255, 105, 180),
    Rgb::new(180, 255, 0),
];
const OUTLINE_SWATCHES: [Rgb; 6] = [
    Rgb::new(0, 0, 0),
    Rgb::new(255, 255, 255),
    Rgb::new(40, 40, 40),
    Rgb::new(128, 128, 128),
    Rgb::new(90, 0, 0),
    Rgb::new(0, 60, 0),
];

thread_local! {
    /// Las miras de la galería no cambian: se dibujan una vez.
    static PRESET_ART: RefCell<Vec<(Rc<Pixmap>, f32, i32)>> = const { RefCell::new(Vec::new()) };
}

struct Page {
    icon: Icon,
    name: (&'static str, &'static str),
    about: (&'static str, &'static str),
}

const PAGES: [Page; 7] = [
    Page {
        icon: Icon::Gallery,
        name: ("Galería", "Gallery"),
        about: (
            "Elige una mira para el perfil activo y retócala después.",
            "Pick a crosshair for the active profile, then fine-tune it.",
        ),
    },
    Page {
        icon: Icon::Shape,
        name: ("Forma", "Shape"),
        about: (
            "Tamaño, grosor, separación y estilo, píxel a píxel.",
            "Size, thickness, gap and style, pixel by pixel.",
        ),
    },
    Page {
        icon: Icon::Color,
        name: ("Color", "Color"),
        about: ("Color, opacidad, brillo y contorno de la mira.", "Crosshair color, opacity, glow and outline."),
    },
    Page {
        icon: Icon::Position,
        name: ("Posición", "Position"),
        about: ("Pantalla y centro exacto de la mira.", "Screen and exact center of the crosshair."),
    },
    Page {
        icon: Icon::Theme,
        name: ("Apariencia", "Appearance"),
        about: (
            "Idioma y fondo de esta ventana. Nunca cambia la mira del juego.",
            "Language and background of this window. Never changes the in-game crosshair.",
        ),
    },
    Page {
        icon: Icon::General,
        name: ("General", "General"),
        about: (
            "Atajos, ocultar al apuntar, inicio y actualizaciones.",
            "Hotkeys, hide when aiming, startup and updates.",
        ),
    },
    Page {
        icon: Icon::Codes,
        name: ("Códigos", "Codes"),
        about: (
            "Importa y comparte miras de Crosshair T1 y de CS2.",
            "Import and share Crosshair T1 and CS2 crosshairs.",
        ),
    },
];

fn shape_name(s: Shape) -> &'static str {
    match s {
        Shape::Cross => tr("Cruz", "Cross"),
        Shape::Dot => tr("Punto", "Dot"),
        Shape::Circle => tr("Círculo", "Circle"),
        Shape::CrossCircle => tr("Cruz y aro", "Cross and ring"),
        Shape::Image => tr("Imagen", "Image"),
    }
}

fn opacity_pct(alpha: i32) -> i32 {
    (alpha as f32 / 2.55).round() as i32
}

fn alpha_from_pct(v: i32) -> i32 {
    (v as f32 * 2.55).round() as i32
}

// ---------- Ventana de configuración ----------

pub fn build_main(ui: &mut Ui, d: &mut PanelData, w_px: i32, h_px: i32) {
    let (w, h) = MAIN_SIZE;
    backdrop(ui, d, w_px, h_px);
    sidebar(ui, d, h);

    let page = &PAGES[d.page.min(PAGES.len() - 1)];
    ui.label(tr(page.name.0, page.name.1), R::new(COL_X, 26.0, 400.0, 32.0), 24.0, Weight::Bold, TEXT);
    ui.f.text(
        tr(page.about.0, page.about.1),
        R::new(COL_X, 58.0, 640.0, 20.0),
        12.5,
        Weight::Regular,
        MUTED,
        Align::Left,
    );

    preview_card(ui, d);

    // Columna de ajustes con desplazamiento.
    let view = R::new(COL_X - 4.0, TOP - 4.0, COL_W + 8.0, h - TOP + 4.0);
    let max_scroll = (d.content_h - (h - TOP) + 20.0).max(0.0);
    let idx = d.page.min(7);
    if let Ev::Wheel(delta) = ui.ev {
        let (mx, my) = ui.mouse();
        if view.contains(mx, my) || mx >= SIDEBAR_W {
            d.scroll[idx] = (d.scroll[idx] - delta * 56.0).clamp(0.0, max_scroll);
            ui.repaint = true;
        }
    }
    d.scroll[idx] = d.scroll[idx].clamp(0.0, max_scroll);
    let y0 = TOP - d.scroll[idx];
    ui.set_clip(Some(view));
    let end = match d.page {
        0 => page_gallery(ui, y0),
        1 => page_shape(ui, y0),
        2 => page_color(ui, y0),
        3 => page_position(ui, y0),
        4 => page_appearance(ui, d, y0),
        5 => page_general(ui, y0),
        _ => page_codes(ui, d, y0),
    };
    ui.set_clip(None);
    d.content_h = end - y0;
    if max_scroll > 0.0 {
        // Barra de desplazamiento fina.
        let track_h = h - TOP - 16.0;
        let bar_h = (track_h * (h - TOP) / (d.content_h + 20.0)).max(30.0);
        let t = d.scroll[idx] / max_scroll;
        let bar = R::new(COL_X + COL_W + 6.0, TOP + t * (track_h - bar_h), 4.0, bar_h);
        ui.f.fill_round(bar, 2.0, Col(255, 255, 255, 40));
    }
    let _ = w;
}

fn backdrop(ui: &mut Ui, d: &mut PanelData, w_px: i32, h_px: i32) {
    let s = &*ui.s;
    let mode = s.background.clamp(0, 2);
    if mode == 0 || w_px <= 0 || h_px <= 0 {
        return;
    }
    let raw = if mode == 2 { s.background_path.clone() } else { String::new() };
    let path = resolve_app_path(&raw);
    let key = BackdropKey { mode, w: w_px, h: h_px, time: image::modified(&path), path: raw.clone() };
    if d.backdrop.as_ref().map(|b| &b.0) != Some(&key) {
        let scale = ui.f.scale;
        let pix = Canvas2::new(w_px as u32, h_px as u32, BG).and_then(|mut c| {
            if mode == 1 {
                draw_backdrop_art(&mut c, w_px as f32, h_px as f32, scale);
                Some(Rc::new(c.pix))
            } else {
                let src = if raw.is_empty() { None } else { image::load(&path) }?;
                c.cover(&src);
                Some(Rc::new(c.pix))
            }
        });
        d.backdrop_failed = mode == 2 && pix.is_none() && !raw.is_empty();
        d.backdrop = Some((key, pix));
    }
    if let Some((_, Some(pix))) = &d.backdrop {
        ui.f.backdrop(pix.clone());
        let dim = s.background_dim.clamp(20, 90);
        ui.f.fill_rect(R::new(0.0, 0.0, MAIN_SIZE.0, MAIN_SIZE.1), BG.with_alpha((dim * 255 / 100) as u8));
    }
}

/// Mira roja gigante con brillo, dibujada con código: no añade ningún archivo al programa.
fn draw_backdrop_art(c: &mut Canvas2, w: f32, h: f32, s: f32) {
    let cx = (SIDEBAR_W * s + w) * 0.5;
    let cy = h * 0.5;
    let r = h * 0.40;
    let layers: [(f32, u8); 5] = [(34.0, 10), (20.0, 18), (10.0, 34), (4.0, 70), (0.0, 255)];
    for (extra, alpha) in layers {
        let red = Col(255, 28, 38, alpha);
        let thick = (7.0 + extra) * s;
        let thin = (3.5 + extra) * s;
        c.stroke_oval(R::new(cx - r, cy - r * 0.74, r * 2.0, r * 1.48), red, thick);
        c.stroke_oval(R::new(cx - r * 0.72, cy - r * 0.53, r * 1.44, r * 1.06), red, thin);
        for sign in [-1.0f32, 1.0] {
            c.line(cx + sign * r * 1.6, cy, cx + sign * r * 0.72, cy, red, thick);
            c.line(cx + sign * r * 0.72, cy, cx + sign * r * 0.3, cy, red, thin);
            c.line(cx + sign * r * 0.24, cy, cx + sign * r * 0.08, cy, red, thick);
            c.line(cx, cy + sign * r * 1.15, cx, cy + sign * r * 0.53, red, thick);
            c.line(cx, cy + sign * r * 0.53, cx, cy + sign * r * 0.3, red, thin);
            c.line(cx, cy + sign * r * 0.24, cx, cy + sign * r * 0.08, red, thick);
        }
    }
}

fn sidebar(ui: &mut Ui, d: &mut PanelData, h: f32) {
    ui.f.fill_rect(R::new(0.0, 0.0, SIDEBAR_W, h), SIDEBAR.with_alpha(246));
    ui.f.fill_rect(R::new(SIDEBAR_W - 1.0, 0.0, 1.0, h), CARD_BORDER);
    draw_logo(&mut ui.f, 20.0, 22.0, 36.0);
    ui.label(APP_TITLE, R::new(66.0, 21.0, 150.0, 20.0), 15.5, Weight::Bold, TEXT);
    ui.f.text(
        format!("v{VERSION} · {}", tr("gratis, sin anuncios", "free, no ads")),
        R::new(66.0, 41.0, 150.0, 16.0),
        11.0,
        Weight::Regular,
        MUTED,
        Align::Left,
    );

    let mut y = 86.0;
    for (i, page) in PAGES.iter().enumerate() {
        let r = R::new(12.0, y, SIDEBAR_W - 24.0, 40.0);
        let id = ui.id();
        let resp = ui.interact(id, r);
        if resp.pressed && d.page != i {
            d.page = i;
            ui.repaint = true;
        }
        let selected = d.page == i;
        if selected {
            ui.f.fill_round(r, 10.0, ACCENT_TINT);
            ui.f.fill_round(R::new(r.x, r.y + 11.0, 3.0, 18.0), 1.5, ACCENT);
        } else if ui.is_hot(id) {
            ui.f.fill_round(r, 10.0, FIELD.with_alpha(200));
        }
        draw_icon(&mut ui.f, page.icon, r.x + 14.0, r.y + 11.0, if selected { ACCENT_HOT } else { MUTED });
        ui.f.text(
            tr(page.name.0, page.name.1),
            R::new(r.x + 44.0, r.y, r.w - 50.0, r.h),
            13.5,
            if selected { Weight::Semibold } else { Weight::Regular },
            if selected { TEXT } else { MUTED.mix(TEXT, 0.35) },
            Align::Left,
        );
        y += 44.0;
    }

    // Perfil activo y mostrar u ocultar, siempre a mano.
    let by = h - 156.0;
    ui.f.fill_rect(R::new(20.0, by - 16.0, SIDEBAR_W - 40.0, 1.0), CARD_BORDER);
    ui.caption(tr("Perfil activo", "Active profile"), 20.0, by, 180.0);
    profile_chips(ui, R::new(20.0, by + 22.0, SIDEBAR_W - 40.0, 34.0));
    let visible = ui.s.visible;
    let hint = hotkey_text(ui.s.toggle_key);
    let hint = if ui.s.toggle_key.vk == 0 { String::new() } else { hint };
    if let Some(v) =
        ui.toggle(tr("Mostrar mira", "Show crosshair"), &hint, visible, R::new(20.0, by + 72.0, SIDEBAR_W - 40.0, 36.0))
    {
        ui.act(Action::SetVisible(v));
        ui.repaint = true;
    }
    let status =
        if visible { tr("Mira en pantalla", "Crosshair on screen") } else { tr("Mira oculta", "Crosshair hidden") };
    ui.f.fill_circle(26.0, by + 122.0, 3.5, if visible { OK } else { FAINT });
    ui.f.text(status, R::new(36.0, by + 114.0, 170.0, 16.0), 11.0, Weight::Regular, MUTED, Align::Left);
}

fn profile_chips(ui: &mut Ui, r: R) {
    let gap = 6.0;
    let cw = (r.w - gap * (PROFILE_COUNT as f32 - 1.0)) / PROFILE_COUNT as f32;
    for i in 0..PROFILE_COUNT {
        let c = R::new(r.x + i as f32 * (cw + gap), r.y, cw, r.h);
        let id = ui.id();
        let resp = ui.interact(id, c);
        if resp.pressed && ui.s.active != i {
            ui.s.active = i;
            ui.mark_changed(true);
        }
        let sel = ui.s.active == i;
        if sel {
            ui.f.fill_round(c, 9.0, ACCENT);
        } else {
            ui.f.fill_round(c, 9.0, if ui.is_hot(id) { FIELD_HOT } else { FIELD });
        }
        ui.f.text(
            format!("{}", i + 1),
            c,
            13.0,
            if sel { Weight::Bold } else { Weight::Regular },
            if sel { Col::rgb(255, 255, 255) } else { MUTED },
            Align::Center,
        );
    }
}

/// Fondo de la vista previa: negro, gris, claro o cielo.
fn preview_background(ui: &mut Ui, r: R, bg: usize, rad: f32) {
    match bg {
        1 => ui.f.fill_round(r, rad, Col::rgb(90, 90, 96)),
        2 => ui.f.fill_round(r, rad, Col::rgb(220, 220, 220)),
        3 => ui.f.vgradient(r, rad, Col::rgb(96, 150, 210), Col::rgb(214, 228, 240)),
        _ => {
            ui.f.fill_round(r, rad, Col::rgb(0, 0, 0));
            // Rejilla tenue para apreciar el tamaño real.
            let step = 24.0;
            let mut x = r.x + (r.w / 2.0) % step;
            while x < r.right() {
                ui.f.fill_rect(R::new(x, r.y + 6.0, 1.0, r.h - 12.0), Col(255, 255, 255, 9));
                x += step;
            }
            let mut y = r.y + (r.h / 2.0) % step;
            while y < r.bottom() {
                ui.f.fill_rect(R::new(r.x + 6.0, y, r.w - 12.0, 1.0), Col(255, 255, 255, 9));
                y += step;
            }
        }
    }
}

fn draw_current(ui: &mut Ui, area: R, zoom: f32) {
    let canvas = image::render_for_screen(ui.s.current());
    if let Some(pix) = canvas_pixmap(&canvas) {
        let pix = Rc::new(pix);
        ui.f.clip(Some(area));
        ui.crosshair_image(&pix, canvas.center, area.x + area.w / 2.0, area.y + area.h / 2.0, zoom);
        ui.f.clip(None);
    }
}

fn preview_card(ui: &mut Ui, d: &mut PanelData) {
    let x = PREVIEW_X;
    ui.card(x, TOP, PREVIEW_W, |ui, x, y, w| {
        let area = R::new(x, y, w, w);
        preview_background(ui, area, d.preview_bg, 10.0);
        let zooms = [1.0, 2.0, 4.0];
        draw_current(ui, area, zooms[d.zoom.min(2)]);
        let light = d.preview_bg >= 2;
        let caption = if d.zoom == 0 {
            tr("Tamaño real", "Actual size").to_string()
        } else {
            format!("Zoom {}x", zooms[d.zoom] as i32)
        };
        ui.f.text(
            caption,
            R::new(x + 10.0, y + w - 26.0, 140.0, 18.0),
            11.0,
            Weight::Regular,
            if light { Col(0, 0, 0, 170) } else { Col(255, 255, 255, 150) },
            Align::Left,
        );

        let row = y + w + 12.0;
        if let Some(z) = ui.segmented(&["1x", "2x", "4x"], d.zoom, R::new(x, row, 118.0, 32.0), 12.0) {
            d.zoom = z;
        }
        // Fondos de prueba.
        let bgs = [Col::rgb(0, 0, 0), Col::rgb(90, 90, 96), Col::rgb(220, 220, 220), Col::rgb(120, 170, 222)];
        for (i, c) in bgs.iter().enumerate() {
            let cx = x + w - 12.0 - (3 - i) as f32 * 30.0;
            let cy = row + 16.0;
            let id = ui.id();
            if ui.interact(id, R::new(cx - 14.0, row, 28.0, 32.0)).pressed {
                d.preview_bg = i;
            }
            if d.preview_bg == i {
                ui.f.stroke_circle(cx, cy, 13.0, TEXT, 2.0);
            } else if ui.is_hot(id) {
                ui.f.stroke_circle(cx, cy, 13.0, MUTED, 1.5);
            }
            ui.f.fill_circle(cx, cy, 9.0, *c);
            ui.f.stroke_circle(cx, cy, 9.0, Col(255, 255, 255, 50), 1.0);
        }
        let c = ui.s.current();
        let info = format!("{} {} · {}", tr("Perfil", "Profile"), ui.s.active + 1, shape_name(c.shape));
        let hex = color_hex(c.color);
        let col = Col::rgb(c.color.r, c.color.g, c.color.b);
        let iy = row + 46.0;
        ui.f.text(info, R::new(x, iy, w - 90.0, 18.0), 12.5, Weight::Semibold, TEXT, Align::Left);
        ui.f.fill_circle(x + w - 74.0, iy + 9.0, 5.0, col);
        ui.f.text(hex, R::new(x + w - 64.0, iy, 64.0, 18.0), 11.5, Weight::Regular, MUTED, Align::Left);
        ui.f.text(
            tr("Así se verá en el centro de tu pantalla.", "This is how it looks at the center of your screen."),
            R::new(x, iy + 20.0, w, 18.0),
            11.5,
            Weight::Regular,
            MUTED,
            Align::Left,
        );
        w + 12.0 + 32.0 + 14.0 + 40.0
    });
    let by = TOP + PREVIEW_W + 104.0 + 12.0;
    if ui.button(
        tr("Copiar código de esta mira", "Copy this crosshair's code"),
        R::new(PREVIEW_X, by, PREVIEW_W, 38.0),
        false,
    ) {
        let code = encode_t1(ui.s.current());
        ui.act(Action::CopyText(code));
        d.quick_status = tr(
            "Código T1 copiado. Pégalo en Códigos o pásalo a quien quieras.",
            "T1 code copied. Paste it in Codes or send it to anyone.",
        )
        .into();
        ui.repaint = true;
    }
    if !d.quick_status.is_empty() {
        let status = d.quick_status.clone();
        ui.paragraph(&status, PREVIEW_X + 2.0, by + 46.0, PREVIEW_W - 4.0, MUTED);
    }
}

// ---------- Páginas ----------

fn page_gallery(ui: &mut Ui, y: f32) -> f32 {
    let list = presets();
    PRESET_ART.with(|art| {
        let mut art = art.borrow_mut();
        if art.is_empty() {
            for p in &list {
                let c = crate::crosshair::render(&p.crosshair);
                if let Some(pix) = canvas_pixmap(&c) {
                    art.push((Rc::new(pix), c.center, c.side));
                }
            }
        }
    });
    let cols = 3;
    let gap = 12.0;
    let tw = (COL_W - gap * (cols as f32 - 1.0)) / cols as f32;
    let th = 108.0;
    let current = ui.s.current().clone();
    for (i, p) in list.iter().enumerate() {
        let r = R::new(COL_X + (i % cols) as f32 * (tw + gap), y + (i / cols) as f32 * (th + gap), tw, th);
        let id = ui.id();
        let resp = ui.interact(id, r);
        let hot = ui.is_hot(id);
        let same = {
            let mut a = p.crosshair.clone();
            a.image_path = current.image_path.clone();
            a.image_scale = current.image_scale;
            a.cs2_style = current.cs2_style;
            a.cs2_follow_recoil = current.cs2_follow_recoil;
            a.cs2_deployed_gap = current.cs2_deployed_gap;
            a == current
        };
        ui.f.fill_round(r, 12.0, if hot { FIELD } else { CARD.with_alpha(236) });
        ui.f.stroke_round(
            r,
            12.0,
            if same {
                ACCENT
            } else if hot {
                BORDER.mix(TEXT, 0.2)
            } else {
                CARD_BORDER
            },
            if same { 1.5 } else { 1.0 },
        );
        let area = R::new(r.x + 8.0, r.y + 8.0, r.w - 16.0, r.h - 40.0);
        ui.f.fill_round(area, 8.0, Col::rgb(0, 0, 0));
        if let Some((pix, center, side)) = PRESET_ART.with(|a| a.borrow().get(i).cloned()) {
            let zoom = if side as f32 * 2.0 <= area.h * ui.f.scale - 4.0 { 2.0 } else { 1.0 };
            ui.f.clip(Some(area.intersect(&R::new(COL_X - 4.0, TOP - 4.0, COL_W + 8.0, MAIN_SIZE.1))));
            ui.crosshair_image(&pix, center, area.x + area.w / 2.0, area.y + area.h / 2.0, zoom);
            ui.f.clip(Some(R::new(COL_X - 4.0, TOP - 4.0, COL_W + 8.0, MAIN_SIZE.1 - TOP + 4.0)));
        }
        ui.f.text(
            p.label(),
            R::new(r.x + 8.0, r.bottom() - 30.0, r.w - 16.0, 22.0),
            12.5,
            if same || hot { Weight::Semibold } else { Weight::Regular },
            if same || hot { TEXT } else { MUTED.mix(TEXT, 0.3) },
            Align::Center,
        );
        if resp.clicked {
            let mut c = p.crosshair.clone();
            // La imagen elegida se conserva por si vuelves a ella.
            c.image_path = current.image_path.clone();
            c.image_scale = current.image_scale;
            *ui.s.current_mut() = c;
            ui.mark_changed(true);
        }
    }
    let rows = list.len().div_ceil(cols);
    let mut yy = y + rows as f32 * (th + gap) + 2.0;
    yy += ui.paragraph(
        tr("Toca una mira para ponerla en el perfil activo. Después puedes retocarla en Forma y Color: se guarda sola.", "Tap a crosshair to put it in the active profile. You can then tweak it in Shape and Color: it saves itself."),
        COL_X,
        yy,
        COL_W,
        MUTED,
    );
    yy + 8.0
}

/// Deslizador en una tarjeta que escribe en la mira actual.
#[allow(clippy::too_many_arguments)]
fn slide(
    ui: &mut Ui,
    x: f32,
    y: &mut f32,
    w: f32,
    label: &str,
    value: i32,
    min: i32,
    max: i32,
    suffix: &str,
) -> Option<i32> {
    let out = ui.slider(label, value, min, max, suffix, R::new(x, *y, w, 50.0));
    *y += 58.0;
    if out.is_some() {
        ui.mark_changed(false);
    }
    out
}

fn toggle_row(ui: &mut Ui, x: f32, y: &mut f32, w: f32, label: &str, on: bool, structural: bool) -> Option<bool> {
    let out = ui.toggle(label, "", on, R::new(x, *y, w, 36.0));
    *y += 40.0;
    if out.is_some() {
        ui.mark_changed(structural);
    }
    out
}

fn card_title(ui: &mut Ui, text: &str, x: f32, y: &mut f32, w: f32) {
    ui.f.text(text, R::new(x, *y, w, 20.0), 14.0, Weight::Semibold, TEXT, Align::Left);
    *y += 30.0;
}

fn page_shape(ui: &mut Ui, y: f32) -> f32 {
    let mut y = y;
    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Forma", "Shape"), x, &mut y, w);
        let opts = [
            tr("Cruz", "Cross"),
            tr("Punto", "Dot"),
            tr("Círculo", "Circle"),
            tr("Cruz+aro", "Cross+ring"),
            tr("Imagen", "Image"),
        ];
        if let Some(v) = ui.segmented(&opts, ui.s.current().shape as usize, R::new(x, y, w, 36.0), 12.0) {
            ui.s.current_mut().shape = Shape::from_index(v as i32);
            ui.mark_changed(true);
        }
        y += 36.0;
        y - y0
    }) + 14.0;

    let shape = ui.s.current().shape;
    if shape == Shape::Image {
        y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
            let mut y = y0;
            card_title(ui, tr("Tu imagen", "Your image"), x, &mut y, w);
            let path = ui.s.current().image_path.clone();
            let label = if path.is_empty() { tr("Elegir imagen…", "Choose image…") } else { tr("Cambiar imagen…", "Change image…") };
            if ui.button(label, R::new(x, y, w, 38.0), true) {
                ui.act(Action::ChooseCrosshairImage);
            }
            y += 48.0;
            let info = if path.is_empty() {
                tr("Aún no has elegido una imagen: se muestra un punto.", "No image chosen yet: a dot is shown instead.").to_string()
            } else if !image::usable(&path) {
                format!("{}{}{}", tr("No se puede abrir ", "Can't open "), file_name(&path), tr(". Se muestra un punto.", ". A dot is shown instead."))
            } else {
                file_name(&path)
            };
            y += ui.paragraph(&info, x, y, w, if path.is_empty() { MUTED } else { TEXT }) + 12.0;
            let c = ui.s.current().clone();
            if let Some(v) = slide(ui, x, &mut y, w, tr("Escala", "Scale"), c.image_scale, 10, 400, "%") {
                ui.s.current_mut().image_scale = v;
            }
            if let Some(v) = slide(ui, x, &mut y, w, tr("Opacidad", "Opacity"), opacity_pct(c.alpha), 0, 100, "%") {
                ui.s.current_mut().alpha = alpha_from_pct(v);
            }
            y += ui.paragraph(tr("Usa un PNG con fondo transparente. El centro de la imagen será el centro de la mira. La imagen se lee de tu disco y no sale de tu PC.", "Use a PNG with a transparent background. The center of the image becomes the center of the crosshair. The image is read from your disk and never leaves your PC."), x, y, w, MUTED);
            y - y0
        }) + 14.0;
        return y;
    }

    let c = ui.s.current().clone();
    let cross = shape.has_cross();
    let circle = shape.has_circle();
    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Medidas", "Size"), x, &mut y, w);
        if cross {
            if let Some(v) = slide(ui, x, &mut y, w, tr("Largo", "Length"), c.length, 0, 60, " px") {
                ui.s.current_mut().length = v;
            }
            if let Some(v) = slide(ui, x, &mut y, w, tr("Grosor", "Thickness"), c.thickness, 1, 20, " px") {
                ui.s.current_mut().thickness = v;
            }
            if let Some(v) = slide(ui, x, &mut y, w, tr("Separación", "Gap"), c.gap, -10, 60, " px") {
                ui.s.current_mut().gap = v;
            }
            if let Some(v) = slide(ui, x, &mut y, w, tr("Rotación", "Rotation"), c.rotation, 0, 90, "°") {
                ui.s.current_mut().rotation = v;
            }
        }
        if shape == Shape::Dot {
            if let Some(v) = slide(ui, x, &mut y, w, tr("Tamaño del punto", "Dot size"), c.dot_size, 1, 40, " px") {
                ui.s.current_mut().dot_size = v;
            }
        }
        if circle {
            if let Some(v) = slide(ui, x, &mut y, w, tr("Radio del círculo", "Circle radius"), c.radius, 2, 120, " px")
            {
                ui.s.current_mut().radius = v;
            }
            if !cross {
                if let Some(v) = slide(ui, x, &mut y, w, tr("Grosor", "Thickness"), c.thickness, 1, 20, " px") {
                    ui.s.current_mut().thickness = v;
                }
            }
        }
        y - y0 - 8.0
    }) + 14.0;

    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Estilo", "Style"), x, &mut y, w);
        if cross {
            if let Some(v) = toggle_row(
                ui,
                x,
                &mut y,
                w,
                tr("Estilo T (sin brazo superior)", "T style (no top arm)"),
                c.t_style,
                false,
            ) {
                ui.s.current_mut().t_style = v;
            }
        }
        if shape != Shape::Dot {
            if let Some(v) = toggle_row(ui, x, &mut y, w, tr("Punto central", "Center dot"), c.center_dot, false) {
                ui.s.current_mut().center_dot = v;
            }
        }
        if let Some(v) = toggle_row(ui, x, &mut y, w, tr("Contorno", "Outline"), c.outline, true) {
            ui.s.current_mut().outline = v;
        }
        if c.outline {
            y += 6.0;
            if let Some(v) = slide(
                ui,
                x,
                &mut y,
                w,
                tr("Grosor del contorno", "Outline thickness"),
                c.outline_thickness,
                1,
                5,
                " px",
            ) {
                ui.s.current_mut().outline_thickness = v;
            }
            y -= 8.0;
        }
        y - y0 - 4.0
    }) + 14.0;
    y
}

fn color_row(ui: &mut Ui, key: &'static str, label: &str, color: Rgb, x: f32, y: &mut f32, w: f32) {
    ui.f.text(label, R::new(x, *y, w - 150.0, 34.0), 13.0, Weight::Regular, TEXT, Align::Left);
    let bx = R::new(x + w - 110.0, *y, 110.0, 34.0);
    ui.f.fill_circle(bx.x - 20.0, *y + 17.0, 9.0, Col::rgb(color.r, color.g, color.b));
    ui.f.stroke_circle(bx.x - 20.0, *y + 17.0, 9.0, Col(255, 255, 255, 50), 1.0);
    ui.edit_box(key, color_hex(color), bx, 7);
    *y += 44.0;
}

fn page_color(ui: &mut Ui, y: f32) -> f32 {
    let mut y = y;
    let c = ui.s.current().clone();
    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Color de la mira", "Crosshair color"), x, &mut y, w);
        if let Some(col) = ui.swatches(&MAIN_SWATCHES, c.color, x - 4.0, y, w + 8.0) {
            ui.s.current_mut().color = col;
            ui.mark_changed(false);
        }
        y += 42.0;
        for (i, name) in [tr("Rojo", "Red"), tr("Verde", "Green"), tr("Azul", "Blue")].iter().enumerate() {
            let v = [c.color.r, c.color.g, c.color.b][i] as i32;
            if let Some(nv) = slide(ui, x, &mut y, w, name, v, 0, 255, "") {
                let cur = &mut ui.s.current_mut().color;
                match i {
                    0 => cur.r = nv as u8,
                    1 => cur.g = nv as u8,
                    _ => cur.b = nv as u8,
                }
            }
        }
        color_row(ui, "color", tr("Código de color", "Color code"), c.color, x, &mut y, w);
        if let Some(v) = slide(ui, x, &mut y, w, tr("Opacidad", "Opacity"), opacity_pct(c.alpha), 0, 100, "%") {
            ui.s.current_mut().alpha = alpha_from_pct(v);
        }
        y - y0 - 8.0
    }) + 14.0;

    if c.shape != Shape::Image {
        y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
            let mut y = y0;
            if let Some(v) = ui.toggle(tr("Brillo (bloom)", "Glow (bloom)"), "", c.glow, R::new(x, y, w, 30.0)) {
                ui.s.current_mut().glow = v;
                ui.mark_changed(true);
            }
            y += 36.0;
            y += ui.paragraph(
                tr(
                    "Un halo suave del mismo color que hace la mira más visible en fondos claros.",
                    "A soft halo in the same color that makes the crosshair easier to see on bright backgrounds.",
                ),
                x,
                y,
                w,
                MUTED,
            ) + 10.0;
            if c.glow {
                if let Some(v) =
                    slide(ui, x, &mut y, w, tr("Tamaño del brillo", "Glow size"), c.glow_size, 2, 30, " px")
                {
                    ui.s.current_mut().glow_size = v;
                }
                if let Some(v) = slide(
                    ui,
                    x,
                    &mut y,
                    w,
                    tr("Intensidad del brillo", "Glow intensity"),
                    c.glow_strength,
                    10,
                    100,
                    "%",
                ) {
                    ui.s.current_mut().glow_strength = v;
                }
                y -= 8.0;
            }
            y - y0 - 6.0
        }) + 14.0;
    }

    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Contorno", "Outline"), x, &mut y, w);
        if let Some(col) = ui.swatches(&OUTLINE_SWATCHES, c.outline_color, x - 4.0, y, w + 8.0) {
            ui.s.current_mut().outline_color = col;
            ui.mark_changed(false);
        }
        y += 42.0;
        color_row(ui, "outline", tr("Código del contorno", "Outline code"), c.outline_color, x, &mut y, w);
        if !c.outline {
            y += ui.paragraph(
                tr("El contorno está desactivado: actívalo en Forma.", "The outline is off: turn it on in Shape."),
                x,
                y,
                w,
                MUTED,
            );
        } else {
            y -= 10.0;
        }
        y - y0
    }) + 14.0;
    y
}

fn page_position(ui: &mut Ui, y: f32) -> f32 {
    let mut y = y;
    let monitors = app::monitors();
    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Pantalla", "Screen"), x, &mut y, w);
        let names: Vec<String> = (0..monitors.len().min(4))
            .map(|i| {
                if i == 0 {
                    tr("Principal", "Primary").to_string()
                } else {
                    format!("{}{}", tr("Pantalla ", "Screen "), i + 1)
                }
            })
            .collect();
        let refs: Vec<&str> = names.iter().map(String::as_str).collect();
        let sel = (ui.s.monitor.max(0) as usize).min(refs.len() - 1);
        if let Some(v) = ui.segmented(&refs, sel, R::new(x, y, w, 36.0), 12.5) {
            ui.s.monitor = v as i32;
            ui.mark_changed(true);
        }
        y += 48.0;
        let r = monitors[sel];
        let (mw, mh) = (r.right - r.left, r.bottom - r.top);
        let text = format!(
            "{}{mw} × {mh}{}{}, {}).",
            tr("Resolución ", "Resolution "),
            tr(". Centro de la mira en (", ". Crosshair center at ("),
            mw / 2 + ui.s.offset_x,
            mh / 2 + ui.s.offset_y
        );
        y += ui.paragraph(&text, x, y, w, MUTED);
        y - y0
    }) + 14.0;

    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Ajuste fino", "Fine tuning"), x, &mut y, w);
        let (ox, oy) = (ui.s.offset_x, ui.s.offset_y);
        if let Some(v) =
            slide(ui, x, &mut y, w, tr("Desplazamiento horizontal", "Horizontal offset"), ox, -500, 500, " px")
        {
            ui.s.offset_x = v;
        }
        if let Some(v) = slide(ui, x, &mut y, w, tr("Desplazamiento vertical", "Vertical offset"), oy, -500, 500, " px")
        {
            ui.s.offset_y = v;
        }
        if ui.button(tr("Volver al centro exacto", "Back to exact center"), R::new(x, y, w, 38.0), false) {
            ui.s.offset_x = 0;
            ui.s.offset_y = 0;
            ui.mark_changed(false);
        }
        y += 38.0;
        y - y0
    }) + 14.0;
    y += ui.paragraph(
        tr("La mira se coloca en el centro exacto de la pantalla, en píxeles reales, y se recoloca sola si cambias la resolución, la escala de Windows o el monitor. Usa el modo ventana sin bordes en tus juegos.", "The crosshair sits at the exact center of the screen, in real pixels, and moves by itself if you change the resolution, the Windows scale or the monitor. Use borderless windowed mode in your games."),
        COL_X + 4.0,
        y,
        COL_W - 8.0,
        MUTED,
    ) + 12.0;
    y
}

fn page_appearance(ui: &mut Ui, d: &mut PanelData, y: f32) -> f32 {
    let mut y = y;
    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Idioma", "Language"), x, &mut y, w);
        if let Some(v) = ui.segmented(
            &[tr("Automático", "Automatic"), "Español", "English"],
            ui.s.language.clamp(0, 2) as usize,
            R::new(x, y, w, 36.0),
            12.5,
        ) {
            ui.s.language = v as i32;
            ui.mark_changed(true);
        }
        y += 36.0;
        y - y0
    }) + 14.0;

    let failed = d.backdrop_failed;
    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Fondo de esta ventana", "Background of this window"), x, &mut y, w);
        let opts = [tr("Liso", "Plain"), tr("Mira T1", "T1 crosshair"), tr("Imagen propia", "Your image")];
        if let Some(v) = ui.segmented(&opts, ui.s.background.clamp(0, 2) as usize, R::new(x, y, w, 36.0), 12.5) {
            ui.s.background = v as i32;
            ui.mark_changed(true);
        }
        y += 48.0;
        if ui.s.background == 2 {
            let path = ui.s.background_path.clone();
            let label = if path.is_empty() { tr("Elegir imagen…", "Choose image…") } else { tr("Cambiar imagen…", "Change image…") };
            if ui.button(label, R::new(x, y, w, 38.0), true) {
                ui.act(Action::ChooseBackgroundImage);
            }
            y += 48.0;
            let info = if path.is_empty() {
                tr("Aún no has elegido una imagen.", "No image chosen yet.").to_string()
            } else if failed {
                format!("{}{}", file_name(&path), tr(": no se pudo abrir.", ": couldn't be opened."))
            } else {
                file_name(&path)
            };
            y += ui.paragraph(&info, x, y, w, TEXT) + 12.0;
        }
        if ui.s.background != 0 {
            let dim = ui.s.background_dim;
            if let Some(v) = slide(ui, x, &mut y, w, tr("Oscurecer", "Darken"), dim, 20, 90, "%") {
                ui.s.background_dim = v;
            }
        }
        y += ui.paragraph(tr("Usa la imagen que quieras (PNG, JPG, BMP o GIF), mejor apaisada como un fondo de pantalla: se recorta para llenar la ventana sin deformarse. Se lee de tu disco y no sale de tu PC.", "Use any image you like (PNG, JPG, BMP or GIF), ideally landscape like a wallpaper: it's cropped to fill the window without stretching. It's read from your disk and never leaves your PC."), x, y, w, MUTED);
        y - y0
    }) + 14.0;
    y
}

fn page_general(ui: &mut Ui, y: f32) -> f32 {
    let mut y = y;
    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Atajos de teclado", "Hotkeys"), x, &mut y, w);
        let (tk, nk) = (ui.s.toggle_key, ui.s.next_profile_key);
        if let Some(k) =
            ui.hotkey_row(tr("Mostrar u ocultar la mira", "Show or hide the crosshair"), tk, R::new(x, y, w, 36.0))
        {
            ui.s.toggle_key = k;
            ui.mark_changed(true);
        }
        y += 44.0;
        if let Some(k) = ui.hotkey_row(tr("Pasar al siguiente perfil", "Next profile"), nk, R::new(x, y, w, 36.0)) {
            ui.s.next_profile_key = k;
            ui.mark_changed(true);
        }
        y += 46.0;
        y += ui.paragraph(
            tr(
                "Haz clic y pulsa la combinación. Esc cancela y Retroceso quita el atajo.",
                "Click and press the combination. Esc cancels and Backspace clears it.",
            ),
            x,
            y,
            w,
            MUTED,
        );
        y - y0
    }) + 14.0;

    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Ocultar la mira al apuntar", "Hide the crosshair when aiming"), x, &mut y, w);
        let opts = [tr("No", "Off"), tr("Al mantener", "While held"), tr("Alternar", "Toggle")];
        if let Some(v) = ui.segmented(&opts, ui.s.hide_on_aim.clamp(0, 2) as usize, R::new(x, y, w, 36.0), 12.5) {
            ui.s.hide_on_aim = v as i32;
            ui.mark_changed(true);
        }
        y += 46.0;
        if ui.s.hide_on_aim != 0 {
            ui.f.text(tr("Botón con el que apuntas", "Button you aim with"), R::new(x, y, w, 18.0), 12.0, Weight::Regular, MUTED, Align::Left);
            y += 24.0;
            let opts = [tr("Derecho", "Right"), tr("Central", "Middle"), tr("Lateral 1", "Side 1"), tr("Lateral 2", "Side 2")];
            if let Some(v) = ui.segmented(&opts, ui.s.aim_button.clamp(0, 3) as usize, R::new(x, y, w, 36.0), 12.5) {
                ui.s.aim_button = v as i32;
                ui.mark_changed(false);
            }
            y += 46.0;
        }
        y += ui.paragraph(tr("Funciona igual en cualquier juego: solo se consulta si ese botón del ratón está pulsado, como hace Windows con cualquier programa. Nunca el teclado, nunca el juego. \"Al mantener\" sirve para apuntar manteniendo el botón; \"Alternar\" si en tu juego cada clic entra o sale de la mira.", "Works the same in any game: it only checks whether that mouse button is pressed, like Windows does for any program. Never the keyboard, never the game. \"While held\" is for hold-to-aim; \"Toggle\" if each click enters or leaves aim in your game."), x, y, w, MUTED);
        y - y0
    }) + 14.0;

    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Inicio y actualizaciones", "Startup and updates"), x, &mut y, w);
        if is_packaged() {
            // En la versión de Microsoft Store el inicio con Windows lo controla Windows (tarea de inicio del
            // paquete, desactivada por defecto): se activa en Configuración > Aplicaciones > Inicio.
            if ui.button(tr("Iniciar con Windows…", "Start with Windows…"), R::new(x, y, w, 38.0), false) {
                ui.act(Action::OpenStartupSettings);
            }
            y += 46.0;
            y += ui.paragraph(
                tr(
                    "Se activa en Configuración de Windows > Aplicaciones > Inicio.",
                    "Turn it on in Windows Settings > Apps > Startup.",
                ),
                x,
                y,
                w,
                MUTED,
            ) + 10.0;
        } else {
            let on = app::autostart();
            if let Some(v) = ui.toggle(tr("Iniciar con Windows", "Start with Windows"), "", on, R::new(x, y, w, 36.0)) {
                ui.act(Action::SetAutostart(v));
                ui.repaint = true;
            }
            y += 42.0;
        }
        if update::supported() {
            let on = ui.s.updates == 1;
            if let Some(v) =
                ui.toggle(tr("Actualizaciones automáticas", "Automatic updates"), "", on, R::new(x, y, w, 36.0))
            {
                ui.s.updates = if v { 1 } else { 2 };
                ui.mark_changed(true);
                if v {
                    ui.act(Action::CheckUpdates);
                }
            }
            y += 42.0;
            if on {
                if ui.button(tr("Buscar ahora", "Check now"), R::new(x, y, 140.0, 34.0), false) {
                    ui.act(Action::CheckUpdates);
                }
                y += 44.0;
            }
        }
        let status = update::status(ui.s.updates == 1);
        y += ui.paragraph(&status, x, y, w, MUTED);
        y - y0
    }) + 14.0;

    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Perfil y archivos", "Profile and files"), x, &mut y, w);
        let half = (w - 10.0) / 2.0;
        if ui.button(tr("Restablecer este perfil", "Reset this profile"), R::new(x, y, half, 38.0), false) {
            let slot = ui.s.active;
            ui.s.profiles[slot] = Settings::default().profiles[slot].clone();
            ui.mark_changed(true);
        }
        if ui.button(tr("Términos y privacidad", "Terms and privacy"), R::new(x + half + 10.0, y, half, 38.0), false) {
            ui.act(Action::ShowTerms);
        }
        y += 48.0;
        let path = super::sys::config_path().display().to_string();
        y += ui.paragraph(&format!("{}{path}", tr("Archivo de configuración: ", "Settings file: ")), x, y, w, MUTED);
        y - y0
    }) + 14.0;
    y
}

fn import_code(ui: &mut Ui, d: &mut PanelData) {
    let code: String = d.code.chars().map(|c| if c.is_ascii() { c } else { '?' }).collect();
    let slot = ui.s.active + 1;
    let height = app::screen_height(ui.s);
    if let Some(c) = decode_t1(&code, ui.s.current()) {
        *ui.s.current_mut() = c;
        d.status = format!("{}{slot}.", tr("Mira importada en el perfil ", "Crosshair imported into profile "));
        d.status_ok = true;
        ui.mark_changed(true);
    } else if let Some(cs) = decode_cs2(&code) {
        let c = from_cs2(&cs, height, ui.s.current());
        *ui.s.current_mut() = c;
        d.status =
            format!("{}{slot}.", tr("Mira de CS2 importada en el perfil ", "CS2 crosshair imported into profile "));
        d.status_ok = true;
        ui.mark_changed(true);
    } else {
        d.status = tr(
            "Ese código no es válido. Debe empezar por T1- o por CSGO-.",
            "That code isn't valid. It must start with T1- or CSGO-.",
        )
        .into();
        d.status_ok = false;
        ui.repaint = true;
    }
}

fn page_codes(ui: &mut Ui, d: &mut PanelData, y: f32) -> f32 {
    let mut y = y;
    if ui.ev == Ev::Key(IMPORT_KEY) {
        import_code(ui, d);
    }
    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Importar una mira", "Import a crosshair"), x, &mut y, w);
        y += ui.paragraph(
            tr(
                "Pega aquí un código de Crosshair T1 (T1-…) o de CS2 (CSGO-…).",
                "Paste a Crosshair T1 code (T1-…) or a CS2 code (CSGO-…) here.",
            ),
            x,
            y,
            w,
            MUTED,
        ) + 10.0;
        ui.edit_box("code", d.code.clone(), R::new(x, y, w, 38.0), 64);
        y += 48.0;
        let half = (w - 10.0) / 2.0;
        if ui.button(tr("Pegar e importar", "Paste and import"), R::new(x, y, half, 38.0), false) {
            ui.act(Action::PasteCode);
        }
        if ui.button(tr("Importar", "Import"), R::new(x + half + 10.0, y, half, 38.0), true) {
            import_code(ui, d);
        }
        y += 48.0;
        if !d.status.is_empty() {
            let st = d.status.clone();
            y += ui.paragraph(&st, x, y, w, if d.status_ok { OK } else { ACCENT_HOT }) + 4.0;
        }
        y - y0 - 6.0
    }) + 14.0;

    y += ui.card(COL_X, y, COL_W, |ui, x, y0, w| {
        let mut y = y0;
        card_title(ui, tr("Compartir tu mira", "Share your crosshair"), x, &mut y, w);
        let half = (w - 10.0) / 2.0;
        let c = ui.s.current().clone();
        if ui.button(tr("Copiar código T1", "Copy T1 code"), R::new(x, y, half, 38.0), false) {
            let code = encode_t1(&c);
            d.code = code.clone();
            ui.act(Action::CopyText(code));
            d.status = tr("Código T1 copiado. Guarda todo el diseño; pásalo a quien quieras.", "T1 code copied. It keeps the whole design; send it to anyone.").into();
            d.status_ok = true;
            if c.shape == Shape::Image {
                d.status += tr(" La imagen no cabe en un código: se copia una cruz.", " An image can't fit in a code: a cross is copied instead.");
            }
            ui.repaint = true;
        }
        if ui.button(tr("Copiar código de CS2", "Copy CS2 code"), R::new(x + half + 10.0, y, half, 38.0), false) {
            let code = encode_cs2(&to_cs2(&c, app::screen_height(ui.s)));
            d.code = code.clone();
            ui.act(Action::CopyText(code));
            d.status = tr("Código copiado. Pégalo en CS2 con \"Compartir o importar\".", "Code copied. Paste it in CS2 with \"Share or import\".").into();
            d.status_ok = true;
            if c.shape.has_circle() || c.shape == Shape::Image || c.rotation != 0 {
                d.status += tr(" CS2 no tiene círculo, imagen ni rotación: se exporta solo la cruz.", " CS2 has no circle, image or rotation: only the cross is exported.");
            }
            ui.repaint = true;
        }
        y += 48.0;
        let text = format!(
            "{}{}{}",
            tr("En CS2: Ajustes > Juego > Mira > \"Compartir o importar\". Las medidas se convierten para una pantalla de ", "In CS2: Settings > Game > Crosshair > \"Share or import\". Sizes are converted for a screen "),
            app::screen_height(ui.s),
            tr(" píxeles de alto. Los estilos dinámicos de CS2 solo funcionan dentro del juego.", " pixels tall. CS2 dynamic styles only work inside the game.")
        );
        y += ui.paragraph(&text, x, y, w, MUTED);
        y - y0
    }) + 14.0;
    y
}

// ---------- Mini ventana junto a la bandeja ----------

pub fn build_mini(ui: &mut Ui, d: &mut PanelData) {
    let w = MINI_WIDTH;
    let x = 16.0;
    let iw = w - 32.0;
    ui.f.fill_rect(R::new(0.0, 0.0, w, 2000.0), SIDEBAR);
    draw_logo(&mut ui.f, x, 14.0, 30.0);
    ui.label(APP_TITLE, R::new(x + 40.0, 14.0, 150.0, 30.0), 14.5, Weight::Bold, TEXT);
    let visible = ui.s.visible;
    let pill_text = if visible { tr("Activa", "On") } else { tr("Oculta", "Hidden") };
    let pw = ui.text_width(pill_text, 11.0, Weight::Semibold) + 26.0;
    let pill = R::new(w - x - pw, 18.0, pw, 22.0);
    ui.f.fill_round(pill, 11.0, if visible { Col(70, 200, 120, 36) } else { FIELD });
    ui.f.fill_circle(pill.x + 11.0, pill.y + 11.0, 3.5, if visible { OK } else { FAINT });
    ui.f.text(
        pill_text,
        R::new(pill.x + 18.0, pill.y, pw - 22.0, 22.0),
        11.0,
        Weight::Semibold,
        if visible { OK } else { MUTED },
        Align::Left,
    );

    let mut y = 56.0;
    let area = R::new(x, y, iw, 132.0);
    preview_background(ui, area, 0, 12.0);
    ui.f.stroke_round(area, 12.0, CARD_BORDER, 1.0);
    draw_current(ui, area, 1.0);
    y += 144.0;

    let hint = if ui.s.toggle_key.vk == 0 { String::new() } else { hotkey_text(ui.s.toggle_key) };
    if let Some(v) = ui.toggle(tr("Mostrar mira", "Show crosshair"), &hint, visible, R::new(x, y, iw, 36.0)) {
        ui.act(Action::SetVisible(v));
        ui.repaint = true;
    }
    y += 46.0;
    ui.caption(tr("Perfil", "Profile"), x, y, iw);
    y += 22.0;
    profile_chips(ui, R::new(x, y, iw, 34.0));
    y += 46.0;
    ui.caption(tr("Color", "Color"), x, y, iw);
    y += 20.0;
    let cur = ui.s.current().color;
    if let Some(c) = ui.swatches(&MAIN_SWATCHES[..8], cur, x - 4.0, y, iw + 8.0) {
        ui.s.current_mut().color = c;
        ui.mark_changed(false);
    }
    y += 40.0;
    let alpha = ui.s.current().alpha;
    if let Some(v) = ui.slider(tr("Opacidad", "Opacity"), opacity_pct(alpha), 0, 100, "%", R::new(x, y, iw, 50.0)) {
        ui.s.current_mut().alpha = alpha_from_pct(v);
        ui.mark_changed(false);
    }
    y += 62.0;
    let bw = iw - 104.0;
    if ui.button(tr("Configuración", "Settings"), R::new(x, y, bw, 40.0), true) {
        ui.act(Action::OpenSettings);
    }
    if ui.button(tr("Salir", "Exit"), R::new(x + bw + 10.0, y, 94.0, 40.0), false) {
        ui.act(Action::Exit);
    }
    y += 40.0 + 16.0;
    ui.f.stroke_round(R::new(0.0, 0.0, w, y), 0.0, CARD_BORDER, 1.0);
    d.height = y;
}

// ---------- Términos de uso y privacidad ----------

pub fn build_consent(ui: &mut Ui, d: &mut PanelData) {
    let (w, h) = CONSENT_SIZE;
    let m = 28.0;
    let en = d.english;
    let t = |es: &'static str, english: &'static str| if en { english } else { es };
    draw_logo(&mut ui.f, m, 26.0, 40.0);
    let title = if d.ask_to_accept {
        t("Antes de empezar", "Before you start")
    } else {
        t("Términos y privacidad", "Terms and privacy")
    };
    ui.label(title, R::new(m + 54.0, 24.0, 420.0, 26.0), 21.0, Weight::Bold, TEXT);
    ui.f.text(APP_TITLE, R::new(m + 54.0, 48.0, 300.0, 18.0), 12.0, Weight::Regular, MUTED, Align::Left);
    if ui.button(t("English", "Español"), R::new(w - m - 100.0, 28.0, 100.0, 34.0), false) {
        d.english = !d.english;
        ui.repaint = true;
    }
    let mut y = 86.0;
    let intro = t(
        "Crosshair T1 es gratis, sin anuncios y no recopila datos. Solo usa internet si activas las actualizaciones. Algunos juegos y torneos prohíben miras externas; revisa sus normas.",
        "Crosshair T1 is free, has no ads and collects no data. It only goes online if you turn on updates. Some games and tournaments ban external crosshairs; check their rules.",
    );
    y += ui.paragraph(intro, m, y, w - 2.0 * m, MUTED.mix(TEXT, 0.3)) + 14.0;
    let tabs = [t("Términos de uso", "Terms of use"), t("Privacidad y permisos", "Privacy and permissions")];
    if let Some(v) = ui.segmented(&tabs, d.privacy_tab as usize, R::new(m, y, 380.0, 36.0), 12.5) {
        d.privacy_tab = v == 1;
    }
    y += 48.0;
    let bottom = h - m - 44.0 - if d.ask_to_accept { 48.0 } else { 0.0 };
    let doc_box = R::new(m, y, w - 2.0 * m, bottom - y - 14.0);
    ui.f.fill_round(doc_box, 12.0, CARD);
    ui.f.stroke_round(doc_box, 12.0, CARD_BORDER, 1.0);
    let doc = match (d.privacy_tab, en) {
        (false, false) => legal::TERMS_ES,
        (false, true) => legal::TERMS_EN,
        (true, false) => legal::PRIVACY_ES,
        (true, true) => legal::PRIVACY_EN,
    };
    ui.edits.push(super::ui::EditReq {
        key: "doc",
        rect: doc_box.inset(10.0),
        text: legal::markdown_to_text(doc),
        max: 0x7FFF_FFFE,
    });

    if d.ask_to_accept {
        let r = R::new(m, bottom, w - 2.0 * m, 32.0);
        let id = ui.id();
        if ui.interact(id, r).pressed {
            d.checked = !d.checked;
        }
        let bx = R::new(m, bottom + 6.0, 20.0, 20.0);
        if d.checked {
            ui.f.fill_round(bx, 5.0, ACCENT);
            ui.f.polyline(
                &[(bx.x + 4.5, bx.y + 10.5), (bx.x + 8.5, bx.y + 14.5), (bx.x + 15.5, bx.y + 6.0)],
                Col::rgb(255, 255, 255),
                2.2,
                false,
            );
        } else {
            ui.f.fill_round(bx, 5.0, if ui.is_hot(id) { FIELD_HOT } else { FIELD });
            ui.f.stroke_round(bx, 5.0, BORDER, 1.0);
        }
        ui.f.text(
            t(
                "He leído y acepto los Términos de uso y la Política de privacidad",
                "I have read and accept the Terms of use and the Privacy policy",
            ),
            R::new(m + 32.0, bottom, w - 2.0 * m - 32.0, 32.0),
            13.0,
            Weight::Regular,
            TEXT,
            Align::Left,
        );
    }
    let by = h - m - 42.0;
    let accept = R::new(w - m - 210.0, by, 210.0, 42.0);
    if d.ask_to_accept {
        if ui.button(t("Rechazar y salir", "Decline and exit"), R::new(accept.x - 12.0 - 170.0, by, 170.0, 42.0), false)
        {
            ui.act(Action::ConsentDecline);
        }
        if d.checked {
            if ui.button(t("Aceptar y continuar", "Accept and continue"), accept, true) {
                ui.act(Action::ConsentAccept);
            }
        } else {
            ui.f.fill_round(accept, 9.0, FIELD);
            ui.f.text(
                t("Aceptar y continuar", "Accept and continue"),
                accept,
                13.0,
                Weight::Semibold,
                FAINT,
                Align::Center,
            );
        }
    } else if ui.button(t("Cerrar", "Close"), accept, true) {
        ui.act(Action::Close);
    }
}
