# Crosshair T1 en Rust (versión 2)

La misma mira que la versión en C++, reescrita en Rust y con una interfaz nueva. Vive en esta carpeta mientras se
prueba: la versión 1.0.0 en C++ (`src/`) sigue siendo la oficial y no cambia hasta que esta la sustituya.

## Qué cambia

- **Interfaz nueva**: barra lateral con siete secciones (Galería, Forma, Color, Posición, Apariencia, General y
  Códigos), vista previa siempre visible con zoom y fondos, tarjetas, interruptores y deslizadores propios con
  ajuste fino por teclado. La ventana mini y la de términos usan el mismo estilo.
- **Mismo comportamiento**: `crosshair.ini` con las mismas claves (en UTF-16 como antes, así que la configuración
  se conserva), los mismos códigos `T1-` y de CS2, atajos, bandeja, inicio con Windows, mira con imagen,
  versión de Microsoft Store (configuración en `%LOCALAPPDATA%\CrosshairT1` y sin actualizador) y de Steam.
- **Mismas reglas anti-cheat**: `tools/politica/verificar.py` revisa también `rust/src/` y el `.exe` de Rust. La
  red solo existe en `src/win/update.rs` y solo si se activan las actualizaciones.

## Compilar

Necesitas [Rust](https://rustup.rs) estable.

```sh
cd rust
cargo build --release          # Windows con Visual Studio: target/release/CrosshairT1.exe
cargo test
```

Desde Linux con MinGW-w64:

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

El flujo [`rust`](../.github/workflows/rust.yml) comprueba el formato, las pruebas, Clippy y las reglas
anti-cheat, y en Windows compila el `.exe` y un paquete MSIX de prueba.

## Estructura

| Archivo | Contenido |
|---|---|
| `src/crosshair.rs` | Dibujo de la mira y códigos T1 y de CS2 (sin dependencias de Windows) |
| `src/config.rs` | Ajustes, plantillas y lectura/escritura de `crosshair.ini` |
| `src/update_core.rs` | Versiones, SHA-256 y lectura de la respuesta de GitHub |
| `src/i18n.rs`, `src/legal.rs` | Textos en español e inglés y términos incluidos en el `.exe` |
| `src/win/app.rs` | Ventana de la mira, bandeja, atajos e inicio con Windows |
| `src/win/ui.rs`, `src/win/gfx.rs` | Controles de la interfaz y dibujo (tiny-skia + texto de Windows) |
| `src/win/pages.rs`, `src/win/panels.rs` | Secciones de configuración, ventana mini y ventana de términos |
| `src/win/image.rs` | Mira con imagen propia |
| `src/win/update.rs` | Actualizaciones opcionales (el único código que usa la red) |

## Plan

1. Probar este `.exe` en Windows (artefacto `CrosshairT1-rust` del flujo `rust`).
2. Cuando esté bien, cambiar los flujos `build` y `release` a Rust y retirar el código C++.
