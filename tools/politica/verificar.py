#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
# Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
"""Comprueba que Crosshair T1 sigue siendo solo una superposición limpia (ver docs/ANTICHEAT.md).

1. Busca en el código (src/ en C++ y rust/src/ en Rust) funciones de Windows que un programa de miras nunca
   necesita: leer o escribir la memoria de otros procesos, inyectar código, ganchos de entrada, enviar clics o
   teclas, drivers, capturar la pantalla, antidepuración o red. La única excepción es la red de las
   actualizaciones opcionales: WinHTTP solo se permite en src/update.cpp y rust/src/win/update.rs
   (ver docs/ANTICHEAT.md).
2. Si se le pasa un .exe, lee su tabla de importaciones (con objdump de MinGW) y comprueba que solo usa DLL de
   Windows permitidas y ninguna de esas funciones.

Uso:
    python tools/politica/verificar.py                       # solo el código
    python tools/politica/verificar.py build/CrosshairT1.exe # código y ejecutable
    python tools/politica/verificar.py --rust rust/target/x86_64-pc-windows-gnu/release/CrosshairT1.exe

Termina con código 1 si encuentra algo. Así, un cambio que rompa estas reglas no puede entrar en main sin que
se vea en la revisión.
"""
import os
import re
import shutil
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

# Función -> motivo. Se comparan sin el sufijo A/W/Ex.
FORBIDDEN = {
    # Memoria de otros procesos e inyección
    "OpenProcess": "abrir otros procesos",
    "ReadProcessMemory": "leer memoria de otros procesos",
    "WriteProcessMemory": "escribir memoria de otros procesos",
    "VirtualAllocEx": "reservar memoria en otros procesos",
    "VirtualProtectEx": "cambiar la protección de memoria de otros procesos",
    "CreateRemoteThread": "inyectar hilos en otros procesos",
    "NtCreateThreadEx": "inyectar hilos en otros procesos",
    "RtlCreateUserThread": "inyectar hilos en otros procesos",
    "QueueUserAPC": "inyectar código con APC",
    "NtReadVirtualMemory": "leer memoria de otros procesos",
    "NtWriteVirtualMemory": "escribir memoria de otros procesos",
    "DebugActiveProcess": "depurar otros procesos",
    "CreateToolhelp32Snapshot": "enumerar procesos o módulos",
    "Process32First": "enumerar procesos",
    "Module32First": "enumerar módulos de otros procesos",
    "EnumProcesses": "enumerar procesos",
    # Ganchos y entrada simulada
    "SetWindowsHook": "ganchos globales de teclado o ratón",
    "SetWinEventHook": "ganchos de eventos de otras ventanas",
    "SendInput": "simular clics o teclas",
    "mouse_event": "simular el ratón",
    "keybd_event": "simular el teclado",
    "SetCursorPos": "mover el cursor",
    "RegisterRawInputDevices": "leer la entrada en bruto",
    "GetRawInputData": "leer la entrada en bruto",
    # Drivers y servicios
    "DeviceIoControl": "hablar con drivers",
    "CreateService": "instalar servicios o drivers",
    "OpenSCManager": "administrar servicios",
    "NtLoadDriver": "cargar drivers",
    # Captura de pantalla de otras ventanas
    "PrintWindow": "capturar otras ventanas",
    "GetPixel": "leer píxeles de la pantalla",
    "DwmGetDxSharedSurface": "capturar superficies de otras ventanas",
    # Antidepuración u ocultación
    "IsDebuggerPresent": "detectar depuradores",
    "CheckRemoteDebuggerPresent": "detectar depuradores",
    "NtSetInformationThread": "ocultar hilos al depurador",
    "SetWindowDisplayAffinity": "ocultar ventanas de las capturas",
    # Red
    "WSAStartup": "red (sockets)",
    "socket": "red (sockets)",
    "connect": "red (sockets)",
    "WinHttpOpen": "red (WinHTTP) fuera del actualizador",
    "InternetOpen": "red (WinINet)",
    "URLDownloadToFile": "descargar archivos",
}

# Funciones prohibidas que sí se permiten en un único archivo (uno por versión: C++ y Rust).
NETWORK_FILES = ("src/update.cpp", "rust/src/win/update.rs")
ALLOWED_ONLY_IN = {"WinHttpOpen": NETWORK_FILES}
# Cualquier identificador que empiece así solo puede aparecer en esos archivos.
PREFIX_ONLY_IN = {"WinHttp": NETWORK_FILES, "WINHTTP_": NETWORK_FILES}

# Solo bibliotecas que trae Windows (y el runtime de C del compilador).
ALLOWED_DLLS = {
    "kernel32.dll", "user32.dll", "gdi32.dll", "gdiplus.dll", "shell32.dll", "dwmapi.dll", "advapi32.dll",
    "comdlg32.dll", "winhttp.dll", "msvcrt.dll", "ucrtbase.dll", "vcruntime140.dll", "vcruntime140_1.dll", "msvcp140.dll",
}
ALLOWED_DLL_PREFIXES = ("api-ms-win-crt-",)
# Además, la versión en Rust usa estas, también de Windows:
#   - ntdll.dll, bcryptprimitives.dll (números aleatorios del sistema) y api-ms-win-core-synch-l1-2-0.dll
#     (WaitOnAddress): las importa la biblioteca estándar de Rust para archivos, hilos y esperas.
#   - uxtheme.dll: SetWindowTheme, para que las barras de desplazamiento de los cuadros de texto sean oscuras.
RUST_DLLS = {"ntdll.dll", "bcryptprimitives.dll", "api-ms-win-core-synch-l1-2-0.dll", "uxtheme.dll"}

# El runtime de C que el compilador mete en el .exe (MinGW o MSVC) importa estas por su cuenta: IsDebuggerPresent
# para sus informes de error y OpenProcess en la biblioteca de hilos. En el código de src/ siguen prohibidas.
RUNTIME_IMPORTS = {"IsDebuggerPresent", "OpenProcess"}
# La biblioteca estándar de Rust lista los módulos de su PROPIO proceso (CreateToolhelp32Snapshot con el
# proceso actual) para escribir el informe de un error interno (backtrace). No abre otros procesos: OpenProcess,
# ReadProcessMemory y el resto siguen prohibidos, y en rust/src/ estas funciones también lo están.
RUST_RUNTIME_IMPORTS = {"CreateToolhelp32Snapshot", "Module32FirstW", "Module32NextW"}

SUFFIX = re.compile(r"(Ex)?(A|W)?$")


def base_name(name):
    return SUFFIX.sub("", name) if name not in FORBIDDEN else name


def strip_comments(text):
    text = re.sub(r'r(#*)".*?"\1', '""', text, flags=re.S)  # textos literales de Rust: r"..." y r#"..."#
    text = re.sub(r"/\*.*?\*/", "", text, flags=re.S)
    text = re.sub(r"//[^\n]*", "", text)
    return re.sub(r'L?"(\\.|[^"\\])*"', '""', text)


def source_files():
    """Código de las dos versiones: src/ (C++) y rust/src/ (Rust), con rutas relativas a la raíz."""
    files = []
    for name in sorted(os.listdir(os.path.join(ROOT, "src"))):
        if name.endswith((".cpp", ".h")):
            files.append(f"src/{name}")
    rust = os.path.join(ROOT, "rust", "src")
    for folder, _, names in sorted(os.walk(rust)):
        for name in sorted(names):
            if name.endswith(".rs"):
                files.append(os.path.relpath(os.path.join(folder, name), ROOT).replace(os.sep, "/"))
    return files


def check_sources():
    problems = []
    for rel in source_files():
        with open(os.path.join(ROOT, rel), encoding="utf-8") as f:
            code = strip_comments(f.read())
        for ident in set(re.findall(r"\b[A-Za-z_][A-Za-z0-9_]*\b", code)):
            for prefix, only in PREFIX_ONLY_IN.items():
                if ident.startswith(prefix) and rel not in only:
                    problems.append(f"{rel}: {ident} (la red solo se permite en {' y '.join(only)})")
            for candidate in (ident, base_name(ident)):
                if candidate in FORBIDDEN and rel in ALLOWED_ONLY_IN.get(candidate, ()):
                    break
                if candidate in FORBIDDEN:
                    problems.append(f"{rel}: {ident} ({FORBIDDEN[candidate]})")
                    break
    return problems


def check_exe(path, rust=False):
    objdump = shutil.which("x86_64-w64-mingw32-objdump") or shutil.which("objdump")
    if not objdump:
        return ["no se encontró objdump para leer el ejecutable"]
    out = subprocess.run([objdump, "-p", path], capture_output=True, text=True, check=True).stdout
    problems = []
    dlls = [d.strip().lower() for d in re.findall(r"DLL Name:\s*(\S+)", out)]
    for dll in dlls:
        if dll in RUST_DLLS and rust:
            continue
        if dll not in ALLOWED_DLLS and not dll.startswith(ALLOWED_DLL_PREFIXES):
            problems.append(f"{os.path.basename(path)}: importa {dll}, que no está en la lista permitida")
    # Tras cada "DLL Name:" vienen sus funciones, una por línea, con el nombre al final, hasta una línea vacía.
    # (El formato de las columnas cambia entre versiones de binutils, así que solo se toma la última palabra.)
    imports = []
    in_dll = False
    for line in out.splitlines():
        if "DLL Name:" in line:
            in_dll = True
            continue
        if not line.strip():
            in_dll = False
            continue
        if in_dll:
            m = re.match(r"^\s*[0-9a-fA-F]+\s.*?([A-Za-z_][A-Za-z0-9_]*)\s*$", line)
            if m:
                imports.append(m.group(1))
    if not imports:
        i = out.find("DLL Name:")
        sample = out[i:i + 300] if i >= 0 else out[:300]
        problems.append(f"{os.path.basename(path)}: no se pudo leer la tabla de importaciones:\n{sample}")
    for fn in imports:
        if fn in RUNTIME_IMPORTS or fn in ALLOWED_ONLY_IN or (rust and fn in RUST_RUNTIME_IMPORTS):
            continue
        for candidate in (fn, base_name(fn)):
            if candidate in FORBIDDEN:
                problems.append(f"{os.path.basename(path)}: importa {fn} ({FORBIDDEN[candidate]})")
                break
    print(f"DLL importadas: {', '.join(sorted(set(dlls)))} ({len(imports)} funciones)")
    return problems


def main():
    problems = check_sources()
    args = sys.argv[1:]
    rust = "--rust" in args
    for exe in (a for a in args if a != "--rust"):
        problems += check_exe(exe, rust)
    if problems:
        print("Crosshair T1 debe ser solo una superposición limpia (docs/ANTICHEAT.md). Se encontró:")
        for p in problems:
            print(f"  - {p}")
        return 1
    print("OK: sin acceso a otros procesos, inyección, ganchos, entrada simulada, drivers ni captura; "
          "red solo en el actualizador opcional.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
