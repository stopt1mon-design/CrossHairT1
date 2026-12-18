// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Partes del actualizador que no dependen de Windows: versiones, el JSON de GitHub, SHA256SUMS y SHA-256.

/// Única fuente de las versiones: la API de GitHub y sus descargas de este repositorio.
pub const API_URL: &str = "https://api.github.com/repos/stopt1mon-design/CrossHairT1/releases/latest";
pub const DOWNLOAD_PREFIX: &str = "https://github.com/stopt1mon-design/CrossHairT1/releases/download/";

/// Versión de esta app (la de Cargo.toml). El flujo `release` comprueba que coincide con la etiqueta.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

// Comillas del JSON. Se escriben con su código para que el control anti-cheat (que quita los textos entre
// comillas antes de buscar funciones prohibidas) lea bien este archivo.
const QUOTE: u8 = 0x22;
const BACKSLASH: u8 = 0x5C;

/// "v1.2.3" o "1.2.3" -> [1, 2, 3]. `None` si no tiene esa forma (nada de sufijos como -beta).
pub fn parse_version(text: &str) -> Option<[u32; 3]> {
    let t = text.strip_prefix(['v', 'V']).unwrap_or(text);
    let mut out = [0u32; 3];
    let mut parts = t.split('.');
    for slot in out.iter_mut() {
        let p = parts.next()?;
        if p.is_empty() || p.len() > 6 || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        *slot = p.parse().ok()?;
        if *slot > 100_000 {
            return None;
        }
    }
    if parts.next().is_some() {
        return None;
    }
    Some(out)
}

/// true si `candidate` es una versión válida y mayor que `current`.
pub fn is_newer_version(candidate: &str, current: &str) -> bool {
    match (parse_version(candidate), parse_version(current)) {
        (Some(a), Some(b)) => a > b,
        _ => false,
    }
}

/// Lee una cadena JSON que empieza en `json[pos] == '"'`. Devuelve el valor y la posición tras la comilla final.
fn read_json_string(json: &[u8], pos: usize) -> Option<(String, usize)> {
    let mut out = Vec::new();
    let mut i = pos + 1;
    while i < json.len() {
        let c = json[i];
        if c == QUOTE {
            return Some((String::from_utf8_lossy(&out).into_owned(), i + 1));
        }
        if c == BACKSLASH && i + 1 < json.len() {
            i += 1;
            match json[i] {
                b'n' => out.push(b'\n'),
                b't' => out.push(b'\t'),
                b'r' => out.push(b'\r'),
                b'u' => {
                    i += 4; // no hace falta para URL ni versiones
                    out.push(b'?');
                }
                e => out.push(e),
            }
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    None
}

/// Busca la siguiente aparición de `"key": "valor"` desde `from`. Devuelve el valor y la posición tras él.
fn next_value(json: &[u8], key: &str, from: usize) -> Option<(String, usize)> {
    let mut quoted = vec![QUOTE];
    quoted.extend_from_slice(key.as_bytes());
    quoted.push(QUOTE);
    let mut start = from;
    while start + quoted.len() <= json.len() {
        let rel = json[start..].windows(quoted.len()).position(|w| w == quoted.as_slice())?;
        let p = start + rel;
        start = p + 1;
        let mut i = p + quoted.len();
        while i < json.len() && json[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= json.len() || json[i] != b':' {
            continue;
        }
        i += 1;
        while i < json.len() && json[i].is_ascii_whitespace() {
            i += 1;
        }
        if i >= json.len() || json[i] != QUOTE {
            continue;
        }
        return read_json_string(json, i);
    }
    None
}

/// Valor de texto de `key` en el JSON de una versión de GitHub (primera aparición), sin escapes.
pub fn json_string_value(json: &str, key: &str) -> String {
    next_value(json.as_bytes(), key, 0).map(|(v, _)| v).unwrap_or_default()
}

/// URL de descarga del archivo `name` de la versión, solo si está en [`DOWNLOAD_PREFIX`]. Vacía si no.
pub fn release_asset_url(json: &str, name: &str) -> String {
    let bytes = json.as_bytes();
    let mut pos = 0;
    while let Some((url, next)) = next_value(bytes, "browser_download_url", pos) {
        pos = next;
        if !url.starts_with(DOWNLOAD_PREFIX) {
            continue;
        }
        if url.rsplit('/').next() == Some(name) {
            return url;
        }
    }
    String::new()
}

/// Huella de `name` en un SHA256SUMS.txt ("<64 hex>  <nombre>" por línea), en minúsculas. Vacía si no está.
pub fn checksum_for(sums: &str, name: &str) -> String {
    for raw in sums.split('\n') {
        let line = raw.strip_suffix('\r').unwrap_or(raw);
        if line.len() < 66 || !line.is_char_boundary(64) {
            continue;
        }
        let (hash, rest) = line.split_at(64);
        if !hash.bytes().all(|b| b.is_ascii_hexdigit()) {
            continue;
        }
        let file = rest.trim_start_matches([' ', '*']);
        if file.len() < rest.len() && file == name {
            return hash.to_ascii_lowercase();
        }
    }
    String::new()
}

const K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98,
    0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786,
    0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8,
    0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13,
    0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819,
    0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a,
    0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7,
    0xc67178f2,
];

fn block(h: &mut [u32; 8], p: &[u8]) {
    let mut w = [0u32; 64];
    for i in 0..16 {
        w[i] = u32::from_be_bytes([p[4 * i], p[4 * i + 1], p[4 * i + 2], p[4 * i + 3]]);
    }
    for i in 16..64 {
        let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
        let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
    }
    let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = *h;
    for i in 0..64 {
        let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
        let ch = (e & f) ^ (!e & g);
        let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
        let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
        let maj = (a & b) ^ (a & c) ^ (b & c);
        let t2 = s0.wrapping_add(maj);
        hh = g;
        g = f;
        f = e;
        e = d.wrapping_add(t1);
        d = c;
        c = b;
        b = a;
        a = t1.wrapping_add(t2);
    }
    for (x, v) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
        *x = x.wrapping_add(v);
    }
}

/// SHA-256 en hexadecimal (minúsculas).
pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] =
        [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let mut chunks = data.chunks_exact(64);
    for chunk in &mut chunks {
        block(&mut h, chunk);
    }
    let rest = chunks.remainder();
    let mut tail = [0u8; 128];
    tail[..rest.len()].copy_from_slice(rest);
    tail[rest.len()] = 0x80;
    let blocks = if rest.len() + 9 > 64 { 2 } else { 1 };
    let bits = (data.len() as u64).wrapping_mul(8);
    tail[blocks * 64 - 8..blocks * 64].copy_from_slice(&bits.to_be_bytes());
    for i in 0..blocks {
        block(&mut h, &tail[i * 64..i * 64 + 64]);
    }
    h.iter().map(|v| format!("{v:08x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(is_newer_version("v1.0.1", "1.0.0"));
        assert!(is_newer_version("v1.10.0", "1.9.9"));
        assert!(!is_newer_version("v1.0.0", "1.0.0"));
        assert!(!is_newer_version("v0.9.0", "1.0.0"));
        assert!(!is_newer_version("v2.0.0-beta", "1.0.0"));
        assert!(!is_newer_version("latest", "1.0.0"));
        assert!(parse_version(VERSION).is_some(), "la versión de Cargo.toml debe ser x.y.z");
    }

    #[test]
    fn github_json() {
        let json = r#"{"tag_name": "v1.2.0", "assets": [{"name":"CrosshairT1.exe","browser_download_url":"https://evil.example/CrosshairT1.exe"},{"name":"CrosshairT1.exe","browser_download_url":"https://github.com/stopt1mon-design/CrossHairT1/releases/download/v1.2.0/CrosshairT1.exe"},{"name":"SHA256SUMS.txt","browser_download_url":"https://github.com/stopt1mon-design/CrossHairT1/releases/download/v1.2.0/SHA256SUMS.txt"}]}"#;
        assert_eq!(json_string_value(json, "tag_name"), "v1.2.0");
        assert_eq!(
            release_asset_url(json, "CrosshairT1.exe"),
            "https://github.com/stopt1mon-design/CrossHairT1/releases/download/v1.2.0/CrosshairT1.exe",
            "solo URL del repositorio oficial"
        );
        assert!(release_asset_url(json, "otro.exe").is_empty());
    }

    #[test]
    fn sums() {
        let sums = "E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855  CrosshairT1.exe\r\n\
                    0000000000000000000000000000000000000000000000000000000000000000  otro.exe\n";
        assert_eq!(
            checksum_for(sums, "CrosshairT1.exe"),
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
        assert!(checksum_for(sums, "CrosshairT1").is_empty(), "nombre exacto");
    }

    #[test]
    fn sha256() {
        assert_eq!(sha256_hex(b""), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha256_hex(b"abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(
            sha256_hex(&vec![b'a'; 1_000_000]),
            "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
        );
        assert_eq!(
            sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
    }
}
