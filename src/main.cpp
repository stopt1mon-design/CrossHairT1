// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Crosshair T1 - mira superpuesta ultraligera para Windows.
// Win32 puro: sin dependencias externas, sin anuncios ni telemetría. La única conexión a internet es la de las
// actualizaciones opcionales (update.cpp), desactivada hasta que el usuario la acepta.

#include "app.h"

#include <shellapi.h>

#include <algorithm>
#include <cstring>

namespace {

const wchar_t kOverlayClass[] = L"CrosshairT1Overlay";
const wchar_t kRunKey[] = L"Software\\Microsoft\\Windows\\CurrentVersion\\Run";
const wchar_t kRunValue[] = L"CrosshairT1";
const UINT kTrayMsg = WM_APP + 1;
const UINT kShowSettingsMsg = WM_APP + 2;  // enviado por una segunda instancia
const UINT kUpdateMsg = WM_APP + 3;        // el actualizador terminó (wParam 1 = versión nueva instalada)
const UINT_PTR kTimerWatch = 1;
const UINT_PTR kTimerSave = 2;
const UINT_PTR kTimerAim = 3;
const UINT_PTR kTimerUpdate = 4;
const int kHotkeyToggle = 1;
const int kHotkeyNextProfile = 2;

enum TrayCmd { kCmdToggle = 100, kCmdSettings, kCmdExit, kCmdTerms };

struct State {
    HINSTANCE instance = nullptr;
    HWND overlay = nullptr;
    Settings settings;
    FILETIME savedTime = {};
    bool savePending = false;
    bool hotkeysSuspended = false;
    bool aimHidden = false;  // oculta mientras se apunta
    bool aimButtonDown = false;
    HWND aimWindow = nullptr;  // ventana delante cuando se ocultó en modo alternar
    RECT placed = {};  // dónde está ahora la mira en la pantalla
    HICON iconSmall = nullptr;
    HICON iconLarge = nullptr;
    NOTIFYICONDATAW tray = {};
} g;

// ---------- Posición y dibujo de la mira ----------

BOOL CALLBACK CollectMonitor(HMONITOR mon, HDC, LPRECT, LPARAM param) {
    auto* list = reinterpret_cast<std::vector<std::pair<bool, RECT>>*>(param);
    MONITORINFO mi = {};
    mi.cbSize = sizeof(mi);
    if (GetMonitorInfoW(mon, &mi)) list->push_back({(mi.dwFlags & MONITORINFOF_PRIMARY) != 0, mi.rcMonitor});
    return TRUE;
}

// Rectángulo de la mira en la pantalla para los ajustes actuales.
RECT TargetRect(const Canvas& canvas) {
    const Settings& s = g.settings;
    RECT mon = AppTargetMonitor();
    // Centro exacto del monitor en píxeles físicos (el proceso es consciente del DPI).
    int cx = mon.left + (mon.right - mon.left) / 2 + s.offsetX;
    int cy = mon.top + (mon.bottom - mon.top) / 2 + s.offsetY;
    return RECT{cx - canvas.half, cy - canvas.half, cx - canvas.half + canvas.side, cy - canvas.half + canvas.side};
}

bool ShouldShow() { return g.settings.visible && !g.aimHidden; }

void UpdateOverlay() {
    Canvas canvas;
    RenderForScreen(g.settings.Current(), canvas);
    RECT r = TargetRect(canvas);

    BITMAPINFO bi = {};
    bi.bmiHeader.biSize = sizeof(bi.bmiHeader);
    bi.bmiHeader.biWidth = canvas.side;
    bi.bmiHeader.biHeight = -canvas.side;
    bi.bmiHeader.biPlanes = 1;
    bi.bmiHeader.biBitCount = 32;
    bi.bmiHeader.biCompression = BI_RGB;
    void* bits = nullptr;
    HDC screen = GetDC(nullptr);
    HDC mem = CreateCompatibleDC(screen);
    HBITMAP dib = CreateDIBSection(screen, &bi, DIB_RGB_COLORS, &bits, nullptr, 0);
    if (dib && bits) {
        memcpy(bits, canvas.px.data(), canvas.px.size() * sizeof(uint32_t));
        HGDIOBJ old = SelectObject(mem, dib);
        POINT dst = {r.left, r.top};
        SIZE size = {canvas.side, canvas.side};
        POINT src = {0, 0};
        BLENDFUNCTION blend = {AC_SRC_OVER, 0, 255, AC_SRC_ALPHA};
        UpdateLayeredWindow(g.overlay, screen, &dst, &size, mem, &src, 0, &blend, ULW_ALPHA);
        SelectObject(mem, old);
        DeleteObject(dib);
    }
    DeleteDC(mem);
    ReleaseDC(nullptr, screen);
    g.placed = r;
    if (ShouldShow()) {
        SetWindowPos(g.overlay, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW);
    }
}

// Se llama cada medio segundo: si cambió la resolución, la escala o el monitor, recoloca la mira.
void VerifyPlacement() {
    if (!ShouldShow()) return;
    RECT now = {};
    GetWindowRect(g.overlay, &now);
    Canvas canvas;
    RenderForScreen(g.settings.Current(), canvas);
    RECT want = TargetRect(canvas);
    if (!EqualRect(&now, &want) || !EqualRect(&now, &g.placed)) {
        UpdateOverlay();
    } else {
        // Algunos juegos en ventana sin bordes se ponen por encima; se reafirma.
        SetWindowPos(g.overlay, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
    }
}

// ---------- Ocultar al apuntar ----------

// Solo si el usuario activa la opción: se consulta si está pulsado UN botón del ratón, el que
// el usuario elige para apuntar (nada más: ni teclado, ni posición, ni el juego) para ocultar la mira.
// Es la misma consulta pública de Windows (GetAsyncKeyState) que usa cualquier programa; no se
// instalan ganchos de entrada, no se lee la memoria del juego y no se toca su proceso.
void SetAimHidden(bool hidden) {
    if (g.aimHidden == hidden) return;
    g.aimHidden = hidden;
    if (!g.settings.visible) return;
    if (hidden) ShowWindow(g.overlay, SW_HIDE);
    else UpdateOverlay();
}

int AimVirtualKey() {
    switch (g.settings.aimButton) {
        case 1: return VK_MBUTTON;
        case 2: return VK_XBUTTON1;
        case 3: return VK_XBUTTON2;
        default:
            // GetAsyncKeyState mira los botones físicos: con los botones intercambiados (zurdos)
            // el clic derecho de los juegos es el botón físico izquierdo.
            return GetSystemMetrics(SM_SWAPBUTTON) ? VK_LBUTTON : VK_RBUTTON;
    }
}

void PollAimButton() {
    // Con una ventana de Crosshair T1 delante, los clics son para la propia app.
    HWND front = GetForegroundWindow();
    DWORD pid = 0;
    GetWindowThreadProcessId(front, &pid);
    bool down = pid != GetCurrentProcessId() && (GetAsyncKeyState(AimVirtualKey()) & 0x8000) != 0;
    bool pressed = down && !g.aimButtonDown;
    g.aimButtonDown = down;
    if (g.settings.hideOnAim == 1) {
        SetAimHidden(down);
    } else if (pressed) {
        SetAimHidden(!g.aimHidden);
        g.aimWindow = front;
    } else if (g.aimHidden && front != g.aimWindow) {
        // En modo alternar, si cambias de ventana (Alt+Tab) la mira vuelve en lugar de quedarse oculta.
        SetAimHidden(false);
    }
}

void SyncAimTimer() {
    if (g.settings.hideOnAim != 0) {
        SetTimer(g.overlay, kTimerAim, 10, nullptr);
    } else {
        KillTimer(g.overlay, kTimerAim);
        g.aimButtonDown = false;
        SetAimHidden(false);
    }
}

// ---------- Atajos, guardado e icono ----------

void RegisterHotkeys() {
    SyncAimTimer();
    UnregisterHotKey(g.overlay, kHotkeyToggle);
    UnregisterHotKey(g.overlay, kHotkeyNextProfile);
    if (g.hotkeysSuspended) return;
    const Settings& s = g.settings;
    if (s.toggleKey.vk) RegisterHotKey(g.overlay, kHotkeyToggle, s.toggleKey.mods | MOD_NOREPEAT, s.toggleKey.vk);
    if (s.nextProfileKey.vk) {
        RegisterHotKey(g.overlay, kHotkeyNextProfile, s.nextProfileKey.mods | MOD_NOREPEAT, s.nextProfileKey.vk);
    }
}

void ScheduleSave() {
    g.savePending = true;
    SetTimer(g.overlay, kTimerSave, 400, nullptr);
}

void SaveNow() {
    KillTimer(g.overlay, kTimerSave);
    if (!g.savePending) return;
    g.savePending = false;
    SaveSettings(g.settings);
    g.savedTime = ConfigWriteTime();
}

HICON LoadAppIcon(int size) {
    HICON icon = static_cast<HICON>(LoadImageW(g.instance, MAKEINTRESOURCEW(1), IMAGE_ICON, size, size, 0));
    return icon ? icon : LoadIcon(nullptr, IDI_APPLICATION);
}

// ---------- Bandeja del sistema ----------

void AddTrayIcon() {
    g.tray.cbSize = sizeof(g.tray);
    g.tray.hWnd = g.overlay;
    g.tray.uID = 1;
    g.tray.uFlags = NIF_ICON | NIF_MESSAGE | NIF_TIP;
    g.tray.uCallbackMessage = kTrayMsg;
    g.tray.hIcon = g.iconSmall;
    lstrcpynW(g.tray.szTip, kAppTitle, ARRAYSIZE(g.tray.szTip));
    Shell_NotifyIconW(NIM_ADD, &g.tray);
}

void ShowTrayMenu() {
    HMENU menu = CreatePopupMenu();
    AppendMenuW(menu, MF_STRING, kCmdToggle,
                g.settings.visible ? Tr(L"Ocultar mira", L"Hide crosshair") : Tr(L"Mostrar mira", L"Show crosshair"));
    AppendMenuW(menu, MF_STRING, kCmdSettings, Tr(L"Configuración", L"Settings"));
    AppendMenuW(menu, MF_STRING, kCmdTerms, Tr(L"Términos y privacidad", L"Terms and privacy"));
    AppendMenuW(menu, MF_SEPARATOR, 0, nullptr);
    AppendMenuW(menu, MF_STRING, kCmdExit, Tr(L"Salir", L"Exit"));
    POINT pt;
    GetCursorPos(&pt);
    SetForegroundWindow(g.overlay);
    TrackPopupMenu(menu, TPM_RIGHTBUTTON, pt.x, pt.y, 0, g.overlay, nullptr);
    PostMessageW(g.overlay, WM_NULL, 0, 0);
    DestroyMenu(menu);
}

LRESULT CALLBACK OverlayProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    static const UINT taskbarCreated = RegisterWindowMessageW(L"TaskbarCreated");
    switch (msg) {
        case WM_HOTKEY:
            if (wp == kHotkeyToggle) {
                AppSetVisible(!g.settings.visible);
                UiRefresh(false);
            } else if (wp == kHotkeyNextProfile) {
                g.settings.active = (g.settings.active + 1) % kProfileCount;
                AppChanged(true);
                UiRefresh(true);
            }
            return 0;
        case WM_TIMER:
            if (wp == kTimerAim) {
                PollAimButton();
            } else if (wp == kTimerUpdate) {
                UpdateMaybeCheck();
            } else if (wp == kTimerSave) {
                SaveNow();
            } else if (wp == kTimerWatch) {
                VerifyPlacement();
                // El archivo se editó a mano: se recarga.
                FILETIME t = ConfigWriteTime();
                if (!g.savePending && CompareFileTime(&t, &g.savedTime) != 0) {
                    g.savedTime = t;
                    LoadSettings(g.settings);
                    RegisterHotkeys();
                    AppSetVisible(g.settings.visible);
                    UpdateOverlay();
                    UiRefresh(true);
                }
            }
            return 0;
        case WM_DISPLAYCHANGE:
        case WM_DPICHANGED:
            UpdateOverlay();
            UiRefresh(true);
            return 0;
        case kTrayMsg:
            switch (LOWORD(lp)) {
                case WM_LBUTTONUP: UiToggleMini(); break;
                case WM_LBUTTONDBLCLK: UiShowSettings(); break;
                case WM_RBUTTONUP:
                case WM_CONTEXTMENU: ShowTrayMenu(); break;
            }
            return 0;
        case kShowSettingsMsg:
            UiShowSettings();
            return 0;
        case kUpdateMsg:
            if (wp == 1) {
                // Aviso en la bandeja: la versión nueva ya está en su sitio y se usará en el próximo inicio.
                NOTIFYICONDATAW n = g.tray;
                n.uFlags = NIF_INFO;
                n.dwInfoFlags = NIIF_INFO;
                lstrcpynW(n.szInfoTitle, Tr(L"Crosshair T1 actualizada", L"Crosshair T1 updated"),
                          ARRAYSIZE(n.szInfoTitle));
                lstrcpynW(n.szInfo, UpdateStatus().c_str(), ARRAYSIZE(n.szInfo));
                Shell_NotifyIconW(NIM_MODIFY, &n);
            }
            UiRefresh(false);
            return 0;
        case WM_COMMAND:
            switch (LOWORD(wp)) {
                case kCmdToggle:
                    AppSetVisible(!g.settings.visible);
                    UiRefresh(false);
                    break;
                case kCmdSettings: UiShowSettings(); break;
                case kCmdTerms: ConsentShow(); break;
                case kCmdExit: AppExit(); break;
            }
            return 0;
        case WM_QUERYENDSESSION:
            SaveNow();
            return TRUE;
        case WM_DESTROY:
            SaveNow();
            Shell_NotifyIconW(NIM_DELETE, &g.tray);
            UnregisterHotKey(hwnd, kHotkeyToggle);
            UnregisterHotKey(hwnd, kHotkeyNextProfile);
            KillTimer(hwnd, kTimerAim);
            KillTimer(hwnd, kTimerUpdate);
            PostQuitMessage(0);
            return 0;
    }
    if (msg == taskbarCreated) {  // el Explorador se reinició
        AddTrayIcon();
        return 0;
    }
    return DefWindowProcW(hwnd, msg, wp, lp);
}

void EnableDpiAwareness() {
    HMODULE user32 = GetModuleHandleW(L"user32.dll");
    using SetCtx = BOOL(WINAPI*)(HANDLE);
    auto setCtx = reinterpret_cast<SetCtx>(
        reinterpret_cast<void*>(GetProcAddress(user32, "SetProcessDpiAwarenessContext")));
    // -4 = DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2: coordenadas en píxeles físicos en cada monitor.
    if (setCtx && setCtx(reinterpret_cast<HANDLE>(static_cast<intptr_t>(-4)))) return;
    SetProcessDPIAware();
}

}  // namespace

// ---------- Servicios para la interfaz ----------

Settings& AppSettings() { return g.settings; }

void AppChanged(bool structural) {
    (void)structural;
    UpdateOverlay();
    RegisterHotkeys();
    ScheduleSave();
}

void AppSetVisible(bool visible) {
    if (visible) g.aimHidden = false;
    if (g.settings.visible != visible) {
        g.settings.visible = visible;
        ScheduleSave();
    }
    if (ShouldShow()) UpdateOverlay();
    else ShowWindow(g.overlay, SW_HIDE);
}

void AppSuspendHotkeys(bool suspend) {
    g.hotkeysSuspended = suspend;
    RegisterHotkeys();
}

std::vector<RECT> AppMonitors() {
    std::vector<std::pair<bool, RECT>> found;
    EnumDisplayMonitors(nullptr, nullptr, CollectMonitor, reinterpret_cast<LPARAM>(&found));
    std::stable_sort(found.begin(), found.end(), [](const auto& a, const auto& b) {
        if (a.first != b.first) return a.first;
        if (a.second.left != b.second.left) return a.second.left < b.second.left;
        return a.second.top < b.second.top;
    });
    std::vector<RECT> list;
    for (const auto& m : found) list.push_back(m.second);
    if (list.empty()) list.push_back(RECT{0, 0, GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN)});
    return list;
}

RECT AppTargetMonitor() {
    std::vector<RECT> list = AppMonitors();
    int i = std::clamp(g.settings.monitor, 0, static_cast<int>(list.size()) - 1);
    return list[i];
}

bool AppAutostart() {
    HKEY key;
    if (RegOpenKeyExW(HKEY_CURRENT_USER, kRunKey, 0, KEY_READ, &key) != ERROR_SUCCESS) return false;
    bool exists = RegQueryValueExW(key, kRunValue, nullptr, nullptr, nullptr, nullptr) == ERROR_SUCCESS;
    RegCloseKey(key);
    return exists;
}

void AppSetAutostart(bool enabled) {
    HKEY key;
    if (RegOpenKeyExW(HKEY_CURRENT_USER, kRunKey, 0, KEY_SET_VALUE, &key) != ERROR_SUCCESS) return;
    if (enabled) {
        wchar_t exe[MAX_PATH];
        DWORD n = GetModuleFileNameW(nullptr, exe, MAX_PATH);
        std::wstring cmd = L"\"" + std::wstring(exe, n) + L"\"";
        RegSetValueExW(key, kRunValue, 0, REG_SZ, reinterpret_cast<const BYTE*>(cmd.c_str()),
                       static_cast<DWORD>((cmd.size() + 1) * sizeof(wchar_t)));
    } else {
        RegDeleteValueW(key, kRunValue);
    }
    RegCloseKey(key);
}

HICON AppIcon(int size) { return size > 16 ? g.iconLarge : g.iconSmall; }

void AppExit() { DestroyWindow(g.overlay); }

int WINAPI wWinMain(HINSTANCE instance, HINSTANCE, PWSTR, int) {
    wchar_t exeDir[MAX_PATH];
    if (GetModuleFileNameW(nullptr, exeDir, MAX_PATH)) {
        wchar_t* lastSlash = wcsrchr(exeDir, L'\\');
        if (lastSlash) {
            *lastSlash = L'\0';
            SetCurrentDirectoryW(exeDir);
        }
    }

    HANDLE mutex = CreateMutexW(nullptr, TRUE, L"Local\\CrosshairT1_SingleInstance");
    if (GetLastError() == ERROR_ALREADY_EXISTS) {
        // Ya está abierta: se muestra su ventana de configuración.
        HWND other = FindWindowW(kOverlayClass, nullptr);
        if (other) {
            DWORD pid = 0;
            GetWindowThreadProcessId(other, &pid);
            AllowSetForegroundWindow(pid);
            PostMessageW(other, kShowSettingsMsg, 0, 0);
        }
        return 0;
    }

    EnableDpiAwareness();
    g.instance = instance;
    g.iconSmall = LoadAppIcon(GetSystemMetrics(SM_CXSMICON));
    g.iconLarge = LoadAppIcon(GetSystemMetrics(SM_CXICON));
    bool existed = LoadSettings(g.settings);
    // Sin aceptar los términos no se crea nada ni se muestra la mira.
    if (!ConsentEnsure()) {
        if (mutex) CloseHandle(mutex);
        return 0;
    }
    g.savedTime = ConfigWriteTime();

    WNDCLASSEXW wc = {};
    wc.cbSize = sizeof(wc);
    wc.lpfnWndProc = OverlayProc;
    wc.hInstance = instance;
    wc.hIcon = g.iconLarge;
    wc.hIconSm = g.iconSmall;
    wc.hCursor = LoadCursor(nullptr, IDC_ARROW);
    wc.lpszClassName = kOverlayClass;
    RegisterClassExW(&wc);

    // Transparente, siempre encima, deja pasar los clics y no aparece en la barra de tareas ni en Alt+Tab.
    g.overlay = CreateWindowExW(
        WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, kOverlayClass,
        kAppTitle, WS_POPUP, 0, 0, 1, 1, nullptr, nullptr, instance, nullptr);
    if (!g.overlay) return 1;

    UiInit(instance);
    RegisterHotkeys();
    AddTrayIcon();
    AppSetVisible(g.settings.visible);
    SetTimer(g.overlay, kTimerWatch, 500, nullptr);

    // Actualizaciones: se pregunta una sola vez y no se conecta nada hasta que el usuario dice que sí.
    UpdateInit(g.overlay, kUpdateMsg);
    if (UpdateSupported()) {
        if (g.settings.updates == 0) {
            int answer = MessageBoxW(
                nullptr,
                Tr(L"¿Quieres que Crosshair T1 se actualice sola?\n\n"
                   L"Si dices que sí, una vez al día consultará en GitHub si hay una versión nueva oficial, la "
                   L"descargará, comprobará su huella SHA-256 y la usará la próxima vez que abras la app. No se "
                   L"envía ningún dato tuyo.\n\nSi dices que no, la app nunca se conectará a internet. Puedes "
                   L"cambiarlo cuando quieras en Configuración > General.",
                   L"Do you want Crosshair T1 to update itself?\n\n"
                   L"If you say yes, once a day it will check GitHub for a new official version, download it, "
                   L"verify its SHA-256 checksum and use it the next time you open the app. None of your data is "
                   L"sent.\n\nIf you say no, the app will never go online. You can change this at any time in "
                   L"Settings > General."),
                kAppTitle, MB_YESNO | MB_ICONQUESTION | MB_SETFOREGROUND);
            g.settings.updates = answer == IDYES ? 1 : 2;
            g.savePending = true;
            SaveNow();
        }
        SetTimer(g.overlay, kTimerUpdate, 60 * 60 * 1000, nullptr);
        UpdateMaybeCheck();
    }
    if (!existed) {
        // Primera vez: se crea el archivo y se abre la configuración para que se vea la app.
        g.savePending = true;
        SaveNow();
        UiShowSettings();
    }

    MSG msg;
    while (GetMessageW(&msg, nullptr, 0, 0) > 0) {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
    UiShutdown();
    if (mutex) CloseHandle(mutex);
    return 0;
}
