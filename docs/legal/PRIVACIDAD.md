# Política de privacidad de Crosshair T1

Versión 1, en vigor desde el 7 de octubre de 2026.

## Resumen

**Crosshair T1 no recopila, no guarda fuera de tu PC y no envía ningún dato personal.** No tiene cuentas, ni telemetría, ni estadísticas de uso, ni informes de errores automáticos, ni anuncios, y no se conecta a internet.

## Qué datos trata la app

| Dato | Dónde se queda | Para qué |
|---|---|---|
| Tu configuración (miras, colores, perfiles, atajos, idioma, fondo) y la versión de los términos que aceptaste | Archivo `crosshair.ini`, junto al `.exe`, en tu PC | Recordar tus ajustes |
| La ruta de las imágenes que elijas como mira o como fondo | El mismo `crosshair.ini` | Volver a cargarlas al abrir la app |

Nada de esto sale de tu PC. Para borrarlo todo, cierra la app y borra `crosshair.ini` (o desinstálala).

## Permisos que usa la app en tu PC

Ninguno necesita permisos de administrador. Los marcados como opcionales están desactivados hasta que los actives tú.

| Permiso | Cuándo | Qué hace exactamente |
|---|---|---|
| Ventana superpuesta | Siempre | Dibuja la mira en una ventana transparente que deja pasar los clics. No toca el juego. |
| Atajos de teclado globales | Siempre (puedes cambiarlos o quitarlos) | Registra solo sus propios atajos con `RegisterHotKey` (por defecto `F8`). No ve ninguna otra tecla. |
| Botón derecho del ratón | Opcional: solo con *Ocultar al apuntar* | Comprueba si el botón derecho está pulsado para ocultar la mira. No registra, guarda ni envía nada, y no lee ninguna otra tecla ni la posición del ratón. |
| Iniciar con Windows | Opcional | Añade un valor `CrosshairT1` en `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Se borra al desactivarlo. |
| Portapapeles | Solo al pulsar *Copiar* o *Pegar* un código de mira | Lee o escribe ese código. No mira el portapapeles en ningún otro momento. |
| Archivos de imagen | Solo cuando eliges una imagen | Abre la imagen que eliges para usarla como mira o fondo. |

El detalle técnico, comprobable en el código, está en [TRANSPARENCIA.md](../TRANSPARENCIA.md).

## Steam

Si usas la versión de Steam, Steam (Valve) puede registrar datos como el tiempo de uso, igual que con cualquier programa de su tienda. Eso lo hace Steam, no Crosshair T1, y se rige por la [política de privacidad de Valve](https://store.steampowered.com/privacy_agreement/). Crosshair T1 no usa la API de Steam para recoger datos.

## Menores

Como la app no recoge datos de nadie, tampoco recoge datos de menores.

## Tus derechos

Las leyes de protección de datos (como el RGPD en la Unión Europea, o las leyes de México, Argentina, Colombia, Chile y otros países) te dan derecho a acceder a tus datos, corregirlos y borrarlos. Como todos los datos de la app están solo en tu PC, puedes hacerlo tú mismo abriendo o borrando `crosshair.ini`. Los autores no tienen ningún dato tuyo que entregar ni borrar.

## Cambios

Si una versión futura cambiara algo de esta política (por ejemplo, si añadiera una función opcional que use internet), se subirá el número de versión, se explicará el cambio y la app te pedirá que lo aceptes antes de activarlo.

## Contacto

https://github.com/stopt1mon-design/CrossHairT1/issues
