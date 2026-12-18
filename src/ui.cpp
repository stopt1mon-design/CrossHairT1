// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Interfaz gráfica: ventana mini junto a la bandeja y ventana grande de configuración.
// Dibujada a mano con GDI+ (incluido en Windows) para mantener el programa ligero.

#include "app.h"

#include <commdlg.h>
#include <shellapi.h>
#include <objidl.h>

#include <algorithm>
#include <cmath>
#include <cstring>
#include <functional>
#include <memory>
namespace Gdiplus {
using std::max;
using std::min;
}  // namespace Gdiplus
#include <dwmapi.h>
#include <gdiplus.h>

namespace gp = Gdiplus;

namespace {

// ---------- Tema ----------

const gp::Color kBg(255, 10, 10, 12);
const gp::Color kPanelBg(255, 16, 16, 19);
const gp::Color kField(255, 26, 26, 31);
const gp::Color kFieldHot(255, 36, 36, 42);
const gp::Color kBorder(255, 40, 40, 47);
const gp::Color kText(255, 232, 232, 236);
const gp::Color kMuted(255, 128, 128, 138);
const gp::Color kAccent(255, 229, 72, 77);
const gp::Color kAccentHot(255, 240, 96, 100);
const gp::Color kAccentTint(255, 52, 24, 28);
const gp::Color kTrack(255, 46, 46, 54);
const COLORREF kFieldRef = RGB(26, 26, 31);
const COLORREF kTextRef = RGB(232, 232, 236);

const Rgb kMainSwatches[] = {{250, 50, 50},  {50, 250, 50},  {250, 250, 50}, {50, 50, 250},  {50, 250, 250},
                             {255, 255, 255}, {255, 0, 255}, {255, 140, 0},  {255, 105, 180}, {180, 255, 0}};
const Rgb kOutlineSwatches[] = {{0, 0, 0}, {255, 255, 255}, {40, 40, 40}, {128, 128, 128}, {90, 0, 0}, {0, 60, 0}};

// ---------- Controles ----------

enum class WType {
    Label, Info, Divider, Slider, Toggle, Segmented, Button, Swatches, Hotkey, ColorEdit, CodeEdit, Preview, PresetTile
};

struct Widget {
    WType type = WType::Label;
    gp::RectF rc;
    std::wstring text;
    std::wstring hint;
    float size = 13.0f;
    bool bold = false;
    bool muted = false;
    bool primary = false;
    bool structural = false;
    bool uiOnly = false;  // cambia algo fuera de la mira: solo se repinta
    int min = 0, max = 0;
    std::vector<std::wstring> options;
    std::vector<Rgb> colors;
    std::function<int()> get;
    std::function<void(int)> set;
    std::function<Rgb()> getColor;
    std::function<void(Rgb)> setColor;
    std::function<Hotkey()> getKey;
    std::function<void(Hotkey)> setKey;
    std::function<std::wstring()> getText;
    std::function<void(const std::wstring&)> onEdit;
    std::function<void()> click;
    HWND edit = nullptr;
};

enum class Kind { Main, Mini };

struct Panel {
    explicit Panel(Kind k) : kind(k) {}
    Kind kind;
    HWND hwnd = nullptr;
    float s = 1.0f;  // escala por DPI
    std::vector<Widget> w;
    int hot = -1, hotPart = -1, drag = -1, pressed = -1, capture = -1;
    int tab = 0, zoom = 0, bg = 0;
    std::wstring status;
    std::wstring code;
    float height = 0;  // alto del contenido en DIP
    HFONT editFont = nullptr;
    bool updatingEdits = false;
    bool tracking = false;
};

Panel gMain(Kind::Main);
Panel gMini(Kind::Mini);
HINSTANCE gInstance = nullptr;
ULONG_PTR gGdiplusToken = 0;
HBRUSH gFieldBrush = nullptr;
gp::FontFamily* gFamily = nullptr;
DWORD gMiniHiddenAt = 0;

const wchar_t kMainClass[] = L"CrosshairT1Settings";
const wchar_t kMiniClass[] = L"CrosshairT1Mini";
const float kMainWidth = 820.0f;
const float kMainHeight = 628.0f;
const float kMiniWidth = 300.0f;

void Rebuild(Panel& p);
void RefreshPanels(bool rebuild);

// ---------- Utilidades ----------

UINT DpiOf(HWND hwnd) {
    using Fn = UINT(WINAPI*)(HWND);
    static auto fn = reinterpret_cast<Fn>(
        reinterpret_cast<void*>(GetProcAddress(GetModuleHandleW(L"user32.dll"), "GetDpiForWindow")));
    if (fn && hwnd) return fn(hwnd);
    HDC dc = GetDC(nullptr);
    UINT dpi = static_cast<UINT>(GetDeviceCaps(dc, LOGPIXELSX));
    ReleaseDC(nullptr, dc);
    return dpi ? dpi : 96;
}

void AdjustRectForDpi(RECT* r, DWORD style, DWORD exStyle, UINT dpi) {
    using Fn = BOOL(WINAPI*)(LPRECT, DWORD, BOOL, DWORD, UINT);
    static auto fn = reinterpret_cast<Fn>(
        reinterpret_cast<void*>(GetProcAddress(GetModuleHandleW(L"user32.dll"), "AdjustWindowRectExForDpi")));
    if (fn) fn(r, style, FALSE, exStyle, dpi);
    else AdjustWindowRectEx(r, style, FALSE, exStyle);
}

void StyleWindow(HWND hwnd, bool rounded) {
    BOOL dark = TRUE;
    DwmSetWindowAttribute(hwnd, 20, &dark, sizeof(dark));  // DWMWA_USE_IMMERSIVE_DARK_MODE
    COLORREF caption = RGB(10, 10, 12);
    DwmSetWindowAttribute(hwnd, 35, &caption, sizeof(caption));  // DWMWA_CAPTION_COLOR (Windows 11)
    if (rounded) {
        int corner = 2;  // DWMWCP_ROUND
        DwmSetWindowAttribute(hwnd, 33, &corner, sizeof(corner));
    }
}

void CopyText(HWND owner, const std::wstring& text) {
    if (!OpenClipboard(owner)) return;
    EmptyClipboard();
    size_t bytes = (text.size() + 1) * sizeof(wchar_t);
    HGLOBAL mem = GlobalAlloc(GMEM_MOVEABLE, bytes);
    if (mem) {
        memcpy(GlobalLock(mem), text.c_str(), bytes);
        GlobalUnlock(mem);
        if (!SetClipboardData(CF_UNICODETEXT, mem)) GlobalFree(mem);
    }
    CloseClipboard();
}

std::wstring PasteText(HWND owner) {
    std::wstring text;
    if (!OpenClipboard(owner)) return text;
    HANDLE data = GetClipboardData(CF_UNICODETEXT);
    if (data) {
        const wchar_t* ptr = static_cast<const wchar_t*>(GlobalLock(data));
        if (ptr) text = ptr;
        GlobalUnlock(data);
    }
    CloseClipboard();
    return text;
}

Crosshair& Cur() { return AppSettings().Current(); }

int ScreenHeight() {
    RECT r = AppTargetMonitor();
    return r.bottom - r.top;
}

void Changed(bool structural) {
    AppChanged(structural);
    RefreshPanels(structural);
}

// ---------- Dibujo de controles ----------

void RoundPath(gp::GraphicsPath& path, const gp::RectF& r, float rad) {
    float d = std::min(rad * 2.0f, std::min(r.Width, r.Height));
    if (d <= 0.5f) {
        path.AddRectangle(r);
        return;
    }
    path.AddArc(r.X, r.Y, d, d, 180, 90);
    path.AddArc(r.X + r.Width - d, r.Y, d, d, 270, 90);
    path.AddArc(r.X + r.Width - d, r.Y + r.Height - d, d, d, 0, 90);
    path.AddArc(r.X, r.Y + r.Height - d, d, d, 90, 90);
    path.CloseFigure();
}

void FillRound(gp::Graphics& g, const gp::RectF& r, float rad, const gp::Color& c) {
    gp::GraphicsPath path;
    RoundPath(path, r, rad);
    gp::SolidBrush brush(c);
    g.FillPath(&brush, &path);
}

void StrokeRound(gp::Graphics& g, const gp::RectF& r, float rad, const gp::Color& c, float width) {
    gp::GraphicsPath path;
    gp::RectF inset(r.X + width / 2, r.Y + width / 2, r.Width - width, r.Height - width);
    RoundPath(path, inset, rad);
    gp::Pen pen(c, width);
    g.DrawPath(&pen, &path);
}

void Txt(gp::Graphics& g, const std::wstring& text, const gp::RectF& r, float px, bool bold, const gp::Color& c,
              gp::StringAlignment h = gp::StringAlignmentNear, bool wrap = false) {
    gp::Font font(gFamily, px, bold ? gp::FontStyleBold : gp::FontStyleRegular, gp::UnitPixel);
    gp::StringFormat fmt;
    fmt.SetAlignment(h);
    fmt.SetLineAlignment(wrap ? gp::StringAlignmentNear : gp::StringAlignmentCenter);
    if (!wrap) {
        fmt.SetFormatFlags(gp::StringFormatFlagsNoWrap);
        fmt.SetTrimming(gp::StringTrimmingEllipsisCharacter);
    }
    gp::SolidBrush brush(c);
    g.DrawString(text.c_str(), -1, &font, r, &fmt, &brush);
}

gp::Color ToColor(const Rgb& c) { return gp::Color(255, c.r, c.g, c.b); }

// Partes de un deslizador: botón menos, valor, botón más y barra.
struct SliderParts {
    gp::RectF minus, value, plus;
    float x0, x1, y;
};

SliderParts PartsOf(const Widget& w, float s) {
    SliderParts p;
    float right = w.rc.X + w.rc.Width;
    p.plus = gp::RectF(right - 22 * s, w.rc.Y, 22 * s, 20 * s);
    p.value = gp::RectF(right - 70 * s, w.rc.Y, 48 * s, 20 * s);
    p.minus = gp::RectF(right - 92 * s, w.rc.Y, 22 * s, 20 * s);
    p.x0 = w.rc.X + 7 * s;
    p.x1 = right - 7 * s;
    p.y = w.rc.Y + 34 * s;
    return p;
}

gp::RectF BoxOf(const Widget& w, float s) {
    if (w.type == WType::CodeEdit) return w.rc;
    float width = w.type == WType::Hotkey ? 150 * s : 110 * s;
    return gp::RectF(w.rc.X + w.rc.Width - width, w.rc.Y + 1 * s, width, w.rc.Height - 2 * s);
}

int SegmentAt(const Widget& w, float x) {
    int n = static_cast<int>(w.options.size());
    if (n == 0) return -1;
    return std::clamp(static_cast<int>((x - w.rc.X) / (w.rc.Width / n)), 0, n - 1);
}

float SwatchStep(const Widget& w, float s) {
    return std::min(34 * s, w.rc.Width / std::max<size_t>(1, w.colors.size()));
}

int SwatchAt(const Widget& w, float x, float s) {
    int i = static_cast<int>((x - w.rc.X) / SwatchStep(w, s));
    return i >= 0 && i < static_cast<int>(w.colors.size()) ? i : -1;
}

void PaintPreview(gp::Graphics& g, const Panel& p, const Widget& w) {
    float s = p.s;
    gp::GraphicsPath clip;
    RoundPath(clip, w.rc, 10 * s);
    g.SetClip(&clip);
    switch (p.bg) {
        case 1: g.Clear(gp::Color(255, 90, 90, 96)); break;
        case 2: g.Clear(gp::Color(255, 220, 220, 220)); break;
        case 3: {
            gp::LinearGradientBrush sky(gp::PointF(0, w.rc.Y), gp::PointF(0, w.rc.Y + w.rc.Height),
                                        gp::Color(255, 96, 150, 210), gp::Color(255, 214, 228, 240));
            g.FillRectangle(&sky, w.rc);
            break;
        }
        default: g.Clear(gp::Color(255, 0, 0, 0)); break;
    }

    Canvas canvas;
    RenderForScreen(AppSettings().Current(), canvas);
    const int zooms[] = {1, 2, 4};
    int z = zooms[std::clamp(p.zoom, 0, 2)];
    gp::Bitmap bmp(canvas.side, canvas.side, canvas.side * 4, PixelFormat32bppPARGB,
                   reinterpret_cast<BYTE*>(canvas.px.data()));
    float cx = std::floor(w.rc.X + w.rc.Width / 2);
    float cy = std::floor(w.rc.Y + w.rc.Height / 2);
    float left = std::round(cx - canvas.center * z);
    float top = std::round(cy - canvas.center * z);
    g.SetInterpolationMode(gp::InterpolationModeNearestNeighbor);
    g.SetPixelOffsetMode(gp::PixelOffsetModeHalf);
    g.DrawImage(&bmp, gp::RectF(left, top, static_cast<float>(canvas.side * z), static_cast<float>(canvas.side * z)));
    g.SetPixelOffsetMode(gp::PixelOffsetModeDefault);
    g.SetInterpolationMode(gp::InterpolationModeDefault);

    gp::Color caption = p.bg >= 2 ? gp::Color(160, 0, 0, 0) : gp::Color(150, 255, 255, 255);
    Txt(g, z == 1 ? std::wstring(Tr(L"Tamaño real", L"Actual size")) : L"Zoom " + std::to_wstring(z) + L"x",
             gp::RectF(w.rc.X + 10 * s, w.rc.Y + w.rc.Height - 26 * s, 160 * s, 20 * s), 11 * s, false, caption);
    g.ResetClip();
    StrokeRound(g, w.rc, 10 * s, kBorder, 1);
}

// Ficha de la galería: la mira de la plantilla dibujada de verdad, con su nombre debajo.
void PaintPresetTile(gp::Graphics& g, const Panel& p, const Widget& w, bool hot) {
    float s = p.s;
    const Preset& preset = Presets()[w.min];
    FillRound(g, w.rc, 8 * s, hot ? kFieldHot : kField);
    StrokeRound(g, w.rc, 8 * s, hot ? kAccent : kBorder, 1);
    gp::RectF art(w.rc.X + 6 * s, w.rc.Y + 6 * s, w.rc.Width - 12 * s, w.rc.Height - 30 * s);
    FillRound(g, art, 6 * s, gp::Color(255, 0, 0, 0));
    Canvas canvas;
    RenderCrosshair(preset.crosshair, canvas);
    int z = canvas.side * 2 <= art.Height - 6 * s ? 2 : 1;
    gp::Bitmap bmp(canvas.side, canvas.side, canvas.side * 4, PixelFormat32bppPARGB,
                   reinterpret_cast<BYTE*>(canvas.px.data()));
    float left = std::round(art.X + art.Width / 2 - canvas.center * z);
    float top = std::round(art.Y + art.Height / 2 - canvas.center * z);
    gp::GraphicsPath clip;
    RoundPath(clip, art, 6 * s);
    g.SetClip(&clip);
    g.SetInterpolationMode(gp::InterpolationModeNearestNeighbor);
    g.SetPixelOffsetMode(gp::PixelOffsetModeHalf);
    g.DrawImage(&bmp, gp::RectF(left, top, static_cast<float>(canvas.side * z), static_cast<float>(canvas.side * z)));
    g.SetPixelOffsetMode(gp::PixelOffsetModeDefault);
    g.SetInterpolationMode(gp::InterpolationModeDefault);
    g.ResetClip();
    Txt(g, UiEnglish() ? preset.nameEn : preset.name,
        gp::RectF(w.rc.X + 6 * s, w.rc.Y + w.rc.Height - 24 * s, w.rc.Width - 12 * s, 20 * s), 12 * s, hot,
        hot ? kText : kMuted, gp::StringAlignmentCenter);
}

void PaintWidget(gp::Graphics& g, const Panel& p, const Widget& w, int index) {
    float s = p.s;
    bool hot = p.hot == index;
    switch (w.type) {
        case WType::Label:
            Txt(g, w.text, w.rc, w.size * s, w.bold, w.muted ? kMuted : kText);
            break;
        case WType::Info:
            Txt(g, w.getText ? w.getText() : w.text, w.rc, w.size * s, false, w.primary ? kAccentHot : kMuted,
                     gp::StringAlignmentNear, true);
            break;
        case WType::Divider: {
            gp::Pen pen(kBorder, 1);
            float y = std::floor(w.rc.Y + w.rc.Height / 2) + 0.5f;
            g.DrawLine(&pen, w.rc.X, y, w.rc.X + w.rc.Width, y);
            break;
        }
        case WType::Slider: {
            SliderParts sp = PartsOf(w, s);
            int v = w.get();
            Txt(g, w.text, gp::RectF(w.rc.X, w.rc.Y, w.rc.Width - 96 * s, 20 * s), 13 * s, false, kText);
            FillRound(g, sp.minus, 5 * s, hot && p.hotPart == 1 ? kFieldHot : kField);
            FillRound(g, sp.plus, 5 * s, hot && p.hotPart == 2 ? kFieldHot : kField);
            Txt(g, L"−", sp.minus, 13 * s, false, kText, gp::StringAlignmentCenter);
            Txt(g, L"+", sp.plus, 13 * s, false, kText, gp::StringAlignmentCenter);
            Txt(g, std::to_wstring(v) + w.hint, sp.value, 12.5f * s, false, kText, gp::StringAlignmentCenter);
            float t = w.max > w.min ? static_cast<float>(v - w.min) / (w.max - w.min) : 0.0f;
            float x = sp.x0 + t * (sp.x1 - sp.x0);
            FillRound(g, gp::RectF(sp.x0, sp.y - 2 * s, sp.x1 - sp.x0, 4 * s), 2 * s, kTrack);
            FillRound(g, gp::RectF(sp.x0, sp.y - 2 * s, x - sp.x0, 4 * s), 2 * s, kAccent);
            float r = (p.drag == index || (hot && p.hotPart == 0) ? 8.0f : 7.0f) * s;
            gp::SolidBrush knob(kText);
            g.FillEllipse(&knob, x - r, sp.y - r, r * 2, r * 2);
            break;
        }
        case WType::Toggle: {
            bool on = w.get() != 0;
            Txt(g, w.text, gp::RectF(w.rc.X, w.rc.Y, w.rc.Width - 110 * s, w.rc.Height), 13 * s, false, kText);
            gp::RectF sw(w.rc.X + w.rc.Width - 38 * s, w.rc.Y + (w.rc.Height - 20 * s) / 2, 38 * s, 20 * s);
            if (!w.hint.empty()) {
                Txt(g, w.hint, gp::RectF(sw.X - 110 * s, w.rc.Y, 100 * s, w.rc.Height), 11.5f * s, false, kMuted,
                         gp::StringAlignmentFar);
            }
            FillRound(g, sw, 10 * s, on ? (hot ? kAccentHot : kAccent) : (hot ? kFieldHot : kTrack));
            float r = 7 * s;
            float kx = on ? sw.X + sw.Width - 10 * s : sw.X + 10 * s;
            gp::SolidBrush knob(kText);
            g.FillEllipse(&knob, kx - r, sw.Y + 10 * s - r, r * 2, r * 2);
            break;
        }
        case WType::Segmented: {
            FillRound(g, w.rc, 8 * s, kField);
            int n = static_cast<int>(w.options.size());
            int sel = w.get();
            float cw = w.rc.Width / n;
            for (int i = 0; i < n; ++i) {
                gp::RectF cell(w.rc.X + i * cw + 3 * s, w.rc.Y + 3 * s, cw - 6 * s, w.rc.Height - 6 * s);
                if (i == sel) {
                    FillRound(g, cell, 6 * s, kAccentTint);
                    StrokeRound(g, cell, 6 * s, kAccent, 1);
                } else if (hot && p.hotPart == i) {
                    FillRound(g, cell, 6 * s, kFieldHot);
                }
                Txt(g, w.options[i], cell, w.size * s, i == sel, i == sel ? kText : kMuted,
                         gp::StringAlignmentCenter);
            }
            break;
        }
        case WType::Button: {
            bool down = p.pressed == index && hot;
            if (w.primary) FillRound(g, w.rc, 8 * s, hot && !down ? kAccentHot : kAccent);
            else {
                FillRound(g, w.rc, 8 * s, hot ? kFieldHot : kField);
                StrokeRound(g, w.rc, 8 * s, kBorder, 1);
            }
            Txt(g, w.text, w.rc, 13 * s, w.primary, kText, gp::StringAlignmentCenter);
            break;
        }
        case WType::Swatches: {
            float step = SwatchStep(w, s);
            float d = 22 * s;
            Rgb cur = w.getColor();
            for (size_t i = 0; i < w.colors.size(); ++i) {
                float cx = w.rc.X + step * i + step / 2;
                float cy = w.rc.Y + w.rc.Height / 2;
                if (w.colors[i] == cur || (hot && p.hotPart == static_cast<int>(i))) {
                    gp::Pen ring(w.colors[i] == cur ? kText : kMuted, 2 * s);
                    g.DrawEllipse(&ring, cx - d / 2 - 3 * s, cy - d / 2 - 3 * s, d + 6 * s, d + 6 * s);
                }
                gp::SolidBrush fill(ToColor(w.colors[i]));
                g.FillEllipse(&fill, cx - d / 2, cy - d / 2, d, d);
                gp::Pen edge(gp::Color(70, 255, 255, 255), 1);
                g.DrawEllipse(&edge, cx - d / 2, cy - d / 2, d, d);
            }
            break;
        }
        case WType::Hotkey: {
            bool capturing = p.capture == index;
            Txt(g, w.text, gp::RectF(w.rc.X, w.rc.Y, w.rc.Width - 160 * s, w.rc.Height), 13 * s, false, kText);
            gp::RectF box = BoxOf(w, s);
            FillRound(g, box, 7 * s, hot || capturing ? kFieldHot : kField);
            StrokeRound(g, box, 7 * s, capturing ? kAccent : kBorder, 1);
            Txt(g, capturing ? std::wstring(Tr(L"Pulsa una tecla…", L"Press a key…")) : HotkeyText(w.getKey()), box, 12.5f * s, false,
                     capturing ? kAccentHot : kText, gp::StringAlignmentCenter);
            break;
        }
        case WType::ColorEdit:
        case WType::CodeEdit: {
            if (w.type == WType::ColorEdit) {
                Txt(g, w.text, gp::RectF(w.rc.X, w.rc.Y, w.rc.Width - 150 * s, w.rc.Height), 13 * s, false,
                         kText);
                Rgb c = w.getColor();
                gp::SolidBrush chip(ToColor(c));
                gp::RectF box = BoxOf(w, s);
                g.FillEllipse(&chip, box.X - 28 * s, w.rc.Y + w.rc.Height / 2 - 9 * s, 18 * s, 18 * s);
            }
            gp::RectF box = BoxOf(w, s);
            FillRound(g, box, 7 * s, kField);
            StrokeRound(g, box, 7 * s, GetFocus() == w.edit ? kAccent : kBorder, 1);
            break;
        }
        case WType::Preview:
            PaintPreview(g, p, w);
            break;
        case WType::PresetTile:
            PaintPresetTile(g, p, w, hot);
            break;
    }
}

// ---------- Fondo de la ventana de configuración ----------

// Fondo ya escalado al tamaño de la ventana: se rehace solo si cambia el modo, la imagen o el tamaño.
// No se guarda la imagen original, así no se queda abierta ni ocupa memoria de más.
struct Backdrop {
    int mode = -1, w = 0, h = 0;
    std::wstring path;
    FILETIME time = {};
    bool failed = false;
    std::unique_ptr<gp::Bitmap> bmp;
} gBackdrop;

FILETIME FileTime(const std::wstring& path) {
    WIN32_FILE_ATTRIBUTE_DATA data = {};
    if (path.empty() || !GetFileAttributesExW(path.c_str(), GetFileExInfoStandard, &data)) return {};
    return data.ftLastWriteTime;
}

// Mira roja gigante con brillo, dibujada con código: no añade ningún archivo al programa.
void DrawBackdropArt(gp::Graphics& g, float w, float h, float s) {
    float cx = w * 0.5f, cy = h * 0.5f, r = h * 0.40f;
    struct Stroke {
        float extra;
        BYTE alpha;
    };
    const Stroke layers[] = {{34, 10}, {20, 18}, {10, 34}, {4, 70}, {0, 255}};
    for (const Stroke& st : layers) {
        gp::Color red(st.alpha, 255, 28, 38);
        gp::Pen thick(red, (7 + st.extra) * s), thin(red, (3.5f + st.extra) * s);
        thick.SetStartCap(gp::LineCapRound);
        thick.SetEndCap(gp::LineCapRound);
        thin.SetStartCap(gp::LineCapRound);
        thin.SetEndCap(gp::LineCapRound);
        g.DrawEllipse(&thick, cx - r, cy - r * 0.74f, r * 2, r * 1.48f);
        g.DrawEllipse(&thin, cx - r * 0.72f, cy - r * 0.53f, r * 1.44f, r * 1.06f);
        for (int sign = -1; sign <= 1; sign += 2) {
            g.DrawLine(&thick, cx + sign * r * 1.6f, cy, cx + sign * r * 0.72f, cy);
            g.DrawLine(&thin, cx + sign * r * 0.72f, cy, cx + sign * r * 0.3f, cy);
            g.DrawLine(&thick, cx + sign * r * 0.24f, cy, cx + sign * r * 0.08f, cy);
            g.DrawLine(&thick, cx, cy + sign * r * 1.15f, cx, cy + sign * r * 0.53f);
            g.DrawLine(&thin, cx, cy + sign * r * 0.53f, cx, cy + sign * r * 0.3f);
            g.DrawLine(&thick, cx, cy + sign * r * 0.24f, cx, cy + sign * r * 0.08f);
        }
    }
}

std::wstring ResolveAppPath(const std::wstring& path) {
    if (path.empty()) return path;
    // Absoluta (C:\..., \\servidor\... o \carpeta\...): se usa tal cual. Relativa: junto al .exe.
    if (path[0] == L'\\' || path[0] == L'/' || (path.size() >= 2 && path[1] == L':')) return path;
    wchar_t exe[MAX_PATH];
    if (GetModuleFileNameW(nullptr, exe, MAX_PATH)) {
        wchar_t* s = wcsrchr(exe, L'\\');
        if (s) {
            *(s + 1) = L'\0';
            return std::wstring(exe) + path;
        }
    }
    return path;
}

// Devuelve el fondo listo para pintar, o nullptr si el fondo es liso (o la imagen no se puede leer).
gp::Bitmap* BackdropFor(int w, int h, float s) {
    const Settings& st = AppSettings();
    int mode = std::clamp(st.background, 0, 2);
    if (mode == 0 || w <= 0 || h <= 0) return nullptr;
    std::wstring rawPath = mode == 2 ? st.backgroundPath : L"";
    std::wstring path = ResolveAppPath(rawPath);
    FILETIME t = FileTime(path);
    Backdrop& b = gBackdrop;
    if (b.mode == mode && b.w == w && b.h == h && b.path == rawPath && CompareFileTime(&b.time, &t) == 0) {
        return b.bmp.get();
    }
    b = Backdrop{};
    b.mode = mode;
    b.w = w;
    b.h = h;
    b.path = rawPath;
    b.time = t;
    std::unique_ptr<gp::Bitmap> out(new gp::Bitmap(w, h, PixelFormat32bppPARGB));
    gp::Graphics g(out.get());
    g.Clear(kBg);
    g.SetSmoothingMode(gp::SmoothingModeAntiAlias);
    if (mode == 1) {
        DrawBackdropArt(g, static_cast<float>(w), static_cast<float>(h), s);
    } else {
        std::unique_ptr<gp::Bitmap> src(path.empty() ? nullptr : gp::Bitmap::FromFile(path.c_str()));
        if (!src || src->GetLastStatus() != gp::Ok || src->GetWidth() == 0 || src->GetHeight() == 0) {
            b.failed = true;
            return nullptr;
        }
        // Rellena la ventana sin deformar la imagen: se recorta lo que sobra, centrado.
        float iw = static_cast<float>(src->GetWidth()), ih = static_cast<float>(src->GetHeight());
        float k = std::max(w / iw, h / ih);
        g.SetInterpolationMode(gp::InterpolationModeHighQualityBicubic);
        g.SetPixelOffsetMode(gp::PixelOffsetModeHalf);
        g.DrawImage(src.get(), gp::RectF((w - iw * k) / 2, (h - ih * k) / 2, iw * k, ih * k));
    }
    b.bmp = std::move(out);
    return b.bmp.get();
}

void PaintBackdrop(gp::Graphics& g, int w, int h, float s) {
    gp::Bitmap* bmp = BackdropFor(w, h, s);
    if (!bmp) return;
    g.DrawImage(bmp, 0, 0, w, h);
    int dim = std::clamp(AppSettings().backgroundDim, 20, 90);
    gp::SolidBrush shade(gp::Color(static_cast<BYTE>(dim * 255 / 100), 10, 10, 12));
    g.FillRectangle(&shade, 0, 0, w, h);
}

void Paint(Panel& p) {
    PAINTSTRUCT ps;
    HDC hdc = BeginPaint(p.hwnd, &ps);
    RECT cr;
    GetClientRect(p.hwnd, &cr);
    int width = cr.right, height = cr.bottom;
    HDC mem = CreateCompatibleDC(hdc);
    HBITMAP bmp = CreateCompatibleBitmap(hdc, std::max(width, 1), std::max(height, 1));
    HGDIOBJ old = SelectObject(mem, bmp);
    {
        gp::Graphics g(mem);
        g.SetSmoothingMode(gp::SmoothingModeAntiAlias);
        g.SetTextRenderingHint(gp::TextRenderingHintClearTypeGridFit);
        g.Clear(p.kind == Kind::Mini ? kPanelBg : kBg);
        if (p.kind == Kind::Main) PaintBackdrop(g, width, height, p.s);
        if (p.kind == Kind::Mini) {
            gp::Pen border(kBorder, 1);
            g.DrawRectangle(&border, 0.5f, 0.5f, width - 1.0f, height - 1.0f);
        }
        for (size_t i = 0; i < p.w.size(); ++i) PaintWidget(g, p, p.w[i], static_cast<int>(i));
    }
    BitBlt(hdc, 0, 0, width, height, mem, 0, 0, SRCCOPY);
    SelectObject(mem, old);
    DeleteObject(bmp);
    DeleteDC(mem);
    EndPaint(p.hwnd, &ps);
}

// ---------- Construcción de las pantallas ----------

struct Builder {
    Panel& p;
    float x, y, w;

    std::vector<Widget>& Widgets() { return p.w; }

    Widget& Add(WType type, float h, float gapAfter) {
        Widget wd;
        wd.type = type;
        if (type == WType::Segmented) wd.size = 12.5f;
        wd.rc = gp::RectF(x * p.s, y * p.s, w * p.s, h * p.s);
        y += h + gapAfter;
        p.w.push_back(wd);
        return p.w.back();
    }
    Widget& AddAt(WType type, float ax, float ay, float aw, float h) {
        Widget wd;
        wd.type = type;
        if (type == WType::Segmented) wd.size = 12.5f;
        wd.rc = gp::RectF(ax * p.s, ay * p.s, aw * p.s, h * p.s);
        p.w.push_back(wd);
        return p.w.back();
    }
    void Label(const std::wstring& text, float size = 12.0f, bool bold = false, bool muted = true, float h = 18,
               float gapAfter = 6) {
        Widget& wd = Add(WType::Label, h, gapAfter);
        wd.text = text;
        wd.size = size;
        wd.bold = bold;
        wd.muted = muted;
    }
    void Info(std::function<std::wstring()> text, float h, float gapAfter = 8, bool accent = false) {
        Widget& wd = Add(WType::Info, h, gapAfter);
        wd.getText = std::move(text);
        wd.size = 11.5f;
        wd.primary = accent;
    }
    void Divider() { Add(WType::Divider, 12, 6); }
    void Slider(const std::wstring& text, int mn, int mx, std::function<int()> get, std::function<void(int)> set,
                const std::wstring& suffix = L" px") {
        Widget& wd = Add(WType::Slider, 44, 10);
        wd.text = text;
        wd.min = mn;
        wd.max = mx;
        wd.hint = suffix;
        wd.get = std::move(get);
        wd.set = std::move(set);
    }
    void Toggle(const std::wstring& text, std::function<int()> get, std::function<void(int)> set,
                bool structural = false, const std::wstring& hint = L"") {
        Widget& wd = Add(WType::Toggle, 34, 6);
        wd.text = text;
        wd.hint = hint;
        wd.get = std::move(get);
        wd.set = std::move(set);
        wd.structural = structural;
    }
    Widget& Segmented(std::vector<std::wstring> options, std::function<int()> get, std::function<void(int)> set,
                      bool structural, float h = 32, float gapAfter = 14) {
        Widget& wd = Add(WType::Segmented, h, gapAfter);
        wd.options = std::move(options);
        wd.get = std::move(get);
        wd.set = std::move(set);
        wd.structural = structural;
        return wd;
    }
    void Swatches(std::vector<Rgb> colors, std::function<Rgb()> get, std::function<void(Rgb)> set) {
        Widget& wd = Add(WType::Swatches, 30, 12);
        wd.colors = std::move(colors);
        wd.getColor = std::move(get);
        wd.setColor = std::move(set);
    }
    void ColorEdit(const std::wstring& text, std::function<Rgb()> get, std::function<void(Rgb)> set) {
        Widget& wd = Add(WType::ColorEdit, 34, 10);
        wd.text = text;
        auto getter = get;
        wd.getColor = std::move(get);
        wd.getText = [getter] { return ColorHex(getter()); };
        wd.onEdit = [set](const std::wstring& text) {
            Rgb c;
            if (ParseColorHex(text, &c)) {
                set(c);
                Changed(false);
            }
        };
    }
    void Button(const std::wstring& text, std::function<void()> click, bool primary = false, float h = 34,
                float gapAfter = 10) {
        Widget& wd = Add(WType::Button, h, gapAfter);
        wd.text = text;
        wd.click = std::move(click);
        wd.primary = primary;
    }
    void HotkeyRow(const std::wstring& text, std::function<Hotkey()> get, std::function<void(Hotkey)> set) {
        Widget& wd = Add(WType::Hotkey, 34, 8);
        wd.text = text;
        wd.getKey = std::move(get);
        wd.setKey = std::move(set);
    }
};

std::vector<std::wstring> ProfileNames() {
    std::vector<std::wstring> names;
    for (int i = 1; i <= kProfileCount; ++i) names.push_back(std::to_wstring(i));
    return names;
}

std::wstring FileName(const std::wstring& path) {
    size_t slash = path.find_last_of(L"\\/");
    return slash == std::wstring::npos ? path : path.substr(slash + 1);
}

std::wstring PickImage(HWND owner) {
    wchar_t file[MAX_PATH] = {};
    OPENFILENAMEW ofn = {};
    ofn.lStructSize = sizeof(ofn);
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = UiEnglish() ? L"Images (PNG, BMP, JPG, GIF)\0*.png;*.bmp;*.jpg;*.jpeg;*.gif\0"
                                  : L"Imágenes (PNG, BMP, JPG, GIF)\0*.png;*.bmp;*.jpg;*.jpeg;*.gif\0";
    ofn.lpstrFile = file;
    ofn.nMaxFile = MAX_PATH;
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR;
    return GetOpenFileNameW(&ofn) ? std::wstring(file) : std::wstring();
}

void ChooseImage(HWND owner) {
    std::wstring file = PickImage(owner);
    if (file.empty()) return;
    Cur().imagePath = file;
    Cur().shape = Shape::Image;
    Changed(true);
}

void BuildShapeTab(Builder& b, Panel& p) {
    Crosshair& c = Cur();
    bool cross = c.shape == Shape::Cross || c.shape == Shape::CrossCircle;
    bool circle = c.shape == Shape::Circle || c.shape == Shape::CrossCircle;
    b.Label(Tr(L"Forma", L"Shape"));
    b.Segmented({Tr(L"Cruz", L"Cross"), Tr(L"Punto", L"Dot"), Tr(L"Círculo", L"Circle"),
                 Tr(L"Cruz+aro", L"Cross+ring"), Tr(L"Imagen", L"Image")},
                [] { return static_cast<int>(Cur().shape); }, [](int v) { Cur().shape = static_cast<Shape>(v); }, true);
    if (c.shape == Shape::Image) {
        HWND owner = p.hwnd;
        b.Button(c.imagePath.empty() ? Tr(L"Elegir imagen…", L"Choose image…") : Tr(L"Cambiar imagen…", L"Change image…"),
                 [owner] { ChooseImage(owner); }, true);
        b.Info([] {
            const std::wstring& path = Cur().imagePath;
            if (path.empty()) {
                return std::wstring(Tr(L"Aún no has elegido una imagen: se muestra un punto.",
                                       L"No image chosen yet: a dot is shown instead."));
            }
            if (!ImageUsable(path)) {
                return Tr(L"No se puede abrir ", L"Can't open ") + FileName(path) +
                       Tr(L". Se muestra un punto.", L". A dot is shown instead.");
            }
            return FileName(path);
        }, 20, 12);
        b.Slider(Tr(L"Escala", L"Scale"), 10, 400, [] { return Cur().imageScale; },
                 [](int v) { Cur().imageScale = v; }, L"%");
        b.Slider(Tr(L"Opacidad", L"Opacity"), 0, 100, [] { return static_cast<int>(std::lround(Cur().alpha / 2.55)); },
                 [](int v) { Cur().alpha = static_cast<int>(std::lround(v * 2.55)); }, L"%");
        b.Info([] {
            return std::wstring(Tr(
                L"Usa un PNG con fondo transparente. El centro de la imagen será el centro de la mira. La imagen "
                L"se lee de tu disco y no sale de tu PC.",
                L"Use a PNG with a transparent background. The center of the image becomes the center of the "
                L"crosshair. The image is read from your disk and never leaves your PC."));
        }, 64);
        return;
    }
    if (cross) {
        b.Slider(Tr(L"Largo", L"Length"), 0, 60, [] { return Cur().length; }, [](int v) { Cur().length = v; });
        b.Slider(Tr(L"Grosor", L"Thickness"), 1, 20, [] { return Cur().thickness; }, [](int v) { Cur().thickness = v; });
        b.Slider(Tr(L"Separación", L"Gap"), -10, 60, [] { return Cur().gap; }, [](int v) { Cur().gap = v; });
        b.Slider(Tr(L"Rotación", L"Rotation"), 0, 90, [] { return Cur().rotation; }, [](int v) { Cur().rotation = v; },
                 L"°");
    }
    if (c.shape == Shape::Dot) {
        b.Slider(Tr(L"Tamaño del punto", L"Dot size"), 1, 40, [] { return Cur().dotSize; },
                 [](int v) { Cur().dotSize = v; });
    }
    if (circle) {
        b.Slider(Tr(L"Radio del círculo", L"Circle radius"), 2, 120, [] { return Cur().radius; },
                 [](int v) { Cur().radius = v; });
        if (!cross) {
            b.Slider(Tr(L"Grosor", L"Thickness"), 1, 20, [] { return Cur().thickness; },
                     [](int v) { Cur().thickness = v; });
        }
    }
    if (cross) {
        b.Toggle(Tr(L"Estilo T (sin brazo superior)", L"T style (no top arm)"), [] { return Cur().tStyle ? 1 : 0; },
                 [](int v) { Cur().tStyle = v != 0; });
    }
    if (c.shape != Shape::Dot) {
        b.Toggle(Tr(L"Punto central", L"Center dot"), [] { return Cur().centerDot ? 1 : 0; },
                 [](int v) { Cur().centerDot = v != 0; });
    }
    b.Toggle(Tr(L"Contorno", L"Outline"), [] { return Cur().outline ? 1 : 0; }, [](int v) { Cur().outline = v != 0; },
             true);
    if (c.outline) {
        b.Slider(Tr(L"Grosor del contorno", L"Outline thickness"), 1, 5, [] { return Cur().outlineThickness; },
                 [](int v) { Cur().outlineThickness = v; });
    }
}

void BuildColorTab(Builder& b) {
    b.Label(Tr(L"Color de la mira", L"Crosshair color"));
    b.Swatches(std::vector<Rgb>(std::begin(kMainSwatches), std::end(kMainSwatches)), [] { return Cur().color; },
               [](Rgb c) { Cur().color = c; });
    b.Slider(Tr(L"Rojo", L"Red"), 0, 255, [] { return static_cast<int>(Cur().color.r); },
             [](int v) { Cur().color.r = static_cast<uint8_t>(v); }, L"");
    b.Slider(Tr(L"Verde", L"Green"), 0, 255, [] { return static_cast<int>(Cur().color.g); },
             [](int v) { Cur().color.g = static_cast<uint8_t>(v); }, L"");
    b.Slider(Tr(L"Azul", L"Blue"), 0, 255, [] { return static_cast<int>(Cur().color.b); },
             [](int v) { Cur().color.b = static_cast<uint8_t>(v); }, L"");
    b.ColorEdit(Tr(L"Código de color", L"Color code"), [] { return Cur().color; }, [](Rgb c) { Cur().color = c; });
    b.Slider(Tr(L"Opacidad", L"Opacity"), 0, 100, [] { return static_cast<int>(std::lround(Cur().alpha / 2.55)); },
             [](int v) { Cur().alpha = static_cast<int>(std::lround(v * 2.55)); }, L"%");
    b.Divider();
    if (Cur().shape != Shape::Image) {
        b.Toggle(Tr(L"Brillo (bloom)", L"Glow (bloom)"), [] { return Cur().glow ? 1 : 0; },
                 [](int v) { Cur().glow = v != 0; }, true);
        if (Cur().glow) {
            b.Slider(Tr(L"Tamaño del brillo", L"Glow size"), 2, 30, [] { return Cur().glowSize; },
                     [](int v) { Cur().glowSize = v; });
            b.Slider(Tr(L"Intensidad del brillo", L"Glow intensity"), 10, 100, [] { return Cur().glowStrength; },
                     [](int v) { Cur().glowStrength = v; }, L"%");
        }
        b.Info([] {
            return std::wstring(Tr(L"Un halo suave del mismo color que hace la mira más visible en fondos claros.",
                                   L"A soft halo in the same color that makes the crosshair easier to see."));
        }, 18, 6);
        b.Divider();
    }
    b.Label(Tr(L"Color del contorno", L"Outline color"));
    b.Swatches(std::vector<Rgb>(std::begin(kOutlineSwatches), std::end(kOutlineSwatches)),
               [] { return Cur().outlineColor; }, [](Rgb c) { Cur().outlineColor = c; });
    b.ColorEdit(Tr(L"Código del contorno", L"Outline code"), [] { return Cur().outlineColor; },
                [](Rgb c) { Cur().outlineColor = c; });
}

void BuildPositionTab(Builder& b) {
    std::vector<RECT> monitors = AppMonitors();
    std::vector<std::wstring> names;
    for (size_t i = 0; i < monitors.size() && i < 4; ++i) {
        names.push_back(i == 0 ? std::wstring(Tr(L"Principal", L"Primary"))
                               : Tr(L"Pantalla ", L"Screen ") + std::to_wstring(i + 1));
    }
    b.Label(Tr(L"Pantalla", L"Screen"));
    b.Segmented(names, [n = names.size()] { return std::clamp(AppSettings().monitor, 0, static_cast<int>(n) - 1); },
                [](int v) { AppSettings().monitor = v; }, true);
    b.Info([] {
        RECT r = AppTargetMonitor();
        int w = r.right - r.left, h = r.bottom - r.top;
        const Settings& s = AppSettings();
        return Tr(L"Resolución ", L"Resolution ") + std::to_wstring(w) + L" × " + std::to_wstring(h) +
               Tr(L". Centro de la mira en (", L". Crosshair center at (") + std::to_wstring(w / 2 + s.offsetX) +
               L", " + std::to_wstring(h / 2 + s.offsetY) + L").";
    }, 20, 12);
    b.Slider(Tr(L"Desplazamiento horizontal", L"Horizontal offset"), -500, 500, [] { return AppSettings().offsetX; },
             [](int v) { AppSettings().offsetX = v; });
    b.Slider(Tr(L"Desplazamiento vertical", L"Vertical offset"), -500, 500, [] { return AppSettings().offsetY; },
             [](int v) { AppSettings().offsetY = v; });
    b.Button(Tr(L"Volver al centro exacto", L"Back to exact center"), [] {
        AppSettings().offsetX = 0;
        AppSettings().offsetY = 0;
        Changed(false);
    });
    b.Info([] {
        return std::wstring(Tr(
            L"La mira se coloca en el centro exacto de la pantalla, en píxeles reales, y se recoloca sola si "
            L"cambias la resolución, la escala de Windows o el monitor. Usa el modo ventana sin bordes en tus juegos.",
            L"The crosshair sits at the exact center of the screen, in real pixels, and moves by itself if you "
            L"change the resolution, the Windows scale or the monitor. Use borderless windowed mode in your games."));
    }, 64);
}

void BuildGalleryTab(Builder& b) {
    b.Label(Tr(L"Elige una mira para el perfil actual", L"Pick a crosshair for the current profile"));
    const auto& presets = Presets();
    const int cols = 3;
    float gap = 10;
    float tileW = (b.w - gap * (cols - 1)) / cols;
    float tileH = 92;
    for (size_t i = 0; i < presets.size(); ++i) {
        float px = b.x + (i % cols) * (tileW + gap);
        float py = b.y + (i / cols) * (tileH + gap);
        Widget& wd = b.AddAt(WType::PresetTile, px, py, tileW, tileH);
        wd.min = static_cast<int>(i);
        wd.structural = true;
        wd.click = [i] {
            Crosshair c = Presets()[i].crosshair;
            c.imagePath = Cur().imagePath;  // la imagen elegida se conserva por si vuelves a ella
            c.imageScale = Cur().imageScale;
            Cur() = c;
            Changed(true);
        };
    }
    b.y += ((presets.size() + cols - 1) / cols) * (tileH + gap) + 2;
    b.Info([] {
        return std::wstring(Tr(L"Después puedes retocarla en Forma y Color. Se guarda sola en el perfil.",
                               L"You can then tweak it in Shape and Color. It's saved to the profile automatically."));
    }, 20, 0);
}

void BuildBackgroundTab(Builder& b, Panel& p) {
    HWND owner = p.hwnd;
    b.Label(Tr(L"Fondo de esta ventana", L"Background of this window"));
    b.Segmented({Tr(L"Liso", L"Plain"), Tr(L"Mira T1", L"T1 crosshair"), Tr(L"Imagen propia", L"Your image")},
                [] { return AppSettings().background; }, [](int v) { AppSettings().background = v; }, true);
    const Settings& st = AppSettings();
    if (st.background == 2) {
        b.Button(st.backgroundPath.empty() ? Tr(L"Elegir imagen…", L"Choose image…")
                                           : Tr(L"Cambiar imagen…", L"Change image…"),
                 [owner] {
                     std::wstring file = PickImage(owner);
                     if (file.empty()) return;
                     AppSettings().backgroundPath = file;
                     Changed(true);
                 },
                 true);
        b.Info([] {
            const std::wstring& path = AppSettings().backgroundPath;
            if (path.empty()) {
                return std::wstring(Tr(L"Aún no has elegido una imagen.", L"No image chosen yet."));
            }
            if (gBackdrop.failed && gBackdrop.path == path) {
                return FileName(path) + Tr(L": no se pudo abrir.", L": couldn't be opened.");
            }
            return FileName(path);
        }, 20, 12);
    }
    if (st.background != 0) {
        b.Slider(Tr(L"Oscurecer", L"Darken"), 20, 90, [] { return AppSettings().backgroundDim; },
                 [](int v) { AppSettings().backgroundDim = v; }, L"%");
    }
    b.Info([] {
        return std::wstring(Tr(
            L"Usa la imagen que quieras (PNG, JPG, BMP o GIF), mejor apaisada como un fondo de pantalla: se "
            L"recorta para llenar la ventana sin deformarse. Se lee de tu disco y no sale de tu PC. El fondo solo "
            L"cambia esta ventana, nunca la mira del juego.",
            L"Use any image you like (PNG, JPG, BMP or GIF), ideally landscape like a wallpaper: it's cropped to "
            L"fill the window without stretching. It's read from your disk and never leaves your PC. The "
            L"background only changes this window, never the in-game crosshair."));
    }, 80);
}

void BuildGeneralTab(Builder& b) {
    b.Label(Tr(L"Atajos de teclado", L"Hotkeys"));
    b.HotkeyRow(Tr(L"Mostrar u ocultar la mira", L"Show or hide the crosshair"),
                [] { return AppSettings().toggleKey; }, [](Hotkey k) { AppSettings().toggleKey = k; });
    b.HotkeyRow(Tr(L"Pasar al siguiente perfil", L"Next profile"), [] { return AppSettings().nextProfileKey; },
                [](Hotkey k) { AppSettings().nextProfileKey = k; });
    b.Info([] {
        return std::wstring(Tr(L"Haz clic y pulsa la combinación. Esc cancela y Retroceso quita el atajo.",
                               L"Click and press the combination. Esc cancels and Backspace clears it."));
    }, 18, 6);
    b.Divider();
    b.Label(Tr(L"Ocultar la mira al apuntar", L"Hide the crosshair when aiming"));
    b.Segmented({Tr(L"No", L"Off"), Tr(L"Al mantener", L"While held"), Tr(L"Alternar", L"Toggle")},
                [] { return AppSettings().hideOnAim; }, [](int v) { AppSettings().hideOnAim = v; }, true, 32, 6);
    if (AppSettings().hideOnAim != 0) {
        b.Label(Tr(L"Botón con el que apuntas", L"Button you aim with"));
        b.Segmented({Tr(L"Derecho", L"Right"), Tr(L"Central", L"Middle"), Tr(L"Lateral 1", L"Side 1"),
                     Tr(L"Lateral 2", L"Side 2")},
                    [] { return AppSettings().aimButton; }, [](int v) { AppSettings().aimButton = v; }, false, 32, 6);
    }
    b.Info([] {
        return std::wstring(Tr(
            L"Funciona igual en cualquier juego: solo se consulta si ese botón del ratón está pulsado, como hace "
            L"Windows con cualquier programa. Nunca el teclado, nunca el juego. \"Al mantener\" sirve para "
            L"apuntar manteniendo el botón; \"Alternar\" si en tu juego cada clic entra o sale de la mira.",
            L"Works the same in any game: it only checks whether that mouse button is pressed, like Windows does "
            L"for any program. Never the keyboard, never the game. \"While held\" is for hold-to-aim; "
            L"\"Toggle\" if each click enters or leaves aim in your game."));
    }, 64, 6);
    b.Divider();
    b.Label(Tr(L"Idioma", L"Language"));
    b.Segmented({Tr(L"Automático", L"Automatic"), L"Español", L"English"}, [] { return AppSettings().language; },
                [](int v) { AppSettings().language = v; }, true, 32, 12);
    if (AppIsPackaged()) {
        // En la versión de Microsoft Store el inicio con Windows lo controla Windows (tarea de inicio del
        // paquete, desactivada por defecto): se activa o desactiva en Configuración > Aplicaciones > Inicio.
        b.Button(Tr(L"Iniciar con Windows…", L"Start with Windows…"),
                 [] { ShellExecuteW(nullptr, L"open", L"ms-settings:startupapps", nullptr, nullptr, SW_SHOWNORMAL); });
        b.Info([] {
            return std::wstring(Tr(L"Se activa en Configuración de Windows > Aplicaciones > Inicio.",
                                   L"Turn it on in Windows Settings > Apps > Startup."));
        }, 22, 8);
    } else {
        b.Toggle(Tr(L"Iniciar con Windows", L"Start with Windows"), [] { return AppAutostart() ? 1 : 0; },
                 [](int v) { AppSetAutostart(v != 0); });
        b.Widgets().back().uiOnly = true;
    }
    if (UpdateSupported()) {
        b.Toggle(Tr(L"Actualizaciones automáticas", L"Automatic updates"),
                 [] { return AppSettings().updates == 1 ? 1 : 0; },
                 [](int v) {
                     AppSettings().updates = v ? 1 : 2;
                     if (v) UpdateCheckNow();
                 },
                 true);
        if (AppSettings().updates == 1) {
            b.Button(Tr(L"Buscar ahora", L"Check now"), [] { UpdateCheckNow(); }, false, 30, 6);
        }
    }
    b.Info([] { return UpdateStatus(); }, 34, 10);
    int slot = AppSettings().active;
    b.Button(Tr(L"Restablecer este perfil", L"Reset this profile"), [slot] {
        AppSettings().profiles[slot] = DefaultSettings().profiles[slot];
        Changed(true);
    });
    b.Info([] { return Tr(L"Archivo de configuración: ", L"Settings file: ") + ConfigPath(); }, 34, 0);
}

void BuildShareTab(Builder& b, Panel& p) {
    Panel* pp = &p;
    b.Info([] {
        return std::wstring(Tr(L"Pega aquí un código de Crosshair T1 (T1-…) o de CS2 (CSGO-…).",
                               L"Paste a Crosshair T1 code (T1-…) or a CS2 code (CSGO-…) here."));
    }, 18, 8);
    Widget& edit = b.Add(WType::CodeEdit, 38, 10);
    edit.getText = [pp] { return pp->code; };
    edit.onEdit = [pp](const std::wstring& text) { pp->code = text; };

    auto import = [pp] {
        std::string code;
        for (wchar_t ch : pp->code) code += static_cast<char>(ch < 128 ? ch : '?');
        std::wstring slot = std::to_wstring(AppSettings().active + 1);
        Crosshair t1;
        Cs2Crosshair cs;
        if (DecodeT1Code(code, Cur(), t1)) {
            Cur() = t1;
            pp->status = Tr(L"Mira importada en el perfil ", L"Crosshair imported into profile ") + slot + L".";
            Changed(true);
        } else if (DecodeCs2Code(code, cs)) {
            Cur() = FromCs2(cs, ScreenHeight(), Cur());
            pp->status = Tr(L"Mira de CS2 importada en el perfil ", L"CS2 crosshair imported into profile ") + slot +
                         L".";
            Changed(true);
        } else {
            pp->status = Tr(L"Ese código no es válido. Debe empezar por T1- o por CSGO-.",
                            L"That code isn't valid. It must start with T1- or CSGO-.");
            RefreshPanels(false);
        }
    };
    float half = (b.w - 10) / 2;
    Widget& paste = b.AddAt(WType::Button, b.x, b.y, half, 34);
    paste.text = Tr(L"Pegar e importar", L"Paste and import");
    paste.click = [pp, import] {
        pp->code = PasteText(pp->hwnd);
        import();
    };
    Widget& imp = b.AddAt(WType::Button, b.x + half + 10, b.y, half, 34);
    imp.text = Tr(L"Importar", L"Import");
    imp.primary = true;
    imp.click = import;
    b.y += 44;
    b.Info([pp] { return pp->status; }, 34, 8, true);
    b.Divider();

    b.Label(Tr(L"Compartir tu mira", L"Share your crosshair"));
    Widget& t1 = b.AddAt(WType::Button, b.x, b.y, half, 34);
    t1.text = Tr(L"Copiar código T1", L"Copy T1 code");
    t1.click = [pp] {
        const Crosshair& c = Cur();
        std::string code = EncodeT1Code(c);
        pp->code.assign(code.begin(), code.end());
        CopyText(pp->hwnd, pp->code);
        pp->status = Tr(L"Código T1 copiado. Guarda todo el diseño; pásalo a quien quieras.",
                        L"T1 code copied. It keeps the whole design; send it to anyone.");
        if (c.shape == Shape::Image) {
            pp->status += Tr(L" La imagen no cabe en un código: se copia una cruz.",
                             L" An image can't fit in a code: a cross is copied instead.");
        }
        RefreshPanels(false);
    };
    Widget& cs2 = b.AddAt(WType::Button, b.x + half + 10, b.y, half, 34);
    cs2.text = Tr(L"Copiar código de CS2", L"Copy CS2 code");
    cs2.click = [pp] {
        const Crosshair& c = Cur();
        std::string code = EncodeCs2Code(ToCs2(c, ScreenHeight()));
        pp->code.assign(code.begin(), code.end());
        CopyText(pp->hwnd, pp->code);
        pp->status = Tr(L"Código copiado. Pégalo en CS2 con \"Compartir o importar\".",
                        L"Code copied. Paste it in CS2 with \"Share or import\".");
        if (c.shape == Shape::Circle || c.shape == Shape::CrossCircle || c.shape == Shape::Image || c.rotation != 0) {
            pp->status += Tr(L" CS2 no tiene círculo, imagen ni rotación: se exporta solo la cruz.",
                             L" CS2 has no circle, image or rotation: only the cross is exported.");
        }
        RefreshPanels(false);
    };
    b.y += 44;
    b.Info([] {
        return Tr(L"En CS2: Ajustes > Juego > Mira > \"Compartir o importar\". Las medidas se convierten para una "
                  L"pantalla de ",
                  L"In CS2: Settings > Game > Crosshair > \"Share or import\". Sizes are converted for a screen ") +
               std::to_wstring(ScreenHeight()) +
               Tr(L" píxeles de alto. Los estilos dinámicos de CS2 solo funcionan dentro del juego.",
                  L" pixels tall. CS2 dynamic styles only work inside the game.");
    }, 64);
}

void BuildMain(Panel& p) {
    Panel* pp = &p;
    Builder left{p, 24, 18, 340};
    left.Label(kAppTitle, 22, true, false, 30, 0);
    left.Label(Tr(L"Mira superpuesta ligera. Gratis, sin anuncios ni telemetría.",
                  L"Lightweight crosshair overlay. Free, no ads, no telemetry."),
               12, false, true, 18, 14);
    left.Add(WType::Preview, 300, 10);
    left.AddAt(WType::Segmented, 24, left.y, 120, 30).options = {L"1x", L"2x", L"4x"};
    p.w.back().get = [pp] { return pp->zoom; };
    p.w.back().set = [pp](int v) { pp->zoom = v; };
    p.w.back().hint = L"ui";
    left.AddAt(WType::Segmented, 152, left.y, 212, 30).options = {Tr(L"Negro", L"Black"), Tr(L"Gris", L"Gray"),
                                                                    Tr(L"Claro", L"Light"), Tr(L"Cielo", L"Sky")};
    p.w.back().get = [pp] { return pp->bg; };
    p.w.back().set = [pp](int v) { pp->bg = v; };
    p.w.back().hint = L"ui";
    left.y += 42;
    left.Toggle(Tr(L"Mostrar mira en pantalla", L"Show crosshair on screen"),
                [] { return AppSettings().visible ? 1 : 0; }, [](int v) { AppSetVisible(v != 0); }, false,
                HotkeyText(AppSettings().toggleKey));
    left.y += 6;
    left.Label(Tr(L"Perfil", L"Profile"));
    left.Segmented(ProfileNames(), [] { return AppSettings().active; }, [](int v) { AppSettings().active = v; },
                   true);

    Builder right{p, 392, 24, 404};
    Widget& tabs = right.Segmented({Tr(L"Galería", L"Gallery"), Tr(L"Forma", L"Shape"), L"Color",
                                    Tr(L"Posición", L"Position"), Tr(L"Fondo", L"Theme"),
                                    Tr(L"General", L"General"), Tr(L"Códigos", L"Codes")},
                                   [pp] { return pp->tab; }, [pp](int v) { pp->tab = v; }, true, 34, 18);
    tabs.hint = L"ui";
    tabs.size = 11.5f;  // siete pestañas: letra algo menor para que quepa "Posición"
    switch (p.tab) {
        case 0: BuildGalleryTab(right); break;
        case 1: BuildShapeTab(right, p); break;
        case 2: BuildColorTab(right); break;
        case 3: BuildPositionTab(right); break;
        case 4: BuildBackgroundTab(right, p); break;
        case 5: BuildGeneralTab(right); break;
        default: BuildShareTab(right, p); break;
    }
    p.height = kMainHeight;
}

void BuildMini(Panel& p) {
    Builder b{p, 16, 14, kMiniWidth - 32};
    b.Label(kAppTitle, 15, true, false, 22, 10);
    b.Add(WType::Preview, 132, 10);
    b.Toggle(Tr(L"Mostrar mira", L"Show crosshair"), [] { return AppSettings().visible ? 1 : 0; },
             [](int v) { AppSetVisible(v != 0); }, false, HotkeyText(AppSettings().toggleKey));
    b.y += 4;
    b.Label(Tr(L"Perfil", L"Profile"));
    b.Segmented(ProfileNames(), [] { return AppSettings().active; }, [](int v) { AppSettings().active = v; }, true,
                30, 10);
    b.Label(L"Color");
    b.Swatches(std::vector<Rgb>(std::begin(kMainSwatches), std::begin(kMainSwatches) + 8), [] { return Cur().color; },
               [](Rgb c) { Cur().color = c; });
    b.Slider(Tr(L"Opacidad", L"Opacity"), 0, 100, [] { return static_cast<int>(std::lround(Cur().alpha / 2.55)); },
             [](int v) { Cur().alpha = static_cast<int>(std::lround(v * 2.55)); }, L"%");
    b.Button(Tr(L"Configuración avanzada", L"Advanced settings"), [] { UiShowSettings(); }, true, 36, 8);
    b.Button(Tr(L"Salir", L"Exit"), [] { AppExit(); }, false, 30, 14);
    p.height = b.y;
}

void DestroyEdits(Panel& p) {
    for (auto& w : p.w) {
        if (w.edit) DestroyWindow(w.edit);
        w.edit = nullptr;
    }
}

void UpdateEdits(Panel& p) {
    p.updatingEdits = true;
    for (auto& w : p.w) {
        if (!w.edit || !w.getText || GetFocus() == w.edit) continue;
        std::wstring want = w.getText();
        wchar_t buf[128];
        GetWindowTextW(w.edit, buf, 128);
        if (want != buf) SetWindowTextW(w.edit, want.c_str());
    }
    p.updatingEdits = false;
}

void CancelCapture(Panel& p) {
    if (p.capture >= 0) {
        p.capture = -1;
        AppSuspendHotkeys(false);
    }
}

void Rebuild(Panel& p) {
    if (!p.hwnd) return;
    CancelCapture(p);
    DestroyEdits(p);
    p.w.clear();
    p.hot = p.hotPart = p.drag = p.pressed = -1;
    if (p.kind == Kind::Main) BuildMain(p);
    else BuildMini(p);

    if (p.editFont) DeleteObject(p.editFont);
    p.editFont = CreateFontW(-static_cast<int>(std::lround(13 * p.s)), 0, 0, 0, FW_NORMAL, FALSE, FALSE, FALSE,
                             DEFAULT_CHARSET, OUT_DEFAULT_PRECIS, CLIP_DEFAULT_PRECIS, CLEARTYPE_QUALITY,
                             DEFAULT_PITCH, L"Segoe UI");
    for (size_t i = 0; i < p.w.size(); ++i) {
        Widget& w = p.w[i];
        if (w.type != WType::ColorEdit && w.type != WType::CodeEdit) continue;
        gp::RectF box = BoxOf(w, p.s);
        int h = static_cast<int>(std::lround(18 * p.s));
        w.edit = CreateWindowExW(0, L"EDIT", L"", WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL,
                                 static_cast<int>(box.X + 10 * p.s), static_cast<int>(box.Y + (box.Height - h) / 2),
                                 static_cast<int>(box.Width - 20 * p.s), h, p.hwnd,
                                 reinterpret_cast<HMENU>(static_cast<INT_PTR>(1000 + i)), gInstance, nullptr);
        SendMessageW(w.edit, WM_SETFONT, reinterpret_cast<WPARAM>(p.editFont), TRUE);
        SendMessageW(w.edit, EM_SETLIMITTEXT, w.type == WType::CodeEdit ? 64 : 7, 0);
    }
    UpdateEdits(p);
    InvalidateRect(p.hwnd, nullptr, FALSE);
}

void RefreshPanels(bool rebuild) {
    for (Panel* p : {&gMain, &gMini}) {
        if (!p->hwnd || !IsWindowVisible(p->hwnd)) continue;
        if (rebuild) Rebuild(*p);
        else UpdateEdits(*p);
        InvalidateRect(p->hwnd, nullptr, FALSE);
    }
}

// ---------- Interacción ----------

bool Interactive(WType t) {
    return t == WType::Slider || t == WType::Toggle || t == WType::Segmented || t == WType::Button ||
           t == WType::Swatches || t == WType::Hotkey || t == WType::PresetTile;
}

int HitTest(Panel& p, float x, float y, int* part) {
    *part = -1;
    for (size_t i = 0; i < p.w.size(); ++i) {
        const Widget& w = p.w[i];
        if (!Interactive(w.type) || !w.rc.Contains(x, y)) continue;
        if (w.type == WType::Slider) {
            SliderParts sp = PartsOf(w, p.s);
            *part = sp.minus.Contains(x, y) ? 1 : sp.plus.Contains(x, y) ? 2 : (y > w.rc.Y + 22 * p.s ? 0 : -1);
            if (*part < 0) continue;
        } else if (w.type == WType::Segmented) {
            *part = SegmentAt(w, x);
        } else if (w.type == WType::Swatches) {
            *part = SwatchAt(w, x, p.s);
            if (*part < 0) continue;
        } else if (w.type == WType::Hotkey && !BoxOf(w, p.s).Contains(x, y)) {
            continue;
        }
        return static_cast<int>(i);
    }
    return -1;
}

void SetSliderFromX(Panel& p, int index, float x) {
    Widget w = p.w[index];
    SliderParts sp = PartsOf(w, p.s);
    float t = std::clamp((x - sp.x0) / std::max(1.0f, sp.x1 - sp.x0), 0.0f, 1.0f);
    int v = w.min + static_cast<int>(std::lround(t * (w.max - w.min)));
    if (v != w.get()) {
        w.set(v);
        Changed(false);
    }
}

void StepSlider(const Widget& w, int delta) {
    int v = std::clamp(w.get() + delta, w.min, w.max);
    if (v != w.get()) {
        w.set(v);
        Changed(false);
    }
}

void OnMouseDown(Panel& p, float x, float y) {
    SetFocus(p.hwnd);
    int part;
    int i = HitTest(p, x, y, &part);
    if (p.capture >= 0 && i != p.capture) {
        CancelCapture(p);
        InvalidateRect(p.hwnd, nullptr, FALSE);
    }
    if (i < 0) return;
    Widget w = p.w[i];  // copia: un cambio estructural reconstruye la lista
    switch (w.type) {
        case WType::Slider:
            if (part == 1) StepSlider(w, -1);
            else if (part == 2) StepSlider(w, 1);
            else {
                p.drag = i;
                SetCapture(p.hwnd);
                SetSliderFromX(p, i, x);
            }
            break;
        case WType::Toggle:
            w.set(w.get() ? 0 : 1);
            if (w.uiOnly) RefreshPanels(false);
            else Changed(w.structural);
            break;
        case WType::Segmented:
            if (part >= 0 && part != w.get()) {
                w.set(part);
                if (w.hint == L"ui") {
                    if (w.structural) Rebuild(p);
                    else InvalidateRect(p.hwnd, nullptr, FALSE);
                } else {
                    Changed(w.structural);
                }
            }
            break;
        case WType::Swatches:
            w.setColor(w.colors[part]);
            Changed(false);
            break;
        case WType::Button:
        case WType::PresetTile:
            p.pressed = i;
            SetCapture(p.hwnd);
            InvalidateRect(p.hwnd, nullptr, FALSE);
            break;
        case WType::Hotkey:
            p.capture = i;
            AppSuspendHotkeys(true);
            InvalidateRect(p.hwnd, nullptr, FALSE);
            break;
        default: break;
    }
}

void OnMouseUp(Panel& p, float x, float y) {
    if (GetCapture() == p.hwnd) ReleaseCapture();
    p.drag = -1;
    if (p.pressed >= 0) {
        int i = p.pressed;
        p.pressed = -1;
        if (i < static_cast<int>(p.w.size()) && p.w[i].rc.Contains(x, y) && p.w[i].click) {
            auto click = p.w[i].click;
            click();
            return;
        }
    }
    InvalidateRect(p.hwnd, nullptr, FALSE);
}

void OnMouseMove(Panel& p, float x, float y) {
    if (!p.tracking) {
        TRACKMOUSEEVENT tme = {sizeof(tme), TME_LEAVE, p.hwnd, 0};
        TrackMouseEvent(&tme);
        p.tracking = true;
    }
    if (p.drag >= 0) {
        SetSliderFromX(p, p.drag, x);
        return;
    }
    int part;
    int i = HitTest(p, x, y, &part);
    if (i != p.hot || part != p.hotPart) {
        p.hot = i;
        p.hotPart = part;
        InvalidateRect(p.hwnd, nullptr, FALSE);
    }
}

void OnWheel(Panel& p, float x, float y, int delta) {
    int part;
    int i = HitTest(p, x, y, &part);
    if (i >= 0 && p.w[i].type == WType::Slider) StepSlider(p.w[i], delta > 0 ? 1 : -1);
}

bool IsModifier(UINT vk) {
    return vk == VK_SHIFT || vk == VK_CONTROL || vk == VK_MENU || vk == VK_LSHIFT || vk == VK_RSHIFT ||
           vk == VK_LCONTROL || vk == VK_RCONTROL || vk == VK_LMENU || vk == VK_RMENU || vk == VK_LWIN ||
           vk == VK_RWIN;
}

bool OnKey(Panel& p, UINT vk) {
    if (p.capture < 0 || p.capture >= static_cast<int>(p.w.size())) return false;
    if (IsModifier(vk)) return true;
    Widget w = p.w[p.capture];
    if (vk == VK_ESCAPE) {
        CancelCapture(p);
    } else {
        Hotkey k;
        if (vk != VK_BACK && vk != VK_DELETE) {
            k.vk = vk;
            if (GetKeyState(VK_CONTROL) < 0) k.mods |= MOD_CONTROL;
            if (GetKeyState(VK_MENU) < 0) k.mods |= MOD_ALT;
            if (GetKeyState(VK_SHIFT) < 0) k.mods |= MOD_SHIFT;
            if (GetKeyState(VK_LWIN) < 0 || GetKeyState(VK_RWIN) < 0) k.mods |= MOD_WIN;
        }
        w.setKey(k);
        p.capture = -1;
        AppSuspendHotkeys(false);
        Changed(true);  // el atajo aparece también en otros textos
    }
    InvalidateRect(p.hwnd, nullptr, FALSE);
    return true;
}

Panel* PanelOf(HWND hwnd) {
    if (hwnd == gMain.hwnd) return &gMain;
    if (hwnd == gMini.hwnd) return &gMini;
    return nullptr;
}

void PositionMini() {
    Panel& p = gMini;
    POINT pt;
    GetCursorPos(&pt);
    MONITORINFO mi = {};
    mi.cbSize = sizeof(mi);
    GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTONEAREST), &mi);
    RECT work = mi.rcWork;
    // Primero se mueve al monitor correcto para conocer su escala.
    SetWindowPos(p.hwnd, HWND_TOPMOST, work.right - 2, work.bottom - 2, 1, 1, SWP_NOACTIVATE);
    p.s = DpiOf(p.hwnd) / 96.0f;
    Rebuild(p);
    int w = static_cast<int>(std::lround(kMiniWidth * p.s));
    int h = static_cast<int>(std::lround(p.height * p.s));
    int margin = static_cast<int>(12 * p.s);
    SetWindowPos(p.hwnd, HWND_TOPMOST, work.right - w - margin, work.bottom - h - margin, w, h, SWP_NOACTIVATE);
}

LRESULT CALLBACK PanelProc(HWND hwnd, UINT msg, WPARAM wp, LPARAM lp) {
    Panel* p = PanelOf(hwnd);
    if (!p) return DefWindowProcW(hwnd, msg, wp, lp);
    auto mx = [&] { return static_cast<float>(static_cast<short>(LOWORD(lp))); };
    auto my = [&] { return static_cast<float>(static_cast<short>(HIWORD(lp))); };
    switch (msg) {
        case WM_PAINT:
            Paint(*p);
            return 0;
        case WM_ERASEBKGND:
            return 1;
        case WM_LBUTTONDOWN:
        case WM_LBUTTONDBLCLK:
            OnMouseDown(*p, mx(), my());
            return 0;
        case WM_LBUTTONUP:
            OnMouseUp(*p, mx(), my());
            return 0;
        case WM_MOUSEMOVE:
            OnMouseMove(*p, mx(), my());
            return 0;
        case WM_MOUSELEAVE:
            p->tracking = false;
            if (p->hot >= 0) {
                p->hot = p->hotPart = -1;
                InvalidateRect(hwnd, nullptr, FALSE);
            }
            return 0;
        case WM_MOUSEWHEEL: {
            POINT pt = {static_cast<short>(LOWORD(lp)), static_cast<short>(HIWORD(lp))};
            ScreenToClient(hwnd, &pt);
            OnWheel(*p, static_cast<float>(pt.x), static_cast<float>(pt.y), GET_WHEEL_DELTA_WPARAM(wp));
            return 0;
        }
        case WM_SETCURSOR:
            if (LOWORD(lp) == HTCLIENT && p->hot >= 0) {
                SetCursor(LoadCursor(nullptr, IDC_HAND));
                return TRUE;
            }
            break;
        case WM_KEYDOWN:
        case WM_SYSKEYDOWN:
            if (OnKey(*p, static_cast<UINT>(wp))) return 0;
            if (wp == VK_ESCAPE && p->kind == Kind::Mini) ShowWindow(hwnd, SW_HIDE);
            break;
        case WM_SYSCHAR:
        case WM_SYSKEYUP:
            if (p->capture >= 0) return 0;
            break;
        case WM_KILLFOCUS:
            if (p->capture >= 0) {
                CancelCapture(*p);
                InvalidateRect(hwnd, nullptr, FALSE);
            }
            break;
        case WM_COMMAND:
            if (HIWORD(wp) == EN_CHANGE && !p->updatingEdits) {
                size_t i = LOWORD(wp) - 1000;
                if (i < p->w.size() && p->w[i].onEdit && GetFocus() == p->w[i].edit) {
                    wchar_t buf[128];
                    GetWindowTextW(p->w[i].edit, buf, 128);
                    auto onEdit = p->w[i].onEdit;
                    onEdit(buf);
                }
            } else if (HIWORD(wp) == EN_SETFOCUS || HIWORD(wp) == EN_KILLFOCUS) {
                InvalidateRect(hwnd, nullptr, FALSE);
            }
            return 0;
        case WM_CTLCOLOREDIT: {
            HDC dc = reinterpret_cast<HDC>(wp);
            SetTextColor(dc, kTextRef);
            SetBkColor(dc, kFieldRef);
            return reinterpret_cast<LRESULT>(gFieldBrush);
        }
        case WM_ACTIVATE:
            if (p->kind == Kind::Mini && LOWORD(wp) == WA_INACTIVE) {
                ShowWindow(hwnd, SW_HIDE);
                gMiniHiddenAt = GetTickCount();
            }
            break;
        case WM_DPICHANGED:
            if (p->kind == Kind::Main) {
                const RECT* r = reinterpret_cast<const RECT*>(lp);
                p->s = HIWORD(wp) / 96.0f;
                SetWindowPos(hwnd, nullptr, r->left, r->top, r->right - r->left, r->bottom - r->top,
                             SWP_NOZORDER | SWP_NOACTIVATE);
                Rebuild(*p);
            } else {
                p->s = HIWORD(wp) / 96.0f;
            }
            return 0;
        case WM_CLOSE:
            CancelCapture(*p);
            ShowWindow(hwnd, SW_HIDE);
            return 0;
    }
    return DefWindowProcW(hwnd, msg, wp, lp);
}

HWND CreatePanelWindow(Panel& p, const wchar_t* cls, DWORD style, DWORD exStyle) {
    p.hwnd = CreateWindowExW(exStyle, cls, kAppTitle, style, 0, 0, 100, 100, nullptr, nullptr, gInstance, nullptr);
    if (!p.hwnd) return nullptr;
    SendMessageW(p.hwnd, WM_SETICON, ICON_SMALL, reinterpret_cast<LPARAM>(AppIcon(16)));
    SendMessageW(p.hwnd, WM_SETICON, ICON_BIG, reinterpret_cast<LPARAM>(AppIcon(32)));
    StyleWindow(p.hwnd, p.kind == Kind::Mini);
    return p.hwnd;
}

}  // namespace

// ---------- API pública ----------

void UiInit(HINSTANCE instance) {
    gInstance = instance;
    gp::GdiplusStartupInput input;
    gp::GdiplusStartup(&gGdiplusToken, &input, nullptr);
    gFieldBrush = CreateSolidBrush(kFieldRef);
    gFamily = new gp::FontFamily(L"Segoe UI");
    if (!gFamily->IsAvailable()) {
        delete gFamily;
        gFamily = gp::FontFamily::GenericSansSerif()->Clone();
    }

    WNDCLASSEXW wc = {};
    wc.cbSize = sizeof(wc);
    wc.style = CS_DBLCLKS;
    wc.lpfnWndProc = PanelProc;
    wc.hInstance = instance;
    wc.hCursor = LoadCursor(nullptr, IDC_ARROW);
    wc.hIcon = AppIcon(32);
    wc.hIconSm = AppIcon(16);
    wc.lpszClassName = kMainClass;
    RegisterClassExW(&wc);
    wc.lpszClassName = kMiniClass;
    wc.style |= CS_DROPSHADOW;
    RegisterClassExW(&wc);
}

void UiShutdown() {
    DestroyEdits(gMain);
    DestroyEdits(gMini);
    if (gMain.hwnd) DestroyWindow(gMain.hwnd);
    if (gMini.hwnd) DestroyWindow(gMini.hwnd);
    if (gMain.editFont) DeleteObject(gMain.editFont);
    if (gMini.editFont) DeleteObject(gMini.editFont);
    if (gFieldBrush) DeleteObject(gFieldBrush);
    delete gFamily;
    gFamily = nullptr;
    ImageRelease();
    gBackdrop = Backdrop{};
    gp::GdiplusShutdown(gGdiplusToken);
}

void UiToggleMini() {
    if (!gMini.hwnd) {
        CreatePanelWindow(gMini, kMiniClass, WS_POPUP | WS_CLIPCHILDREN, WS_EX_TOOLWINDOW | WS_EX_TOPMOST);
    }
    if (IsWindowVisible(gMini.hwnd)) {
        ShowWindow(gMini.hwnd, SW_HIDE);
        return;
    }
    // Si el clic en la bandeja acaba de cerrarla (al perder el foco), no se vuelve a abrir.
    if (GetTickCount() - gMiniHiddenAt < 300) return;
    PositionMini();
    ShowWindow(gMini.hwnd, SW_SHOW);
    SetForegroundWindow(gMini.hwnd);
}

void UiShowSettings() {
    if (gMini.hwnd) ShowWindow(gMini.hwnd, SW_HIDE);
    const DWORD style = WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_CLIPCHILDREN;
    if (!gMain.hwnd) {
        CreatePanelWindow(gMain, kMainClass, style, 0);
        // Se coloca a la izquierda para que la mira del centro de la pantalla siga a la vista.
        POINT pt;
        GetCursorPos(&pt);
        MONITORINFO mi = {};
        mi.cbSize = sizeof(mi);
        GetMonitorInfoW(MonitorFromPoint(pt, MONITOR_DEFAULTTOPRIMARY), &mi);
        RECT work = mi.rcWork;
        SetWindowPos(gMain.hwnd, nullptr, work.left + 10, work.top + 10, 100, 100, SWP_NOZORDER | SWP_NOACTIVATE);
        UINT dpi = DpiOf(gMain.hwnd);
        gMain.s = dpi / 96.0f;
        RECT r = {0, 0, static_cast<LONG>(std::lround(kMainWidth * gMain.s)),
                  static_cast<LONG>(std::lround(kMainHeight * gMain.s))};
        AdjustRectForDpi(&r, style, 0, dpi);
        int w = r.right - r.left, h = r.bottom - r.top;
        int x = work.left + static_cast<int>(24 * gMain.s);
        int y = work.top + std::max(0, static_cast<int>((work.bottom - work.top - h) / 2));
        SetWindowPos(gMain.hwnd, nullptr, x, y, w, h, SWP_NOZORDER | SWP_NOACTIVATE);
    }
    Rebuild(gMain);
    ShowWindow(gMain.hwnd, IsIconic(gMain.hwnd) ? SW_RESTORE : SW_SHOW);
    SetForegroundWindow(gMain.hwnd);
}

void UiRefresh(bool rebuild) { RefreshPanels(rebuild); }
