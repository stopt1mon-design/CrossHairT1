"""Genera los logos del paquete MSIX (Microsoft Store) con el mismo diseño que res/icon.ico.

Uso: python tools/msix/assets.py packaging/msix/Assets
Nombres y medidas según learn.microsoft.com/windows/apps/design/style/iconography/app-icon-construction:
cada logo en escala 100 y 200, y el de 44x44 también en los tamaños fijos de la barra de tareas
(targetsize), con y sin placa (altform-unplated). makepri los empaqueta en resources.pri.
"""
import os
import sys

from PIL import Image, ImageDraw, ImageFont

BG = (10, 10, 12, 255)
RED = (229, 72, 77, 255)
SS = 4  # sobremuestreo para bordes suaves
FONT_B = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"


def reticle(d, cx, cy, size):
    """Cruz con hueco y punto central, con las mismas proporciones que el icono de res/icon.ico."""
    t = max(2 * SS, round(size / 14))
    gap = max(SS, size // 9)
    length = size // 2 - gap - max(2 * SS, size // 8)
    h = t / 2
    for sx, sy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        a, b = gap, gap + length
        if sx:
            x0, x1 = sorted((cx + sx * a, cx + sx * b))
            d.rectangle([x0, cy - h, x1, cy + h], fill=RED)
        else:
            y0, y1 = sorted((cy + sy * a, cy + sy * b))
            d.rectangle([cx - h, y0, cx + h, y1], fill=RED)
    d.rectangle([cx - h, cy - h, cx + h, cy + h], fill=RED)


def square(px, plated=True, inner=1.0):
    """Logo cuadrado de px píxeles. inner < 1 deja margen alrededor (como piden los mosaicos)."""
    s = px * SS
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    side = s * inner
    off = (s - side) / 2
    if plated:
        d.rounded_rectangle([off, off, off + side - 1, off + side - 1], radius=side * 0.22, fill=BG)
    reticle(d, s / 2, s / 2, side)
    return img.resize((px, px), Image.LANCZOS)


def wide(w, h):
    s = SS
    img = Image.new("RGBA", (w * s, h * s), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([0, 0, w * s - 1, h * s - 1], radius=h * s * 0.12, fill=BG)
    icon = h * s * 0.6
    reticle(d, h * s * 0.45, h * s / 2, icon)
    font = ImageFont.truetype(FONT_B, int(h * s * 0.15))
    d.text((h * s * 0.82, h * s / 2), "Crosshair T1", font=font, fill=(240, 240, 242, 255), anchor="lm")
    return img.resize((w, h), Image.LANCZOS)


def main(out):
    os.makedirs(out, exist_ok=True)

    def save(img, name):
        img.save(os.path.join(out, name))

    for scale in (100, 200):
        k = scale / 100
        save(square(round(44 * k)), f"Square44x44Logo.scale-{scale}.png")
        save(square(round(150 * k), inner=0.66), f"Square150x150Logo.scale-{scale}.png")
        save(square(round(50 * k)), f"StoreLogo.scale-{scale}.png")
        save(wide(round(310 * k), round(150 * k)), f"Wide310x150Logo.scale-{scale}.png")
    for size in (16, 24, 32, 48, 256):
        save(square(size), f"Square44x44Logo.targetsize-{size}.png")
        save(square(size, plated=False), f"Square44x44Logo.targetsize-{size}_altform-unplated.png")


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "packaging/msix/Assets")
