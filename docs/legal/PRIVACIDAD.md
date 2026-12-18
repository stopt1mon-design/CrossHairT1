# Política de privacidad de Crosshair T1

Versión 3, en vigor desde el 18 de diciembre de 2026. Cambio respecto a la versión 2: se añade la versión de Microsoft Store (dónde guarda la configuración, cómo se inicia con Windows y que no usa las actualizaciones automáticas). Lo que la app recoge no cambia.

## Resumen

**Crosshair T1 no recopila, no guarda fuera de tu PC y no envía ningún dato personal.** No tiene cuentas, ni telemetría, ni estadísticas de uso, ni informes de errores automáticos, ni anuncios. No se conecta a internet, salvo que actives las actualizaciones automáticas, y aun así solo para consultar y descargar versiones nuevas de GitHub.

**Tampoco captura ni graba la pantalla, no lee la memoria ni los archivos de ningún juego, no inyecta código en otros programas, no instala drivers y no simula el teclado ni el ratón.** Solo dibuja la mira en su propia ventana transparente.

## Qué datos trata la app

| Dato | Dónde se queda | Para qué |
|---|---|---|
| Tu configuración (miras, colores, perfiles, atajos, idioma, fondo) y la versión de los términos que aceptaste | Archivo `crosshair.ini`, en tu PC: junto al `.exe`, o en la carpeta privada de la app (`%LOCALAPPDATA%\CrosshairT1`, que Windows guarda aparte) si la instalaste desde Microsoft Store | Recordar tus ajustes |
| La ruta de las imágenes que elijas como mira o como fondo | El mismo `crosshair.ini` | Volver a cargarlas al abrir la app |
| Si activaste las actualizaciones y cuándo se comprobó por última vez | El mismo `crosshair.ini` | No comprobar más de una vez al día |

Nada de esto sale de tu PC. Para borrarlo todo, cierra la app y borra `crosshair.ini`, o desinstálala (en la versión de Microsoft Store, al desinstalarla Windows borra también su carpeta privada).

## Permisos que usa la app en tu PC

Ninguno necesita permisos de administrador. Los marcados como opcionales están desactivados hasta que los actives tú.

| Permiso | Cuándo | Qué hace exactamente |
|---|---|---|
| Ventana superpuesta | Siempre | Dibuja la mira en una ventana transparente que deja pasar los clics. No toca el juego. |
| Atajos de teclado globales | Siempre (puedes cambiarlos o quitarlos) | Registra solo sus propios atajos con `RegisterHotKey` (por defecto `F8`). No ve ninguna otra tecla. |
| Un botón del ratón | Opcional: solo con *Ocultar al apuntar* | Comprueba si el botón que elijas (derecho, central o lateral) está pulsado para ocultar la mira. No registra, guarda ni envía nada, y no lee ninguna otra tecla ni la posición del ratón. |
| Iniciar con Windows | Opcional | Añade un valor `CrosshairT1` en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Se borra al desactivarlo. En la versión de Microsoft Store es una tarea de inicio de Windows, desactivada por defecto, que activas o desactivas tú en *Configuración > Aplicaciones > Inicio*. |
| Portapapeles | Solo al pulsar *Copiar* o *Pegar* un código de mira | Lee o escribe ese código. No mira el portapapeles en ningún otro momento. |
| Archivos de imagen | Solo cuando eliges una imagen | Abre la imagen que eliges para usarla como mira o fondo. |
| Internet | Opcional: solo con *Actualizaciones automáticas* (la app pregunta la primera vez; puedes cambiarlo en Configuración > General) | Una vez al día consulta en `api.github.com` la última versión publicada de este repositorio. Si hay una nueva, descarga `CrosshairT1.exe` y `SHA256SUMS.txt` de las Releases oficiales en GitHub, comprueba la huella SHA-256 y sustituye el `.exe` para el próximo inicio. No envía ningún dato tuyo ni de la app; como en cualquier conexión, GitHub ve tu dirección IP, regida por la [declaración de privacidad de GitHub](https://docs.github.com/es/site-policy/privacy-policies/github-general-privacy-statement). Las versiones de Steam y de Microsoft Store no usan esto: las actualiza su tienda. |

El detalle técnico, comprobable en el código, está en [TRANSPARENCIA.md](../TRANSPARENCIA.md).

## Steam

Si usas la versión de Steam, Steam (Valve) puede registrar datos como el tiempo de uso, igual que con cualquier programa de su tienda. Eso lo hace Steam, no Crosshair T1, y se rige por la [política de privacidad de Valve](https://store.steampowered.com/privacy_agreement/). Crosshair T1 no usa la API de Steam para recoger datos.

## Microsoft Store

Si instalas la app desde Microsoft Store, Microsoft puede registrar datos de la descarga, la instalación, las actualizaciones y los informes de error de Windows, igual que con cualquier app de su tienda, y puede compartir con el desarrollador estadísticas agregadas y anónimas (por ejemplo, el número de descargas). Eso lo hace Microsoft, no Crosshair T1, y se rige por la [declaración de privacidad de Microsoft](https://privacy.microsoft.com/privacystatement). En la versión de la tienda las actualizaciones automáticas no existen (la actualiza Microsoft Store), así que la app no se conecta nunca a internet.

## Menores

Como la app no recoge datos de nadie, tampoco recoge datos de menores.

## Tus derechos

Las leyes de protección de datos (como el RGPD en la Unión Europea, o las leyes de México, Argentina, Colombia, Chile y otros países) te dan derecho a acceder a tus datos, corregirlos y borrarlos. Como todos los datos de la app están solo en tu PC, puedes hacerlo tú mismo abriendo o borrando `crosshair.ini`, o desinstalando la app. Los autores no tienen ningún dato tuyo que entregar ni borrar.

## Cambios

Si una versión futura cambiara algo de esta política, se subirá el número de versión, se explicará el cambio y la app te pedirá que lo aceptes antes de activarlo. La versión 2 añadió las actualizaciones automáticas opcionales.

## Contacto

https://github.com/stopt1mon-design/CrossHairT1/issues
