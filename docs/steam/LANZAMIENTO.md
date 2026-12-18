# Lanzar Crosshair T1 en Steam: lista de pasos

Actualizada el 7 de octubre de 2026. Plazos y precios según la documentación de Steamworks; la investigación completa
con fuentes está en las notas del proyecto.

## Ya está hecho en el repositorio

- [x] Términos de uso y política de privacidad en español e inglés: [`docs/legal`](../legal).
- [x] La app los muestra al abrirse la primera vez y no hace nada (ni crea archivos ni muestra la mira) hasta que se
      aceptan. Si cambian, se sube `TERMS_VERSION` en `src/config.rs` y la app vuelve a pedirlos.
- [x] Pantalla de permisos dentro de la misma ventana (pestaña *Privacidad y permisos*): qué toca la app en el PC y qué
      es opcional.
- [x] Se pueden volver a leer desde el icono de la bandeja: *Términos y privacidad*.
- [x] Textos de la tienda, requisitos y etiquetas: [`TIENDA.md`](TIENDA.md).
- [x] Cápsulas de la tienda y de la biblioteca: `tools/steam/capsulas.py`.
- [x] Plantilla de subida con SteamPipe: `tools/steam/app_build.vdf`.
- [x] Código abierto (MIT), compilación en GitHub Actions con atestación de procedencia, `SECURITY.md` y
      [`TRANSPARENCIA.md`](../TRANSPARENCIA.md).

## Lo que solo puedes hacer tú, en este orden

Los tiempos de espera empiezan a contar en el paso 4, así que conviene hacer los pasos 1 a 4 cuanto antes.

1. **Cuenta de Steamworks.** Entra en partner.steamgames.com con tu cuenta de Steam y regístrate con tu **nombre legal
   real**, el mismo del titular de la cuenta bancaria. Activa Steam Guard con el móvil (lo exige Steamworks).
2. **Información fiscal.** Rellena la entrevista fiscal de Steamworks (si no vives en EE. UU., genera el equivalente al
   formulario W-8BEN; si tu país tiene tratado fiscal con EE. UU., indícalo). Valve tarda de 2 a 7 días hábiles en
   validarla.
3. **Datos bancarios.** Valve los pide aunque la app sea gratis.
4. **Pagar los 100 USD de Steam Direct** (no se puede con saldo del monedero de Steam). Con la app gratis no se
   recuperan. **Desde aquí hay que esperar 30 días para poder lanzar.**
5. **Crear la app en Steamworks** y apuntar el **App ID** y el **ID del depósito** de Windows. Ponlos en
   `tools/steam/app_build.vdf` (o pásamelos y lo hago yo).
6. **Página de la tienda** (*Store Page Admin*):
   - Copia los textos de `TIENDA.md` en inglés y español.
   - Sube las cápsulas que genera `tools/steam/capsulas.py` (o las tuyas).
   - Haz al menos **5 capturas reales a 1920×1080** (la lista sugerida está en `TIENDA.md`).
   - Rellena el **cuestionario de contenido** (no hay violencia, sexo ni compras) y la **declaración de contenido
     generado con IA** (ninguno en la app).
   - En *Información de soporte*, pon como web el repositorio de GitHub y un correo de contacto.
   - Opcional: un tráiler corto de la app funcionando.
7. **Enviar la página a revisión.** Valve tarda de 3 a 5 días hábiles.
8. **Publicar la página "Próximamente".** Tiene que estar visible al menos **2 semanas** antes del lanzamiento.
9. **Subir la build:**
   1. Descarga el SDK de Steamworks (incluye `steamcmd` y `ContentBuilder`).
   2. Descarga el `.exe` de la última Release de GitHub (el que tiene atestación) en `build/Release/`.
   3. Ejecuta `steamcmd +login <tu_usuario> +run_app_build <ruta>/tools/steam/app_build.vdf +quit`.
   4. En Steamworks, en *Installation > General*, crea la opción de inicio: ejecutable `CrosshairT1.exe`, sistema
      Windows.
   5. Pon la build en la rama `default` y prueba a instalarla desde tu biblioteca de Steam.
10. **Enviar la build a revisión** (3 a 5 días hábiles). Valve comprueba que arranca y que hace lo que dice la página.
11. **Lanzar** cuando hayan pasado los 30 días del paso 4 y las 2 semanas de "Próximamente".

## Recomendado antes del lanzamiento

- **Hacer público el repositorio** (Settings > General > Change visibility). Es necesario para pedir la firma gratuita.
- **Firmar el `.exe` gratis con SignPath Foundation** (signpath.org, solicitud para proyectos open source). Es lo que más
  reduce los avisos de antivirus y de SmartScreen.
- Analizar cada versión en VirusTotal y, si algún antivirus da un falso positivo, enviarla a ese fabricante (Microsoft:
  portal WDSI).
- Que un abogado revise los términos y la privacidad, sobre todo si vas a ganar dinero con la app más adelante o a
  añadir funciones con internet. Los de `docs/legal` están escritos con cuidado, pero no son asesoramiento legal.

## Si algo cambia después del lanzamiento

- **Cambias los términos o la privacidad:** edita los cuatro archivos de `docs/legal`, sube su número de versión y
  `TERMS_VERSION` en `src/config.rs`. La app los pedirá de nuevo a todo el mundo.
- **Añades algo que use internet o recoja datos:** primero hay que cambiar la política de privacidad y
  `TRANSPARENCIA.md`, y la función tiene que estar desactivada hasta que el usuario la acepte.
