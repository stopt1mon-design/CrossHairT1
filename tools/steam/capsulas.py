# SPDX-License-Identifier: MIT
# Copyright (c) 2026 stopt1mon-design. Crosshair T1: https://github.com/stopt1mon-design/CrossHairT1
"""Genera las imágenes de la tienda y la biblioteca de Steam de Crosshair T1 (arte propio, sin contenido ajeno).

Uso: python tools/steam/capsulas.py carpeta_de_salida
Medidas según partner.steamgames.com/doc/store/assets (comprobadas el 7 de octubre de 2026).
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFilter, ImageFont

RED = (255, 32, 42)
FONT_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"


def reticle(size, cx, cy, r):
    """Mira roja con brillo, como la de la app (aros, cruz con hueco y punto central)."""
    w, h = size
    line = Image.new("L", size, 0)
    d = ImageDraw.Draw(line)
    t = max(2, int(r * 0.035))
    d.ellipse([cx - r, cy - r * 0.78, cx + r, cy + r * 0.78], outline=255, width=t)
    r2 = r * 0.72
    d.ellipse([cx - r2, cy - r2 * 0.78, cx + r2, cy + r2 * 0.78], outline=255, width=max(1, t // 2))
    gap, arm = r * 0.12, r * 0.30
    for sx, sy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        d.line([cx + sx * gap, cy + sy * gap, cx + sx * (gap + arm), cy + sy * (gap + arm)], fill=255, width=t)
        d.line([cx + sx * r * 0.85, cy + sy * r * 0.66, cx + sx * r * 1.6, cy + sy * r * 1.25], fill=255, width=t)
    dot = t * 0.9
    d.ellipse([cx - dot, cy - dot, cx + dot, cy + dot], fill=255)
    glow = line.filter(ImageFilter.GaussianBlur(r * 0.06))
    glow2 = line.filter(ImageFilter.GaussianBlur(r * 0.25))
    img = Image.new("RGB", size, (6, 6, 8))
    for mask, k in ((glow2, 0.5), (glow, 0.9), (line, 1.0)):
        layer = Image.new("RGB", size, RED)
        img = Image.composite(layer, img, mask.point(lambda v, k=k: int(v * k)))
    return img


def vignette(img):
    w, h = img.size
    m = Image.new("L", (w, h), 0)
    ImageDraw.Draw(m).ellipse([-w * 0.25, -h * 0.35, w * 1.25, h * 1.35], fill=255)
    m = m.filter(ImageFilter.GaussianBlur(min(w, h) * 0.2))
    return Image.composite(img, Image.new("RGB", (w, h), (0, 0, 0)), m)


def logo(img, cx, cy, width):
    """Texto "CROSSHAIR T1" centrado; es el único texto permitido en las cápsulas."""
    d = ImageDraw.Draw(img)
    word, t1 = "CROSSHAIR ", "T1"
    probe = ImageFont.truetype(FONT_B, 100)
    size = int(100 * width / d.textlength(word + t1, font=probe))
    f = ImageFont.truetype(FONT_B, size)
    tw = d.textlength(word + t1, font=f)
    x, y = cx - tw / 2, cy - size / 2
    shadow = Image.new("L", img.size, 0)
    ImageDraw.Draw(shadow).text((x, y), word + t1, font=f, fill=255)
    img.paste((0, 0, 0), mask=shadow.filter(ImageFilter.GaussianBlur(size * 0.18)))
    d.text((x, y), word, font=f, fill=(240, 240, 244))
    d.text((x + d.textlength(word, font=f), y), t1, font=f, fill=RED)


def capsule(size, logo_at, logo_w, rc, r):
    img = vignette(reticle(size, rc[0], rc[1], r))
    if logo_at:
        logo(img, logo_at[0], logo_at[1], logo_w)
    return img


def main():
    out = sys.argv[1]
    os.makedirs(out, exist_ok=True)
    jobs = {
        # Tienda
        "header_capsule_920x430.png": ((920, 430), (460, 340), 700, (460, 160), 105),
        "small_capsule_462x174.png": ((462, 174), (231, 87), 420, (231, 87), 60),
        "main_capsule_1232x706.png": ((1232, 706), (616, 580), 900, (616, 270), 180),
        "vertical_capsule_748x896.png": ((748, 896), (374, 760), 640, (374, 370), 170),
        "page_background_1438x810.png": ((1438, 810), None, 0, (1100, 405), 260),
        # Biblioteca
        "library_capsule_600x900.png": ((600, 900), (300, 770), 520, (300, 370), 140),
        "library_header_920x430.png": ((920, 430), (460, 340), 700, (460, 160), 105),
        "library_hero_3840x1240.png": ((3840, 1240), None, 0, (1920, 620), 420),
    }
    for name, (size, at, w, rc, r) in jobs.items():
        capsule(size, at, w, rc, r).save(os.path.join(out, name))
    # Logo de la biblioteca: solo el texto, fondo transparente.
    lg = Image.new("RGBA", (1280, 360), (0, 0, 0, 0))
    d = ImageDraw.Draw(lg)
    word = "CROSSHAIR "
    f = ImageFont.truetype(FONT_B, int(190 * 1180 / d.textlength(word + "T1", font=ImageFont.truetype(FONT_B, 190))))
    tw = d.textlength(word + "T1", font=f)
    x = (1280 - tw) / 2
    d.text((x, 180 - f.size / 2), word, font=f, fill=(240, 240, 244, 255))
    d.text((x + d.textlength(word, font=f), 180 - f.size / 2), "T1", font=f, fill=RED + (255,))
    lg.save(os.path.join(out, "library_logo_1280x360.png"))
    # Icono de la comunidad.
    capsule((184, 184), None, 0, (92, 92), 46).save(os.path.join(out, "community_icon_184x184.jpg"), quality=95)


if __name__ == "__main__":
    main()
