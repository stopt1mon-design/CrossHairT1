// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Forma "imagen": carga un PNG (o BMP, JPG, GIF) elegido por el usuario y lo convierte en la mira.
// Usa GDI+, incluido en Windows. La imagen se lee solo del disco local.

#include "app.h"

#include <objidl.h>

#include <algorithm>
#include <cmath>
#include <memory>
namespace Gdiplus {
using std::max;
using std::min;
}  // namespace Gdiplus
#include <gdiplus.h>

namespace gp = Gdiplus;

namespace {

const int kMaxSide = 1025;  // la mira no pasa de 1025 × 1025 píxeles

// Última imagen cargada: se vuelve a leer solo si cambia la ruta o la fecha del archivo.
struct Cached {
    std::wstring path;
    FILETIME time = {};
    std::unique_ptr<gp::Bitmap> bitmap;
    // Último resultado: la mira se vuelve a dibujar cada medio segundo y así no se reescala la imagen.
    int scale = 0, alpha = -1;
    Canvas canvas;
} gCache;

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

FILETIME WriteTime(const std::wstring& path) {
    WIN32_FILE_ATTRIBUTE_DATA data = {};
    if (!GetFileAttributesExW(path.c_str(), GetFileExInfoStandard, &data)) return {};
    return data.ftLastWriteTime;
}

gp::Bitmap* Load(const std::wstring& rawPath) {
    if (rawPath.empty()) return nullptr;
    std::wstring path = ResolveAppPath(rawPath);
    FILETIME t = WriteTime(path);
    if (gCache.bitmap && gCache.path == rawPath && CompareFileTime(&t, &gCache.time) == 0) return gCache.bitmap.get();
    gCache.bitmap.reset();
    gCache.scale = 0;
    gCache.path = rawPath;
    gCache.time = t;
    if (t.dwLowDateTime == 0 && t.dwHighDateTime == 0) return nullptr;
    std::unique_ptr<gp::Bitmap> bmp(gp::Bitmap::FromFile(path.c_str()));
    if (!bmp || bmp->GetLastStatus() != gp::Ok || bmp->GetWidth() == 0 || bmp->GetHeight() == 0) return nullptr;
    gCache.bitmap = std::move(bmp);
    return gCache.bitmap.get();
}

}  // namespace

bool ImageUsable(const std::wstring& path) { return Load(path) != nullptr; }

void ImageRelease() { gCache = Cached{}; }

void RenderForScreen(const Crosshair& c, Canvas& out) {
    gp::Bitmap* src = c.shape == Shape::Image ? Load(c.imagePath) : nullptr;
    if (!src) {
        RenderCrosshair(c, out);
        return;
    }
    if (gCache.scale == c.imageScale && gCache.alpha == c.alpha) {
        out = gCache.canvas;
        return;
    }
    float scale = std::clamp(c.imageScale, 10, 400) / 100.0f;
    float w = src->GetWidth() * scale, h = src->GetHeight() * scale;
    float fit = std::min(1.0f, (kMaxSide - 2) / std::max(w, h));
    w = std::max(1.0f, std::round(w * fit));
    h = std::max(1.0f, std::round(h * fit));

    // Lado impar: el centro de la imagen cae en el centro de un píxel, como en el resto de formas.
    out.half = static_cast<int>(std::ceil(std::max(w, h) / 2)) + 1;
    out.side = out.half * 2 + 1;
    out.center = out.half + 0.5f;
    out.px.assign(static_cast<size_t>(out.side) * out.side, 0);

    {
        gp::Bitmap dst(out.side, out.side, out.side * 4, PixelFormat32bppPARGB,
                       reinterpret_cast<BYTE*>(out.px.data()));
        gp::Graphics g(&dst);
        g.SetInterpolationMode(scale >= 2.0f ? gp::InterpolationModeNearestNeighbor
                                             : gp::InterpolationModeHighQualityBicubic);
        g.SetPixelOffsetMode(gp::PixelOffsetModeHalf);
        float x = out.center - w / 2, y = out.center - h / 2;
        g.DrawImage(src, gp::RectF(x, y, w, h));
    }
    // Opacidad de la mira aplicada a toda la imagen (los píxeles ya están premultiplicados).
    int alpha = std::clamp(c.alpha, 0, 255);
    if (alpha < 255) {
        for (uint32_t& p : out.px) {
            uint32_t a = (p >> 24) * alpha / 255, r = ((p >> 16) & 255) * alpha / 255;
            uint32_t gg = ((p >> 8) & 255) * alpha / 255, b = (p & 255) * alpha / 255;
            p = (a << 24) | (r << 16) | (gg << 8) | b;
        }
    }
    gCache.scale = c.imageScale;
    gCache.alpha = c.alpha;
    gCache.canvas = out;
}
