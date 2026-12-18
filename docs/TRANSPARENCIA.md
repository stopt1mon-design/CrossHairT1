# Transparencia: qué hace Crosshair T1 en tu PC

Este documento es para usuarios, antivirus, sistemas anti-cheat y tiendas (Steam) que quieran saber exactamente qué
hace el programa. Todo lo que se afirma aquí se puede comprobar en el código de [`src/`](../src).

*An English summary is at the end.*

## Qué es

Una ventana de Windows transparente, siempre encima y que deja pasar los clics (`WS_EX_LAYERED | WS_EX_TRANSPARENT`,
dibujada con `UpdateLayeredWindow`). En esa ventana se dibuja la mira. Es el mismo mecanismo que usan las
superposiciones de Discord, Steam o los contadores de FPS.

## Qué NO hace

| No hace | Cómo se puede comprobar |
|---|---|
| Leer o escribir la memoria de otros procesos | No usa `OpenProcess`, `ReadProcessMemory` ni `WriteProcessMemory` |
| Inyectar código o DLL en juegos | No usa `CreateRemoteThread`, `SetWindowsHookEx` ni `LoadLibrary` sobre otros procesos |
| Instalar drivers o servicios | No hay ningún `.sys` ni llamadas al administrador de servicios |
| Capturar ni analizar la pantalla | No lee píxeles de la pantalla ni de otras ventanas |
| Registrar el teclado o el ratón | No usa ganchos de teclado ni de ratón; solo `RegisterHotKey` para sus propios atajos. Única excepción: si activas *Ocultar la mira al apuntar* (desactivada por defecto), consulta cada 10 ms con `GetAsyncKeyState` si está pulsado el botón del ratón que hayas elegido para apuntar (derecho, central, lateral 1 o lateral 2; clave `boton_apuntar` de `crosshair.ini`), y nada más: nunca lee el teclado, ni la posición del ratón, ni nada del juego. No guarda ni envía esa información |
| Mover el ratón, disparar o apuntar | No usa `SendInput` ni `mouse_event` |
| Conectarse a internet | No usa sockets, WinHTTP ni WinINet. No hay telemetría, anuncios ni actualizaciones automáticas |
| Pedir permisos de administrador | El manifiesto pide `asInvoker`: se ejecuta con los permisos normales del usuario |

## Qué SÍ toca en el sistema

| Qué | Dónde | Para qué |
|---|---|---|
| Archivo `crosshair.ini` | Junto al `.exe`; en la versión de Microsoft Store, en `%LOCALAPPDATA%\CrosshairT1` (la carpeta privada del paquete, que Windows borra al desinstalar) | Guardar la configuración y los perfiles |
| Valor del registro `CrosshairT1` | `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` | Solo si activas *Iniciar con Windows*; se borra al desactivarlo. En la versión de Microsoft Store no se usa el registro: es la tarea de inicio `CrosshairT1Startup` del paquete, desactivada por defecto, que se activa en *Configuración > Aplicaciones > Inicio* |
| Portapapeles | — | Solo al pulsar *Pegar* o *Copiar* un código de mira de CS2 |
| Imagen PNG propia | Archivo que eliges en tu disco (`GetOpenFileNameW`, `comdlg32`) | Solo con la forma *Imagen*: se lee con GDI+ para dibujarla como mira y su ruta se guarda en `crosshair.ini`. No se copia ni se sube a ningún sitio |
| Imagen de fondo propia | Archivo que eliges en tu disco (`GetOpenFileNameW`) o la ruta `fondo_imagen` de `crosshair.ini` | Solo si eliges el fondo *Imagen* en la ventana de configuración: se abre con GDI+, se ajusta al tamaño de la ventana y se cierra. Se guardan en `crosshair.ini` las claves `fondo` (liso, mira o imagen), `fondo_imagen` y `fondo_oscurecer`. No se copia ni se sube a ningún sitio |
| Atajos globales | `RegisterHotKey` | Mostrar u ocultar la mira y cambiar de perfil |
| Icono en la bandeja | `Shell_NotifyIcon` | Abrir la configuración |

Bibliotecas que usa, todas incluidas en Windows: `user32`, `gdi32`, `gdiplus`, `shell32`, `dwmapi`, `advapi32`, `comdlg32`.

## Origen del ejecutable

- Código abierto con licencia MIT.
- Cada `.exe` publicado lo compila GitHub Actions desde este repositorio y lleva una atestación de procedencia
  firmada. Se verifica con `gh attestation verify CrosshairT1.exe -R stopt1mon-design/CrossHairT1`.
- Los datos de versión del `.exe` (clic derecho > Propiedades > Detalles) indican el nombre del producto, el autor y la
  dirección de este repositorio.
- Más detalles en [SECURITY.md](../SECURITY.md).

## Anti-cheat

Al no tocar el proceso del juego, Crosshair T1 funciona igual que cualquier superposición externa. Aun así, algunos
juegos prohíben en sus normas cualquier mira externa en partidas competitivas. Revisa las reglas de cada juego.

---

## English summary

Crosshair T1 is an **external overlay**: a transparent, topmost, click-through window (`WS_EX_LAYERED |
WS_EX_TRANSPARENT`) that draws a static crosshair. It does **not** read or write other processes' memory, inject code
or DLLs, install drivers or services, capture the screen, hook the keyboard or mouse, send input, or access the
network. It runs without administrator rights (`asInvoker`). The only input it reads is optional: when the user
enables "Hide crosshair while aiming" (off by default), it polls `GetAsyncKeyState` every 10 ms for the single mouse
button the user picked as the aim button (right, middle, side 1 or side 2), and nothing else. It never reads the
keyboard or the cursor position, uses no keyboard or mouse hooks and never touches the game.

It only writes `crosshair.ini` next to the executable (in the Microsoft Store/MSIX build: `%LOCALAPPDATA%\CrosshairT1`,
the package's private folder), and an optional `HKCU\...\Run` value when the user enables "Start with Windows" (in
the MSIX build: the package startup task, disabled by default and controlled by the user in Windows Settings). It uses the clipboard only when the user imports or exports a CS2 crosshair code. With the
"Image" shape it reads a local PNG file the user picks through the standard Open dialog (`GetOpenFileNameW`).
Likewise, if the user picks an "Image" background for the settings window, it reads that local image (chosen in the
same dialog or stored as `fondo_imagen` in `crosshair.ini`), scales it to the window and closes it.

Every released binary is built by GitHub Actions from this public repository (MIT license) and carries a signed build
provenance attestation: `gh attestation verify CrosshairT1.exe -R stopt1mon-design/CrossHairT1`.
Security reports: see [SECURITY.md](../SECURITY.md).
