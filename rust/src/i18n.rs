// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Idioma de la interfaz: español o inglés.

use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

/// La parte de Windows lo fija según los ajustes (o el idioma de Windows en modo automático).
pub fn set_english(english: bool) {
    ENGLISH.store(english, Ordering::Relaxed);
}

pub fn is_english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// Texto de la interfaz en el idioma activo.
pub fn tr(es: &'static str, en: &'static str) -> &'static str {
    if is_english() {
        en
    } else {
        es
    }
}
