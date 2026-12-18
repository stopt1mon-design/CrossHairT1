// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Modelo de la mira, dibujo y códigos de CS2.
// Este archivo no depende de Windows para poder probarse en cualquier sistema.
#pragma once

#include <cstdint>
#include <string>
#include <vector>

struct Rgb {
    uint8_t r = 0, g = 0, b = 0;
    bool operator==(const Rgb& o) const { return r == o.r && g == o.g && b == o.b; }
    bool operator!=(const Rgb& o) const { return !(*this == o); }
};

enum class Shape : int { Cross = 0, Dot = 1, Circle = 2, CrossCircle = 3, Image = 4 };

// Todas las medidas están en píxeles reales de la pantalla.
struct Crosshair {
    Shape shape = Shape::Cross;
    int length = 6;     // largo de cada brazo
    int thickness = 2;  // grosor de brazos, anillo y punto central
    int gap = 3;        // distancia del centro al inicio de cada brazo (puede ser negativa)
    int dotSize = 4;    // diámetro cuando la forma es "punto"
    int radius = 12;    // radio del círculo
    int rotation = 0;   // grados (0-90)
    bool tStyle = false;
    bool centerDot = false;
    Rgb color{0, 255, 0};
    int alpha = 255;  // 0-255
    bool outline = true;
    int outlineThickness = 1;
    Rgb outlineColor{0, 0, 0};
    // Brillo (bloom): un halo suave del mismo color alrededor de la mira. Solo es dibujo.
    bool glow = false;
    int glowSize = 6;       // px que se extiende el halo (2-30)
    int glowStrength = 60;  // % de intensidad (10-100)
    // Forma "imagen": un PNG propio. RenderCrosshair no lo carga (lo hace la parte de Windows)
    // y, si no hay imagen, dibuja un punto.
    std::wstring imagePath;
    int imageScale = 100;  // %
    // Valores de CS2 que no afectan al dibujo, pero se conservan al exportar.
    int cs2Style = 4;
    bool cs2FollowRecoil = false;
    bool cs2DeployedGap = false;
};

// Imagen BGRA premultiplicada de lado impar; el centro de la mira está en (center, center).
struct Canvas {
    int side = 0;
    int half = 0;
    float center = 0.0f;
    std::vector<uint32_t> px;
};

void RenderCrosshair(const Crosshair& c, Canvas& out);

// ---- Códigos de Crosshair T1 (formato "T1-xxxx"): guardan todo lo que se dibuja salvo la imagen ----

std::string EncodeT1Code(const Crosshair& c);
// Solo cambia los campos del dibujo; lo demás (imagen, valores de CS2) se toma de "base".
bool DecodeT1Code(const std::string& code, const Crosshair& base, Crosshair& out);

// ---- Códigos de CS2 (formato "CSGO-xxxxx-xxxxx-xxxxx-xxxxx-xxxxx") ----

struct Cs2Crosshair {
    float gap = 1.0f;
    float outline = 1.0f;
    int red = 50, green = 250, blue = 50, alpha = 200;
    int splitDistance = 3;
    bool followRecoil = false;
    float fixedGap = 3.0f;
    int color = 1;  // 0 rojo, 1 verde, 2 amarillo, 3 azul, 4 cian, 5 personalizado
    bool outlineEnabled = false;
    float innerSplitAlpha = 0.0f, outerSplitAlpha = 1.0f, splitSizeRatio = 1.0f;
    float thickness = 0.5f;
    bool centerDot = false, deployedWeaponGap = false, alphaEnabled = true, tStyle = false;
    int style = 4;
    float length = 5.0f;
};

extern const Rgb kCs2Colors[5];

bool DecodeCs2Code(const std::string& code, Cs2Crosshair& out);
std::string EncodeCs2Code(const Cs2Crosshair& c);

// Convierte entre las unidades de CS2 y píxeles según la altura de la pantalla.
Crosshair FromCs2(const Cs2Crosshair& cs, int screenHeight, const Crosshair& base);
Cs2Crosshair ToCs2(const Crosshair& c, int screenHeight);
