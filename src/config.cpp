// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Guardado y lectura de crosshair.ini, plantillas y atajos.
#include <algorithm>
#include <cwchar>
#include <cwctype>

#include "app.h"

#include <shlobj.h>

namespace {

Crosshair Make(Shape shape, Rgb color, int length, int thickness, int gap) {
    Crosshair c;
    c.shape = shape;
    c.color = color;
    c.length = length;
    c.thickness = thickness;
    c.gap = gap;
    return c;
}

std::vector<Preset> BuildPresets() {
    std::vector<Preset> list;
    list.push_back({L"Clásica", L"Classic", Make(Shape::Cross, {0, 255, 0}, 6, 2, 3)});
    list.push_back({L"Compacta", L"Compact", Make(Shape::Cross, {0, 255, 255}, 4, 2, 1)});
    Crosshair dot = Make(Shape::Dot, {255, 255, 255}, 6, 2, 3);
    dot.dotSize = 4;
    list.push_back({L"Punto", L"Dot", dot});
    Crosshair ring = Make(Shape::Circle, {255, 255, 255}, 6, 2, 3);
    ring.radius = 12;
    ring.centerDot = true;
    list.push_back({L"Círculo y punto", L"Ring and dot", ring});
    Crosshair t = Make(Shape::Cross, {255, 255, 0}, 7, 2, 3);
    t.tStyle = true;
    list.push_back({L"Estilo T", L"T style", t});
    Crosshair x = Make(Shape::Cross, {255, 0, 255}, 6, 2, 4);
    x.rotation = 45;
    list.push_back({L"Cruz en X", L"X cross", x});
    Crosshair big = Make(Shape::CrossCircle, {0, 255, 0}, 8, 2, 6);
    big.radius = 16;
    list.push_back({L"Mira completa", L"Full reticle", big});
    Crosshair mini = Make(Shape::Dot, {255, 60, 60}, 6, 2, 3);
    mini.dotSize = 2;
    mini.outline = false;
    list.push_back({L"Punto mínimo", L"Tiny dot", mini});
    Crosshair neon = Make(Shape::Cross, {255, 20, 147}, 5, 1, 2);
    neon.centerDot = true;
    neon.outline = false;
    neon.glow = true;
    neon.glowSize = 5;
    list.push_back({L"Neón rosa", L"Neon pink", neon});
    Crosshair sniper = Make(Shape::Cross, {255, 255, 255}, 22, 1, 0);
    list.push_back({L"Francotirador", L"Sniper", sniper});
    Crosshair shotgun = Make(Shape::Circle, {255, 230, 0}, 6, 1, 3);
    shotgun.radius = 26;
    shotgun.centerDot = true;
    list.push_back({L"Aro de escopeta", L"Shotgun ring", shotgun});
    Crosshair tactical = Make(Shape::CrossCircle, {255, 60, 60}, 14, 1, 6);
    tactical.radius = 14;
    tactical.centerDot = true;
    list.push_back({L"Retícula táctica", L"Tactical reticle", tactical});
    return list;
}

const wchar_t* ShapeKey(Shape s) {
    switch (s) {
        case Shape::Dot: return L"punto";
        case Shape::Circle: return L"circulo";
        case Shape::CrossCircle: return L"cruz_circulo";
        case Shape::Image: return L"imagen";
        default: return L"cruz";
    }
}

Shape ParseShape(const std::wstring& v) {
    if (v == L"punto") return Shape::Dot;
    if (v == L"circulo") return Shape::Circle;
    if (v == L"cruz_circulo") return Shape::CrossCircle;
    if (v == L"imagen") return Shape::Image;
    return Shape::Cross;
}

std::wstring Lower(std::wstring s) {
    for (auto& c : s) c = static_cast<wchar_t>(towlower(c));
    return s;
}

std::wstring Trim(const std::wstring& s) {
    size_t a = s.find_first_not_of(L" \t");
    if (a == std::wstring::npos) return L"";
    return s.substr(a, s.find_last_not_of(L" \t") - a + 1);
}

struct Reader {
    std::wstring path;
    std::wstring section;
    std::wstring Str(const wchar_t* key, const std::wstring& def) const {
        wchar_t buf[1024];
        GetPrivateProfileStringW(section.c_str(), key, def.c_str(), buf, 1024, path.c_str());
        return Trim(buf);
    }
    int Int(const wchar_t* key, int def, int lo, int hi) const {
        std::wstring v = Str(key, std::to_wstring(def));
        wchar_t* end = nullptr;
        long n = wcstol(v.c_str(), &end, 10);
        if (end == v.c_str()) n = def;
        return std::clamp(static_cast<int>(n), lo, hi);
    }
    bool Bool(const wchar_t* key, bool def) const {
        std::wstring v = Lower(Str(key, def ? L"si" : L"no"));
        return v == L"1" || v == L"si" || v == L"sí" || v == L"true";
    }
    Rgb Color(const wchar_t* key, Rgb def) const {
        Rgb c = def;
        ParseColorHex(Str(key, ColorHex(def)), &c);
        return c;
    }
};

struct Named {
    const wchar_t* name;
    UINT vk;
};

const Named kKeyNames[] = {
    {L"Insert", VK_INSERT}, {L"Supr", VK_DELETE},   {L"Inicio", VK_HOME},     {L"Fin", VK_END},
    {L"RePag", VK_PRIOR},   {L"AvPag", VK_NEXT},    {L"Pausa", VK_PAUSE},     {L"BloqDespl", VK_SCROLL},
    {L"Espacio", VK_SPACE}, {L"Tab", VK_TAB},       {L"Arriba", VK_UP},       {L"Abajo", VK_DOWN},
    {L"Izquierda", VK_LEFT}, {L"Derecha", VK_RIGHT}, {L"Num0", VK_NUMPAD0},   {L"Num1", VK_NUMPAD1},
    {L"Num2", VK_NUMPAD2},  {L"Num3", VK_NUMPAD3},  {L"Num4", VK_NUMPAD4},    {L"Num5", VK_NUMPAD5},
    {L"Num6", VK_NUMPAD6},  {L"Num7", VK_NUMPAD7},  {L"Num8", VK_NUMPAD8},    {L"Num9", VK_NUMPAD9},
    {L"NumPor", VK_MULTIPLY}, {L"NumMas", VK_ADD},  {L"NumMenos", VK_SUBTRACT}, {L"NumDiv", VK_DIVIDE},
    {L"NumPunto", VK_DECIMAL},
};

std::wstring KeyName(UINT vk) {
    if (vk >= VK_F1 && vk <= VK_F24) return L"F" + std::to_wstring(vk - VK_F1 + 1);
    if ((vk >= 'A' && vk <= 'Z') || (vk >= '0' && vk <= '9')) return std::wstring(1, static_cast<wchar_t>(vk));
    for (const auto& n : kKeyNames) {
        if (n.vk == vk) return n.name;
    }
    return L"VK" + std::to_wstring(vk);
}

bool ParseHotkey(const std::wstring& text, Hotkey* out) {
    Hotkey k;
    std::wstring s = Trim(text);
    if (s.empty() || Lower(s) == L"ninguna") {
        *out = k;
        return true;
    }
    size_t start = 0;
    while (start <= s.size()) {
        size_t plus = s.find(L'+', start);
        std::wstring tok = Trim(s.substr(start, plus == std::wstring::npos ? std::wstring::npos : plus - start));
        start = plus == std::wstring::npos ? s.size() + 1 : plus + 1;
        std::wstring low = Lower(tok);
        if (low.empty()) continue;
        if (low == L"ctrl") k.mods |= MOD_CONTROL;
        else if (low == L"alt") k.mods |= MOD_ALT;
        else if (low == L"shift" || low == L"mayús" || low == L"mayus") k.mods |= MOD_SHIFT;
        else if (low == L"win") k.mods |= MOD_WIN;
        else if (low.size() >= 2 && low[0] == L'f' && iswdigit(low[1])) {
            int n = _wtoi(low.c_str() + 1);
            if (n < 1 || n > 24) return false;
            k.vk = VK_F1 + n - 1;
        } else if (low.size() > 2 && low[0] == L'v' && low[1] == L'k') {
            k.vk = static_cast<UINT>(_wtoi(low.c_str() + 2));
        } else if (tok.size() == 1 && iswalnum(tok[0])) {
            k.vk = towupper(tok[0]);
        } else {
            bool found = false;
            for (const auto& n : kKeyNames) {
                if (Lower(n.name) == low) {
                    k.vk = n.vk;
                    found = true;
                }
            }
            if (!found) return false;
        }
    }
    if (k.vk == 0) return false;
    *out = k;
    return true;
}

std::wstring HotkeyIni(const Hotkey& k) { return k.vk ? HotkeyText(k) : L"ninguna"; }

const wchar_t* const kHideOnAimKeys[] = {L"no", L"mantener", L"alternar"};
const wchar_t* const kAimButtonKeys[] = {L"derecho", L"central", L"lateral1", L"lateral2"};
const wchar_t* const kLanguageKeys[] = {L"auto", L"es", L"en"};
const wchar_t* const kBackgroundKeys[] = {L"liso", L"mira", L"imagen"};
const wchar_t* const kUpdateKeys[] = {L"preguntar", L"si", L"no"};

int KeyIndex(const std::wstring& v, const wchar_t* const* keys, int n, int def) {
    for (int i = 0; i < n; ++i) {
        if (v == keys[i]) return i;
    }
    return def;
}

}  // namespace

const wchar_t kAppTitle[] = L"Crosshair T1";

bool AppIsPackaged() {
    // GetCurrentPackageFullName existe desde Windows 8; se busca en tiempo de ejecución para no depender de
    // appmodel.h. Sin paquete devuelve APPMODEL_ERROR_NO_PACKAGE (15700).
    static const bool packaged = [] {
        using Fn = LONG(WINAPI*)(UINT32*, PWSTR);
        HMODULE k32 = GetModuleHandleW(L"kernel32.dll");
        auto fn = k32 ? reinterpret_cast<Fn>(reinterpret_cast<void*>(GetProcAddress(k32, "GetCurrentPackageFullName")))
                      : nullptr;
        if (!fn) return false;
        UINT32 len = 0;
        return fn(&len, nullptr) != 15700L;
    }();
    return packaged;
}

std::wstring ConfigPath() {
    if (AppIsPackaged()) {
        // La carpeta de instalación de un paquete MSIX es de solo lectura: la configuración va a
        // %LOCALAPPDATA%\CrosshairT1, que Windows guarda aparte para este paquete y borra al desinstalarlo.
        // Se pide a Windows (no a una variable de entorno, que cualquiera puede cambiar).
        wchar_t local[MAX_PATH];
        if (SUCCEEDED(SHGetFolderPathW(nullptr, CSIDL_LOCAL_APPDATA, nullptr, SHGFP_TYPE_CURRENT, local))) {
            std::wstring dir = std::wstring(local) + L"\\CrosshairT1";
            CreateDirectoryW(dir.c_str(), nullptr);
            return dir + L"\\crosshair.ini";
        }
    }
    wchar_t buf[MAX_PATH];
    DWORD n = GetModuleFileNameW(nullptr, buf, MAX_PATH);
    std::wstring path(buf, n);
    size_t slash = path.find_last_of(L"\\/");
    return (slash == std::wstring::npos ? L"." : path.substr(0, slash)) + L"\\crosshair.ini";
}

const std::vector<Preset>& Presets() {
    static const std::vector<Preset> list = BuildPresets();
    return list;
}

bool UiEnglish() {
    int lang = AppSettings().language;
    if (lang != 0) return lang == 2;
    return PRIMARYLANGID(GetUserDefaultUILanguage()) != LANG_SPANISH;
}

Settings DefaultSettings() {
    Settings s;
    const auto& p = Presets();
    s.profiles[0] = p[0].crosshair;
    s.profiles[1] = p[2].crosshair;
    s.profiles[2] = p[3].crosshair;
    s.profiles[3] = p[4].crosshair;
    s.profiles[4] = p[5].crosshair;
    return s;
}

std::wstring HotkeyText(const Hotkey& k) {
    if (!k.vk) return Tr(L"Ninguna", L"None");
    std::wstring s;
    if (k.mods & MOD_CONTROL) s += L"Ctrl+";
    if (k.mods & MOD_ALT) s += L"Alt+";
    if (k.mods & MOD_SHIFT) s += L"Shift+";
    if (k.mods & MOD_WIN) s += L"Win+";
    return s + KeyName(k.vk);
}

std::wstring ColorHex(const Rgb& c) {
    wchar_t buf[16];
    swprintf(buf, 16, L"#%02X%02X%02X", c.r, c.g, c.b);
    return buf;
}

bool ParseColorHex(const std::wstring& text, Rgb* out) {
    std::wstring hex = Trim(text);
    if (!hex.empty() && hex[0] == L'#') hex = hex.substr(1);
    if (hex.size() != 6) return false;
    for (wchar_t ch : hex) {
        if (!iswxdigit(ch)) return false;
    }
    unsigned long v = wcstoul(hex.c_str(), nullptr, 16);
    *out = Rgb{static_cast<uint8_t>(v >> 16), static_cast<uint8_t>(v >> 8), static_cast<uint8_t>(v)};
    return true;
}

FILETIME ConfigWriteTime() {
    WIN32_FILE_ATTRIBUTE_DATA data = {};
    if (!GetFileAttributesExW(ConfigPath().c_str(), GetFileExInfoStandard, &data)) return {};
    return data.ftLastWriteTime;
}

bool LoadSettings(Settings& s) {
    s = DefaultSettings();
    std::wstring path = ConfigPath();
    if (GetFileAttributesW(path.c_str()) == INVALID_FILE_ATTRIBUTES) return false;

    Reader g{path, L"general"};
    s.active = g.Int(L"perfil_activo", 1, 1, kProfileCount) - 1;
    s.visible = g.Bool(L"visible", true);
    s.monitor = g.Int(L"pantalla", 0, 0, 16);
    s.offsetX = g.Int(L"desplazamiento_x", 0, -4000, 4000);
    s.offsetY = g.Int(L"desplazamiento_y", 0, -4000, 4000);
    Hotkey k;
    if (ParseHotkey(g.Str(L"tecla_mostrar", L"F8"), &k)) s.toggleKey = k;
    if (ParseHotkey(g.Str(L"tecla_perfil", L"ninguna"), &k)) s.nextProfileKey = k;
    s.hideOnAim = KeyIndex(Lower(g.Str(L"ocultar_al_apuntar", L"no")), kHideOnAimKeys, 3, 0);
    s.aimButton = KeyIndex(Lower(g.Str(L"boton_apuntar", L"derecho")), kAimButtonKeys, 4, 0);
    s.language = KeyIndex(Lower(g.Str(L"idioma", L"auto")), kLanguageKeys, 3, 0);
    s.background = KeyIndex(Lower(g.Str(L"fondo", L"mira")), kBackgroundKeys, 3, 1);
    s.backgroundPath = g.Str(L"fondo_imagen", L"");
    s.backgroundDim = g.Int(L"fondo_oscurecer", 60, 20, 90);
    s.termsAccepted = g.Int(L"terminos_aceptados", 0, 0, 1000);
    s.updates = KeyIndex(Lower(g.Str(L"actualizaciones", L"preguntar")), kUpdateKeys, 3, 0);
    s.updatesLastCheck = _wtoi64(g.Str(L"actualizaciones_ultima", L"0").c_str());

    for (int i = 0; i < kProfileCount; ++i) {
        Reader r{path, L"perfil" + std::to_wstring(i + 1)};
        Crosshair& c = s.profiles[i];
        const Crosshair d = c;
        c.shape = ParseShape(Lower(r.Str(L"forma", ShapeKey(d.shape))));
        c.length = r.Int(L"largo", d.length, 0, 200);
        c.thickness = r.Int(L"grosor", d.thickness, 1, 50);
        c.gap = r.Int(L"separacion", d.gap, -50, 200);
        c.dotSize = r.Int(L"tamano_punto", d.dotSize, 1, 100);
        c.radius = r.Int(L"radio", d.radius, 1, 200);
        c.rotation = r.Int(L"rotacion", d.rotation, 0, 90);
        c.tStyle = r.Bool(L"estilo_t", d.tStyle);
        c.centerDot = r.Bool(L"punto_central", d.centerDot);
        c.color = r.Color(L"color", d.color);
        c.alpha = r.Int(L"alfa", d.alpha, 0, 255);
        c.outline = r.Bool(L"contorno", d.outline);
        c.outlineThickness = r.Int(L"grosor_contorno", d.outlineThickness, 1, 10);
        c.outlineColor = r.Color(L"color_contorno", d.outlineColor);
        c.glow = r.Bool(L"brillo", d.glow);
        c.glowSize = r.Int(L"brillo_tamano", d.glowSize, 2, 30);
        c.glowStrength = r.Int(L"brillo_intensidad", d.glowStrength, 10, 100);
        c.imagePath = r.Str(L"imagen", d.imagePath);
        c.imageScale = r.Int(L"escala_imagen", d.imageScale, 10, 400);
        c.cs2Style = r.Int(L"cs2_estilo", d.cs2Style, 0, 7);
        c.cs2FollowRecoil = r.Bool(L"cs2_seguir_retroceso", d.cs2FollowRecoil);
        c.cs2DeployedGap = r.Bool(L"cs2_separacion_arma", d.cs2DeployedGap);
    }
    return true;
}

void SaveSettings(const Settings& s) {
    auto yes = [](bool b) { return std::wstring(b ? L"si" : L"no"); };
    auto num = [](int v) { return std::to_wstring(v); };
    std::wstring t;
    t += L"; Configuración de Crosshair T1. Se puede editar a mano: los cambios se aplican al guardar.\r\n";
    t += L"[general]\r\n";
    t += L"perfil_activo=" + num(s.active + 1) + L"\r\n";
    t += L"visible=" + yes(s.visible) + L"\r\n";
    t += L"; 0 = pantalla principal\r\n";
    t += L"pantalla=" + num(s.monitor) + L"\r\n";
    t += L"desplazamiento_x=" + num(s.offsetX) + L"\r\n";
    t += L"desplazamiento_y=" + num(s.offsetY) + L"\r\n";
    t += L"; Ejemplos: F8, Ctrl+F8, Alt+Shift+H, ninguna\r\n";
    t += L"tecla_mostrar=" + HotkeyIni(s.toggleKey) + L"\r\n";
    t += L"tecla_perfil=" + HotkeyIni(s.nextProfileKey) + L"\r\n";
    t += L"; Ocultar la mira al apuntar: no, mantener o alternar\r\n";
    t += L"ocultar_al_apuntar=" + std::wstring(kHideOnAimKeys[std::clamp(s.hideOnAim, 0, 2)]) + L"\r\n";
    t += L"; Botón del ratón con el que apuntas: derecho, central, lateral1 (atrás) o lateral2 (adelante)\r\n";
    t += L"boton_apuntar=" + std::wstring(kAimButtonKeys[std::clamp(s.aimButton, 0, 3)]) + L"\r\n";
    t += L"; Idioma de la interfaz: auto (el de Windows), es o en\r\n";
    t += L"idioma=" + std::wstring(kLanguageKeys[std::clamp(s.language, 0, 2)]) + L"\r\n";
    t += L"; Fondo de la ventana de configuración: liso, mira o imagen (ruta en fondo_imagen)\r\n";
    t += L"fondo=" + std::wstring(kBackgroundKeys[std::clamp(s.background, 0, 2)]) + L"\r\n";
    t += L"fondo_imagen=" + s.backgroundPath + L"\r\n";
    t += L"; Oscurecer el fondo, en % (20 a 90)\r\n";
    t += L"fondo_oscurecer=" + num(s.backgroundDim) + L"\r\n";
    t += L"; Versión de los términos de uso y la privacidad que se aceptó (docs/legal)\r\n";
    t += L"terminos_aceptados=" + num(s.termsAccepted) + L"\r\n";
    t += L"; Buscar versiones nuevas en GitHub una vez al día: preguntar, si o no (no = nunca se conecta a internet)\r\n";
    t += L"actualizaciones=" + std::wstring(kUpdateKeys[std::clamp(s.updates, 0, 2)]) + L"\r\n";
    t += L"actualizaciones_ultima=" + std::to_wstring(s.updatesLastCheck) + L"\r\n";
    for (int i = 0; i < kProfileCount; ++i) {
        const Crosshair& c = s.profiles[i];
        t += L"\r\n[perfil" + num(i + 1) + L"]\r\n";
        t += L"; forma: cruz, punto, circulo, cruz_circulo o imagen\r\n";
        t += L"forma=" + std::wstring(ShapeKey(c.shape)) + L"\r\n";
        t += L"largo=" + num(c.length) + L"\r\n";
        t += L"grosor=" + num(c.thickness) + L"\r\n";
        t += L"separacion=" + num(c.gap) + L"\r\n";
        t += L"tamano_punto=" + num(c.dotSize) + L"\r\n";
        t += L"radio=" + num(c.radius) + L"\r\n";
        t += L"rotacion=" + num(c.rotation) + L"\r\n";
        t += L"estilo_t=" + yes(c.tStyle) + L"\r\n";
        t += L"punto_central=" + yes(c.centerDot) + L"\r\n";
        t += L"color=" + ColorHex(c.color) + L"\r\n";
        t += L"alfa=" + num(c.alpha) + L"\r\n";
        t += L"contorno=" + yes(c.outline) + L"\r\n";
        t += L"grosor_contorno=" + num(c.outlineThickness) + L"\r\n";
        t += L"color_contorno=" + ColorHex(c.outlineColor) + L"\r\n";
        t += L"brillo=" + yes(c.glow) + L"\r\n";
        t += L"brillo_tamano=" + num(c.glowSize) + L"\r\n";
        t += L"brillo_intensidad=" + num(c.glowStrength) + L"\r\n";
        t += L"; imagen: ruta de un PNG (con forma=imagen); escala_imagen en %\r\n";
        t += L"imagen=" + c.imagePath + L"\r\n";
        t += L"escala_imagen=" + num(c.imageScale) + L"\r\n";
        t += L"cs2_estilo=" + num(c.cs2Style) + L"\r\n";
        t += L"cs2_seguir_retroceso=" + yes(c.cs2FollowRecoil) + L"\r\n";
        t += L"cs2_separacion_arma=" + yes(c.cs2DeployedGap) + L"\r\n";
    }

    // UTF-16 con BOM: así Windows lee bien las tildes. Se escribe en un temporal y se reemplaza.
    std::wstring path = ConfigPath();
    std::wstring tmp = path + L".tmp";
    HANDLE f = CreateFileW(tmp.c_str(), GENERIC_WRITE, 0, nullptr, CREATE_ALWAYS, FILE_ATTRIBUTE_NORMAL, nullptr);
    if (f == INVALID_HANDLE_VALUE) return;
    const wchar_t bom = 0xFEFF;
    DWORD written = 0;
    bool ok = WriteFile(f, &bom, sizeof(bom), &written, nullptr) &&
              WriteFile(f, t.data(), static_cast<DWORD>(t.size() * sizeof(wchar_t)), &written, nullptr);
    CloseHandle(f);
    if (ok) MoveFileExW(tmp.c_str(), path.c_str(), MOVEFILE_REPLACE_EXISTING);
    else DeleteFileW(tmp.c_str());
}
