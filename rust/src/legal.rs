// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Términos de uso y privacidad: los mismos archivos de docs/legal que se publican en el repositorio van dentro
//! del .exe, así que lo que se acepta en la app es exactamente lo publicado.

pub const TERMS_ES: &str = include_str!("../../docs/legal/TERMINOS.md");
pub const TERMS_EN: &str = include_str!("../../docs/legal/TERMS.md");
pub const PRIVACY_ES: &str = include_str!("../../docs/legal/PRIVACIDAD.md");
pub const PRIVACY_EN: &str = include_str!("../../docs/legal/PRIVACY.md");

/// "[texto](url)" pasa a "texto (url)", y si el texto ya es la url, solo la url.
fn plain_links(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    loop {
        let found = rest.find('[').and_then(|open| {
            let mid = open + rest[open..].find("](")?;
            let close = mid + rest[mid..].find(')')?;
            Some((open, mid, close))
        });
        let Some((open, mid, close)) = found else {
            out.push_str(rest);
            return out;
        };
        let label = &rest[open + 1..mid];
        let url = &rest[mid + 2..close];
        out.push_str(&rest[..open]);
        out.push_str(label);
        if url.starts_with("http") && url != label {
            out.push_str(&format!(" ({url})"));
        }
        rest = &rest[close + 1..];
    }
}

fn cells(row: &str) -> Vec<String> {
    let r = row.trim();
    let inner = r.strip_prefix('|').unwrap_or(r);
    let mut parts: Vec<String> = inner.split('|').map(|c| c.trim().to_string()).collect();
    if r.ends_with('|') {
        parts.pop();
    }
    parts
}

/// Convierte el Markdown sencillo de docs/legal en texto plano legible en un cuadro de texto (saltos \r\n).
pub fn markdown_to_text(md: &str) -> String {
    let md = md.strip_prefix('\u{feff}').unwrap_or(md);
    let lines: Vec<&str> = md.split('\n').collect();
    let mut out = String::new();
    let mut header: Vec<String> = Vec::new();
    for (i, raw) in lines.iter().enumerate() {
        let line = plain_links(&raw.trim().replace("**", "").replace('`', ""));
        if line.starts_with('|') {
            let c = cells(&line);
            if c.first().is_some_and(|f| f.chars().all(|ch| matches!(ch, '-' | ':' | ' '))) {
                continue; // separador
            }
            if lines.get(i + 1).is_some_and(|n| n.trim().starts_with("|-")) {
                header = c;
                continue;
            }
            // Cada fila de la tabla queda como "• Primera celda" y debajo "Encabezado: celda".
            out.push_str(&format!("• {}\r\n", c.first().map(String::as_str).unwrap_or("")));
            for (j, cell) in c.iter().enumerate().skip(1) {
                let name = header.get(j).map(|h| format!("{h}: ")).unwrap_or_default();
                out.push_str(&format!("    {name}{cell}\r\n"));
            }
            continue;
        }
        header.clear();
        if line.starts_with('#') {
            let level = line.chars().take_while(|&c| c == '#').count();
            let h = line[level..].trim();
            // Los apartados en mayúsculas para que se distingan del texto.
            out.push_str(&if level > 1 { h.to_uppercase() } else { h.to_string() });
            out.push_str("\r\n");
            continue;
        }
        let line = match line.strip_prefix("- ") {
            Some(rest) => format!("• {rest}"),
            None => line,
        };
        out.push_str(&line);
        out.push_str("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markdown() {
        let md = "# Título\n## Apartado\nTexto **fuerte** con [enlace](https://a.b) y [https://c.d](https://c.d).\n\
                  - punto\n| Permiso | Para qué |\n|---|---|\n| Red | Actualizar |\n";
        let t = markdown_to_text(md);
        assert!(t.contains("Título\r\nAPARTADO\r\n"));
        assert!(t.contains("Texto fuerte con enlace (https://a.b) y https://c.d."));
        assert!(t.contains("• punto"));
        assert!(t.contains("• Red\r\n    Para qué: Actualizar"));
    }

    #[test]
    fn legal_docs_are_embedded() {
        for doc in [TERMS_ES, TERMS_EN, PRIVACY_ES, PRIVACY_EN] {
            assert!(markdown_to_text(doc).len() > 200);
        }
    }
}
