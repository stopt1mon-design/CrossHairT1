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

    Crosshair& Current() { return profiles[active]; }
};

struct Preset {
    const wchar_t* name;
    Crosshair crosshair;
};

// config.cpp
std::wstring ConfigPath();
Settings DefaultSettings();
bool LoadSettings(Settings& s);  // false si el archivo no existía
void SaveSettings(const Settings& s);
FILETIME ConfigWriteTime();
const std::vector<Preset>& Presets();
std::wstring HotkeyText(const Hotkey& k);
std::wstring ColorHex(const Rgb& c);
bool ParseColorHex(const std::wstring& text, Rgb* out);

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

// ui.cpp
void UiInit(HINSTANCE instance);
void UiShutdown();
void UiToggleMini();
void UiShowSettings();
void UiRefresh(bool rebuild);  // los ajustes cambiaron desde fuera de la interfaz
