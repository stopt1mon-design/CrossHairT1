// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Pruebas del importador/exportador de códigos de CS2 y del dibujo.
// Vectores generados con la biblioteca de referencia csgo-sharecode.
#include <cmath>
#include <cstdio>
#include <string>

#include "../src/crosshair.h"
#include "../src/update_core.h"

namespace {

struct Vector {
    const char* code;
    float gap, outline;
    int red, green, blue, alpha, splitDistance;
    bool followRecoil;
    float fixedGap;
    int color;
    bool outlineEnabled;
    float innerSplitAlpha, outerSplitAlpha, splitSizeRatio, thickness;
    bool centerDot, deployedWeaponGap, alphaEnabled, tStyle;
    int style;
    float length;
};

const Vector kVectors[] = {
    {"CSGO-uVhrP-hUTaH-4At7P-3sMQX-zNxoO", -3.4f, 3.0f, 0, 0, 0, 0, 0, false, -3.8f, 2, false, 0.0f, 0.8f, 0.4f, 4.0f, false, false, false, false, 4, 16.0f},
    {"CSGO-esvXn-YUNfy-KEBmm-KiKWX-ohoUE", -2.2f, 3.0f, 0, 0, 64, 0, 0, false, 1.0f, 4, false, 0.4f, 0.8f, 0.4f, 3.2f, false, false, false, false, 3, 8.8f},
    {"CSGO-DYBv2-OjxQm-hfmCX-xhx9M-NQQmH", 1.0f, 3.0f, 0, 0, 0, 64, 0, false, -3.8f, 4, false, 0.2f, 0.2f, 0.0f, 0.0f, false, false, false, false, 0, 4.0f},
    {"CSGO-mm9OF-HpqN6-iNvam-v5ax3-hRDRE", 1.0f, 0.5f, 0, 64, 0, 64, 0, false, 1.4f, 2, false, 0.0f, 0.6f, 0.0f, 2.0f, false, false, false, false, 3, 13.6f},
    {"CSGO-6j2A5-FThbh-5yycp-a4kuP-7tXsO", -4.6f, 2.5f, 0, 0, 0, 0, 0, false, 4.2f, 0, false, 0.6f, 0.0f, 0.0f, 4.8f, false, false, false, false, 0, 7.2f},
    {"CSGO-pZCLo-kjziD-xXBLd-FfCXS-ZbatH", 3.1f, 1.5f, 192, 0, 0, 0, 0, false, 4.6f, 0, false, 0.8f, 0.2f, 0.2f, 1.6f, false, false, false, false, 4, 17.6f},
    {"CSGO-WsnnD-eHaMw-QNDf9-oxuDh-ydOUD", -2.2f, 1.0f, 50, 250, 50, 200, 3, true, 3.0f, 1, true, 0.0f, 1.0f, 1.0f, 0.6f, false, true, true, false, 2, 10.0f},
};

int failures = 0;

void Check(bool ok, const char* what, const char* code) {
    if (!ok) {
        std::printf("FALLO %s en %s\n", what, code);
        ++failures;
    }
}

bool Near(float a, float b) { return std::fabs(a - b) < 0.001f; }

}  // namespace

int main() {
    for (const Vector& v : kVectors) {
        Cs2Crosshair c;
        Check(DecodeCs2Code(v.code, c), "decodificar", v.code);
        Check(Near(c.gap, v.gap) && Near(c.outline, v.outline) && Near(c.fixedGap, v.fixedGap), "separacion/contorno", v.code);
        Check(c.red == v.red && c.green == v.green && c.blue == v.blue && c.alpha == v.alpha, "color", v.code);
        Check(c.splitDistance == v.splitDistance && c.followRecoil == v.followRecoil && c.color == v.color, "campos", v.code);
        Check(c.outlineEnabled == v.outlineEnabled && c.centerDot == v.centerDot && c.tStyle == v.tStyle, "banderas", v.code);
        Check(c.deployedWeaponGap == v.deployedWeaponGap && c.alphaEnabled == v.alphaEnabled && c.style == v.style, "banderas2", v.code);
        Check(Near(c.innerSplitAlpha, v.innerSplitAlpha) && Near(c.outerSplitAlpha, v.outerSplitAlpha), "split", v.code);
        Check(Near(c.splitSizeRatio, v.splitSizeRatio) && Near(c.thickness, v.thickness) && Near(c.length, v.length), "tamanos", v.code);
        Check(EncodeCs2Code(c) == v.code, "codificar", v.code);
    }

    Cs2Crosshair bad;
    Check(!DecodeCs2Code("CSGO-WsnnD-eHaMw-QNDf9-oxuDh-ydOUE", bad), "rechazar suma incorrecta", "-");
    Check(!DecodeCs2Code("hola", bad), "rechazar texto", "-");

    // Ida y vuelta de nuestra mira a CS2 a 1080p.
    Crosshair mine;
    mine.length = 9;
    mine.thickness = 2;
    mine.gap = 2;
    mine.tStyle = true;
    mine.centerDot = true;
    mine.color = Rgb{12, 200, 240};
    mine.alpha = 180;
    Cs2Crosshair cs;
    Check(DecodeCs2Code(EncodeCs2Code(ToCs2(mine, 1080)), cs), "ida y vuelta", "mia");
    Crosshair back = FromCs2(cs, 1080, Crosshair{});
    Check(back.length == 9 && back.thickness == 2 && back.gap == 2, "ida y vuelta tamanos", "mia");
    Check(back.tStyle && back.centerDot && back.color == mine.color && back.alpha == 180, "ida y vuelta estilo", "mia");

    // Códigos de Crosshair T1: ida y vuelta con todos los campos del dibujo.
    Crosshair t1;
    t1.shape = Shape::CrossCircle;
    t1.length = 14;
    t1.thickness = 3;
    t1.gap = -4;
    t1.radius = 22;
    t1.rotation = 45;
    t1.centerDot = true;
    t1.outline = false;
    t1.color = Rgb{255, 20, 147};
    t1.alpha = 200;
    t1.outlineThickness = 2;
    t1.outlineColor = Rgb{10, 20, 30};
    std::string t1code = EncodeT1Code(t1);
    Crosshair t1back;
    Check(DecodeT1Code(t1code, Crosshair{}, t1back), "T1 decodificar", t1code.c_str());
    Check(t1back.shape == t1.shape && t1back.length == 14 && t1back.thickness == 3 && t1back.gap == -4,
          "T1 tamanos", t1code.c_str());
    Check(t1back.radius == 22 && t1back.rotation == 45 && t1back.centerDot && !t1back.outline && !t1back.tStyle,
          "T1 forma", t1code.c_str());
    Check(t1back.color == t1.color && t1back.alpha == 200 && t1back.outlineThickness == 2 &&
              t1back.outlineColor == t1.outlineColor,
          "T1 color", t1code.c_str());
    std::string broken = t1code;
    broken[5] = broken[5] == 'A' ? 'B' : 'A';
    Check(!DecodeT1Code(broken, Crosshair{}, t1back), "T1 rechazar cambio", broken.c_str());
    Check(!DecodeT1Code("CSGO-WsnnD-eHaMw-QNDf9-oxuDh-ydOUD", Crosshair{}, t1back), "T1 rechazar CS2", "-");
    Check(t1code.size() == 29 && !t1back.glow, "T1 sin brillo sigue en version 1", t1code.c_str());

    // Brillo (bloom): viaja en el código T1 y dibuja un halo del color de la mira.
    Crosshair glow = t1;
    glow.glow = true;
    glow.glowSize = 9;
    glow.glowStrength = 70;
    std::string glowCode = EncodeT1Code(glow);
    Crosshair glowBack;
    Check(DecodeT1Code(glowCode, Crosshair{}, glowBack) && glowBack.glow && glowBack.glowSize == 9 &&
              glowBack.glowStrength == 70 && glowBack.color == glow.color,
          "T1 brillo ida y vuelta", glowCode.c_str());
    std::string glowBroken = glowCode;
    glowBroken[7] = glowBroken[7] == 'A' ? 'B' : 'A';
    Check(!DecodeT1Code(glowBroken, Crosshair{}, glowBack), "T1 brillo rechazar cambio", glowBroken.c_str());
    Crosshair dotGlow;
    dotGlow.shape = Shape::Dot;
    dotGlow.outline = false;
    dotGlow.color = Rgb{255, 0, 0};
    Canvas plainCanvas, glowCanvas;
    RenderCrosshair(dotGlow, plainCanvas);
    dotGlow.glow = true;
    RenderCrosshair(dotGlow, glowCanvas);
    Check(glowCanvas.side > plainCanvas.side, "brillo agranda el lienzo", "-");
    // Un píxel justo fuera del punto: transparente sin brillo, rojizo y semitransparente con brillo.
    uint32_t halo = glowCanvas.px[static_cast<size_t>(glowCanvas.half) * glowCanvas.side + glowCanvas.half + 4];
    uint32_t haloA = halo >> 24, haloR = (halo >> 16) & 255, haloG = (halo >> 8) & 255;
    Check(haloA > 0 && haloA < 255 && haloR == haloA && haloG == 0, "brillo halo del color", "-");

    // El dibujo queda centrado y simétrico.
    Canvas canvas;
    mine.thickness = 3;
    mine.tStyle = false;
    RenderCrosshair(mine, canvas);
    int c = canvas.half;
    Check(canvas.side % 2 == 1 && canvas.px[c * canvas.side + c] != 0, "punto central dibujado", "canvas");
    bool symmetric = true;
    for (int y = 0; y < canvas.side; ++y) {
        for (int x = 0; x < canvas.side; ++x) {
            if (canvas.px[y * canvas.side + x] != canvas.px[y * canvas.side + (canvas.side - 1 - x)]) symmetric = false;
        }
    }
    Check(symmetric, "simetria horizontal", "canvas");

    // Actualizador: versiones, JSON de GitHub, SHA256SUMS y SHA-256.
    Check(IsNewerVersion("v1.0.1", "1.0.0"), "1.0.1 > 1.0.0", "update");
    Check(IsNewerVersion("v1.10.0", "1.9.9"), "1.10.0 > 1.9.9", "update");
    Check(!IsNewerVersion("v1.0.0", "1.0.0"), "misma version", "update");
    Check(!IsNewerVersion("v0.9.0", "1.0.0"), "version anterior", "update");
    Check(!IsNewerVersion("v2.0.0-beta", "1.0.0"), "sufijo rechazado", "update");
    Check(!IsNewerVersion("latest", "1.0.0"), "texto rechazado", "update");
    const std::string json =
        "{\"tag_name\": \"v1.2.0\", \"assets\": ["
        "{\"name\":\"CrosshairT1.exe\",\"browser_download_url\":\"https://evil.example/CrosshairT1.exe\"},"
        "{\"name\":\"CrosshairT1.exe\",\"browser_download_url\":"
        "\"https://github.com/stopt1mon-design/CrossHairT1/releases/download/v1.2.0/CrosshairT1.exe\"},"
        "{\"name\":\"SHA256SUMS.txt\",\"browser_download_url\":"
        "\"https://github.com/stopt1mon-design/CrossHairT1/releases/download/v1.2.0/SHA256SUMS.txt\"}]}";
    Check(JsonStringValue(json, "tag_name") == "v1.2.0", "tag_name", "update");
    Check(ReleaseAssetUrl(json, "CrosshairT1.exe") ==
              "https://github.com/stopt1mon-design/CrossHairT1/releases/download/v1.2.0/CrosshairT1.exe",
          "solo URL del repositorio oficial", "update");
    Check(ReleaseAssetUrl(json, "otro.exe").empty(), "archivo inexistente", "update");
    const std::string sums =
        "E3B0C44298FC1C149AFBF4C8996FB92427AE41E4649B934CA495991B7852B855  CrosshairT1.exe\r\n"
        "0000000000000000000000000000000000000000000000000000000000000000  otro.exe\n";
    Check(ChecksumFor(sums, "CrosshairT1.exe") == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855",
          "SHA256SUMS", "update");
    Check(ChecksumFor(sums, "CrosshairT1").empty(), "nombre exacto", "update");
    Check(Sha256Hex("", 0) == "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855", "sha256 vacio",
          "update");
    Check(Sha256Hex("abc", 3) == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad", "sha256 abc",
          "update");
    std::string million(1000000, 'a');
    Check(Sha256Hex(million.data(), million.size()) ==
              "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0",
          "sha256 un millon de a", "update");
    std::string s56 = "abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq";
    Check(Sha256Hex(s56.data(), s56.size()) == "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1",
          "sha256 56 bytes", "update");

    if (failures == 0) std::printf("OK: todas las pruebas pasaron\n");
    return failures == 0 ? 0 : 1;
}
