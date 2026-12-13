// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Genera res/icon.ico con el mismo motor de dibujo de la mira.
// Uso: g++ -std=c++17 tools/make_icon.cpp src/crosshair.cpp -o make_icon && ./make_icon res/icon.ico
#include <algorithm>
#include <cmath>
#include <cstdio>
#include <vector>

#include "../src/crosshair.h"

namespace {

void Put16(std::vector<uint8_t>& b, int v) {
    b.push_back(v & 0xFF);
    b.push_back((v >> 8) & 0xFF);
}

void Put32(std::vector<uint8_t>& b, int v) {
    Put16(b, v & 0xFFFF);
    Put16(b, (v >> 16) & 0xFFFF);
}

// Imagen BGRA (no premultiplicada) de lado 'size': fondo oscuro redondeado y mira roja.
std::vector<uint32_t> Draw(int size) {
    std::vector<uint32_t> px(size * size, 0);
    float radius = size * 0.22f;
    for (int y = 0; y < size; ++y) {
        for (int x = 0; x < size; ++x) {
            float cx = std::clamp(x + 0.5f, radius, size - radius);
            float cy = std::clamp(y + 0.5f, radius, size - radius);
            float d = std::hypot(x + 0.5f - cx, y + 0.5f - cy) - radius;
            float a = std::clamp(0.5f - d, 0.0f, 1.0f);
            if (a > 0) px[y * size + x] = (static_cast<uint32_t>(a * 255) << 24) | 0x0A0A0C;
        }
    }
    Crosshair c;
    c.color = Rgb{229, 72, 77};
    c.outline = false;
    c.thickness = std::max(2, static_cast<int>(std::lround(size / 14.0)));
    if (size % 2 != c.thickness % 2) c.thickness += 1;  // centrado nítido
    c.gap = std::max(1, size / 9);
    c.length = size / 2 - c.gap - std::max(2, size / 8);
    c.centerDot = true;
    Canvas canvas;
    RenderCrosshair(c, canvas);
    float offset = size / 2.0f - canvas.center;
    for (int y = 0; y < size; ++y) {
        for (int x = 0; x < size; ++x) {
            int sx = static_cast<int>(std::lround(x - offset)), sy = static_cast<int>(std::lround(y - offset));
            if (sx < 0 || sy < 0 || sx >= canvas.side || sy >= canvas.side) continue;
            uint32_t s = canvas.px[sy * canvas.side + sx];
            float sa = (s >> 24) / 255.0f;
            if (sa <= 0) continue;
            uint32_t& d = px[y * size + x];
            float da = (d >> 24) / 255.0f;
            float oa = sa + da * (1 - sa);
            auto mix = [&](int shift) {
                float sc = ((s >> shift) & 0xFF) / 255.0f;  // premultiplicado
                float dc = ((d >> shift) & 0xFF) / 255.0f * da;
                return static_cast<uint32_t>(std::lround((sc + dc * (1 - sa)) / oa * 255));
            };
            d = (static_cast<uint32_t>(std::lround(oa * 255)) << 24) | (mix(16) << 16) | (mix(8) << 8) | mix(0);
        }
    }
    return px;
}

}  // namespace

int main(int argc, char** argv) {
    const int sizes[] = {16, 20, 24, 32, 40, 48, 64};
    const int n = sizeof(sizes) / sizeof(sizes[0]);
    std::vector<std::vector<uint8_t>> images;
    for (int size : sizes) {
        std::vector<uint32_t> px = Draw(size);
        std::vector<uint8_t> img;
        Put32(img, 40);
        Put32(img, size);
        Put32(img, size * 2);
        Put16(img, 1);
        Put16(img, 32);
        for (int i = 0; i < 6; ++i) Put32(img, 0);
        for (int y = size - 1; y >= 0; --y) {
            for (int x = 0; x < size; ++x) Put32(img, static_cast<int>(px[y * size + x]));
        }
        int maskRow = ((size + 31) / 32) * 4;
        img.insert(img.end(), static_cast<size_t>(maskRow) * size, 0);
        images.push_back(img);
    }
    std::vector<uint8_t> out;
    Put16(out, 0);
    Put16(out, 1);
    Put16(out, n);
    int offset = 6 + 16 * n;
    for (int i = 0; i < n; ++i) {
        out.push_back(sizes[i] >= 256 ? 0 : sizes[i]);
        out.push_back(sizes[i] >= 256 ? 0 : sizes[i]);
        out.push_back(0);
        out.push_back(0);
        Put16(out, 1);
        Put16(out, 32);
        Put32(out, static_cast<int>(images[i].size()));
        Put32(out, offset);
        offset += static_cast<int>(images[i].size());
    }
    for (const auto& img : images) out.insert(out.end(), img.begin(), img.end());
    FILE* f = std::fopen(argc > 1 ? argv[1] : "icon.ico", "wb");
    if (!f) return 1;
    std::fwrite(out.data(), 1, out.size(), f);
    std::fclose(f);
    return 0;
}
