# Reglas anti-cheat de Crosshair T1

Crosshair T1 quiere que cualquier antivirus, anti-cheat o tienda pueda comprobar en minutos que es un programa
inofensivo. Para eso sigue estas reglas, y un control automático en cada cambio impide romperlas.

*An English version is at the end.*

## Las reglas

1. **Solo una ventana superpuesta.** La mira es una ventana de Windows transparente, siempre encima y que deja
   pasar los clics, la misma técnica que usan las superposiciones de Discord, Steam o los contadores de FPS.
2. **Nunca toca el juego.** No abre su proceso, no lee ni escribe su memoria, no inyecta código ni DLL, no instala
   ganchos (`SetWindowsHookEx`) y no se engancha a DirectX, Vulkan ni OpenGL.
3. **Sin drivers ni servicios.** Se ejecuta con permisos de usuario normal (`asInvoker`); nunca pide administrador.
4. **No juega por ti.** No mueve el ratón, no envía clics ni teclas (`SendInput`), no tiene macros ni
   automatismos y no detecta enemigos.
5. **No mira la pantalla.** No captura ni analiza la imagen del juego ni de otras ventanas.
6. **Mira estática.** No sigue el retroceso, la dispersión ni ningún dato del juego: dibuja siempre lo mismo en el
   centro de la pantalla.
7. **Sin red por su cuenta.** No hay telemetría ni anuncios. La única conexión es la de las actualizaciones
   automáticas, opcionales y desactivadas hasta que las aceptas: consulta y descarga versiones solo de las Releases
   de este repositorio en GitHub, comprueba su SHA-256 y nunca habla con un juego.
8. **Sin trucos para esconderse.** No se ofusca, no se empaqueta (UPX y similares), no detecta depuradores, no
   cambia su nombre ni el de su ventana para pasar desapercibido y no se oculta de las capturas. Si un anti-cheat
   quiere verla, la ve.
9. **Código abierto y binario verificable.** Cada `.exe` lo compila GitHub Actions desde este repositorio, con
   atestación de procedencia firmada y huella SHA-256 (ver [SECURITY.md](../SECURITY.md)).

La única entrada que lee es opcional: con *Ocultar la mira al apuntar* activado (desactivado por defecto) consulta
con `GetAsyncKeyState` si está pulsado el botón del ratón que elegiste. Detalle completo en
[TRANSPARENCIA.md](TRANSPARENCIA.md).

## Cómo se hace cumplir

- [`tools/politica/verificar.py`](../tools/politica/verificar.py) busca en `src/` y `rust/src/` las funciones de Windows que
  romperían estas reglas (memoria de otros procesos, inyección, ganchos, entrada simulada, drivers, captura,
  antidepuración, red) y lee la tabla de importaciones del `.exe` para comprobar que solo usa DLL de Windows
  permitidas. La red (WinHTTP) solo se acepta dentro de `src/update.cpp` y, en la versión en Rust, de `rust/src/win/update.rs`.
- El flujo [`politica`](../.github/workflows/politica.yml) lo ejecuta en cada cambio y en cada pull request, y el
  flujo `release` lo ejecuta antes de crear cada versión. Si falla, el cambio no debe entrar.
- Cualquier contribución que necesite saltarse una regla se rechaza (ver [CONTRIBUTING.md](../CONTRIBUTING.md)).

## Lo que no se puede prometer

Ser inofensivo no significa estar permitido en todas partes:

- **Las normas de cada juego mandan.** Algunos juegos, ligas y torneos (por ejemplo, competiciones con
  anti-cheat a nivel kernel o reglas LAN) prohíben cualquier mira externa o cualquier superposición, aunque no
  toque el juego. Revisa sus normas antes de usarla en competitivo. El usuario es responsable de cumplirlas.
- **Ningún anti-cheat "aprueba" programas por adelantado**, y ninguno publica listas blancas. Lo que sí ayuda es
  ser transparente, verificable y firmado, que es lo que hacen estas reglas.
- **Pantalla completa exclusiva**: Windows no deja dibujar encima. Usa ventana sin bordes.

## Para que los antivirus no se quejen

Un `.exe` nuevo y sin firma puede mostrar el aviso de SmartScreen ("Windows protegió su PC") o un falso positivo
en algún antivirus, simplemente porque todavía no tiene reputación. Lo que ayuda, de menos a más:

1. **Huella SHA-256 y atestación** en cada versión (ya se hace).
2. **Análisis en VirusTotal**: sube el `.exe` de cada versión a [virustotal.com](https://www.virustotal.com) y
   pon el enlace en las notas de la versión. Si algún motor da un falso positivo, repórtalo a ese fabricante
   desde su web (Microsoft: [envío de archivos](https://www.microsoft.com/en-us/wdsi/filesubmission)).
3. **Firma de código**. Es lo que más reduce los avisos:
   - **[SignPath Foundation](https://signpath.org)**: certificado gratis para proyectos de código abierto. Pide,
     entre otras cosas, licencia OSI (MIT vale), que el proyecto ya tenga versiones publicadas, compilación en
     CI, MFA en las cuentas y una sección "Code signing policy" en la web de descarga.
   - **Azure Artifact Signing** (antes *Trusted Signing*): de pago y, por ahora, solo para desarrolladores
     individuales de EE. UU. y Canadá u organizaciones de ciertos países; Colombia no está en la lista.
   - **Steam**: los juegos y apps se distribuyen desde Steam, que ya genera confianza aunque el `.exe` no esté
     firmado.
4. **No empaquetar ni ofuscar** el `.exe` (ya se cumple): los empaquetadores son la causa más común de falsos
   positivos.

## Si un anti-cheat bloquea Crosshair T1

Escribe al soporte del juego con este texto (y el enlace a este repositorio):

> Crosshair T1 es una superposición externa de código abierto (MIT): una ventana transparente que dibuja una mira
> estática. No abre el proceso del juego, no lee ni escribe memoria, no inyecta código, no usa drivers, no envía
> entrada y no captura la pantalla. Cada versión se compila en GitHub Actions con atestación de procedencia.
> Código y detalles: https://github.com/stopt1mon-design/CrossHairT1/blob/main/docs/ANTICHEAT.md

---

## English

Crosshair T1 follows these rules, and CI enforces them on every change
([`tools/politica/verificar.py`](../tools/politica/verificar.py), workflow `politica`):

1. It is only a transparent, topmost, click-through window (same technique as Discord, Steam or FPS-counter overlays).
2. It never touches the game: no process handles, no memory reads or writes, no code or DLL injection, no hooks,
   no DirectX/Vulkan/OpenGL hooking.
3. No drivers or services; runs as a normal user (`asInvoker`).
4. No input automation: no `SendInput`, macros or aim assistance.
5. No screen capture or analysis.
6. Static crosshair: no recoil or spread tracking, no game data.
7. No telemetry or ads. The only network access is the optional, off-by-default updater (`src/update.cpp`, or `rust/src/win/update.rs` in the Rust version), which
   only talks to this repository's GitHub releases and verifies SHA-256 checksums.
8. No evasion: no packing, obfuscation, anti-debugging, window renaming or capture hiding.
9. Open source, with CI-built binaries, signed build provenance and SHA-256 checksums.

Being harmless does not mean it is allowed everywhere: some games, leagues and tournaments ban any external
crosshair or overlay. Check their rules before using it in competitive play.
