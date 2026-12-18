// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Modelo de la mira, dibujo y códigos de Crosshair T1 y de CS2.
//! No depende de Windows: se prueba en cualquier sistema con `cargo test`.

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Rgb { r, g, b }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Shape {
    #[default]
    Cross = 0,
    Dot = 1,
    Circle = 2,
    CrossCircle = 3,
    Image = 4,
}

impl Shape {
    pub fn from_index(i: i32) -> Shape {
        match i {
            1 => Shape::Dot,
            2 => Shape::Circle,
            3 => Shape::CrossCircle,
            4 => Shape::Image,
            _ => Shape::Cross,
        }
    }
    pub fn has_cross(self) -> bool {
        matches!(self, Shape::Cross | Shape::CrossCircle)
    }
    pub fn has_circle(self) -> bool {
        matches!(self, Shape::Circle | Shape::CrossCircle)
    }
}

/// Todas las medidas están en píxeles reales de la pantalla.
#[derive(Clone, Debug, PartialEq)]
pub struct Crosshair {
    pub shape: Shape,
    /// Largo de cada brazo.
    pub length: i32,
    /// Grosor de brazos, anillo y punto central.
    pub thickness: i32,
    /// Distancia del centro al inicio de cada brazo (puede ser negativa).
    pub gap: i32,
    /// Diámetro cuando la forma es "punto".
    pub dot_size: i32,
    /// Radio del círculo.
    pub radius: i32,
    /// Grados (0-90).
    pub rotation: i32,
    pub t_style: bool,
    pub center_dot: bool,
    pub color: Rgb,
    /// 0-255.
    pub alpha: i32,
    pub outline: bool,
    pub outline_thickness: i32,
    pub outline_color: Rgb,
    /// Brillo (bloom): un halo suave del mismo color alrededor de la mira. Solo es dibujo.
    pub glow: bool,
    /// Píxeles que se extiende el halo (2-30).
    pub glow_size: i32,
    /// Intensidad en % (10-100).
    pub glow_strength: i32,
    /// Forma "imagen": un PNG propio. `render` no lo carga (lo hace la parte de Windows) y, si no hay
    /// imagen, dibuja un punto.
    pub image_path: String,
    /// Escala de la imagen en %.
    pub image_scale: i32,
    // Valores de CS2 que no afectan al dibujo, pero se conservan al exportar.
    pub cs2_style: i32,
    pub cs2_follow_recoil: bool,
    pub cs2_deployed_gap: bool,
}

impl Default for Crosshair {
    fn default() -> Self {
        Crosshair {
            shape: Shape::Cross,
            length: 6,
            thickness: 2,
            gap: 3,
            dot_size: 4,
            radius: 12,
            rotation: 0,
            t_style: false,
            center_dot: false,
            color: Rgb::new(0, 255, 0),
            alpha: 255,
            outline: true,
            outline_thickness: 1,
            outline_color: Rgb::new(0, 0, 0),
            glow: false,
            glow_size: 6,
            glow_strength: 60,
            image_path: String::new(),
            image_scale: 100,
            cs2_style: 4,
            cs2_follow_recoil: false,
            cs2_deployed_gap: false,
        }
    }
}

/// Imagen BGRA premultiplicada (0xAARRGGBB) de lado impar; el centro de la mira está en (center, center).
#[derive(Clone, Debug, Default)]
pub struct Canvas {
    pub side: i32,
    pub half: i32,
    pub center: f32,
    pub px: Vec<u32>,
}

// ---------- Dibujo ----------

/// Distancia con signo a una caja (negativo = dentro). Con `round`, la distancia fuera de la caja es euclídea
/// (esquinas redondeadas), para que el brillo sea un halo suave y no un cuadrado. La mira usa la distancia
/// simple, que deja las esquinas nítidas.
fn box_dist(px: f32, py: f32, cx: f32, cy: f32, hx: f32, hy: f32, round: bool) -> f32 {
    let qx = (px - cx).abs() - hx;
    let qy = (py - cy).abs() - hy;
    if !round || qx <= 0.0 || qy <= 0.0 {
        return qx.max(qy);
    }
    qx.hypot(qy)
}

fn coverage(d: f32) -> f32 {
    (0.5 - d).clamp(0.0, 1.0)
}

fn shape_dist(c: &Crosshair, px: f32, py: f32, cos_a: f32, sin_a: f32, round: bool) -> f32 {
    let x = px * cos_a + py * sin_a;
    let y = -px * sin_a + py * cos_a;
    let mut d = 1e9_f32;
    let ht = c.thickness as f32 * 0.5;
    if c.shape.has_cross() {
        let hl = c.length as f32 * 0.5;
        let mid = c.gap as f32 + hl;
        d = d.min(box_dist(x, y, -mid, 0.0, hl, ht, round));
        d = d.min(box_dist(x, y, mid, 0.0, hl, ht, round));
        d = d.min(box_dist(x, y, 0.0, mid, ht, hl, round));
        if !c.t_style {
            d = d.min(box_dist(x, y, 0.0, -mid, ht, hl, round));
        }
    }
    if c.shape.has_circle() {
        d = d.min((x.hypot(y) - c.radius as f32).abs() - ht);
    }
    if c.shape == Shape::Dot {
        d = d.min(x.hypot(y) - c.dot_size as f32 * 0.5);
    } else if c.center_dot {
        d = d.min(box_dist(x, y, 0.0, 0.0, ht, ht, round));
    }
    d
}

/// Dibuja la mira con antialiasing en un lienzo nuevo.
pub fn render(c: &Crosshair) -> Canvas {
    if c.shape == Shape::Image {
        let dot = Crosshair { shape: Shape::Dot, ..c.clone() };
        return render(&dot);
    }
    let ht = c.thickness as f32 * 0.5;
    let mut extent = 1.0_f32;
    if c.shape.has_cross() {
        let reach = c.gap.abs().max(c.gap + c.length) as f32;
        extent = extent.max(reach.hypot(ht) + if c.rotation != 0 { ht } else { 0.0 });
    }
    if c.shape.has_circle() {
        extent = extent.max(c.radius as f32 + ht);
    }
    if c.shape == Shape::Dot {
        extent = extent.max(c.dot_size as f32 * 0.5);
    } else if c.center_dot {
        extent = extent.max(ht * 1.5);
    }
    if c.outline {
        extent += c.outline_thickness as f32;
    }
    let edge = if c.outline { c.outline_thickness as f32 } else { 0.0 };
    let glow_size = c.glow_size.clamp(2, 30) as f32;
    let glow_strength = c.glow_strength.clamp(10, 100) as f32 / 100.0;
    if c.glow {
        extent += glow_size * 1.25;
    }

    let half = extent.ceil() as i32 + 2;
    let side = half * 2 + 1;
    // Con ancho impar el centro cae en el medio de un píxel y los bordes quedan nítidos.
    let stroke = if c.shape == Shape::Dot { c.dot_size } else { c.thickness };
    let center = half as f32 + if stroke % 2 != 0 { 0.5 } else { 0.0 };
    let mut px = vec![0u32; (side * side) as usize];

    let angle = (c.rotation as f32).to_radians();
    let (sin_a, cos_a) = angle.sin_cos();
    let opacity = c.alpha.clamp(0, 255) as f32 / 255.0;
    let (fr, fg, fb) = (c.color.r as f32 / 255.0, c.color.g as f32 / 255.0, c.color.b as f32 / 255.0);
    let (or, og, ob) =
        (c.outline_color.r as f32 / 255.0, c.outline_color.g as f32 / 255.0, c.outline_color.b as f32 / 255.0);
    let to8 = |v: f32| -> u32 { ((v * opacity).clamp(0.0, 1.0) * 255.0).round() as u32 };

    for y in 0..side {
        for x in 0..side {
            let sx = x as f32 + 0.5 - center;
            let sy = y as f32 + 0.5 - center;
            let d = shape_dist(c, sx, sy, cos_a, sin_a, false);
            let af = coverage(d);
            let ao = if c.outline { coverage(d - c.outline_thickness as f32) } else { 0.0 };
            let mut a = af + ao * (1.0 - af);
            let mut r = fr * af + or * ao * (1.0 - af);
            let mut g = fg * af + og * ao * (1.0 - af);
            let mut b = fb * af + ob * ao * (1.0 - af);
            if c.glow {
                // Halo detrás de la mira que se apaga con la distancia (curva gaussiana).
                let gd = if d > edge { shape_dist(c, sx, sy, cos_a, sin_a, true) } else { d };
                let t = (gd - edge).max(0.0) / glow_size;
                let ga = if t < 1.25 { glow_strength * (-3.0 * t * t).exp() } else { 0.0 };
                let under = ga * (1.0 - a);
                a += under;
                r += fr * under;
                g += fg * under;
                b += fb * under;
            }
            if a <= 0.0 {
                continue;
            }
            px[(y * side + x) as usize] = (to8(a) << 24) | (to8(r) << 16) | (to8(g) << 8) | to8(b);
        }
    }
    Canvas { side, half, center, px }
}

// ---------- Códigos de Crosshair T1 ----------

const B64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
// Versión 1: 19 bytes. Versión 2: añade el brillo (2 bytes más). Sin brillo se sigue escribiendo la versión 1
// para que versiones anteriores de la app lean el código.
const T1_VERSION: u8 = 1;
const T1_BYTES: usize = 19;
const T1_VERSION_GLOW: u8 = 2;
const T1_BYTES_GLOW: usize = 21;

fn t1_sum(b: &[u8]) -> u32 {
    let mut sum = 0u32;
    for &v in &b[..b.len() - 2] {
        sum = (sum.wrapping_mul(31).wrapping_add(v as u32)) & 0xFFFF;
    }
    sum
}

fn u8_in(v: i32, lo: i32, hi: i32) -> u8 {
    (v.clamp(lo, hi) - lo) as u8
}

fn without_spaces(input: &str) -> String {
    input.chars().filter(|c| !matches!(c, ' ' | '\t' | '\r' | '\n')).collect()
}

/// Código "T1-xxxx": guarda todo lo que se dibuja salvo la imagen.
pub fn encode_t1(c: &Crosshair) -> String {
    let shape = if c.shape == Shape::Image { Shape::Cross } else { c.shape };
    let mut b = [
        if c.glow { T1_VERSION_GLOW } else { T1_VERSION },
        shape as u8,
        u8_in(c.length, 0, 200),
        u8_in(c.thickness, 1, 50),
        u8_in(c.gap, -50, 200),
        u8_in(c.dot_size, 1, 100),
        u8_in(c.radius, 1, 200),
        u8_in(c.rotation, 0, 90),
        (c.t_style as u8) | ((c.center_dot as u8) << 1) | ((c.outline as u8) << 2),
        c.color.r,
        c.color.g,
        c.color.b,
        u8_in(c.alpha, 0, 255),
        u8_in(c.outline_thickness, 1, 10),
        c.outline_color.r,
        c.outline_color.g,
        c.outline_color.b,
        0,
        0,
        0,
        0,
    ];
    let mut n = T1_BYTES;
    if c.glow {
        n = T1_BYTES_GLOW;
        b[17] = u8_in(c.glow_size, 2, 30);
        b[18] = u8_in(c.glow_strength, 10, 100);
    }
    let sum = t1_sum(&b[..n]);
    b[n - 2] = (sum >> 8) as u8;
    b[n - 1] = sum as u8;

    let mut out = String::from("T1-");
    let mut acc = 0u32;
    let mut bits = 0;
    for &v in &b[..n] {
        acc = (acc << 8) | v as u32;
        bits += 8;
        while bits >= 6 {
            bits -= 6;
            out.push(B64[((acc >> bits) & 63) as usize] as char);
        }
    }
    if bits > 0 {
        out.push(B64[((acc << (6 - bits)) & 63) as usize] as char);
    }
    out
}

/// Solo cambia los campos del dibujo; lo demás (imagen, valores de CS2) se toma de `base`.
pub fn decode_t1(input: &str, base: &Crosshair) -> Option<Crosshair> {
    let code = without_spaces(input);
    let bytes = code.as_bytes();
    if bytes.len() < 3 || !(bytes[0] == b'T' || bytes[0] == b't') || bytes[1] != b'1' || bytes[2] != b'-' {
        return None;
    }
    let mut b = Vec::new();
    let mut acc = 0u32;
    let mut bits = 0;
    for &ch in &bytes[3..] {
        let pos = B64.iter().position(|&x| x == ch)? as u32;
        acc = (acc << 6) | pos;
        bits += 6;
        if bits >= 8 {
            bits -= 8;
            b.push((acc >> bits) as u8);
        }
    }
    let glow = b.len() == T1_BYTES_GLOW && b[0] == T1_VERSION_GLOW;
    let plain = b.len() == T1_BYTES && b[0] == T1_VERSION;
    if (!glow && !plain) || b[1] > Shape::CrossCircle as u8 {
        return None;
    }
    let n = b.len();
    let sum = t1_sum(&b);
    if b[n - 2] != (sum >> 8) as u8 || b[n - 1] != sum as u8 {
        return None;
    }
    let mut c = base.clone();
    c.shape = Shape::from_index(b[1] as i32);
    c.length = (b[2] as i32).min(200);
    c.thickness = (b[3] as i32 + 1).min(50);
    c.gap = (b[4] as i32 - 50).min(200);
    c.dot_size = (b[5] as i32 + 1).min(100);
    c.radius = (b[6] as i32 + 1).min(200);
    c.rotation = (b[7] as i32).min(90);
    c.t_style = b[8] & 1 != 0;
    c.center_dot = b[8] & 2 != 0;
    c.outline = b[8] & 4 != 0;
    c.color = Rgb::new(b[9], b[10], b[11]);
    c.alpha = b[12] as i32;
    c.outline_thickness = (b[13] as i32 + 1).min(10);
    c.outline_color = Rgb::new(b[14], b[15], b[16]);
    c.glow = glow;
    if glow {
        c.glow_size = (b[17] as i32 + 2).min(30);
        c.glow_strength = (b[18] as i32 + 10).min(100);
    }
    Some(c)
}

// ---------- Códigos de CS2 ("CSGO-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx") ----------

#[derive(Clone, Debug, PartialEq)]
pub struct Cs2Crosshair {
    pub gap: f32,
    pub outline: f32,
    pub red: i32,
    pub green: i32,
    pub blue: i32,
    pub alpha: i32,
    pub split_distance: i32,
    pub follow_recoil: bool,
    pub fixed_gap: f32,
    /// 0 rojo, 1 verde, 2 amarillo, 3 azul, 4 cian, 5 personalizado.
    pub color: i32,
    pub outline_enabled: bool,
    pub inner_split_alpha: f32,
    pub outer_split_alpha: f32,
    pub split_size_ratio: f32,
    pub thickness: f32,
    pub center_dot: bool,
    pub deployed_weapon_gap: bool,
    pub alpha_enabled: bool,
    pub t_style: bool,
    pub style: i32,
    pub length: f32,
}

impl Default for Cs2Crosshair {
    fn default() -> Self {
        Cs2Crosshair {
            gap: 1.0,
            outline: 1.0,
            red: 50,
            green: 250,
            blue: 50,
            alpha: 200,
            split_distance: 3,
            follow_recoil: false,
            fixed_gap: 3.0,
            color: 1,
            outline_enabled: false,
            inner_split_alpha: 0.0,
            outer_split_alpha: 1.0,
            split_size_ratio: 1.0,
            thickness: 0.5,
            center_dot: false,
            deployed_weapon_gap: false,
            alpha_enabled: true,
            t_style: false,
            style: 4,
            length: 5.0,
        }
    }
}

pub const CS2_COLORS: [Rgb; 5] = [
    Rgb::new(250, 50, 50),
    Rgb::new(50, 250, 50),
    Rgb::new(250, 250, 50),
    Rgb::new(50, 50, 250),
    Rgb::new(50, 250, 250),
];

const DICTIONARY: &[u8; 57] = b"ABCDEFGHJKLMNOPQRSTUVWXYZabcdefhijkmnopqrstuvwxyz23456789";
const BASE: u32 = 57;
const CS2_BYTES: usize = 18;
const CS2_CHARS: usize = 25;

pub fn decode_cs2(input: &str) -> Option<Cs2Crosshair> {
    let code = without_spaces(input);
    let rest = code.strip_prefix("CSGO")?;
    let body: Vec<u8> = rest.bytes().filter(|&c| c != b'-').collect();
    if body.len() != CS2_CHARS {
        return None;
    }
    // Número en base 57 (los caracteres van del menos al más significativo) a 18 bytes big-endian.
    let mut bytes = [0u8; CS2_BYTES];
    for &ch in body.iter().rev() {
        let mut carry = DICTIONARY.iter().position(|&x| x == ch)? as u32;
        for j in (0..CS2_BYTES).rev() {
            let v = bytes[j] as u32 * BASE + carry;
            bytes[j] = (v & 0xFF) as u8;
            carry = v >> 8;
        }
        if carry != 0 {
            return None;
        }
    }
    let sum: u32 = bytes[1..].iter().map(|&v| v as u32).sum();
    if bytes[0] != (sum & 0xFF) as u8 {
        return None;
    }
    let i8v = |v: u8| v as i8 as f32;
    Some(Cs2Crosshair {
        gap: i8v(bytes[2]) / 10.0,
        outline: bytes[3] as f32 / 2.0,
        red: bytes[4] as i32,
        green: bytes[5] as i32,
        blue: bytes[6] as i32,
        alpha: bytes[7] as i32,
        split_distance: (bytes[8] & 7) as i32,
        follow_recoil: bytes[8] & 0x80 != 0,
        fixed_gap: i8v(bytes[9]) / 10.0,
        color: (bytes[10] & 7) as i32,
        outline_enabled: bytes[10] & 8 != 0,
        inner_split_alpha: (bytes[10] >> 4) as f32 / 10.0,
        outer_split_alpha: (bytes[11] & 0xF) as f32 / 10.0,
        split_size_ratio: (bytes[11] >> 4) as f32 / 10.0,
        thickness: bytes[12] as f32 / 10.0,
        center_dot: bytes[13] & 0x10 != 0,
        deployed_weapon_gap: bytes[13] & 0x20 != 0,
        alpha_enabled: bytes[13] & 0x40 != 0,
        t_style: bytes[13] & 0x80 != 0,
        style: ((bytes[13] & 0xF) >> 1) as i32,
        length: bytes[14] as f32 / 10.0,
    })
}

pub fn encode_cs2(c: &Cs2Crosshair) -> String {
    let tenths = |v: f32| (v * 10.0).round() as i32;
    let mut bytes = [0u8; CS2_BYTES];
    bytes[1] = 1;
    bytes[2] = (tenths(c.gap) & 0xFF) as u8;
    bytes[3] = ((c.outline * 2.0).round() as i32).clamp(0, 255) as u8;
    bytes[4] = c.red.clamp(0, 255) as u8;
    bytes[5] = c.green.clamp(0, 255) as u8;
    bytes[6] = c.blue.clamp(0, 255) as u8;
    bytes[7] = c.alpha.clamp(0, 255) as u8;
    bytes[8] = ((c.split_distance & 7) | if c.follow_recoil { 0x80 } else { 0 }) as u8;
    bytes[9] = (tenths(c.fixed_gap) & 0xFF) as u8;
    bytes[10] =
        ((c.color & 7) | if c.outline_enabled { 8 } else { 0 } | (tenths(c.inner_split_alpha).clamp(0, 15) << 4)) as u8;
    bytes[11] = (tenths(c.outer_split_alpha).clamp(0, 15) | (tenths(c.split_size_ratio).clamp(0, 15) << 4)) as u8;
    bytes[12] = tenths(c.thickness).clamp(0, 255) as u8;
    bytes[13] = (((c.style & 7) << 1)
        | if c.center_dot { 0x10 } else { 0 }
        | if c.deployed_weapon_gap { 0x20 } else { 0 }
        | if c.alpha_enabled { 0x40 } else { 0 }
        | if c.t_style { 0x80 } else { 0 }) as u8;
    bytes[14] = tenths(c.length).clamp(0, 255) as u8;
    let sum: u32 = bytes[1..].iter().map(|&v| v as u32).sum();
    bytes[0] = (sum & 0xFF) as u8;

    // 18 bytes big-endian a 25 dígitos en base 57, del menos significativo al más.
    let mut chars = Vec::with_capacity(CS2_CHARS);
    for _ in 0..CS2_CHARS {
        let mut rem = 0u32;
        for b in bytes.iter_mut() {
            let v = (rem << 8) | *b as u32;
            *b = (v / BASE) as u8;
            rem = v % BASE;
        }
        chars.push(DICTIONARY[rem as usize]);
    }
    let mut out = String::from("CSGO");
    for chunk in chars.chunks(5) {
        out.push('-');
        out.push_str(std::str::from_utf8(chunk).unwrap_or_default());
    }
    out
}

/// CS2 escala la mira con la altura de la pantalla, tomando 480 píxeles como referencia.
pub fn from_cs2(cs: &Cs2Crosshair, screen_height: i32, base: &Crosshair) -> Crosshair {
    let scale = screen_height.max(1) as f32 / 480.0;
    let mut c = base.clone();
    c.shape = Shape::Cross;
    c.rotation = 0;
    c.thickness = ((cs.thickness * scale).round() as i32).clamp(1, 30);
    c.length = ((cs.length * scale).round() as i32).clamp(0, 100);
    c.gap = (((cs.gap + 4.0) * scale).round() as i32).clamp(-30, 100);
    c.t_style = cs.t_style;
    c.center_dot = cs.center_dot;
    c.color = if (0..5).contains(&cs.color) {
        CS2_COLORS[cs.color as usize]
    } else {
        Rgb::new(cs.red as u8, cs.green as u8, cs.blue as u8)
    };
    c.alpha = if cs.alpha_enabled { cs.alpha } else { 255 };
    c.outline = cs.outline_enabled;
    c.outline_thickness = (cs.outline.round() as i32).clamp(1, 5);
    c.outline_color = Rgb::new(0, 0, 0);
    c.cs2_style = cs.style;
    c.cs2_follow_recoil = cs.follow_recoil;
    c.cs2_deployed_gap = cs.deployed_weapon_gap;
    if c.length == 0 {
        // Solo punto central: en CS2 es una mira sin brazos.
        c.shape = Shape::Dot;
        c.dot_size = c.thickness;
        c.length = base.length;
    }
    c
}

pub fn to_cs2(c: &Crosshair, screen_height: i32) -> Cs2Crosshair {
    let scale = screen_height.max(1) as f32 / 480.0;
    let units = |px: i32| (px as f32 / scale * 10.0).round() / 10.0;
    let mut cs = Cs2Crosshair::default();
    if c.shape == Shape::Dot {
        cs.length = 0.0;
        cs.thickness = units(c.dot_size).max(0.1);
        cs.center_dot = true;
        cs.gap = 0.0;
        cs.t_style = false;
    } else {
        cs.length = units(c.length).min(25.5);
        cs.thickness = units(c.thickness).max(0.1);
        cs.gap = (units(c.gap) - 4.0).clamp(-12.8, 12.7);
        cs.center_dot = c.center_dot;
        cs.t_style = c.t_style;
    }
    cs.color = CS2_COLORS.iter().position(|&k| k == c.color).map_or(5, |i| i as i32);
    cs.red = c.color.r as i32;
    cs.green = c.color.g as i32;
    cs.blue = c.color.b as i32;
    cs.alpha = c.alpha;
    cs.alpha_enabled = c.alpha < 255;
    cs.outline_enabled = c.outline;
    cs.outline = c.outline_thickness as f32;
    cs.style = c.cs2_style;
    cs.follow_recoil = c.cs2_follow_recoil;
    cs.deployed_weapon_gap = c.cs2_deployed_gap;
    cs
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Vector {
        code: &'static str,
        gap: f32,
        outline: f32,
        rgba: [i32; 4],
        split_distance: i32,
        follow_recoil: bool,
        fixed_gap: f32,
        color: i32,
        outline_enabled: bool,
        split: [f32; 3],
        thickness: f32,
        flags: [bool; 4], // centerDot, deployedWeaponGap, alphaEnabled, tStyle
        style: i32,
        length: f32,
    }

    // Vectores generados con la biblioteca de referencia csgo-sharecode (los mismos que las pruebas en C++).
    #[rustfmt::skip]
    const VECTORS: &[Vector] = &[
        Vector { code: "CSGO-uVhrP-hUTaH-4At7P-3sMQX-zNxoO", gap: -3.4, outline: 3.0, rgba: [0, 0, 0, 0], split_distance: 0, follow_recoil: false, fixed_gap: -3.8, color: 2, outline_enabled: false, split: [0.0, 0.8, 0.4], thickness: 4.0, flags: [false, false, false, false], style: 4, length: 16.0 },
        Vector { code: "CSGO-esvXn-YUNfy-KEBmm-KiKWX-ohoUE", gap: -2.2, outline: 3.0, rgba: [0, 0, 64, 0], split_distance: 0, follow_recoil: false, fixed_gap: 1.0, color: 4, outline_enabled: false, split: [0.4, 0.8, 0.4], thickness: 3.2, flags: [false, false, false, false], style: 3, length: 8.8 },
        Vector { code: "CSGO-DYBv2-OjxQm-hfmCX-xhx9M-NQQmH", gap: 1.0, outline: 3.0, rgba: [0, 0, 0, 64], split_distance: 0, follow_recoil: false, fixed_gap: -3.8, color: 4, outline_enabled: false, split: [0.2, 0.2, 0.0], thickness: 0.0, flags: [false, false, false, false], style: 0, length: 4.0 },
        Vector { code: "CSGO-mm9OF-HpqN6-iNvam-v5ax3-hRDRE", gap: 1.0, outline: 0.5, rgba: [0, 64, 0, 64], split_distance: 0, follow_recoil: false, fixed_gap: 1.4, color: 2, outline_enabled: false, split: [0.0, 0.6, 0.0], thickness: 2.0, flags: [false, false, false, false], style: 3, length: 13.6 },
        Vector { code: "CSGO-6j2A5-FThbh-5yycp-a4kuP-7tXsO", gap: -4.6, outline: 2.5, rgba: [0, 0, 0, 0], split_distance: 0, follow_recoil: false, fixed_gap: 4.2, color: 0, outline_enabled: false, split: [0.6, 0.0, 0.0], thickness: 4.8, flags: [false, false, false, false], style: 0, length: 7.2 },
        Vector { code: "CSGO-pZCLo-kjziD-xXBLd-FfCXS-ZbatH", gap: 3.1, outline: 1.5, rgba: [192, 0, 0, 0], split_distance: 0, follow_recoil: false, fixed_gap: 4.6, color: 0, outline_enabled: false, split: [0.8, 0.2, 0.2], thickness: 1.6, flags: [false, false, false, false], style: 4, length: 17.6 },
        Vector { code: "CSGO-WsnnD-eHaMw-QNDf9-oxuDh-ydOUD", gap: -2.2, outline: 1.0, rgba: [50, 250, 50, 200], split_distance: 3, follow_recoil: true, fixed_gap: 3.0, color: 1, outline_enabled: true, split: [0.0, 1.0, 1.0], thickness: 0.6, flags: [false, true, true, false], style: 2, length: 10.0 },
    ];

    fn near(a: f32, b: f32) -> bool {
        (a - b).abs() < 0.001
    }

    #[test]
    fn cs2_vectors() {
        for v in VECTORS {
            let c = decode_cs2(v.code).unwrap_or_else(|| panic!("decodificar {}", v.code));
            assert!(near(c.gap, v.gap) && near(c.outline, v.outline) && near(c.fixed_gap, v.fixed_gap), "{}", v.code);
            assert_eq!([c.red, c.green, c.blue, c.alpha], v.rgba, "{}", v.code);
            assert_eq!((c.split_distance, c.follow_recoil, c.color), (v.split_distance, v.follow_recoil, v.color));
            assert_eq!(c.outline_enabled, v.outline_enabled);
            assert_eq!([c.center_dot, c.deployed_weapon_gap, c.alpha_enabled, c.t_style], v.flags, "{}", v.code);
            assert_eq!(c.style, v.style);
            assert!(near(c.inner_split_alpha, v.split[0]) && near(c.outer_split_alpha, v.split[1]));
            assert!(near(c.split_size_ratio, v.split[2]) && near(c.thickness, v.thickness) && near(c.length, v.length));
            assert_eq!(encode_cs2(&c), v.code);
        }
        assert!(decode_cs2("CSGO-WsnnD-eHaMw-QNDf9-oxuDh-ydOUE").is_none(), "suma incorrecta");
        assert!(decode_cs2("hola").is_none());
    }

    #[test]
    fn cs2_round_trip_1080p() {
        let mine = Crosshair {
            length: 9,
            thickness: 2,
            gap: 2,
            t_style: true,
            center_dot: true,
            color: Rgb::new(12, 200, 240),
            alpha: 180,
            ..Crosshair::default()
        };
        let cs = decode_cs2(&encode_cs2(&to_cs2(&mine, 1080))).expect("ida y vuelta");
        let back = from_cs2(&cs, 1080, &Crosshair::default());
        assert_eq!((back.length, back.thickness, back.gap), (9, 2, 2));
        assert!(back.t_style && back.center_dot && back.color == mine.color && back.alpha == 180);
    }

    fn sample_t1() -> Crosshair {
        Crosshair {
            shape: Shape::CrossCircle,
            length: 14,
            thickness: 3,
            gap: -4,
            radius: 22,
            rotation: 45,
            center_dot: true,
            outline: false,
            color: Rgb::new(255, 20, 147),
            alpha: 200,
            outline_thickness: 2,
            outline_color: Rgb::new(10, 20, 30),
            ..Crosshair::default()
        }
    }

    #[test]
    fn t1_round_trip() {
        let t1 = sample_t1();
        let code = encode_t1(&t1);
        let back = decode_t1(&code, &Crosshair::default()).expect("T1 decodificar");
        assert_eq!(back.shape, t1.shape);
        assert_eq!((back.length, back.thickness, back.gap, back.radius, back.rotation), (14, 3, -4, 22, 45));
        assert!(back.center_dot && !back.outline && !back.t_style);
        assert_eq!(
            (back.color, back.alpha, back.outline_thickness, back.outline_color),
            (t1.color, 200, 2, t1.outline_color)
        );
        let mut broken = code.clone().into_bytes();
        broken[5] = if broken[5] == b'A' { b'B' } else { b'A' };
        assert!(decode_t1(std::str::from_utf8(&broken).unwrap(), &Crosshair::default()).is_none());
        assert!(decode_t1("CSGO-WsnnD-eHaMw-QNDf9-oxuDh-ydOUD", &Crosshair::default()).is_none());
        assert_eq!(code.len(), 29, "sin brillo sigue en la versión 1");
        assert!(!back.glow);
    }

    #[test]
    fn t1_codes_match_cpp_version() {
        // Mismo código que genera la versión en C++ (compatibilidad entre versiones de la app).
        let mut c = Crosshair::default();
        assert_eq!(encode_t1(&c), "T1-AQAGATUDCwAEAP8A_wAAAABHhQ");
        c.glow = true;
        assert_eq!(encode_t1(&c), "T1-AgAGATUDCwAEAP8A_wAAAAAEMty0");
        assert_eq!(encode_cs2(&to_cs2(&c, 1440)), "CSGO-qewoy-EN6uB-fZuSs-8vNOy-tDu8O");
    }

    #[test]
    fn glow_travels_and_draws_halo() {
        let glow = Crosshair { glow: true, glow_size: 9, glow_strength: 70, ..sample_t1() };
        let code = encode_t1(&glow);
        let back = decode_t1(&code, &Crosshair::default()).expect("brillo");
        assert!(back.glow && back.glow_size == 9 && back.glow_strength == 70 && back.color == glow.color);
        let mut broken = code.into_bytes();
        broken[7] = if broken[7] == b'A' { b'B' } else { b'A' };
        assert!(decode_t1(std::str::from_utf8(&broken).unwrap(), &Crosshair::default()).is_none());

        let mut dot =
            Crosshair { shape: Shape::Dot, outline: false, color: Rgb::new(255, 0, 0), ..Crosshair::default() };
        let plain = render(&dot);
        dot.glow = true;
        let lit = render(&dot);
        assert!(lit.side > plain.side);
        // Un píxel justo fuera del punto: rojizo y semitransparente con brillo.
        let halo = lit.px[(lit.half * lit.side + lit.half + 4) as usize];
        let (a, r, g) = (halo >> 24, (halo >> 16) & 255, (halo >> 8) & 255);
        assert!(a > 0 && a < 255 && r == a && g == 0);
    }

    #[test]
    fn render_is_centered_and_symmetric() {
        let mine = Crosshair { length: 9, thickness: 3, gap: 2, center_dot: true, ..Crosshair::default() };
        let c = render(&mine);
        let h = c.half;
        assert!(c.side % 2 == 1 && c.px[(h * c.side + h) as usize] != 0);
        for y in 0..c.side {
            for x in 0..c.side {
                assert_eq!(c.px[(y * c.side + x) as usize], c.px[(y * c.side + c.side - 1 - x) as usize]);
            }
        }
    }
}
