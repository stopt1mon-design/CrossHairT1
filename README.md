<div align="center">

<img src="docs/banner.png" width="620" alt="Crosshair T1">

# Crosshair T1

**Mira superpuesta para Windows. Gratis, sin anuncios y sin telemetría.**
Un único `.exe` de menos de 1 MB, sin instalador, que se actualiza solo si quieres.

<a href="https://github.com/stopt1mon-design/CrossHairT1/releases/latest/download/CrosshairT1.exe"><img src="https://img.shields.io/badge/%E2%AC%87%20Descargar%20aqu%C3%AD-CrosshairT1.exe-e5484d?style=for-the-badge" alt="Descargar aquí" height="44"></a>

[![Última versión](https://img.shields.io/github/v/release/stopt1mon-design/CrossHairT1?label=%C3%BAltima%20versi%C3%B3n&color=e5484d)](https://github.com/stopt1mon-design/CrossHairT1/releases/latest)

[![Descargas](https://img.shields.io/github/downloads/stopt1mon-design/CrossHairT1/total?label=descargas)](https://github.com/stopt1mon-design/CrossHairT1/releases)
[![build](https://github.com/stopt1mon-design/CrossHairT1/actions/workflows/build.yml/badge.svg)](https://github.com/stopt1mon-design/CrossHairT1/actions/workflows/build.yml)
[![politica anti-cheat](https://github.com/stopt1mon-design/CrossHairT1/actions/workflows/politica.yml/badge.svg)](docs/ANTICHEAT.md)
[![CodeQL](https://github.com/stopt1mon-design/CrossHairT1/actions/workflows/codeql.yml/badge.svg)](https://github.com/stopt1mon-design/CrossHairT1/actions/workflows/codeql.yml)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/stopt1mon-design/CrossHairT1/badge)](https://scorecard.dev/viewer/?uri=github.com/stopt1mon-design/CrossHairT1)
[![Licencia MIT](https://img.shields.io/badge/licencia-MIT-blue.svg)](LICENSE)
![Windows 10 y 11](https://img.shields.io/badge/Windows-10%20%7C%2011-0078D6)

[Descargar](#descargar) · [Qué hace](#qué-hace) · [Anti-cheat](#anti-cheat) · [Seguridad](SECURITY.md) · [English](#english)

</div>

![Crosshair T1: ventana de configuración, mira en el centro y ventana mini](docs/captura.png)

<table>
  <tr>
    <td><img src="docs/captura-galeria.png" alt="Galería de 12 miras listas"></td>
    <td><img src="docs/captura-brillo.png" alt="Color RGB, opacidad y brillo (bloom)"></td>
  </tr>
  <tr>
    <td align="center">Galería de 12 miras listas</td>
    <td align="center">Color, opacidad y brillo (bloom)</td>
  </tr>
</table>

## Descargar

1. **[Descargar aquí](https://github.com/stopt1mon-design/CrossHairT1/releases/latest/download/CrosshairT1.exe)**
   (`CrosshairT1.exe`, siempre la última versión). Las notas y la huella SHA-256 de cada versión están en
   [Releases](https://github.com/stopt1mon-design/CrossHairT1/releases/latest).
2. Ponlo en una carpeta tuya (por ejemplo `Documentos\CrosshairT1`): ahí guardará su `crosshair.ini`.
3. Ábrelo. La primera vez acepta los términos y elige si quieres actualizaciones automáticas. La mira aparece en
   el centro de la pantalla.

Con las actualizaciones automáticas activadas no tienes que volver a descargar nada: una vez al día la app mira si
hay una versión nueva en las Releases oficiales, la descarga, comprueba su huella SHA-256 y la usa la próxima vez
que la abras. Si dices que no, la app nunca se conecta a internet.

> **¿Windows dice "Windows protegió su PC"?** Es el aviso de SmartScreen para programas nuevos que todavía no
> tienen reputación ni firma de código. Pulsa *Más información > Ejecutar de todas formas*. Antes, si quieres,
> comprueba que el archivo es el original con su huella SHA-256 o su atestación ([cómo](SECURITY.md)).

Pronto también gratis en Steam. Descárgalo solo desde aquí o desde Steam: cualquier otra web puede traer un
archivo modificado.

## Qué hace

- **Mira siempre centrada**: se coloca en el centro exacto de la pantalla en píxeles reales y se recoloca sola si cambias la resolución, la escala de Windows o el monitor.
- **No estorba**: la ventana es transparente, siempre encima y deja pasar los clics. No aparece en la barra de tareas ni en Alt+Tab.
- **Opciones de la mira de CS2**: largo, grosor, separación (también negativa), contorno y su grosor, punto central, estilo T, color con los colores de CS2 o RGB libre, y opacidad.
- **Galería de 12 miras listas**, dibujadas de verdad en cada ficha: un clic y ya la tienes en el perfil.
- **Tu propia imagen como mira**: elige un PNG con fondo transparente y ajusta su escala y opacidad.
- **Fondo de la ventana a tu gusto**: liso, la mira roja de Crosshair T1 o tu propia imagen (PNG, JPG…), con un control para oscurecerla. Solo cambia la ventana de configuración, nunca la mira.
- **Brillo (bloom)**: opcional, un halo suave del color de la mira con tamaño e intensidad a tu gusto.
- **Ocultar la mira al apuntar**: opcional, en cualquier juego, mientras mantienes el botón de apuntar o alternando con cada pulsación. Eliges el botón del ratón (derecho, central o laterales) y respeta los botones intercambiados para zurdos.
- **Extras**: formas de punto, círculo y cruz con círculo, rotación (cruz en X), color del contorno, desplazamiento y elección de monitor.
- **Comparte tu mira con un código T1** (`T1-…`): guarda el diseño completo, círculo, rotación y brillo incluidos.
- **Importar y exportar códigos de CS2** (`CSGO-xxxxx-…`): pega el código de tu mira de CS2 y se convierte a tu resolución, o copia el de tu mira para usarlo en el juego.
- **En español e inglés**: elige el idioma o deja que siga el de Windows.
- **5 perfiles**, como en el software de un ratón, con atajo opcional para pasar de uno a otro.
- **Atajos configurables**: `F8` muestra u oculta la mira por defecto.
- **Iniciar con Windows**, opcional.
- **Actualizaciones automáticas**, opcionales: desde las Releases oficiales de GitHub, con comprobación SHA-256. En Steam las hace Steam.

## Uso

1. Ejecuta `CrosshairT1.exe`. La mira aparece en el centro de la pantalla y un icono rojo en la bandeja del sistema, junto al reloj.
2. **Clic en el icono**: se abre la ventana mini, con la vista previa, el interruptor de la mira, los perfiles, colores rápidos y la opacidad.
3. **Configuración avanzada** (o doble clic en el icono): se abre la ventana grande con todas las opciones. Se coloca a la izquierda para que veas la mira real en el centro mientras la ajustas; la vista previa puede ampliarse a 2x o 4x y cambiar de fondo.
4. **Clic derecho en el icono**: mostrar u ocultar, configuración o salir.

Todo se guarda solo en `crosshair.ini`, junto al `.exe` (en la versión de Microsoft Store, en `%LOCALAPPDATA%\CrosshairT1`). Ese archivo también se puede editar a mano y los cambios se aplican al guardarlo.

> Funciona con juegos en **modo ventana** o **ventana sin bordes** (borderless). En pantalla completa exclusiva Windows no deja dibujar encima de otro programa, así que cambia el juego a ventana sin bordes.

### Códigos de CS2

En CS2 abre *Ajustes > Juego > Mira*, pulsa *Compartir o importar* y copia el código. En Crosshair T1 ve a la pestaña **Códigos** y pulsa *Pegar e importar* (sirve igual para códigos `T1-…`). Las medidas de CS2 dependen de la resolución, así que se convierten a píxeles con la altura de tu pantalla. Los estilos dinámicos y el seguimiento del retroceso solo existen dentro del juego: aquí la mira es estática. El círculo y la rotación no existen en CS2 y no se exportan.

## Términos y privacidad

La primera vez que se abre, la app muestra los [términos de uso](docs/legal/TERMINOS.md) y la [política de privacidad](docs/legal/PRIVACIDAD.md) (en inglés: [terms](docs/legal/TERMS.md), [privacy](docs/legal/PRIVACY.md)) y no hace nada hasta que se aceptan. Resumen: es gratis, no recopila ningún dato y solo se conecta a internet si activas las actualizaciones automáticas. Se pueden volver a leer desde el icono de la bandeja.

Algunos juegos, ligas y torneos prohíben cualquier mira externa: revisa sus normas antes de usarla en competitivo.

## Compilar

> **Versión 2 en Rust (en pruebas)**: la carpeta [`rust/`](rust/) contiene la misma app reescrita en Rust con una interfaz nueva. Se compila con `cargo build --release` dentro de `rust/`; detalles en [rust/README.md](rust/README.md). Hasta que se publique, las versiones oficiales siguen saliendo del código C++ de abajo.

Para la versión en C++ solo necesitas un compilador de C++17 para Windows.

**Con Visual Studio**: abre *Developer Command Prompt for VS* en la carpeta del proyecto y ejecuta `build.bat`. El ejecutable queda en `build\CrosshairT1.exe`.

**Con CMake** (Visual Studio o MinGW):

```bat
cmake -S . -B build
cmake --build build --config Release
ctest --test-dir build -C Release
```

**Con MinGW-w64** (también desde Linux):

```sh
x86_64-w64-mingw32-windres res/app.rc -O coff -o app.res.o
x86_64-w64-mingw32-g++ -std=c++17 -O2 -municode -mwindows -static -s \
  src/main.cpp src/ui.cpp src/image.cpp src/config.cpp src/consent.cpp src/crosshair.cpp \
  src/update.cpp src/update_core.cpp app.res.o -o CrosshairT1.exe \
  -luser32 -lgdi32 -lshell32 -lgdiplus -ldwmapi -ladvapi32 -lcomdlg32 -lwinhttp
```

Cada cambio en GitHub se compila y se prueba en Windows (pestaña *Actions*), y el `.exe` queda disponible para descargar.

### Estructura

| Archivo | Contenido |
|---|---|
| `src/crosshair.cpp` | Dibujo de la mira y códigos T1 y de CS2 (sin dependencias de Windows) |
| `src/main.cpp` | Ventana de la mira, centrado, bandeja, atajos e inicio con Windows |
| `src/ui.cpp` | Ventana mini y ventana de configuración (GDI+) |
| `src/image.cpp` | Mira con imagen propia (PNG) |
| `src/config.cpp` | Lectura y guardado de `crosshair.ini`, plantillas |
| `src/consent.cpp` | Ventana de términos de uso y privacidad |
| `src/update.cpp` | Actualizaciones opcionales desde GitHub (el único código que usa la red) |
| `src/update_core.cpp` | Versiones, SHA-256 y lectura de la respuesta de GitHub (probado en `tests/`) |
| `tests/crosshair_test.cpp` | Pruebas del dibujo, de los códigos T1 y de CS2 y del actualizador |
| `tools/politica/verificar.py` | Comprobación de las reglas anti-cheat |
| `res/` | Icono, manifiesto y datos de versión del `.exe` (`tools/make_icon.cpp` regenera el icono) |

## Seguridad y origen

Crosshair T1 es de código abierto y cada `.exe` lo compila GitHub Actions desde este repositorio, con una atestación de procedencia firmada que prueba de qué commit salió:

```sh
gh attestation verify CrosshairT1.exe -R stopt1mon-design/CrossHairT1
```

Descárgalo solo desde [Releases](https://github.com/stopt1mon-design/CrossHairT1/releases) (o Steam, cuando esté publicado). Cómo verificarlo e informar de fallos: [SECURITY.md](SECURITY.md).

## Anti-cheat

Crosshair T1 es una superposición externa, como las de Discord o Steam: no lee ni modifica la memoria de ningún juego, no inyecta código, no instala drivers, no captura la pantalla, no registra el teclado, no envía clics ni teclas y no envía datos a ningún sitio (la única conexión es la de las actualizaciones opcionales, solo a GitHub). Solo si activas *Ocultar la mira al apuntar* consulta si el botón del ratón que elegiste para apuntar está pulsado, y nada más.

Estas reglas están escritas en [docs/ANTICHEAT.md](docs/ANTICHEAT.md) y se comprueban solas en cada cambio: el flujo `politica` revisa el código y la tabla de importaciones del `.exe`. La lista completa de lo que hace en el sistema está en [docs/TRANSPARENCIA.md](docs/TRANSPARENCIA.md).

Aun así, cada juego, liga o torneo tiene sus propias normas y algunos prohíben cualquier mira externa: revísalas antes de usarla en competitivo.

## Contribuir

Ideas, fallos y pull requests son bienvenidos: lee [CONTRIBUTING.md](CONTRIBUTING.md) y el [código de conducta](CODE_OF_CONDUCT.md).

## Licencia

Código bajo licencia [MIT](LICENSE), Copyright (c) 2026 stopt1mon-design. Puedes usarlo, modificarlo y compartirlo manteniendo el aviso de copyright y la licencia.

El nombre "Crosshair T1" y su icono identifican la versión oficial y no forman parte de la licencia: si publicas una versión modificada, usa otro nombre y otro icono.

## English

**Crosshair T1** is a free, ultralight crosshair overlay for Windows: no ads, no telemetry, one sub-1 MB `.exe` with no installer, with optional self-updates from the official GitHub releases (SHA-256 verified; off unless you accept). CS2-style options (length, thickness, gap, outline, dot, T-style, colors, opacity), a 12-crosshair gallery, custom PNG crosshairs, optional bloom, hide-while-aiming, 5 profiles, hotkeys, CS2 code import/export and Spanish/English UI.

- **Download**: [CrosshairT1.exe, latest version](https://github.com/stopt1mon-design/CrossHairT1/releases/latest/download/CrosshairT1.exe) ([release notes](https://github.com/stopt1mon-design/CrossHairT1/releases/latest)). If SmartScreen warns you, choose *More info > Run anyway*; you can verify the file first ([SECURITY.md](SECURITY.md)).
- **Anti-cheat**: a pure click-through overlay; it never touches game processes, memory, input or the screen, enforced in CI ([docs/ANTICHEAT.md](docs/ANTICHEAT.md)). Some games and tournaments still ban external crosshairs: check their rules.
- **License**: MIT. The "Crosshair T1" name and icon identify the official build; forks should use their own.
