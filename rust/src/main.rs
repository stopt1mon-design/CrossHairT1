// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
//! Crosshair T1: mira superpuesta ultraligera para Windows.
//!
//! Sin anuncios ni telemetría. La única conexión a internet es la de las actualizaciones opcionales
//! (`win/update.rs`), desactivada hasta que el usuario la acepta. Reglas en docs/ANTICHEAT.md.
#![cfg_attr(windows, windows_subsystem = "windows")]
#![cfg_attr(not(windows), allow(dead_code))]

mod config;
mod crosshair;
mod i18n;
mod legal;
mod update_core;
#[cfg(windows)]
mod win;

#[cfg(windows)]
fn main() {
    std::process::exit(win::run());
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Crosshair T1 es una app de Windows. En otros sistemas solo se compilan y prueban sus partes comunes.");
}
