# Contribuir a Crosshair T1

¡Gracias por querer ayudar! Crosshair T1 es gratis, sin anuncios y de código abierto (MIT).

## Ideas y fallos

- **Fallo**: abre un issue con la plantilla *Informar de un fallo* e incluye tu versión de Windows, la de
  Crosshair T1 y, si puedes, tu `crosshair.ini`.
- **Idea**: usa la plantilla *Proponer una idea*.
- **Problema de seguridad**: nunca en un issue público. Sigue [SECURITY.md](SECURITY.md).

## Código

1. Haz un fork y crea una rama desde `main`.
2. Compila y pasa las pruebas (ver *Compilar* en el [README](README.md)).
3. Ejecuta la comprobación anti-cheat: `python tools/politica/verificar.py`.
4. Abre un pull request explicando qué cambia y por qué. Si cambia la interfaz, añade una captura.

Estilo: Rust estable, `cargo fmt` y `cargo clippy` sin avisos, Win32 directo (`windows-sys`) y solo bibliotecas que ya
trae Windows. Comentarios en español.

## Reglas que no se negocian

Crosshair T1 debe seguir siendo una superposición limpia ([docs/ANTICHEAT.md](docs/ANTICHEAT.md)). No se aceptan
cambios que:

- lean o escriban la memoria de otros procesos, inyecten código o instalen ganchos;
- envíen clics o teclas, añadan macros o cualquier ayuda para apuntar;
- capturen o analicen la pantalla;
- instalen drivers o servicios, o pidan permisos de administrador;
- se conecten a internet, añadan telemetría o anuncios;
- ofusquen, empaqueten o escondan el programa de antivirus o anti-cheat.

Si algo de lo que hace la app cambia (archivos, registro, permisos), actualiza también
[docs/TRANSPARENCIA.md](docs/TRANSPARENCIA.md).

## Licencia y nombre

Al enviar un pull request aceptas que tu aportación se publique con la [licencia MIT](LICENSE) del proyecto.
Mantén la línea `SPDX-License-Identifier: MIT` al principio de cada archivo de código.

La licencia MIT cubre el código, no el nombre ni el logo: "Crosshair T1" y su icono identifican la versión oficial.
Si publicas una versión modificada, usa otro nombre y otro icono para que nadie la confunda con la original.
