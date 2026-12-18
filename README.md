# Crosshair T1

[![build](https://github.com/stopt1mon-design/CrossHairT1/actions/workflows/build.yml/badge.svg)](https://github.com/stopt1mon-design/CrossHairT1/actions/workflows/build.yml)
[![CodeQL](https://github.com/stopt1mon-design/CrossHairT1/actions/workflows/codeql.yml/badge.svg)](https://github.com/stopt1mon-design/CrossHairT1/actions/workflows/codeql.yml)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/stopt1mon-design/CrossHairT1/badge)](https://scorecard.dev/viewer/?uri=github.com/stopt1mon-design/CrossHairT1)
[![Licencia MIT](https://img.shields.io/badge/licencia-MIT-blue.svg)](LICENSE)

Mira (crosshair) superpuesta para Windows: ligera, gratuita, sin anuncios, sin telemetría y sin conexión a internet. Solo usa bibliotecas que ya trae Windows y ocupa un único `.exe` de unos 400 KB, sin instalador.

![Crosshair T1: ventana de configuración, mira en el centro y ventana mini](docs/captura.png)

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

La primera vez que se abre, la app muestra los [términos de uso](docs/legal/TERMINOS.md) y la [política de privacidad](docs/legal/PRIVACIDAD.md) (en inglés: [terms](docs/legal/TERMS.md), [privacy](docs/legal/PRIVACY.md)) y no hace nada hasta que se aceptan. Resumen: es gratis, no recopila ningún dato y nunca se conecta a internet. Se pueden volver a leer desde el icono de la bandeja.

Algunos juegos, ligas y torneos prohíben cualquier mira externa: revisa sus normas antes de usarla en competitivo.

## Compilar

Solo necesitas un compilador de C++17 para Windows.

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
  src/main.cpp src/ui.cpp src/image.cpp src/config.cpp src/crosshair.cpp app.res.o -o CrosshairT1.exe \
  -luser32 -lgdi32 -lshell32 -lgdiplus -ldwmapi -ladvapi32 -lcomdlg32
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
| `tests/crosshair_test.cpp` | Pruebas del dibujo y de los códigos T1 y de CS2 |
| `res/` | Icono, manifiesto y datos de versión del `.exe` (`tools/make_icon.cpp` regenera el icono) |

## Seguridad y origen

Crosshair T1 es de código abierto y cada `.exe` lo compila GitHub Actions desde este repositorio, con una atestación de procedencia firmada que prueba de qué commit salió:

```sh
gh attestation verify CrosshairT1.exe -R stopt1mon-design/CrossHairT1
```

Descárgalo solo desde [Releases](https://github.com/stopt1mon-design/CrossHairT1/releases) (o Steam, cuando esté publicado). Cómo verificarlo e informar de fallos: [SECURITY.md](SECURITY.md).

## Anti-cheat

Crosshair T1 es una superposición externa, como las de Discord o Steam: no lee ni modifica la memoria de ningún juego, no inyecta código, no instala drivers, no captura la pantalla, no registra el teclado y no se conecta a internet. Solo si activas *Ocultar la mira al apuntar* consulta si el botón del ratón que elegiste para apuntar está pulsado, y nada más. La lista completa de lo que hace y no hace en el sistema está en [docs/TRANSPARENCIA.md](docs/TRANSPARENCIA.md). Aun así, cada juego tiene sus propias reglas; revísalas antes de usarla en partidas competitivas.

## Licencia

MIT. Consulta [LICENSE](LICENSE).
