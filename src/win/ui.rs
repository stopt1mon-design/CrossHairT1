// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Interfaz en modo inmediato: cada fotograma se describe con código (botones, deslizadores, tarjetas…) y la
//! misma función sirve para dibujar y para atender el ratón y el teclado. Sin bibliotecas de interfaz pesadas.

use std::rc::Rc;

use tiny_skia::Pixmap;

use super::gfx::{Align, Col, Frame, Gfx, Weight, R};
use crate::config::{Hotkey, Settings};
use crate::crosshair::Rgb;

// ---------- Tema ----------

pub mod theme {
    use super::Col;
    pub const BG: Col = Col::rgb(11, 11, 15);
    pub const SIDEBAR: Col = Col::rgb(16, 16, 21);
    pub const CARD: Col = Col::rgb(21, 21, 27);
    pub const CARD_BORDER: Col = Col::rgb(36, 36, 45);
    pub const FIELD: Col = Col::rgb(30, 30, 38);
    pub const FIELD_HOT: Col = Col::rgb(40, 40, 50);
    pub const SELECTED: Col = Col::rgb(46, 46, 58);
    pub const BORDER: Col = Col::rgb(48, 48, 60);
    pub const TEXT: Col = Col::rgb(238, 238, 243);
    pub const MUTED: Col = Col::rgb(142, 142, 156);
    pub const FAINT: Col = Col::rgb(96, 96, 110);
    pub const ACCENT: Col = Col::rgb(229, 72, 77);
    pub const ACCENT_HOT: Col = Col::rgb(242, 92, 97);
    pub const ACCENT_TINT: Col = Col(229, 72, 77, 38);
    pub const TRACK: Col = Col::rgb(50, 50, 62);
    pub const OK: Col = Col::rgb(70, 200, 120);
}

use theme::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ev {
    Paint,
    Move,
    Down,
    Up,
    Key(u32),
    Wheel(f32),
}

/// Lo que la interfaz pide hacer cuando termina el fotograma (fuera de él, porque abre diálogos o ventanas).
#[derive(Clone, Debug, PartialEq)]
pub enum Action {
    OpenSettings,
    Exit,
    ChooseCrosshairImage,
    ChooseBackgroundImage,
    CopyText(String),
    PasteCode,
    SetVisible(bool),
    SetAutostart(bool),
    OpenStartupSettings,
    CheckUpdates,
    SuspendHotkeys(bool),
    ConsentAccept,
    ConsentDecline,
    Close,
    ShowTerms,
}

/// Cuadro de texto nativo de Windows que se coloca encima de un control.
pub struct EditReq {
    pub key: &'static str,
    pub rect: R,
    pub text: String,
    pub max: usize,
}

/// Estado de la interfaz de una ventana que dura entre fotogramas.
#[derive(Default)]
pub struct UiState {
    pub mouse: (f32, f32),
    pub hot: Option<u32>,
    pub active: Option<u32>,
    pub focus: Option<u32>,
    pub capture: Option<u32>,
    pub hot_part: i32,
}

pub struct Ui<'a> {
    pub f: Frame,
    pub gfx: &'a mut Gfx,
    pub st: &'a mut UiState,
    pub s: &'a mut Settings,
    pub ev: Ev,
    next_id: u32,
    pub hovered: Option<u32>,
    pub hovered_part: i32,
    pub actions: Vec<Action>,
    /// `Some(true)`: cambió algo que altera qué controles hay; `Some(false)`: solo valores.
    pub changed: Option<bool>,
    pub repaint: bool,
    clip: Option<R>,
    pub edits: Vec<EditReq>,
}

pub struct Resp {
    pub hovered: bool,
    pub pressed: bool,
    pub clicked: bool,
    pub held: bool,
}

impl<'a> Ui<'a> {
    pub fn new(gfx: &'a mut Gfx, st: &'a mut UiState, s: &'a mut Settings, scale: f32, ev: Ev) -> Ui<'a> {
        Ui {
            f: Frame::new(scale),
            gfx,
            st,
            s,
            ev,
            next_id: 0,
            hovered: None,
            hovered_part: -1,
            actions: Vec::new(),
            changed: None,
            repaint: false,
            clip: None,
            edits: Vec::new(),
        }
    }

    pub fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    pub fn mark_changed(&mut self, structural: bool) {
        self.changed = Some(self.changed.unwrap_or(false) || structural);
        self.repaint = true;
    }

    pub fn act(&mut self, a: Action) {
        self.actions.push(a);
    }

    pub fn set_clip(&mut self, r: Option<R>) {
        self.clip = r;
        self.f.clip(r);
    }

    fn in_clip(&self, x: f32, y: f32) -> bool {
        self.clip.map_or(true, |c| c.contains(x, y))
    }

    pub fn mouse(&self) -> (f32, f32) {
        self.st.mouse
    }

    pub fn is_hot(&self, id: u32) -> bool {
        self.st.hot == Some(id) && (self.st.active.is_none() || self.st.active == Some(id))
    }

    /// Ratón sobre un control: pasar por encima, pulsar, soltar encima (clic) y mantener pulsado.
    pub fn interact(&mut self, id: u32, r: R) -> Resp {
        let (mx, my) = self.st.mouse;
        let inside = r.contains(mx, my) && self.in_clip(mx, my);
        if inside {
            self.hovered = Some(id);
        }
        let mut resp = Resp { hovered: inside, pressed: false, clicked: false, held: self.st.active == Some(id) };
        match self.ev {
            Ev::Down if inside => {
                self.st.active = Some(id);
                resp.pressed = true;
                resp.held = true;
                self.repaint = true;
            }
            Ev::Up if self.st.active == Some(id) => {
                resp.clicked = inside;
                self.repaint = true;
            }
            _ => {}
        }
        resp
    }

    pub fn text_width(&mut self, text: &str, size: f32, weight: Weight) -> f32 {
        self.gfx.text_width(text, size, weight, self.f.scale)
    }

    pub fn text_height(&mut self, text: &str, width: f32, size: f32) -> f32 {
        self.gfx.text_height(text, width, size, self.f.scale)
    }

    // ---------- Controles ----------

    pub fn label(&mut self, text: &str, r: R, size: f32, weight: Weight, color: Col) {
        self.f.text(text, r, size, weight, color, Align::Left);
    }

    /// Título pequeño de un grupo, en mayúsculas.
    pub fn caption(&mut self, text: &str, x: f32, y: f32, w: f32) {
        self.f.text(text.to_uppercase(), R::new(x, y, w, 16.0), 10.5, Weight::Semibold, FAINT, Align::Left);
    }

    /// Texto que ocupa varias líneas. Devuelve su alto.
    pub fn paragraph(&mut self, text: &str, x: f32, y: f32, w: f32, color: Col) -> f32 {
        let h = self.text_height(text, w, 12.0).max(16.0);
        self.f.text_wrap(text, R::new(x, y, w, h + 4.0), 12.0, color);
        h
    }

    pub fn button(&mut self, text: &str, r: R, primary: bool) -> bool {
        let id = self.id();
        let resp = self.interact(id, r);
        let hot = self.is_hot(id);
        let down = resp.held && resp.hovered;
        if primary {
            let c = if down {
                ACCENT
            } else if hot {
                ACCENT_HOT
            } else {
                ACCENT
            };
            self.f.fill_round(r, 9.0, c);
            self.f.text(text, r, 13.0, Weight::Semibold, Col::rgb(255, 255, 255), Align::Center);
        } else {
            self.f.fill_round(r, 9.0, if hot { FIELD_HOT } else { FIELD });
            self.f.stroke_round(r, 9.0, if hot { BORDER.mix(TEXT, 0.15) } else { BORDER }, 1.0);
            self.f.text(text, r, 13.0, Weight::Regular, TEXT, Align::Center);
        }
        resp.clicked
    }

    /// Interruptor con su texto a la izquierda. Devuelve el valor nuevo si se pulsó.
    pub fn toggle(&mut self, text: &str, hint: &str, on: bool, r: R) -> Option<bool> {
        let id = self.id();
        let resp = self.interact(id, r);
        let hot = self.is_hot(id);
        let sw = R::new(r.right() - 40.0, r.y + (r.h - 22.0) / 2.0, 40.0, 22.0);
        let mut text_w = r.w - 50.0;
        if !hint.is_empty() {
            let bw = self.text_width(hint, 11.0, Weight::Semibold) + 14.0;
            let badge = R::new(sw.x - 8.0 - bw, r.y + (r.h - 20.0) / 2.0, bw, 20.0);
            self.f.fill_round(badge, 6.0, FIELD);
            self.f.text(hint, badge, 11.0, Weight::Semibold, MUTED, Align::Center);
            text_w -= bw + 8.0;
        }
        self.f.text(text, R::new(r.x, r.y, text_w, r.h), 13.0, Weight::Regular, TEXT, Align::Left);
        let track = if on {
            if hot {
                ACCENT_HOT
            } else {
                ACCENT
            }
        } else if hot {
            FIELD_HOT.mix(TRACK, 0.3)
        } else {
            TRACK
        };
        self.f.fill_round(sw, 11.0, track);
        let kx = if on { sw.right() - 11.0 } else { sw.x + 11.0 };
        self.f.fill_circle(kx, sw.y + 11.0, 8.0, Col::rgb(255, 255, 255));
        if resp.pressed {
            Some(!on)
        } else {
            None
        }
    }

    /// Botones de opción unidos. Devuelve la opción nueva si se eligió otra.
    pub fn segmented(&mut self, options: &[&str], sel: usize, r: R, size: f32) -> Option<usize> {
        let id = self.id();
        let resp = self.interact(id, r);
        let n = options.len().max(1);
        let cw = r.w / n as f32;
        let (mx, _) = self.st.mouse;
        let part = (((mx - r.x) / cw).floor() as i32).clamp(0, n as i32 - 1);
        if resp.hovered {
            self.hovered_part = part;
        }
        self.f.fill_round(r, 10.0, FIELD);
        for (i, opt) in options.iter().enumerate() {
            let cell = R::new(r.x + i as f32 * cw + 3.0, r.y + 3.0, cw - 6.0, r.h - 6.0);
            if i == sel {
                self.f.fill_round(cell, 8.0, SELECTED);
                self.f.stroke_round(cell, 8.0, ACCENT.with_alpha(170), 1.0);
            } else if self.is_hot(id) && self.st.hot_part == i as i32 {
                self.f.fill_round(cell, 8.0, FIELD_HOT);
            }
            let (w, c) = if i == sel { (Weight::Semibold, TEXT) } else { (Weight::Regular, MUTED) };
            self.f.text(*opt, cell, size, w, c, Align::Center);
        }
        if resp.pressed && part as usize != sel {
            Some(part as usize)
        } else {
            None
        }
    }

    /// Deslizador con botones − y + para afinar píxel a píxel. Devuelve el valor nuevo si cambió.
    pub fn slider(&mut self, text: &str, value: i32, min: i32, max: i32, suffix: &str, r: R) -> Option<i32> {
        let id = self.id();
        let minus = R::new(r.right() - 104.0, r.y, 24.0, 22.0);
        let plus = R::new(r.right() - 24.0, r.y, 24.0, 22.0);
        let val = R::new(r.right() - 78.0, r.y, 52.0, 22.0);
        let track = R::new(r.x, r.y + 30.0, r.w, 18.0);
        let (x0, x1) = (track.x + 8.0, track.right() - 8.0);
        let ty = track.y + 9.0;

        let minus_id = self.id();
        let plus_id = self.id();
        let rm = self.interact(minus_id, minus);
        let rp = self.interact(plus_id, plus);
        let rt = self.interact(id, track);
        let mut out = None;
        if rm.pressed {
            out = Some((value - 1).max(min));
            self.st.focus = Some(id);
        }
        if rp.pressed {
            out = Some((value + 1).min(max));
            self.st.focus = Some(id);
        }
        if rt.pressed || (rt.held && self.ev == Ev::Move) {
            let (mx, _) = self.st.mouse;
            let t = ((mx - x0) / (x1 - x0).max(1.0)).clamp(0.0, 1.0);
            out = Some(min + (t * (max - min) as f32).round() as i32);
            self.st.focus = Some(id);
            self.repaint = true;
        }
        if let Ev::Key(vk) = self.ev {
            if self.st.focus == Some(id) {
                let step = match vk {
                    0x25 | 0x28 => -1, // izquierda, abajo
                    0x27 | 0x26 => 1,  // derecha, arriba
                    0x21 => 10,        // RePág
                    0x22 => -10,       // AvPág
                    _ => 0,
                };
                if step != 0 {
                    out = Some((value + step).clamp(min, max));
                }
            }
        }

        let focused = self.st.focus == Some(id);
        self.f.text(text, R::new(r.x, r.y, r.w - 110.0, 22.0), 13.0, Weight::Regular, TEXT, Align::Left);
        for (b, sym, bid) in [(minus, "−", minus_id), (plus, "+", plus_id)] {
            self.f.fill_round(b, 7.0, if self.is_hot(bid) { FIELD_HOT } else { FIELD });
            self.f.text(sym, b, 14.0, Weight::Regular, MUTED, Align::Center);
        }
        self.f.text(format!("{value}{suffix}"), val, 12.5, Weight::Semibold, TEXT, Align::Center);
        let t = if max > min { (value - min) as f32 / (max - min) as f32 } else { 0.0 };
        let kx = x0 + t * (x1 - x0);
        self.f.fill_round(R::new(x0, ty - 2.5, x1 - x0, 5.0), 2.5, TRACK);
        self.f.fill_round(R::new(x0, ty - 2.5, (kx - x0).max(0.0), 5.0), 2.5, ACCENT);
        let big = rt.held || self.is_hot(id);
        if focused || big {
            self.f.fill_circle(kx, ty, if big { 12.0 } else { 10.0 }, ACCENT.with_alpha(55));
        }
        self.f.fill_circle(kx, ty, if big { 8.0 } else { 7.0 }, Col::rgb(255, 255, 255));
        out.filter(|&v| v != value)
    }

    /// Fila de colores. Devuelve el color elegido.
    pub fn swatches(&mut self, colors: &[Rgb], current: Rgb, x: f32, y: f32, w: f32) -> Option<Rgb> {
        let step = (w / colors.len().max(1) as f32).min(34.0);
        let d = 22.0;
        let mut out = None;
        for (i, &c) in colors.iter().enumerate() {
            let cx = x + step * i as f32 + step / 2.0;
            let cy = y + 15.0;
            let id = self.id();
            let resp = self.interact(id, R::new(cx - step / 2.0, y, step, 30.0));
            if resp.pressed {
                out = Some(c);
            }
            let hot = self.is_hot(id);
            if c == current {
                self.f.stroke_circle(cx, cy, d / 2.0 + 3.5, TEXT, 2.0);
            } else if hot {
                self.f.stroke_circle(cx, cy, d / 2.0 + 3.5, MUTED, 1.5);
            }
            self.f.fill_circle(cx, cy, d / 2.0, Col::rgb(c.r, c.g, c.b));
            self.f.stroke_circle(cx, cy, d / 2.0, Col(255, 255, 255, 40), 1.0);
        }
        out.filter(|&c| c != current)
    }

    /// Fila con un cuadro de texto nativo de Windows a la derecha (código de color, código de mira…).
    pub fn edit_box(&mut self, key: &'static str, text: String, r: R, max: usize) {
        self.f.fill_round(r, 8.0, FIELD);
        self.f.stroke_round(r, 8.0, BORDER, 1.0);
        let visible = self.clip.map_or(r, |c| r.intersect(&c));
        if visible.h >= r.h - 0.5 {
            self.edits.push(EditReq {
                key,
                rect: R::new(r.x + 10.0, r.y + (r.h - 18.0) / 2.0, r.w - 20.0, 18.0),
                text,
                max,
            });
        }
    }

    /// Atajo de teclado: se hace clic y se pulsa la combinación.
    pub fn hotkey_row(&mut self, text: &str, key: Hotkey, r: R) -> Option<Hotkey> {
        let id = self.id();
        let bx = R::new(r.right() - 150.0, r.y + 2.0, 150.0, r.h - 4.0);
        let resp = self.interact(id, bx);
        let capturing = self.st.capture == Some(id);
        let mut out = None;
        if resp.pressed && !capturing {
            self.st.capture = Some(id);
            self.act(Action::SuspendHotkeys(true));
        } else if self.ev == Ev::Down && capturing && !resp.hovered {
            self.st.capture = None;
            self.act(Action::SuspendHotkeys(false));
            self.repaint = true;
        }
        if let (Ev::Key(vk), true) = (self.ev, capturing) {
            if !is_modifier(vk) {
                if vk != 0x1B {
                    // Esc cancela; Retroceso y Supr quitan el atajo.
                    out = Some(if vk == 0x08 || vk == 0x2E {
                        Hotkey::default()
                    } else {
                        Hotkey { mods: super::app::modifiers_down(), vk }
                    });
                }
                self.st.capture = None;
                self.act(Action::SuspendHotkeys(false));
                self.repaint = true;
            }
        }
        let capturing = self.st.capture == Some(id);
        self.f.text(text, R::new(r.x, r.y, r.w - 160.0, r.h), 13.0, Weight::Regular, TEXT, Align::Left);
        let hot = self.is_hot(id);
        self.f.fill_round(bx, 8.0, if hot || capturing { FIELD_HOT } else { FIELD });
        self.f.stroke_round(bx, 8.0, if capturing { ACCENT } else { BORDER }, 1.0);
        let label = if capturing {
            crate::i18n::tr("Pulsa una tecla…", "Press a key…").to_string()
        } else {
            crate::config::hotkey_text(key)
        };
        self.f.text(label, bx, 12.5, Weight::Semibold, if capturing { ACCENT_HOT } else { TEXT }, Align::Center);
        out
    }

    /// Tarjeta: fondo redondeado detrás de lo que dibuje `body`, que devuelve la altura del contenido.
    pub fn card(&mut self, x: f32, y: f32, w: f32, body: impl FnOnce(&mut Self, f32, f32, f32) -> f32) -> f32 {
        let slot = self.f.slot();
        let pad = 16.0;
        let h = body(self, x + pad, y + pad, w - 2.0 * pad) + 2.0 * pad;
        self.f.fill_slot(slot, R::new(x, y, w, h), 14.0, CARD.with_alpha(236), CARD_BORDER);
        h
    }

    /// Imagen de la mira centrada en un rectángulo.
    pub fn crosshair_image(&mut self, pix: &Rc<Pixmap>, center: f32, cx: f32, cy: f32, zoom: f32) {
        let s = self.f.scale;
        // Centro de la mira en un píxel entero de la pantalla para que se vea nítida.
        let left = ((cx * s).floor() - center * zoom).round() / s;
        let top = ((cy * s).floor() - center * zoom).round() / s;
        self.f.image_px(pix.clone(), left, top, zoom, false);
    }
}

pub fn is_modifier(vk: u32) -> bool {
    matches!(vk, 0x10 | 0x11 | 0x12 | 0xA0..=0xA5 | 0x5B | 0x5C)
}

// ---------- Iconos (trazos sencillos, sin archivos) ----------

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Icon {
    Gallery,
    Shape,
    Color,
    Position,
    Theme,
    General,
    Codes,
}

pub fn draw_icon(f: &mut Frame, icon: Icon, x: f32, y: f32, c: Col) {
    // Caja de 18 × 18 DIP con origen en (x, y).
    let w = 1.6;
    let p = |a: f32, b: f32| (x + a, y + b);
    match icon {
        Icon::Gallery => {
            for (a, b) in [(2.0, 2.0), (10.5, 2.0), (2.0, 10.5), (10.5, 10.5)] {
                f.stroke_round(R::new(x + a, y + b, 5.5, 5.5), 1.5, c, w);
            }
        }
        Icon::Shape => {
            f.stroke_circle(x + 9.0, y + 9.0, 5.5, c, w);
            f.line(x + 9.0, y + 0.5, x + 9.0, y + 5.0, c, w);
            f.line(x + 9.0, y + 13.0, x + 9.0, y + 17.5, c, w);
            f.line(x + 0.5, y + 9.0, x + 5.0, y + 9.0, c, w);
            f.line(x + 13.0, y + 9.0, x + 17.5, y + 9.0, c, w);
        }
        Icon::Color => {
            f.polyline(
                &[
                    p(9.0, 1.5),
                    p(14.0, 8.5),
                    p(14.5, 11.5),
                    p(12.5, 15.0),
                    p(9.0, 16.5),
                    p(5.5, 15.0),
                    p(3.5, 11.5),
                    p(4.0, 8.5),
                ],
                c,
                w,
                true,
            );
        }
        Icon::Position => {
            f.stroke_round(R::new(x + 1.5, y + 3.0, 15.0, 11.0), 2.0, c, w);
            f.line(x + 6.0, y + 17.0, x + 12.0, y + 17.0, c, w);
            f.fill_circle(x + 9.0, y + 8.5, 1.8, c);
        }
        Icon::Theme => {
            f.stroke_round(R::new(x + 1.5, y + 2.5, 15.0, 13.0), 2.0, c, w);
            f.polyline(&[p(3.0, 14.0), p(7.5, 9.0), p(10.5, 12.0), p(12.5, 10.0), p(15.5, 13.5)], c, w, false);
            f.fill_circle(x + 12.0, y + 6.5, 1.5, c);
        }
        Icon::General => {
            f.stroke_circle(x + 9.0, y + 9.0, 3.0, c, w);
            for i in 0..8 {
                let a = i as f32 * std::f32::consts::FRAC_PI_4;
                let (s, co) = a.sin_cos();
                f.line(x + 9.0 + co * 5.5, y + 9.0 + s * 5.5, x + 9.0 + co * 8.0, y + 9.0 + s * 8.0, c, 2.2);
            }
        }
        Icon::Codes => {
            f.polyline(&[p(6.0, 4.5), p(1.5, 9.0), p(6.0, 13.5)], c, w, false);
            f.polyline(&[p(12.0, 4.5), p(16.5, 9.0), p(12.0, 13.5)], c, w, false);
            f.line(x + 10.5, y + 3.0, x + 7.5, y + 15.0, c, w);
        }
    }
}

/// Logotipo de Crosshair T1: una mira roja dentro de un cuadrado redondeado.
pub fn draw_logo(f: &mut Frame, x: f32, y: f32, size: f32) {
    let k = size / 32.0;
    f.fill_round(R::new(x, y, size, size), 9.0 * k, Col::rgb(30, 14, 17));
    f.stroke_round(R::new(x, y, size, size), 9.0 * k, ACCENT.with_alpha(90), 1.0);
    let (cx, cy) = (x + size / 2.0, y + size / 2.0);
    f.stroke_circle(cx, cy, 8.0 * k, ACCENT, 2.2 * k);
    for (dx, dy) in [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)] {
        f.line(cx + dx * 4.0 * k, cy + dy * 4.0 * k, cx + dx * 12.0 * k, cy + dy * 12.0 * k, ACCENT, 2.2 * k);
    }
    f.fill_circle(cx, cy, 1.6 * k, ACCENT);
}
