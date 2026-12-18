# Seguridad

## Informar de un fallo

Si encuentras un problema de seguridad en Crosshair T1, **no abras un issue público**. Infórmalo en privado desde
[Security > Report a vulnerability](https://github.com/stopt1mon-design/CrossHairT1/security/advisories/new).
Se responde lo antes posible y, una vez corregido, se publica un aviso con el crédito para quien lo encontró.

Solo se da soporte a la última versión publicada en [Releases](https://github.com/stopt1mon-design/CrossHairT1/releases).

## Descargas oficiales

El único origen oficial del programa es este repositorio:

- **Releases** de GitHub: `https://github.com/stopt1mon-design/CrossHairT1/releases`
- La página de Steam de Crosshair T1, cuando esté publicada.

Cualquier otra web que ofrezca "Crosshair T1" puede traer un archivo modificado. Comprueba siempre el origen del `.exe`
como se explica abajo.

## Comprobar que un `.exe` es original

Cada `.exe` lo compila GitHub Actions a partir del código público de este repositorio. Nadie lo compila a mano.
GitHub firma una **atestación de procedencia** (SLSA, con Sigstore) que une el archivo exacto con el commit y el
flujo de trabajo que lo generaron.

Con la [CLI de GitHub](https://cli.github.com/):

```sh
gh attestation verify CrosshairT1.exe -R stopt1mon-design/CrossHairT1
```

Si el archivo se modificó aunque sea un byte, la verificación falla. También puedes comparar la huella SHA-256 con la
de `SHA256SUMS.txt` que acompaña a cada versión:

```powershell
Get-FileHash .\CrosshairT1.exe -Algorithm SHA256
```

Cada versión enlaza también su análisis en [VirusTotal](https://www.virustotal.com). Un `.exe` nuevo y sin firma de
código puede mostrar el aviso de SmartScreen o, rara vez, un falso positivo: si pasa, compara la huella antes de
ejecutarlo y avísanos con un issue.

## Actualizaciones automáticas

Son opcionales. Si las activas, la app solo descarga versiones publicadas en las Releases de este repositorio y
comprueba que la huella SHA-256 del `.exe` coincide con la de `SHA256SUMS.txt` antes de instalarlo. Detalle en
[docs/TRANSPARENCIA.md](docs/TRANSPARENCIA.md#actualizaciones-automáticas-opcionales). Por eso la cuenta que
publica versiones debe tener activada la verificación en dos pasos.

## Protecciones del repositorio

- **CodeQL** analiza el código Rust en cada cambio y cada semana (consultas `security-extended`).
- **OpenSSF Scorecard** puntúa públicamente las prácticas de seguridad del proyecto.
- **Dependabot** mantiene al día las acciones de GitHub, que están fijadas por su hash de commit.
- Los flujos de trabajo tienen permisos de solo lectura salvo lo imprescindible para publicar.
- El programa no tiene dependencias de terceros: solo usa bibliotecas que ya trae Windows.
- El flujo **politica** comprueba en cada cambio que el código y el `.exe` siguen las
  [reglas anti-cheat](docs/ANTICHEAT.md): sin acceso a otros procesos, inyección, ganchos, entrada simulada,
  drivers, captura de pantalla ni red.
- Las versiones se crean como borrador desde GitHub Actions y se publican a mano después de revisarlas; una versión
  publicada nunca se modifica.

Qué hace y qué no hace el programa en el sistema: [docs/TRANSPARENCIA.md](docs/TRANSPARENCIA.md).
