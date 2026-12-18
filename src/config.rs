// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Ajustes, plantillas, atajos y el archivo crosshair.ini (el mismo formato que la versión 1, escrita en C++).
//! No depende de Windows: la lectura y escritura del disco la hace `win::app`.

use crate::crosshair::{Crosshair, Rgb, Shape};
use crate::i18n::tr;

pub const PROFILE_COUNT: usize = 5;
/// Versión de docs/legal. Si se sube, la app vuelve a pedir que se acepten los términos.
/// 2: actualizaciones opcionales; 3: Microsoft Store.
pub const TERMS_VERSION: i32 = 3;
pub const APP_TITLE: &str = "Crosshair T1";

// Modificadores de RegisterHotKey y teclas virtuales de Windows (valores fijos de la API).
pub const MOD_ALT: u32 = 0x1;
pub const MOD_CONTROL: u32 = 0x2;
pub const MOD_SHIFT: u32 = 0x4;
pub const MOD_WIN: u32 = 0x8;
pub const VK_F1: u32 = 0x70;
pub const VK_F8: u32 = 0x77;
pub const VK_F24: u32 = 0x87;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hotkey {
    pub mods: u32,
    /// 0 = sin atajo.
    pub vk: u32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    pub profiles: [Crosshair; PROFILE_COUNT],
    pub active: usize,
    pub visible: bool,
    /// 0 = pantalla principal; 1.. = resto en orden.
    pub monitor: i32,
    pub offset_x: i32,
    pub offset_y: i32,
    pub toggle_key: Hotkey,
    pub next_profile_key: Hotkey,
    /// 0 no; 1 mientras se mantiene el botón de apuntar; 2 cada pulsación alterna.
    pub hide_on_aim: i32,
    /// Botón del ratón para apuntar: 0 derecho, 1 central, 2 lateral atrás, 3 lateral adelante.
    pub aim_button: i32,
    /// 0 automático (el de Windows), 1 español, 2 inglés.
    pub language: i32,
    /// Fondo de la ventana de configuración: 0 liso, 1 mira T1, 2 imagen propia.
    pub background: i32,
    pub background_path: String,
    /// % de negro encima del fondo para que el texto se lea bien.
    pub background_dim: i32,
    /// Versión de los términos y la privacidad que aceptó el usuario (0 = ninguna).
    pub terms_accepted: i32,
    /// Actualizaciones desde GitHub: 0 sin decidir, 1 activadas, 2 desactivadas.
    pub updates: i32,
    /// Última comprobación (segundos Unix).
    pub updates_last_check: i64,
}

impl Settings {
    pub fn current(&self) -> &Crosshair {
        &self.profiles[self.active.min(PROFILE_COUNT - 1)]
    }
    pub fn current_mut(&mut self) -> &mut Crosshair {
        &mut self.profiles[self.active.min(PROFILE_COUNT - 1)]
    }
}

impl Default for Settings {
    fn default() -> Self {
        let p = presets();
        Settings {
            profiles: [
                p[0].crosshair.clone(),
                p[2].crosshair.clone(),
                p[3].crosshair.clone(),
                p[4].crosshair.clone(),
                p[5].crosshair.clone(),
            ],
            active: 0,
            visible: true,
            monitor: 0,
            offset_x: 0,
            offset_y: 0,
            toggle_key: Hotkey { mods: 0, vk: VK_F8 },
            next_profile_key: Hotkey::default(),
            hide_on_aim: 0,
            aim_button: 0,
            language: 0,
            background: 1,
            background_path: String::new(),
            background_dim: 60,
            terms_accepted: 0,
            updates: 0,
            updates_last_check: 0,
        }
    }
}

// ---------- Plantillas ----------

pub struct Preset {
    pub name: &'static str,
    pub name_en: &'static str,
    pub crosshair: Crosshair,
}

impl Preset {
    pub fn label(&self) -> &'static str {
        tr(self.name, self.name_en)
    }
}

fn make(shape: Shape, color: Rgb, length: i32, thickness: i32, gap: i32) -> Crosshair {
    Crosshair { shape, color, length, thickness, gap, ..Crosshair::default() }
}

pub fn presets() -> Vec<Preset> {
    let p = |name, name_en, crosshair| Preset { name, name_en, crosshair };
    vec![
        p("Clásica", "Classic", make(Shape::Cross, Rgb::new(0, 255, 0), 6, 2, 3)),
        p("Compacta", "Compact", make(Shape::Cross, Rgb::new(0, 255, 255), 4, 2, 1)),
        p("Punto", "Dot", Crosshair { dot_size: 4, ..make(Shape::Dot, Rgb::new(255, 255, 255), 6, 2, 3) }),
        p(
            "Círculo y punto",
            "Ring and dot",
            Crosshair { radius: 12, center_dot: true, ..make(Shape::Circle, Rgb::new(255, 255, 255), 6, 2, 3) },
        ),
        p("Estilo T", "T style", Crosshair { t_style: true, ..make(Shape::Cross, Rgb::new(255, 255, 0), 7, 2, 3) }),
        p("Cruz en X", "X cross", Crosshair { rotation: 45, ..make(Shape::Cross, Rgb::new(255, 0, 255), 6, 2, 4) }),
        p(
            "Mira completa",
            "Full reticle",
            Crosshair { radius: 16, ..make(Shape::CrossCircle, Rgb::new(0, 255, 0), 8, 2, 6) },
        ),
        p(
            "Punto mínimo",
            "Tiny dot",
            Crosshair { dot_size: 2, outline: false, ..make(Shape::Dot, Rgb::new(255, 60, 60), 6, 2, 3) },
        ),
        p(
            "Neón rosa",
            "Neon pink",
            Crosshair {
                center_dot: true,
                outline: false,
                glow: true,
                glow_size: 5,
                ..make(Shape::Cross, Rgb::new(255, 20, 147), 5, 1, 2)
            },
        ),
        p("Francotirador", "Sniper", make(Shape::Cross, Rgb::new(255, 255, 255), 22, 1, 0)),
        p(
            "Aro de escopeta",
            "Shotgun ring",
            Crosshair { radius: 26, center_dot: true, ..make(Shape::Circle, Rgb::new(255, 230, 0), 6, 1, 3) },
        ),
        p(
            "Retícula táctica",
            "Tactical reticle",
            Crosshair { radius: 14, center_dot: true, ..make(Shape::CrossCircle, Rgb::new(255, 60, 60), 14, 1, 6) },
        ),
    ]
}

// ---------- Colores y atajos ----------

pub fn color_hex(c: Rgb) -> String {
    format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)
}

pub fn parse_color_hex(text: &str) -> Option<Rgb> {
    let t = text.trim();
    let hex = t.strip_prefix('#').unwrap_or(t);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let v = u32::from_str_radix(hex, 16).ok()?;
    Some(Rgb::new((v >> 16) as u8, (v >> 8) as u8, v as u8))
}

const KEY_NAMES: &[(&str, u32)] = &[
    ("Insert", 0x2D),
    ("Supr", 0x2E),
    ("Inicio", 0x24),
    ("Fin", 0x23),
    ("RePag", 0x21),
    ("AvPag", 0x22),
    ("Pausa", 0x13),
    ("BloqDespl", 0x91),
    ("Espacio", 0x20),
    ("Tab", 0x09),
    ("Arriba", 0x26),
    ("Abajo", 0x28),
    ("Izquierda", 0x25),
    ("Derecha", 0x27),
    ("Num0", 0x60),
    ("Num1", 0x61),
    ("Num2", 0x62),
    ("Num3", 0x63),
    ("Num4", 0x64),
    ("Num5", 0x65),
    ("Num6", 0x66),
    ("Num7", 0x67),
    ("Num8", 0x68),
    ("Num9", 0x69),
    ("NumPor", 0x6A),
    ("NumMas", 0x6B),
    ("NumMenos", 0x6D),
    ("NumDiv", 0x6F),
    ("NumPunto", 0x6E),
];

fn key_name(vk: u32) -> String {
    if (VK_F1..=VK_F24).contains(&vk) {
        return format!("F{}", vk - VK_F1 + 1);
    }
    if (b'A' as u32..=b'Z' as u32).contains(&vk) || (b'0' as u32..=b'9' as u32).contains(&vk) {
        return char::from_u32(vk).map(String::from).unwrap_or_default();
    }
    match KEY_NAMES.iter().find(|(_, v)| *v == vk) {
        Some((name, _)) => name.to_string(),
        None => format!("VK{vk}"),
    }
}

/// Texto de un atajo, por ejemplo "Ctrl+F8". Sin atajo: "Ninguna" / "None".
pub fn hotkey_text(k: Hotkey) -> String {
    if k.vk == 0 {
        return tr("Ninguna", "None").to_string();
    }
    let mut s = String::new();
    for (bit, name) in [(MOD_CONTROL, "Ctrl+"), (MOD_ALT, "Alt+"), (MOD_SHIFT, "Shift+"), (MOD_WIN, "Win+")] {
        if k.mods & bit != 0 {
            s.push_str(name);
        }
    }
    s + &key_name(k.vk)
}

fn hotkey_ini(k: Hotkey) -> String {
    if k.vk == 0 {
        "ninguna".into()
    } else {
        let mut s = String::new();
        for (bit, name) in [(MOD_CONTROL, "Ctrl+"), (MOD_ALT, "Alt+"), (MOD_SHIFT, "Shift+"), (MOD_WIN, "Win+")] {
            if k.mods & bit != 0 {
                s.push_str(name);
            }
        }
        s + &key_name(k.vk)
    }
}

pub fn parse_hotkey(text: &str) -> Option<Hotkey> {
    let s = text.trim();
    let mut k = Hotkey::default();
    if s.is_empty() || s.eq_ignore_ascii_case("ninguna") {
        return Some(k);
    }
    for tok in s.split('+').map(str::trim).filter(|t| !t.is_empty()) {
        let low = tok.to_lowercase();
        match low.as_str() {
            "ctrl" => k.mods |= MOD_CONTROL,
            "alt" => k.mods |= MOD_ALT,
            "shift" | "mayús" | "mayus" => k.mods |= MOD_SHIFT,
            "win" => k.mods |= MOD_WIN,
            _ => {
                let b = low.as_bytes();
                if b.len() >= 2 && b[0] == b'f' && b[1].is_ascii_digit() {
                    let n: u32 = low[1..].parse().ok()?;
                    if !(1..=24).contains(&n) {
                        return None;
                    }
                    k.vk = VK_F1 + n - 1;
                } else if b.len() > 2 && low.starts_with("vk") {
                    k.vk = low[2..].parse().unwrap_or(0);
                } else if tok.chars().count() == 1 && tok.chars().all(|c| c.is_ascii_alphanumeric()) {
                    k.vk = tok.to_ascii_uppercase().as_bytes()[0] as u32;
                } else {
                    k.vk = KEY_NAMES.iter().find(|(n, _)| n.to_lowercase() == low)?.1;
                }
            }
        }
    }
    if k.vk == 0 {
        return None;
    }
    Some(k)
}

// ---------- crosshair.ini ----------

const SHAPE_KEYS: [&str; 5] = ["cruz", "punto", "circulo", "cruz_circulo", "imagen"];
const HIDE_ON_AIM_KEYS: [&str; 3] = ["no", "mantener", "alternar"];
const AIM_BUTTON_KEYS: [&str; 4] = ["derecho", "central", "lateral1", "lateral2"];
const LANGUAGE_KEYS: [&str; 3] = ["auto", "es", "en"];
const BACKGROUND_KEYS: [&str; 3] = ["liso", "mira", "imagen"];
const UPDATE_KEYS: [&str; 3] = ["preguntar", "si", "no"];

/// Archivo INI leído: secciones y claves sin distinguir mayúsculas, como GetPrivateProfileString.
pub struct Ini {
    entries: Vec<(String, String, String)>,
}

impl Ini {
    pub fn parse(text: &str) -> Ini {
        let mut entries = Vec::new();
        let mut section = String::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(name) = line.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
                section = name.trim().to_lowercase();
                continue;
            }
            if let Some((k, v)) = line.split_once('=') {
                let mut v = v.trim();
                // GetPrivateProfileString quita las comillas que rodean el valor.
                if v.len() >= 2
                    && ((v.starts_with('"') && v.ends_with('"')) || (v.starts_with('\'') && v.ends_with('\'')))
                {
                    v = &v[1..v.len() - 1];
                }
                entries.push((section.clone(), k.trim().to_lowercase(), v.to_string()));
            }
        }
        Ini { entries }
    }

    fn get(&self, section: &str, key: &str) -> Option<&str> {
        self.entries.iter().find(|(s, k, _)| s == section && k == key).map(|(_, _, v)| v.as_str())
    }
}

struct Reader<'a> {
    ini: &'a Ini,
    section: String,
}

impl Reader<'_> {
    fn str(&self, key: &str, def: &str) -> String {
        self.ini.get(&self.section, key).unwrap_or(def).trim().to_string()
    }
    fn int(&self, key: &str, def: i32, lo: i32, hi: i32) -> i32 {
        let v = self.str(key, "");
        parse_leading_int(&v).unwrap_or(def as i64).clamp(lo as i64, hi as i64) as i32
    }
    fn bool(&self, key: &str, def: bool) -> bool {
        match self.ini.get(&self.section, key) {
            None => def,
            Some(v) => matches!(v.trim().to_lowercase().as_str(), "1" | "si" | "sí" | "true"),
        }
    }
    fn color(&self, key: &str, def: Rgb) -> Rgb {
        parse_color_hex(&self.str(key, "")).unwrap_or(def)
    }
    fn choice(&self, key: &str, keys: &[&str], def: usize) -> i32 {
        let v = self.str(key, keys[def]).to_lowercase();
        keys.iter().position(|k| *k == v).unwrap_or(def) as i32
    }
}

/// Como wcstol: lee el número del principio y descarta el resto.
fn parse_leading_int(s: &str) -> Option<i64> {
    let s = s.trim_start();
    let (neg, digits) = match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    };
    let end = digits.bytes().position(|b| !b.is_ascii_digit()).unwrap_or(digits.len());
    if end == 0 {
        return None;
    }
    let n: i64 = digits[..end].parse().unwrap_or(i64::MAX);
    Some(if neg { -n } else { n })
}

/// Lee los ajustes de un crosshair.ini. Lo que falte o no se entienda toma el valor por defecto.
pub fn parse_settings(text: &str) -> Settings {
    let ini = Ini::parse(text);
    let mut s = Settings::default();
    let g = Reader { ini: &ini, section: "general".into() };
    s.active = (g.int("perfil_activo", 1, 1, PROFILE_COUNT as i32) - 1) as usize;
    s.visible = g.bool("visible", true);
    s.monitor = g.int("pantalla", 0, 0, 16);
    s.offset_x = g.int("desplazamiento_x", 0, -4000, 4000);
    s.offset_y = g.int("desplazamiento_y", 0, -4000, 4000);
    if let Some(k) = parse_hotkey(&g.str("tecla_mostrar", "F8")) {
        s.toggle_key = k;
    }
    if let Some(k) = parse_hotkey(&g.str("tecla_perfil", "ninguna")) {
        s.next_profile_key = k;
    }
    s.hide_on_aim = g.choice("ocultar_al_apuntar", &HIDE_ON_AIM_KEYS, 0);
    s.aim_button = g.choice("boton_apuntar", &AIM_BUTTON_KEYS, 0);
    s.language = g.choice("idioma", &LANGUAGE_KEYS, 0);
    s.background = g.choice("fondo", &BACKGROUND_KEYS, 1);
    s.background_path = g.str("fondo_imagen", "");
    s.background_dim = g.int("fondo_oscurecer", 60, 20, 90);
    s.terms_accepted = g.int("terminos_aceptados", 0, 0, 1000);
    s.updates = g.choice("actualizaciones", &UPDATE_KEYS, 0);
    s.updates_last_check = parse_leading_int(&g.str("actualizaciones_ultima", "0")).unwrap_or(0);

    for (i, c) in s.profiles.iter_mut().enumerate() {
        let r = Reader { ini: &ini, section: format!("perfil{}", i + 1) };
        let d = c.clone();
        c.shape = Shape::from_index(r.choice("forma", &SHAPE_KEYS, d.shape as usize));
        c.length = r.int("largo", d.length, 0, 200);
        c.thickness = r.int("grosor", d.thickness, 1, 50);
        c.gap = r.int("separacion", d.gap, -50, 200);
        c.dot_size = r.int("tamano_punto", d.dot_size, 1, 100);
        c.radius = r.int("radio", d.radius, 1, 200);
        c.rotation = r.int("rotacion", d.rotation, 0, 90);
        c.t_style = r.bool("estilo_t", d.t_style);
        c.center_dot = r.bool("punto_central", d.center_dot);
        c.color = r.color("color", d.color);
        c.alpha = r.int("alfa", d.alpha, 0, 255);
        c.outline = r.bool("contorno", d.outline);
        c.outline_thickness = r.int("grosor_contorno", d.outline_thickness, 1, 10);
        c.outline_color = r.color("color_contorno", d.outline_color);
        c.glow = r.bool("brillo", d.glow);
        c.glow_size = r.int("brillo_tamano", d.glow_size, 2, 30);
        c.glow_strength = r.int("brillo_intensidad", d.glow_strength, 10, 100);
        c.image_path = r.str("imagen", &d.image_path);
        c.image_scale = r.int("escala_imagen", d.image_scale, 10, 400);
        c.cs2_style = r.int("cs2_estilo", d.cs2_style, 0, 7);
        c.cs2_follow_recoil = r.bool("cs2_seguir_retroceso", d.cs2_follow_recoil);
        c.cs2_deployed_gap = r.bool("cs2_separacion_arma", d.cs2_deployed_gap);
    }
    s
}

/// Texto de crosshair.ini, con comentarios para que se pueda editar a mano.
pub fn serialize_settings(s: &Settings) -> String {
    let yes = |b: bool| if b { "si" } else { "no" };
    let pick = |keys: &[&'static str], i: i32| keys[(i.max(0) as usize).min(keys.len() - 1)];
    let mut t = String::new();
    let mut line = |l: &str| {
        t.push_str(l);
        t.push_str("\r\n");
    };
    line("; Configuración de Crosshair T1. Se puede editar a mano: los cambios se aplican al guardar.");
    line("[general]");
    line(&format!("perfil_activo={}", s.active + 1));
    line(&format!("visible={}", yes(s.visible)));
    line("; 0 = pantalla principal");
    line(&format!("pantalla={}", s.monitor));
    line(&format!("desplazamiento_x={}", s.offset_x));
    line(&format!("desplazamiento_y={}", s.offset_y));
    line("; Ejemplos: F8, Ctrl+F8, Alt+Shift+H, ninguna");
    line(&format!("tecla_mostrar={}", hotkey_ini(s.toggle_key)));
    line(&format!("tecla_perfil={}", hotkey_ini(s.next_profile_key)));
    line("; Ocultar la mira al apuntar: no, mantener o alternar");
    line(&format!("ocultar_al_apuntar={}", pick(&HIDE_ON_AIM_KEYS, s.hide_on_aim)));
    line("; Botón del ratón con el que apuntas: derecho, central, lateral1 (atrás) o lateral2 (adelante)");
    line(&format!("boton_apuntar={}", pick(&AIM_BUTTON_KEYS, s.aim_button)));
    line("; Idioma de la interfaz: auto (el de Windows), es o en");
    line(&format!("idioma={}", pick(&LANGUAGE_KEYS, s.language)));
    line("; Fondo de la ventana de configuración: liso, mira o imagen (ruta en fondo_imagen)");
    line(&format!("fondo={}", pick(&BACKGROUND_KEYS, s.background)));
    line(&format!("fondo_imagen={}", s.background_path));
    line("; Oscurecer el fondo, en % (20 a 90)");
    line(&format!("fondo_oscurecer={}", s.background_dim));
    line("; Versión de los términos de uso y la privacidad que se aceptó (docs/legal)");
    line(&format!("terminos_aceptados={}", s.terms_accepted));
    line("; Buscar versiones nuevas en GitHub una vez al día: preguntar, si o no (no = nunca se conecta a internet)");
    line(&format!("actualizaciones={}", pick(&UPDATE_KEYS, s.updates)));
    line(&format!("actualizaciones_ultima={}", s.updates_last_check));
    for (i, c) in s.profiles.iter().enumerate() {
        line("");
        line(&format!("[perfil{}]", i + 1));
        line("; forma: cruz, punto, circulo, cruz_circulo o imagen");
        line(&format!("forma={}", SHAPE_KEYS[c.shape as usize]));
        line(&format!("largo={}", c.length));
        line(&format!("grosor={}", c.thickness));
        line(&format!("separacion={}", c.gap));
        line(&format!("tamano_punto={}", c.dot_size));
        line(&format!("radio={}", c.radius));
        line(&format!("rotacion={}", c.rotation));
        line(&format!("estilo_t={}", yes(c.t_style)));
        line(&format!("punto_central={}", yes(c.center_dot)));
        line(&format!("color={}", color_hex(c.color)));
        line(&format!("alfa={}", c.alpha));
        line(&format!("contorno={}", yes(c.outline)));
        line(&format!("grosor_contorno={}", c.outline_thickness));
        line(&format!("color_contorno={}", color_hex(c.outline_color)));
        line(&format!("brillo={}", yes(c.glow)));
        line(&format!("brillo_tamano={}", c.glow_size));
        line(&format!("brillo_intensidad={}", c.glow_strength));
        line("; imagen: ruta de un PNG (con forma=imagen); escala_imagen en %");
        line(&format!("imagen={}", c.image_path));
        line(&format!("escala_imagen={}", c.image_scale));
        line(&format!("cs2_estilo={}", c.cs2_style));
        line(&format!("cs2_seguir_retroceso={}", yes(c.cs2_follow_recoil)));
        line(&format!("cs2_separacion_arma={}", yes(c.cs2_deployed_gap)));
    }
    t
}

/// Texto del archivo: UTF-16 con BOM (como lo guarda la app, para que Windows lea bien las tildes) o UTF-8.
pub fn decode_ini_bytes(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] == 0xFE {
        let units: Vec<u16> = bytes[2..].chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
        return String::from_utf16_lossy(&units);
    }
    let b = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes);
    String::from_utf8_lossy(b).into_owned()
}

/// UTF-16 LE con BOM.
pub fn encode_ini_bytes(text: &str) -> Vec<u8> {
    let mut out = vec![0xFF, 0xFE];
    for u in text.encode_utf16() {
        out.extend_from_slice(&u.to_le_bytes());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ini_round_trip() {
        let mut s = Settings::default();
        s.active = 3;
        s.offset_x = -12;
        s.toggle_key = Hotkey { mods: MOD_CONTROL | MOD_SHIFT, vk: b'H' as u32 };
        s.next_profile_key = Hotkey { mods: 0, vk: 0x61 };
        s.hide_on_aim = 2;
        s.background_path = "C:\\Fondos\\león.png".into();
        s.profiles[1].image_path = "mira.png".into();
        s.profiles[1].shape = Shape::Image;
        s.profiles[2].glow = true;
        s.profiles[2].color = Rgb::new(1, 2, 3);
        s.updates = 2;
        s.updates_last_check = 1_766_000_000;
        let bytes = encode_ini_bytes(&serialize_settings(&s));
        assert_eq!(parse_settings(&decode_ini_bytes(&bytes)), s);
    }

    #[test]
    fn reads_hand_edited_files() {
        let text = "[GENERAL]\nperfil_activo = 9\nVisible=No\ntecla_mostrar=alt+f2\nidioma=EN\n\
                    [perfil1]\nforma=punto\nlargo=abc\ngrosor=7px\ncolor=#ff8000\n";
        let s = parse_settings(text);
        assert_eq!(s.active, 4, "se limita al último perfil");
        assert!(!s.visible);
        assert_eq!(s.toggle_key, Hotkey { mods: MOD_ALT, vk: VK_F1 + 1 });
        assert_eq!(s.language, 2);
        let c = &s.profiles[0];
        assert_eq!(c.shape, Shape::Dot);
        assert_eq!(c.length, Settings::default().profiles[0].length, "valor no numérico");
        assert_eq!(c.thickness, 7);
        assert_eq!(c.color, Rgb::new(255, 128, 0));
    }

    #[test]
    fn hotkeys() {
        assert_eq!(parse_hotkey("Ctrl+F8"), Some(Hotkey { mods: MOD_CONTROL, vk: VK_F8 }));
        assert_eq!(parse_hotkey("ninguna"), Some(Hotkey::default()));
        assert_eq!(parse_hotkey("Shift+NumMas"), Some(Hotkey { mods: MOD_SHIFT, vk: 0x6B }));
        assert_eq!(parse_hotkey("Ctrl"), None);
        assert_eq!(parse_hotkey("F25"), None);
        assert_eq!(hotkey_ini(Hotkey { mods: MOD_ALT | MOD_CONTROL, vk: 0x2D }), "Ctrl+Alt+Insert");
    }

    #[test]
    fn colors() {
        assert_eq!(parse_color_hex(" #0aFF10 "), Some(Rgb::new(10, 255, 16)));
        assert_eq!(parse_color_hex("12345"), None);
        assert_eq!(color_hex(Rgb::new(255, 0, 16)), "#FF0010");
    }
}
