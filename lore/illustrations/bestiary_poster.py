#!/usr/bin/env python3
"""Общий постер бестиария из четырёх новых карточек.

Детерминированная сборка на Pillow. Требует рядом готовые:
rats.png, cave-worms.png, spiders.png, snakes.png.
Пересборка: python3 lore/illustrations/bestiary_poster.py
"""

from __future__ import annotations

import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter, ImageFont

HERE = Path(__file__).resolve().parent
OUT = HERE / "bestiary.png"

W, H = 1280, 1040
SERIF_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SANS_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"


def mix(c1, c2, t):
    return tuple(round(c1[i] + (c2[i] - c1[i]) * t) for i in range(3))


def make_paper(rnd):
    paper = Image.new("RGBA", (W, H), (239, 231, 212, 255))
    d = ImageDraw.Draw(paper)
    for yy in range(H):
        t = yy / (H - 1)
        if t < 0.5:
            col = mix((241, 234, 219), (234, 225, 207), t / 0.5)
        else:
            col = mix((234, 225, 207), (224, 213, 193), (t - 0.5) / 0.5)
        d.line([(0, yy), (W, yy)], fill=col + (255,))
    # soft paper blotches
    blot = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    bd = ImageDraw.Draw(blot)
    for _ in range(16):
        cx = rnd.uniform(30, W - 30)
        cy = rnd.uniform(30, H - 30)
        rx = rnd.uniform(80, 220)
        ry = rnd.uniform(50, 140)
        col = rnd.choice([(215, 202, 178, 30), (248, 242, 229, 32)])
        bd.ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=col)
    blot = blot.filter(ImageFilter.GaussianBlur(40))
    paper = Image.alpha_composite(paper, blot)
    d = ImageDraw.Draw(paper)
    # fibres and specks
    for _ in range(2400):
        x = rnd.uniform(0, W)
        y = rnd.uniform(0, H)
        col = mix((232, 223, 205),
                  rnd.choice([(157, 138, 111), (255, 250, 238)]),
                  rnd.uniform(0.06, 0.18))
        r = rnd.uniform(0.35, 1.1)
        d.ellipse([x - r, y - r, x + r, y + r], fill=col + (255,))
    for _ in range(240):
        x = rnd.uniform(8, W - 8)
        y = rnd.uniform(8, H - 8)
        ln = rnd.uniform(2.0, 7.0)
        ang = rnd.uniform(0, math.pi)
        col = mix((232, 223, 205), (148, 129, 102), rnd.uniform(0.06, 0.15))
        d.line([(x, y), (x + math.cos(ang) * ln, y + math.sin(ang) * ln)],
               fill=col + (255,), width=1)
    # frame
    d.rounded_rectangle([20, 20, W - 20, H - 20], radius=14,
                        outline=(142, 122, 94, 255), width=2)
    d.rounded_rectangle([28, 28, W - 28, H - 28], radius=10,
                        outline=(184, 167, 139, 255), width=1)
    return paper


def rounded_card(path, size):
    img = Image.open(path).convert("RGBA").resize(size, Image.LANCZOS)
    mask = Image.new("L", size, 0)
    md = ImageDraw.Draw(mask)
    md.rounded_rectangle([0, 0, size[0] - 1, size[1] - 1], radius=14, fill=255)
    img.putalpha(mask)
    return img


def main():
    rnd = random.Random(20241211)
    paper = make_paper(rnd)
    d = ImageDraw.Draw(paper)

    title_font = ImageFont.truetype(SERIF_BOLD, 56)
    sub_font = ImageFont.truetype(SANS_BOLD, 15)
    d.text((78, 38), "БЕСТИАРИЙ", font=title_font, fill=(41, 36, 29, 255))
    d.text((82, 106), "ДОЛИНА ТИХОЙ ЛУНЫ", font=sub_font, fill=(109, 93, 71, 255))
    d.line([(80, 150), (W - 80, 150)], fill=(156, 136, 107, 255), width=2)
    for cx, cy, r in [(W - 92, 96, 5.5), (W - 108, 96, 3.0)]:
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=(154, 116, 82, 255))

    cards = [
        HERE / "cave-worms.png",
        HERE / "rats.png",
        HERE / "spiders.png",
        HERE / "snakes.png",
    ]
    missing = [p.name for p in cards if not p.exists()]
    if missing:
        raise SystemExit("missing cards: " + ", ".join(missing))

    card_w, card_h = 548, 404
    positions = [
        (80, 176),
        (652, 176),
        (80, 604),
        (652, 604),
    ]

    # card shadows first
    shadow = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    for x, y in positions:
        sd.rounded_rectangle([x + 4, y + 6, x + card_w + 4, y + card_h + 6],
                             radius=15, fill=(61, 48, 33, 86))
    shadow = shadow.filter(ImageFilter.GaussianBlur(5))
    paper = Image.alpha_composite(paper, shadow)

    for path, (x, y) in zip(cards, positions):
        img = rounded_card(path, (card_w, card_h))
        paper.alpha_composite(img, (x, y))
    d = ImageDraw.Draw(paper)
    for x, y in positions:
        d.rounded_rectangle([x, y, x + card_w - 1, y + card_h - 1],
                            radius=14, outline=(58, 50, 39, 255), width=2)

    # deterministic paper grain
    final = paper.convert("RGB")
    noise_bytes = bytes(rnd.randrange(256) for _ in range(W * H))
    noise = Image.frombytes("L", (W, H), noise_bytes)
    noise_rgb = Image.merge("RGB", (noise, noise, noise))
    final = Image.blend(final, noise_rgb, 0.022)
    final.save(OUT, "PNG", optimize=True)
    print(f"wrote {OUT}")


if __name__ == "__main__":
    main()
