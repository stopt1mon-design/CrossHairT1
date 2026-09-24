#include "crosshair.h"

#include <algorithm>
#include <cmath>

// ---------- Dibujo ----------

namespace {

// Distancias con signo (negativo = dentro de la figura).
float BoxDist(float px, float py, float cx, float cy, float hx, float hy) {
    return std::max(std::fabs(px - cx) - hx, std::fabs(py - cy) - hy);
}

float Coverage(float d) { return std::clamp(0.5f - d, 0.0f, 1.0f); }

bool HasCross(Shape s) { return s == Shape::Cross || s == Shape::CrossCircle; }
bool HasCircle(Shape s) { return s == Shape::Circle || s == Shape::CrossCircle; }

float ShapeDist(const Crosshair& c, float px, float py, float cosA, float sinA) {
    float x = px * cosA + py * sinA;
    float y = -px * sinA + py * cosA;
    float d = 1e9f;
    float ht = c.thickness * 0.5f;
    if (HasCross(c.shape)) {
        float hl = c.length * 0.5f;
        float mid = c.gap + hl;
        d = std::min(d, BoxDist(x, y, -mid, 0, hl, ht));
        d = std::min(d, BoxDist(x, y, mid, 0, hl, ht));
        d = std::min(d, BoxDist(x, y, 0, mid, ht, hl));
        if (!c.tStyle) d = std::min(d, BoxDist(x, y, 0, -mid, ht, hl));
    }
    if (HasCircle(c.shape)) {
        d = std::min(d, std::fabs(std::hypot(x, y) - c.radius) - ht);
    }
    if (c.shape == Shape::Dot) {
        d = std::min(d, std::hypot(x, y) - c.dotSize * 0.5f);
    } else if (c.centerDot) {
        d = std::min(d, BoxDist(x, y, 0, 0, ht, ht));
    }
    return d;
}

}  // namespace

void RenderCrosshair(const Crosshair& c, Canvas& out) {
    float ht = c.thickness * 0.5f;
    float extent = 1.0f;
    if (HasCross(c.shape)) {
        float reach = static_cast<float>(std::max(std::abs(c.gap), c.gap + c.length));
        extent = std::max(extent, std::hypot(reach, ht) + (c.rotation ? ht : 0.0f));
    }
    if (HasCircle(c.shape)) extent = std::max(extent, c.radius + ht);
    if (c.shape == Shape::Dot) extent = std::max(extent, c.dotSize * 0.5f);
    else if (c.centerDot) extent = std::max(extent, ht * 1.5f);
    if (c.outline) extent += c.outlineThickness;

    out.half = static_cast<int>(std::ceil(extent)) + 2;
    out.side = out.half * 2 + 1;
    // Con ancho impar el centro cae en el medio de un píxel y los bordes quedan nítidos.
    int stroke = c.shape == Shape::Dot ? c.dotSize : c.thickness;
    out.center = out.half + ((stroke % 2) ? 0.5f : 0.0f);
    out.px.assign(static_cast<size_t>(out.side) * out.side, 0);

    const float kPi = 3.14159265358979f;
    float angle = c.rotation * kPi / 180.0f;
    float cosA = std::cos(angle), sinA = std::sin(angle);
    float opacity = std::clamp(c.alpha, 0, 255) / 255.0f;
    float fr = c.color.r / 255.0f, fg = c.color.g / 255.0f, fb = c.color.b / 255.0f;
    float orr = c.outlineColor.r / 255.0f, og = c.outlineColor.g / 255.0f, ob = c.outlineColor.b / 255.0f;
    auto to8 = [&](float v) {
        return static_cast<uint32_t>(std::lround(std::clamp(v * opacity, 0.0f, 1.0f) * 255.0f));
    };

    for (int y = 0; y < out.side; ++y) {
        for (int x = 0; x < out.side; ++x) {
            float d = ShapeDist(c, x + 0.5f - out.center, y + 0.5f - out.center, cosA, sinA);
            float af = Coverage(d);
            float ao = c.outline ? Coverage(d - c.outlineThickness) : 0.0f;
            float a = af + ao * (1.0f - af);
            if (a <= 0.0f) continue;
            float r = fr * af + orr * ao * (1.0f - af);
            float g = fg * af + og * ao * (1.0f - af);
            float b = fb * af + ob * ao * (1.0f - af);
            out.px[static_cast<size_t>(y) * out.side + x] = (to8(a) << 24) | (to8(r) << 16) | (to8(g) << 8) | to8(b);
        }
    }
}

// ---------- Códigos de CS2 ----------

const Rgb kCs2Colors[5] = {{250, 50, 50}, {50, 250, 50}, {250, 250, 50}, {50, 50, 250}, {50, 250, 250}};

namespace {

const char kDictionary[] = "ABCDEFGHJKLMNOPQRSTUVWXYZabcdefhijkmnopqrstuvwxyz23456789";
const int kBase = 57;
const int kBytes = 18;
const int kChars = 25;

int Int8(uint8_t v) { return static_cast<int8_t>(v); }

}  // namespace

bool DecodeCs2Code(const std::string& input, Cs2Crosshair& out) {
    std::string code;
    for (char ch : input) {
        if (ch != ' ' && ch != '\t' && ch != '\r' && ch != '\n') code += ch;
    }
    if (code.rfind("CSGO", 0) != 0) return false;
    std::string body;
    for (size_t i = 4; i < code.size(); ++i) {
        if (code[i] != '-') body += code[i];
    }
    if (body.size() != kChars) return false;

    // Número en base 57 (los caracteres van del menos al más significativo) a 18 bytes big-endian.
    uint8_t bytes[kBytes] = {};
    for (int i = kChars - 1; i >= 0; --i) {
        const char* pos = std::char_traits<char>::find(kDictionary, kBase, body[i]);
        if (!pos) return false;
        int carry = static_cast<int>(pos - kDictionary);
        for (int j = kBytes - 1; j >= 0; --j) {
            int v = bytes[j] * kBase + carry;
            bytes[j] = static_cast<uint8_t>(v & 0xFF);
            carry = v >> 8;
        }
        if (carry != 0) return false;
    }

    int sum = 0;
    for (int i = 1; i < kBytes; ++i) sum += bytes[i];
    if (bytes[0] != (sum & 0xFF)) return false;

    out.gap = Int8(bytes[2]) / 10.0f;
    out.outline = bytes[3] / 2.0f;
    out.red = bytes[4];
    out.green = bytes[5];
    out.blue = bytes[6];
    out.alpha = bytes[7];
    out.splitDistance = bytes[8] & 7;
    out.followRecoil = (bytes[8] & 0x80) != 0;
    out.fixedGap = Int8(bytes[9]) / 10.0f;
    out.color = bytes[10] & 7;
    out.outlineEnabled = (bytes[10] & 8) != 0;
    out.innerSplitAlpha = (bytes[10] >> 4) / 10.0f;
    out.outerSplitAlpha = (bytes[11] & 0xF) / 10.0f;
    out.splitSizeRatio = (bytes[11] >> 4) / 10.0f;
    out.thickness = bytes[12] / 10.0f;
    out.centerDot = (bytes[13] & 0x10) != 0;
    out.deployedWeaponGap = (bytes[13] & 0x20) != 0;
    out.alphaEnabled = (bytes[13] & 0x40) != 0;
    out.tStyle = (bytes[13] & 0x80) != 0;
    out.style = (bytes[13] & 0xF) >> 1;
    out.length = bytes[14] / 10.0f;
    return true;
}

std::string EncodeCs2Code(const Cs2Crosshair& c) {
    auto tenths = [](float v) { return static_cast<int>(std::lround(v * 10.0f)); };
    uint8_t bytes[kBytes] = {};
    bytes[1] = 1;
    bytes[2] = static_cast<uint8_t>(tenths(c.gap) & 0xFF);
    bytes[3] = static_cast<uint8_t>(std::clamp(static_cast<int>(std::lround(c.outline * 2.0f)), 0, 255));
    bytes[4] = static_cast<uint8_t>(std::clamp(c.red, 0, 255));
    bytes[5] = static_cast<uint8_t>(std::clamp(c.green, 0, 255));
    bytes[6] = static_cast<uint8_t>(std::clamp(c.blue, 0, 255));
    bytes[7] = static_cast<uint8_t>(std::clamp(c.alpha, 0, 255));
    bytes[8] = static_cast<uint8_t>((c.splitDistance & 7) | (c.followRecoil ? 0x80 : 0));
    bytes[9] = static_cast<uint8_t>(tenths(c.fixedGap) & 0xFF);
    bytes[10] = static_cast<uint8_t>((c.color & 7) | (c.outlineEnabled ? 8 : 0) |
                                     (std::clamp(tenths(c.innerSplitAlpha), 0, 15) << 4));
    bytes[11] = static_cast<uint8_t>(std::clamp(tenths(c.outerSplitAlpha), 0, 15) |
                                     (std::clamp(tenths(c.splitSizeRatio), 0, 15) << 4));
    bytes[12] = static_cast<uint8_t>(std::clamp(tenths(c.thickness), 0, 255));
    bytes[13] = static_cast<uint8_t>(((c.style & 7) << 1) | (c.centerDot ? 0x10 : 0) |
                                     (c.deployedWeaponGap ? 0x20 : 0) | (c.alphaEnabled ? 0x40 : 0) |
                                     (c.tStyle ? 0x80 : 0));
    bytes[14] = static_cast<uint8_t>(std::clamp(tenths(c.length), 0, 255));
    int sum = 0;
    for (int i = 1; i < kBytes; ++i) sum += bytes[i];
    bytes[0] = static_cast<uint8_t>(sum & 0xFF);

    // 18 bytes big-endian a 25 dígitos en base 57, del menos significativo al más.
    std::string chars;
    for (int i = 0; i < kChars; ++i) {
        int rem = 0;
        for (int j = 0; j < kBytes; ++j) {
            int v = (rem << 8) | bytes[j];
            bytes[j] = static_cast<uint8_t>(v / kBase);
            rem = v % kBase;
        }
        chars += kDictionary[rem];
    }
    std::string out = "CSGO";
    for (int i = 0; i < kChars; i += 5) out += "-" + chars.substr(i, 5);
    return out;
}

// CS2 escala la mira con la altura de la pantalla, tomando 480 píxeles como referencia.
Crosshair FromCs2(const Cs2Crosshair& cs, int screenHeight, const Crosshair& base) {
    float scale = std::max(screenHeight, 1) / 480.0f;
    Crosshair c = base;
    c.shape = Shape::Cross;
    c.rotation = 0;
    c.thickness = std::clamp(static_cast<int>(std::lround(cs.thickness * scale)), 1, 30);
    c.length = std::clamp(static_cast<int>(std::lround(cs.length * scale)), 0, 100);
    c.gap = std::clamp(static_cast<int>(std::lround((cs.gap + 4.0f) * scale)), -30, 100);
    c.tStyle = cs.tStyle;
    c.centerDot = cs.centerDot;
    if (cs.color >= 0 && cs.color < 5) c.color = kCs2Colors[cs.color];
    else c.color = Rgb{static_cast<uint8_t>(cs.red), static_cast<uint8_t>(cs.green), static_cast<uint8_t>(cs.blue)};
    c.alpha = cs.alphaEnabled ? cs.alpha : 255;
    c.outline = cs.outlineEnabled;
    c.outlineThickness = std::clamp(static_cast<int>(std::lround(cs.outline)), 1, 5);
    c.outlineColor = Rgb{0, 0, 0};
    c.cs2Style = cs.style;
    c.cs2FollowRecoil = cs.followRecoil;
    c.cs2DeployedGap = cs.deployedWeaponGap;
    if (c.length == 0) {
        // Solo punto central: en CS2 es una mira sin brazos.
        c.shape = Shape::Dot;
        c.dotSize = c.thickness;
        c.length = base.length;
    }
    return c;
}

Cs2Crosshair ToCs2(const Crosshair& c, int screenHeight) {
    float scale = std::max(screenHeight, 1) / 480.0f;
    auto units = [&](float px) { return std::round(px / scale * 10.0f) / 10.0f; };
    Cs2Crosshair cs;
    if (c.shape == Shape::Dot) {
        cs.length = 0.0f;
        cs.thickness = std::max(0.1f, units(static_cast<float>(c.dotSize)));
        cs.centerDot = true;
        cs.gap = 0.0f;
        cs.tStyle = false;
    } else {
        cs.length = std::min(25.5f, units(static_cast<float>(c.length)));
        cs.thickness = std::max(0.1f, units(static_cast<float>(c.thickness)));
        cs.gap = std::clamp(units(static_cast<float>(c.gap)) - 4.0f, -12.8f, 12.7f);
        cs.centerDot = c.centerDot;
        cs.tStyle = c.tStyle;
    }
    cs.color = 5;
    for (int i = 0; i < 5; ++i) {
        if (c.color == kCs2Colors[i]) cs.color = i;
    }
    cs.red = c.color.r;
    cs.green = c.color.g;
    cs.blue = c.color.b;
    cs.alpha = c.alpha;
    cs.alphaEnabled = c.alpha < 255;
    cs.outlineEnabled = c.outline;
    cs.outline = static_cast<float>(c.outlineThickness);
    cs.style = c.cs2Style;
    cs.followRecoil = c.cs2FollowRecoil;
    cs.deployedWeaponGap = c.cs2DeployedGap;
    return cs;
}
