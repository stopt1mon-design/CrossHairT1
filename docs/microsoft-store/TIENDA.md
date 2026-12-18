# Ficha de Microsoft Store: textos y respuestas para Partner Center

Todo lo que hay que pegar en Partner Center, en el orden en que lo pide. Comprobado con las
[Microsoft Store Policies 7.20](https://learn.microsoft.com/windows/apps/publish/store-policies) (en vigor desde el
22 de octubre de 2026). Los pasos de la cuenta y la subida están en [LANZAMIENTO.md](LANZAMIENTO.md).

## Identidad

| Campo | Valor |
|---|---|
| Nombre que se reserva | `Crosshair T1`, sin palabras de marketing (política 10.1.1). Si ya está ocupado, prueba `T1 Crosshair`. El nombre reservado tiene que ser idéntico al `DisplayName` del paquete (variable `MSIX_DISPLAY_NAME`). |
| Tipo de producto | App (no juego: así no pide arte de Xbox ni de juego) |
| Paquete | MSIX x64, sin firmar (lo firma Microsoft): `packaging/msix/build-msix.ps1` |

## Precio y disponibilidad

| Campo | Valor |
|---|---|
| Precio | **Gratis** |
| Prueba gratuita / compras en la app | No / No |
| Mercados | Todos |
| Visibilidad | Pública |
| Programación | "Publicar en cuanto pase la certificación" o, si quieres elegir el día, *No publicar hasta que seleccione Publicar ahora* |

## Propiedades

| Campo | Valor |
|---|---|
| Categoría | **Utilidades y herramientas** (*Utilities & tools*). No "Juegos": no es un juego, y la categoría correcta evita que el revisor la trate como un mod o un truco |
| Subcategoría | Ninguna (o la que ofrezca más cercana a "utilidades") |
| URL de la política de privacidad | `https://github.com/stopt1mon-design/CrossHairT1/blob/main/docs/legal/PRIVACY.md` (obligatoria para apps Win32 aunque no recojan datos: política 10.5.1) |
| Sitio web | `https://github.com/stopt1mon-design/CrossHairT1` |
| Contacto de soporte | `https://github.com/stopt1mon-design/CrossHairT1/issues` (o un correo tuyo) |
| Requisitos del sistema | Windows 10 versión 1809 o posterior, x64. Teclado y ratón. Sin requisitos de hardware adicionales |
| Declaraciones del producto | Marca solo lo que sea cierto. **No** marques "accede, recoge o transmite información personal". **No** marques "probado según las directrices de accesibilidad" salvo que lo hayas probado con el Narrador |

## Clasificación por edades (cuestionario IARC)

| Pregunta | Respuesta |
|---|---|
| Correo para el certificado IARC | Tu correo |
| Categoría | **Todas las demás apps** (*All Other App Types*: utilidades, productividad...). No "Juego" |
| Violencia, miedo, sexo, desnudos, lenguaje soez, drogas, alcohol, tabaco, juego con dinero, humor grosero | No a todo |
| ¿Los usuarios pueden comunicarse o compartir contenido entre sí? | No |
| ¿Comparte la ubicación del usuario? | No |
| ¿Permite compras digitales? | No |
| ¿Da acceso sin restricciones a internet (navegador, buscador)? | No |
| Resultado esperado | 3+ / PEGI 3 / ESRB Everyone (equivalente en cada país) |

Los textos, capturas y nombres de la ficha también tienen que ser aptos para PEGI 12 o menos (política 11.1). Por eso
las capturas no muestran juegos con violencia: solo la ventana de la app y la mira.

## Capacidad restringida: `runFullTrust`

Partner Center la detecta en el paquete y pide justificarla (*Opciones de envío > Capacidades restringidas*). Texto
para pegar (en inglés, lo lee un revisor):

> Crosshair T1 is a classic Win32 desktop application (Rust, no runtime dependencies) packaged as MSIX with the Desktop
> Bridge. runFullTrust is required for any packaged Win32 .exe to run. The app uses it only to create its own
> transparent, click-through, topmost window that draws a static crosshair, a tray icon, its own global hotkeys
> (RegisterHotKey) and its settings file in the package's LocalAppData folder. It requests no other capability. The
> self-updater of the standalone build is disabled when the app runs packaged (Microsoft Store handles updates), so the
> Store build never accesses the network. It does not run as administrator (asInvoker), installs no drivers or
> services, and does not read or modify other processes. Source code (MIT): https://github.com/stopt1mon-design/CrossHairT1

## Notas para la certificación

Las lee una persona (*Opciones de envío > Notas para la certificación*). Texto para pegar:

> Thank you for reviewing Crosshair T1. It is a free, open-source (MIT) crosshair overlay: it draws a static crosshair
> in the center of the screen in its own transparent, click-through window, for games running in windowed or
> borderless mode. No account, no internet connection, no ads, no in-app purchases. The optional self-updater of the
> standalone .exe is disabled in this packaged build: updates come only from Microsoft Store.
>
> How to test:
> 1. Launch the app. On first run it shows its terms of use and privacy policy; click "Accept". Nothing is created
>    and no crosshair is shown until they are accepted.
> 2. A crosshair appears in the center of the primary monitor and a red icon appears in the system tray. The settings
>    window opens automatically.
> 3. Change shape, color or size in the settings window: the on-screen crosshair updates immediately. F8 shows or
>    hides it.
> 4. Left-click the tray icon for the mini window; right-click it for Settings, Terms and privacy, and Exit.
> 5. "Start with Windows" (General tab) opens Windows Settings > Apps > Startup, where the user can enable the
>    package's startup task. It is disabled by default.
>
> Anti-cheat and third-party games: the app does not interact with any game. It does not read or write other
> processes' memory, inject code or DLLs, install drivers, capture the screen, hook the keyboard or mouse, or send
> input. The only optional input check ("Hide crosshair while aiming", off by default) polls GetAsyncKeyState for the
> single mouse button the user picks. Its terms tell users to follow the rules of each game and tournament. The source
> code and a technical transparency document are public:
> https://github.com/stopt1mon-design/CrossHairT1/blob/main/docs/TRANSPARENCIA.md
>
> Exclusive fullscreen games do not allow any overlay window on top; this is a Windows limitation and is stated in
> the description.

## Ficha en español (es-ES)

**Descripción** (hasta 10.000 caracteres):

```
Crosshair T1 pone una mira fija en el centro exacto de tu pantalla, encima de cualquier juego en modo ventana o ventana sin bordes. Es gratis, de código abierto y no tiene anuncios, ni cuentas, ni telemetría, ni conexión a internet.

La mira se dibuja en una ventana propia, transparente y que deja pasar los clics. Crosshair T1 no toca el juego: no lee su memoria, no inyecta código, no instala drivers, no captura la pantalla y no simula el teclado ni el ratón.

Qué puedes hacer:
• Elegir entre 12 miras listas o diseñar la tuya: largo, grosor, separación, contorno, punto central, estilo T, círculo y rotación.
• Cualquier color y opacidad, con brillo (bloom) opcional.
• Usar tu propia imagen PNG como mira.
• Guardar 5 perfiles y pasar de uno a otro con un atajo.
• Ocultar la mira mientras apuntas con el botón del ratón que elijas (opcional).
• Compartir tu mira con un código T1, e importar o exportar códigos de mira de Counter-Strike 2.
• Elegir el monitor y mover la mira píxel a píxel.
• Mostrar u ocultar la mira con F8 (configurable).
• En español e inglés.

Importante:
• Funciona con juegos en modo ventana o ventana sin bordes. En pantalla completa exclusiva Windows no deja dibujar encima de otro programa.
• Algunos juegos, ligas y torneos prohíben las miras externas. Revisa sus normas antes de usarla en competitivo.

Crosshair T1 no está afiliada a Valve ni a ningún otro desarrollador de juegos. Counter-Strike 2 es una marca de Valve Corporation.

Código fuente (MIT): https://github.com/stopt1mon-design/CrossHairT1
```

**Características del producto** (una por línea, hasta 20):

```
Mira siempre centrada, en cualquier resolución y escala de Windows
12 miras listas y editor completo
Colores, opacidad, contorno y brillo
Tu propia imagen PNG como mira
5 perfiles con atajo de teclado
Ocultar la mira al apuntar (opcional)
Códigos de mira T1 y de Counter-Strike 2
Sin anuncios, sin telemetría y sin internet
Código abierto (MIT)
```

**Novedades de esta versión**: `Primera versión en Microsoft Store.`

**Términos de búsqueda** (máximo 7, sin nombres de otros productos ni precios: política 10.1.3):

```
crosshair
mira
overlay
retícula
punto de mira
mira superpuesta
FPS
```

**Texto de copyright**: `© 2026 stopt1mon-design. Licencia MIT.`

**Capturas** (PNG, 1366×768 o más; mínimo 1, se recomiendan 4 o más): `es-1` a `es-4` de la carpeta de capturas del
proyecto. Sustitúyelas cuando puedas por capturas reales a 1920×1080 del escritorio con la mira encima de un juego
apto para todos los públicos (o del escritorio).

**Logo de la tienda 1:1** (300×300, recomendado): `logo-tienda-300x300.png` (`python tools/msix/assets.py` genera el
mismo diseño).

## Ficha en inglés (en-US)

**Description**:

```
Crosshair T1 puts a fixed crosshair in the exact center of your screen, on top of any game running in windowed or borderless mode. It is free and open source, with no ads, no accounts, no telemetry and no internet connection.

The crosshair is drawn in its own transparent, click-through window. Crosshair T1 never touches the game: it does not read its memory, inject code, install drivers, capture the screen or simulate keyboard or mouse input.

What you can do:
• Pick one of 12 ready-made crosshairs or design your own: length, thickness, gap, outline, center dot, T style, circle and rotation.
• Any color and opacity, with optional glow (bloom).
• Use your own PNG image as the crosshair.
• Save 5 profiles and switch between them with a hotkey.
• Hide the crosshair while aiming with the mouse button you choose (optional).
• Share your crosshair with a T1 code, and import or export Counter-Strike 2 crosshair codes.
• Choose the monitor and nudge the crosshair pixel by pixel.
• Show or hide it with F8 (configurable).
• In English and Spanish.

Important:
• Works with games in windowed or borderless mode. In exclusive fullscreen, Windows does not allow drawing on top of another program.
• Some games, leagues and tournaments ban external crosshairs. Check their rules before using it in competitive play.

Crosshair T1 is not affiliated with Valve or any other game developer. Counter-Strike 2 is a trademark of Valve Corporation.

Source code (MIT): https://github.com/stopt1mon-design/CrossHairT1
```

**Product features**:

```
Always centered, at any resolution and Windows scaling
12 ready-made crosshairs and a full editor
Colors, opacity, outline and glow
Your own PNG image as the crosshair
5 profiles with a hotkey
Hide the crosshair while aiming (optional)
T1 and Counter-Strike 2 crosshair codes
No ads, no telemetry, no internet
Open source (MIT)
```

**What's new**: `First release on Microsoft Store.`

**Search terms**:

```
crosshair
reticle
overlay
crosshair overlay
aim dot
FPS
custom crosshair
```

**Screenshots**: `en-1` to `en-4`.

## Lo que no hay que poner nunca

- "Aimbot", "cheat", "hack", "trainer", "ventaja injusta", "indetectable" o "anti-ban", ni en la ficha ni en los
  términos de búsqueda: hacen que el revisor la trate como software de trampas.
- Nombres de otros juegos o apps como término de búsqueda (CS2, Valorant, Fortnite...): lo prohíbe la política 10.1.3.
  En la descripción solo se nombra Counter-Strike 2 como compatibilidad de códigos, con el aviso de marca.
- Logos, capturas o arte de juegos de terceros en las capturas o en el icono.
- Promesas que la app no cumple (por ejemplo, que funciona en pantalla completa exclusiva).
