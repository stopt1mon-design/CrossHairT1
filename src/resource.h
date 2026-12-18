// SPDX-License-Identifier: MIT
// Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
// Identificadores de recursos compartidos entre res/app.rc y el código.
#pragma once

#define IDR_TERMS_ES 201
#define IDR_TERMS_EN 202
#define IDR_PRIVACY_ES 203
#define IDR_PRIVACY_EN 204

// Versión de la app: la usan los datos del .exe (res/app.rc), el actualizador y el flujo release, que
// comprueba que la etiqueta (v1.0.0) coincide con CT1_VERSION_STR.
#define CT1_VERSION_NUM 1, 0, 0, 0
#define CT1_VERSION_STR "1.0.0"
