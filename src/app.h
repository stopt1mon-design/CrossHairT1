// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Estado compartido entre la mira, la configuración y la interfaz.
#pragma once

#ifndef UNICODE
#define UNICODE
#endif
#ifndef _UNICODE
#define _UNICODE
#endif
#ifndef NOMINMAX
#define NOMINMAX
#endif
#define WIN32_LEAN_AND_MEAN
#include <windows.h>

#include <string>
#include <vector>

#include "crosshair.h"

constexpr int kProfileCount = 5;
// Versión de docs/legal. Si se sube, la app vuelve a pedir que se acepten los términos.
constexpr int kTermsVersion = 3;  // 2: actualizaciones opcionales; 3: Microsoft Store
extern const wchar_t kAppTitle[];

struct Hotkey {
    UINT mods = 0;  // MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_WIN
    UINT vk = 0;    // 0 = sin atajo
};

struct Settings {
    Crosshair profiles[kProfileCount];
    int active = 0;
    bool visible = true;
    int monitor = 0;  // 0 = pantalla principal; 1.. = resto en orden
    int offsetX = 0;
    int offsetY = 0;
    Hotkey toggleKey{0, VK_F8};
    Hotkey nextProfileKey{};
    int hideOnAim = 0;  // 0 no; 1 mientras se mantiene el botón de apuntar; 2 cada pulsación alterna
    int aimButton = 0;  // botón del ratón para apuntar: 0 derecho, 1 central, 2 lateral atrás, 3 lateral adelante
    int language = 0;   // 0 automático (el de Windows), 1 español, 2 inglés
    int background = 1;       // fondo de la ventana de configuración: 0 liso, 1 mira T1, 2 imagen propia
    std::wstring backgroundPath;
    int backgroundDim = 60;   // % de negro encima del fondo para que el texto se lea bien
    int termsAccepted = 0;    // versión de los términos y la privacidad que aceptó el usuario (0 = ninguna)
    int updates = 0;          // actualizaciones desde GitHub: 0 sin decidir, 1 activadas, 2 desactivadas
    long long updatesLastCheck = 0;  // última comprobación (segundos Unix)

    Crosshair& Current() { return profiles[active]; }
};

struct Preset {
    const wchar_t* name;
    const wchar_t* nameEn;
    Crosshair crosshair;
};

// config.cpp
bool UiEnglish();  // idioma de la interfaz según los ajustes
// Texto de la interfaz en el idioma activo.
inline const wchar_t* Tr(const wchar_t* es, const wchar_t* en) { return UiEnglish() ? en : es; }
// true si la app se ejecuta instalada como paquete MSIX (versión de Microsoft Store).
bool AppIsPackaged();
std::wstring ConfigPath();
Settings DefaultSettings();
bool LoadSettings(Settings& s);  // false si el archivo no existía
void SaveSettings(const Settings& s);
FILETIME ConfigWriteTime();
const std::vector<Preset>& Presets();
std::wstring HotkeyText(const Hotkey& k);
std::wstring ColorHex(const Rgb& c);
bool ParseColorHex(const std::wstring& text, Rgb* out);

// image.cpp: dibuja la mira como en pantalla, incluida la forma "imagen" (PNG propio).
// Necesita GDI+ iniciado (lo inicia UiInit).
void RenderForScreen(const Crosshair& c, Canvas& out);
bool ImageUsable(const std::wstring& path);
void ImageRelease();  // antes de cerrar GDI+

// main.cpp: servicios de la aplicación para la interfaz.
Settings& AppSettings();
void AppChanged(bool structural);  // la interfaz modificó los ajustes
void AppSetVisible(bool visible);
void AppSuspendHotkeys(bool suspend);
std::vector<RECT> AppMonitors();  // la principal va primero
RECT AppTargetMonitor();
bool AppAutostart();
void AppSetAutostart(bool enabled);
HICON AppIcon(int size);
void AppExit();

// consent.cpp: términos de uso y privacidad (textos de docs/legal).
bool ConsentEnsure();  // los pide si no están aceptados; false si el usuario los rechaza
void ConsentShow();    // solo para leerlos (menú de la bandeja)

// update.cpp: actualizaciones opcionales desde las Releases de GitHub (el único código que usa la red).
bool UpdateSupported();               // false en la versión de Steam (se actualiza desde Steam)
void UpdateInit(HWND notify, UINT msg);  // borra restos de la última actualización; avisa con msg al terminar
void UpdateCheckNow();                // solo si el usuario las activó
void UpdateMaybeCheck();              // como mucho una vez al día
std::wstring UpdateStatus();          // texto para la ventana de configuración

// ui.cpp
void UiInit(HINSTANCE instance);
void UiShutdown();
void UiToggleMini();
void UiShowSettings();
void UiRefresh(bool rebuild);  // los ajustes cambiaron desde fuera de la interfaz
