"""Общий стиль карточек бестиария: бумага, рамка, заголовок, сцена, зерно.

Опирается на детерминированные примитивы из rats.py.
"""

from __future__ import annotations

import math
import random

from PIL import Image, ImageDraw, ImageFont

from rats import (
    W, H, S, CW, CH,
    SERIF_BOLD, SANS_BOLD, SANS,
    mix, rgba, sc_pts,
    new_layer, new_mask, comp, fill_gradient,
    paste_glow, draw_tag,
)


def paper_base(seed=5):
    base = Image.new("RGBA", (CW, CH), (239, 231, 212, 255))
    fill_gradient(base, 0, 0, W, H, [
        (0.0, (241, 234, 219)),
        (0.5, (234, 225, 207)),
        (1.0, (224, 213, 193)),
    ])
    rnd = random.Random(seed)
    for _ in range(10):
        cx = rnd.uniform(40, 720)
        cy = rnd.uniform(40, 520)
        diam = rnd.uniform(120, 300)
        col = rnd.choice([(215, 202, 178), (248, 242, 229)])
        base = paste_glow(base, cx, cy, diam, col,
                          peak=rnd.uniform(18, 34), power=1.6)

    d = ImageDraw.Draw(base)
    for _ in range(1500):
        x = rnd.uniform(0, W)
        y = rnd.uniform(0, H)
        col = mix((232, 223, 205),
                  rnd.choice([(157, 138, 111), (255, 250, 238)]),
                  rnd.uniform(0.06, 0.20))
        r = rnd.uniform(0.35, 1.1)
        d.ellipse([(x - r) * S, (y - r) * S, (x + r) * S, (y + r) * S],
                  fill=rgba(col, 255))
    for _ in range(160):
        x = rnd.uniform(10, W - 10)
        y = rnd.uniform(10, H - 10)
        ln = rnd.uniform(2.0, 6.0)
        ang = rnd.uniform(0, math.pi)
        col = mix((232, 223, 205), (148, 129, 102), rnd.uniform(0.06, 0.16))
        d.line([(x * S, y * S),
                ((x + math.cos(ang) * ln) * S, (y + math.sin(ang) * ln) * S)],
               fill=rgba(col, 255), width=max(1, int(0.6 * S)))

    d.rounded_rectangle(
        [14 * S, 14 * S, (W - 14) * S, (H - 14) * S],
        radius=9 * S, outline=(142, 122, 94, 255), width=max(1, int(1.2 * S)),
    )
    d.rounded_rectangle(
        [20 * S, 20 * S, (W - 20) * S, (H - 20) * S],
        radius=6 * S, outline=(184, 167, 139, 255), width=max(1, int(1.0 * S)),
    )
    return base


def fit_font(draw, text, path, max_size, max_width):
    size = max_size
    while size > 18:
        font = ImageFont.truetype(path, int(size * S))
        bbox = draw.textbbox((0, 0), text, font=font)
        if (bbox[2] - bbox[0]) / S <= max_width:
            return font, size
        size -= 1
    return ImageFont.truetype(path, int(size * S)), size


def draw_header(base, title, subtitle):
    d = ImageDraw.Draw(base)
    font, size = fit_font(d, title, SERIF_BOLD, 38, 660)
    y = 20 + (38 - size) * 0.55
    d.text((38 * S, y * S), title, font=font, fill=(41, 36, 29, 255))
    sub_font = ImageFont.truetype(SANS_BOLD, int(10.5 * S))
    d.text((41 * S, 65 * S), subtitle, font=sub_font, fill=(109, 93, 71, 255))
    d.line([(38 * S, 84 * S), ((W - 38) * S, 84 * S)],
           fill=(156, 136, 107, 255), width=max(1, int(1.0 * S)))
    d.ellipse([(W - 47) * S, 59 * S, (W - 41) * S, 65 * S],
              fill=(154, 116, 82, 255))
    d.ellipse([(W - 56) * S, 60.4 * S, (W - 52.8) * S, 63.6 * S],
              fill=(154, 116, 82, 255))
    return base


def add_scene(base, scene):
    shadow = new_layer()
    ds = ImageDraw.Draw(shadow)
    ds.rounded_rectangle(
        [28 * S, 92 * S, 738 * S, 496 * S],
        radius=17 * S, fill=(61, 48, 33, 74),
    )
    base = comp(base, shadow)

    mask = new_mask()
    ImageDraw.Draw(mask).rounded_rectangle(
        [26 * S, 88 * S, (W - 26) * S, (H - 68) * S],
        radius=16 * S, fill=255,
    )
    scene_masked = new_layer()
    scene_masked.paste(scene, (0, 0), mask)
    base = comp(base, scene_masked)

    d = ImageDraw.Draw(base)
    d.rounded_rectangle(
        [26 * S, 88 * S, (W - 26) * S, (H - 68) * S],
        radius=16 * S, outline=(58, 50, 39, 255), width=max(1, int(1.6 * S)),
    )
    return base


def add_tag(base, x, y, text, size=11.5):
    font = ImageFont.truetype(SANS_BOLD, int(size * S))
    base, _, _ = draw_tag(base, x, y, text, font)
    return base


def finish(base, out, grain_seed=20241207):
    final = base.convert("RGB").resize((W, H), Image.LANCZOS)
    rnd = random.Random(grain_seed)
    noise_bytes = bytes(rnd.randrange(256) for _ in range(W * H))
    noise = Image.frombytes("L", (W, H), noise_bytes)
    noise_rgb = Image.merge("RGB", (noise, noise, noise))
    final = Image.blend(final, noise_rgb, 0.028)
    final.save(out, "PNG", optimize=True)
    print(f"wrote {out}")
