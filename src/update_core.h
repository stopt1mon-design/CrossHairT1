// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Partes del actualizador que no dependen de Windows (se prueban en tests/crosshair_test.cpp).
#pragma once

#include <array>
#include <cstdint>
#include <string>

// Única fuente de las versiones: la API de GitHub y sus descargas de este repositorio.
constexpr char kUpdateApiUrl[] = "https://api.github.com/repos/stopt1mon-design/CrossHairT1/releases/latest";
constexpr char kUpdateDownloadPrefix[] = "https://github.com/stopt1mon-design/CrossHairT1/releases/download/";

// "v1.2.3" o "1.2.3" -> {1, 2, 3}. false si no tiene esa forma.
bool ParseVersion(const std::string& text, std::array<int, 3>* out);
// true si "candidate" es una versión válida y mayor que "current".
bool IsNewerVersion(const std::string& candidate, const std::string& current);

// Valor de texto de "key" en el JSON de una versión de GitHub (primera aparición), sin escapes.
std::string JsonStringValue(const std::string& json, const std::string& key);
// URL de descarga del archivo "name" de la versión, solo si está en kUpdateDownloadPrefix. Vacía si no.
std::string ReleaseAssetUrl(const std::string& json, const std::string& name);

// Huella de "name" en un SHA256SUMS.txt ("<64 hex>  <nombre>" por línea), en minúsculas. Vacía si no está.
std::string ChecksumFor(const std::string& sums, const std::string& name);

// SHA-256 en hexadecimal (minúsculas).
std::string Sha256Hex(const void* data, size_t size);
