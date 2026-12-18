# Publicar Crosshair T1 gratis en Microsoft Store

Actualizada el 18 de diciembre de 2026. Fuentes: [registro gratuito para desarrolladores
individuales](https://blogs.windows.com/windowsdeveloper/2025/09/10/free-developer-registration-for-individual-developers-on-microsoft-store/),
[Microsoft Store Policies 7.20](https://learn.microsoft.com/windows/apps/publish/store-policies),
[opciones de envío](https://learn.microsoft.com/windows/uwp/publish/manage-submission-options),
[capturas e imágenes](https://learn.microsoft.com/windows/uwp/publish/app-screenshots-and-images) y
[StartupTask](https://learn.microsoft.com/uwp/api/Windows.ApplicationModel.StartupTask).

## Coste: 0 €

- La cuenta de desarrollador **individual** es gratis (sin tarjeta) desde septiembre de 2025.
- Se publica como **MSIX**, y Microsoft **firma el paquete gratis** al publicarlo: no hace falta comprar un
  certificado de firma de código. (Subir un `.exe` o `.msi` suelto sí exigiría un certificado de pago.)
- La app es gratis, así que no hace falta perfil de pagos ni formularios fiscales.

## Ya está hecho en el repositorio

- [x] La app detecta si se ejecuta como paquete MSIX y entonces guarda `crosshair.ini` en `%LOCALAPPDATA%\CrosshairT1`
      (la carpeta de instalación de la tienda es de solo lectura).
- [x] *Iniciar con Windows* en la versión de la tienda usa la tarea de inicio del paquete, desactivada por defecto; el
      botón abre *Configuración > Aplicaciones > Inicio*. La versión normal (`.exe` suelto y Steam) sigue igual.
- [x] Manifiesto MSIX con una sola capacidad (`runFullTrust`): `packaging/msix/AppxManifest.xml`.
- [x] Empaquetada, la app desactiva las actualizaciones automáticas desde GitHub (las hace Microsoft Store, y la
      política no permite que una app de la tienda se actualice sola), así que no se conecta a internet.
- [x] Logos del paquete en todos los tamaños: `packaging/msix/Assets` (se regeneran con `tools/msix/assets.py`).
- [x] Script de empaquetado: `packaging/msix/build-msix.ps1`.
- [x] GitHub Actions crea un MSIX de prueba en cada cambio y, al publicar una versión (`v*`), el MSIX para la tienda.
- [x] Política de privacidad y términos versión 3, con la versión de Microsoft Store. La app los pide otra vez.
- [x] Textos de la ficha, respuestas de IARC, justificación de `runFullTrust` y notas para el revisor:
      [TIENDA.md](TIENDA.md).

## Lo que solo puedes hacer tú, en este orden

1. **Cuenta de desarrollador.** Entra en <https://developer.microsoft.com/microsoft-store/register> con tu cuenta
   personal de Microsoft, elige **Individual** y verifica tu identidad con tu documento oficial y un selfie.
   El nombre para mostrar del editor (*publisher display name*) es el que verá la gente en la tienda.
2. **Reservar el nombre.** En Partner Center: *Apps y juegos > Nuevo producto > App MSIX o PWA*, nombre
   `Crosshair T1` (ver alternativas en TIENDA.md).
3. **Copiar la identidad del producto.** En *Administración de productos > Identidad del producto* apunta:
   - `Package/Identity/Name` (algo como `12345Tony.CrosshairT1`)
   - `Package/Identity/Publisher` (algo como `CN=1A2B3C4D-...`)
   - `Package/Properties/PublisherDisplayName`
4. **Guardarla en GitHub.** En el repositorio: *Settings > Secrets and variables > Actions > Variables > New
   repository variable*, crea `MSIX_IDENTITY_NAME`, `MSIX_PUBLISHER`, `MSIX_PUBLISHER_DISPLAY_NAME` y, si el nombre
   reservado no es exactamente `Crosshair T1`, `MSIX_DISPLAY_NAME`. (O pásame los valores y lo hago yo.) No son
   secretos: se ven en cualquier paquete publicado.
5. **Publicar una versión.** `git tag v1.1.0 && git push origin v1.1.0`. Cuando termine *release* en Actions, descarga el
   artefacto **CrosshairT1-msix-store** (un `.zip` con `CrosshairT1_1.1.0.0_x64.msix`).
6. **(Recomendado) Probarlo en tu PC antes de subirlo.** En PowerShell, desde el repositorio con el `.exe` compilado:
   `pwsh packaging/msix/build-msix.ps1 -TestCertificate`, importa el `.cer` que genera en *Personas de confianza* del
   equipo local y abre el `.msix`. Comprueba que se instala, que pide los términos, que guarda los ajustes al
   reiniciarla y que el botón *Iniciar con Windows…* abre la página de Inicio de Windows. Para quitar el certificado de
   prueba después: `certmgr.msc`.
   Opcional: pasar el **Windows App Certification Kit** (viene con el SDK de Windows) sobre el `.msix`; es la misma
   prueba automática que hace la tienda.
7. **Crear el envío** en Partner Center, con TIENDA.md al lado:
   1. *Precio y disponibilidad*: gratis, todos los mercados, pública.
   2. *Propiedades*: categoría *Utilidades y herramientas*, URL de privacidad, web y soporte.
   3. *Clasificación por edades*: cuestionario IARC.
   4. *Paquetes*: sube el `.msix`. Partner Center comprueba que la identidad coincide con la reservada.
   5. *Fichas de Store*: español (es-ES) e inglés (en-US), con capturas `es-*` y `en-*` y el logo 300×300.
   6. *Opciones de envío*: justificación de `runFullTrust` y notas para la certificación.
8. **Enviar a certificación.** Suele tardar de unas horas a 3 días hábiles. Si la rechazan, el informe dice qué política
   y en qué paso: pásamelo y lo corrijo.
9. **Publicada.** Las actualizaciones siguientes: nueva etiqueta `v*`, nuevo envío con el `.msix` nuevo (el número de
   versión tiene que subir siempre).

## Si algo cambia después

- **Cambias los términos o la privacidad:** como en Steam, edita los cuatro archivos de `docs/legal`, sube su versión y
  `TERMS_VERSION` en `src/config.rs`. Si la URL de privacidad cambia, actualízala en *Propiedades*.
- **Añades algo que use internet en la versión de la tienda:** cambia antes la privacidad, explícalo en las notas
  para la certificación y en la ficha, y recuerda que las actualizaciones las sigue haciendo Microsoft Store.
