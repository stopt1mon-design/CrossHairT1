<#
.SYNOPSIS
  Empaqueta CrosshairT1.exe como MSIX para subirlo a Microsoft Store.

.DESCRIPTION
  Usa MakePri y MakeAppx del SDK de Windows (vienen con Visual Studio y en los ejecutores windows-latest de GitHub).
  El paquete sale SIN firmar: Microsoft Store lo firma gratis al publicarlo. Para instalarlo en tu PC antes de
  subirlo, pasa -TestCertificate y se firma con un certificado de prueba (ver docs/microsoft-store/LANZAMIENTO.md).

.EXAMPLE
  # Valores de Partner Center > tu app > Administración de productos > Identidad del producto
  pwsh packaging/msix/build-msix.ps1 -Exe build/Release/CrosshairT1.exe -Version 1.0.0.0 `
    -IdentityName "12345Tony.CrosshairT1" -Publisher "CN=ABCD1234-..." -PublisherDisplayName "Tony"
#>
param(
  [string]$Exe = "build/Release/CrosshairT1.exe",
  # Microsoft Store exige que el cuarto número sea 0.
  [string]$Version = "1.0.0.0",
  [string]$IdentityName = "CrosshairT1.Prueba",
  [string]$Publisher = "CN=CrosshairT1-Prueba",
  [string]$PublisherDisplayName = "stopt1mon-design",
  [string]$DisplayName = "Crosshair T1",
  [string]$OutDir = "build/msix",
  [switch]$TestCertificate
)

$ErrorActionPreference = "Stop"
$here = $PSScriptRoot

if ($Version -notmatch '^\d+\.\d+\.\d+\.0$') { throw "La versión debe tener la forma A.B.C.0 (Microsoft Store exige revisión 0): $Version" }
if (-not (Test-Path $Exe)) { throw "No se encuentra el ejecutable: $Exe" }

# Herramientas del SDK de Windows: la versión más nueva que haya instalada.
$kits = Join-Path ${env:ProgramFiles(x86)} "Windows Kits\10\bin"
$bin = Get-ChildItem $kits -Directory | Where-Object { $_.Name -match '^10\.' } |
  Sort-Object { [version]$_.Name } -Descending |
  ForEach-Object { Join-Path $_.FullName "x64" } |
  Where-Object { Test-Path (Join-Path $_ "makeappx.exe") } | Select-Object -First 1
if (-not $bin) { throw "No se encuentra makeappx.exe. Instala el SDK de Windows 10/11." }
$makeappx = Join-Path $bin "makeappx.exe"
$makepri = Join-Path $bin "makepri.exe"
$signtool = Join-Path $bin "signtool.exe"

# Carpeta con el contenido exacto del paquete.
$layout = Join-Path $OutDir "layout"
if (Test-Path $layout) { Remove-Item $layout -Recurse -Force }
New-Item -ItemType Directory -Force -Path (Join-Path $layout "Assets") | Out-Null
Copy-Item $Exe (Join-Path $layout "CrosshairT1.exe")
Copy-Item (Join-Path $here "Assets\*.png") (Join-Path $layout "Assets")
Copy-Item (Join-Path $here "..\..\LICENSE") (Join-Path $layout "LICENSE.txt")

function Escape-Xml([string]$s) { [System.Security.SecurityElement]::Escape($s) }
$manifest = Get-Content (Join-Path $here "AppxManifest.xml") -Raw -Encoding utf8
$manifest = $manifest.Replace('$IDENTITY_NAME$', (Escape-Xml $IdentityName)).
  Replace('$PUBLISHER$', (Escape-Xml $Publisher)).
  Replace('$PUBLISHER_DISPLAY_NAME$', (Escape-Xml $PublisherDisplayName)).
  Replace('$DISPLAY_NAME$', (Escape-Xml $DisplayName)).
  Replace('$VERSION$', $Version)
[System.IO.File]::WriteAllText((Join-Path $layout "AppxManifest.xml"), $manifest, (New-Object System.Text.UTF8Encoding $false))

# resources.pri: indica a Windows qué logo usar según la escala y el tamaño (scale-200, targetsize-48...).
$priconfig = Join-Path $OutDir "priconfig.xml"
& $makepri createconfig /cf $priconfig /dq es-ES /pv 10.0.0 /o
if ($LASTEXITCODE -ne 0) { throw "makepri createconfig falló" }
& $makepri new /pr $layout /cf $priconfig /mn (Join-Path $layout "AppxManifest.xml") /of (Join-Path $layout "resources.pri") /o
if ($LASTEXITCODE -ne 0) { throw "makepri new falló" }

$msix = Join-Path $OutDir "CrosshairT1_$($Version)_x64.msix"
& $makeappx pack /d $layout /p $msix /o
if ($LASTEXITCODE -ne 0) { throw "makeappx pack falló" }

if ($TestCertificate) {
  # Solo para probar en tu PC. El Publisher del certificado tiene que ser igual al del manifiesto.
  $cert = New-SelfSignedCertificate -Type Custom -Subject $Publisher -KeyUsage DigitalSignature `
    -FriendlyName "Crosshair T1 (prueba local)" -CertStoreLocation "Cert:\CurrentUser\My" `
    -TextExtension @("2.5.29.37={text}1.3.6.1.5.5.7.3.3", "2.5.29.19={text}")
  & $signtool sign /fd SHA256 /sha1 $cert.Thumbprint /s My $msix
  if ($LASTEXITCODE -ne 0) { throw "signtool falló" }
  $cer = Join-Path $OutDir "CrosshairT1-prueba.cer"
  Export-Certificate -Cert $cert -FilePath $cer | Out-Null
  Write-Host "Firmado con un certificado de prueba. Para instalarlo, importa $cer en 'Personas de confianza' (Equipo local) y abre el .msix."
}

Write-Host "Paquete listo: $msix"
