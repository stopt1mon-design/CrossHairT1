// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
#include "update_core.h"

#include <cctype>
#include <cstring>

bool ParseVersion(const std::string& text, std::array<int, 3>* out) {
    size_t i = 0;
    if (i < text.size() && (text[i] == 'v' || text[i] == 'V')) ++i;
    std::array<int, 3> v{};
    for (int part = 0; part < 3; ++part) {
        if (i >= text.size() || !std::isdigit(static_cast<unsigned char>(text[i]))) return false;
        long n = 0;
        while (i < text.size() && std::isdigit(static_cast<unsigned char>(text[i]))) {
            n = n * 10 + (text[i] - '0');
            if (n > 100000) return false;
            ++i;
        }
        v[part] = static_cast<int>(n);
        if (part < 2) {
            if (i >= text.size() || text[i] != '.') return false;
            ++i;
        }
    }
    if (i != text.size()) return false;  // nada de sufijos como -beta
    *out = v;
    return true;
}

bool IsNewerVersion(const std::string& candidate, const std::string& current) {
    std::array<int, 3> a, b;
    if (!ParseVersion(candidate, &a) || !ParseVersion(current, &b)) return false;
    return a > b;
}

namespace {

// Lee una cadena JSON que empieza en json[pos] == '"'. Devuelve la posición tras la comilla final.
size_t ReadJsonString(const std::string& json, size_t pos, std::string* out) {
    out->clear();
    for (size_t i = pos + 1; i < json.size(); ++i) {
        char c = json[i];
        if (c == '"') return i + 1;
        if (c == '\\' && i + 1 < json.size()) {
            char e = json[++i];
            switch (e) {
                case 'n': *out += '\n'; break;
                case 't': *out += '\t'; break;
                case 'r': *out += '\r'; break;
                case 'u': i += 4; *out += '?'; break;  // no hace falta para URL ni versiones
                default: *out += e; break;
            }
            continue;
        }
        *out += c;
    }
    return std::string::npos;
}

// Busca la siguiente aparición de "key": "valor" desde "from". Devuelve la posición tras el valor.
size_t NextValue(const std::string& json, const std::string& key, size_t from, std::string* value) {
    std::string quoted = "\"" + key + "\"";
    for (size_t p = json.find(quoted, from); p != std::string::npos; p = json.find(quoted, p + 1)) {
        size_t i = p + quoted.size();
        while (i < json.size() && std::isspace(static_cast<unsigned char>(json[i]))) ++i;
        if (i >= json.size() || json[i] != ':') continue;
        ++i;
        while (i < json.size() && std::isspace(static_cast<unsigned char>(json[i]))) ++i;
        if (i >= json.size() || json[i] != '"') continue;
        return ReadJsonString(json, i, value);
    }
    return std::string::npos;
}

}  // namespace

std::string JsonStringValue(const std::string& json, const std::string& key) {
    std::string value;
    return NextValue(json, key, 0, &value) == std::string::npos ? std::string() : value;
}

std::string ReleaseAssetUrl(const std::string& json, const std::string& name) {
    std::string url;
    size_t pos = 0;
    while ((pos = NextValue(json, "browser_download_url", pos, &url)) != std::string::npos) {
        if (url.rfind(kUpdateDownloadPrefix, 0) != 0) continue;
        size_t slash = url.rfind('/');
        if (slash != std::string::npos && url.compare(slash + 1, std::string::npos, name) == 0) return url;
    }
    return std::string();
}

std::string ChecksumFor(const std::string& sums, const std::string& name) {
    size_t start = 0;
    while (start < sums.size()) {
        size_t nl = sums.find('\n', start);
        std::string line = sums.substr(start, nl == std::string::npos ? std::string::npos : nl - start);
        start = nl == std::string::npos ? sums.size() : nl + 1;
        if (!line.empty() && line.back() == '\r') line.pop_back();
        if (line.size() < 66) continue;
        std::string hash = line.substr(0, 64);
        bool hex = true;
        for (char& c : hash) {
            c = static_cast<char>(std::tolower(static_cast<unsigned char>(c)));
            if (!std::isxdigit(static_cast<unsigned char>(c))) hex = false;
        }
        size_t n = 64;
        while (n < line.size() && (line[n] == ' ' || line[n] == '*')) ++n;
        if (hex && n > 64 && line.compare(n, std::string::npos, name) == 0) return hash;
    }
    return std::string();
}

namespace {

const uint32_t kK[64] = {
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2};

inline uint32_t Rotr(uint32_t x, int n) { return (x >> n) | (x << (32 - n)); }

void Block(uint32_t h[8], const unsigned char* p) {
    uint32_t w[64];
    for (int i = 0; i < 16; ++i)
        w[i] = (uint32_t(p[4 * i]) << 24) | (uint32_t(p[4 * i + 1]) << 16) | (uint32_t(p[4 * i + 2]) << 8) |
               uint32_t(p[4 * i + 3]);
    for (int i = 16; i < 64; ++i) {
        uint32_t s0 = Rotr(w[i - 15], 7) ^ Rotr(w[i - 15], 18) ^ (w[i - 15] >> 3);
        uint32_t s1 = Rotr(w[i - 2], 17) ^ Rotr(w[i - 2], 19) ^ (w[i - 2] >> 10);
        w[i] = w[i - 16] + s0 + w[i - 7] + s1;
    }
    uint32_t a = h[0], b = h[1], c = h[2], d = h[3], e = h[4], f = h[5], g = h[6], hh = h[7];
    for (int i = 0; i < 64; ++i) {
        uint32_t t1 = hh + (Rotr(e, 6) ^ Rotr(e, 11) ^ Rotr(e, 25)) + ((e & f) ^ (~e & g)) + kK[i] + w[i];
        uint32_t t2 = (Rotr(a, 2) ^ Rotr(a, 13) ^ Rotr(a, 22)) + ((a & b) ^ (a & c) ^ (b & c));
        hh = g; g = f; f = e; e = d + t1; d = c; c = b; b = a; a = t1 + t2;
    }
    h[0] += a; h[1] += b; h[2] += c; h[3] += d; h[4] += e; h[5] += f; h[6] += g; h[7] += hh;
}

}  // namespace

std::string Sha256Hex(const void* data, size_t size) {
    uint32_t h[8] = {0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19};
    const unsigned char* p = static_cast<const unsigned char*>(data);
    size_t full = size / 64;
    for (size_t i = 0; i < full; ++i) Block(h, p + 64 * i);
    unsigned char tail[128] = {};
    size_t rest = size - full * 64;
    if (rest) std::memcpy(tail, p + full * 64, rest);
    tail[rest] = 0x80;
    size_t blocks = rest + 9 > 64 ? 2 : 1;
    uint64_t bits = static_cast<uint64_t>(size) * 8;
    for (int i = 0; i < 8; ++i) tail[blocks * 64 - 1 - i] = static_cast<unsigned char>(bits >> (8 * i));
    for (size_t i = 0; i < blocks; ++i) Block(h, tail + 64 * i);
    static const char kHex[] = "0123456789abcdef";
    std::string out;
    for (uint32_t v : h)
        for (int s = 28; s >= 0; s -= 4) out += kHex[(v >> s) & 0xF];
    return out;
}
