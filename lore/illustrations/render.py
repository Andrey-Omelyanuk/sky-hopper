#!/usr/bin/env python3
"""Render lore illustrations without neural networks.

Everything here is deterministic Pillow drawing: gradients, polygons, lines
and text. The output is lore-only and never used as a game asset; in-game
visuals stay code-drawn in GDScript.

Usage:
    python3 lore/illustrations/render.py

Requires Pillow and the DejaVu fonts shipped with most Linux systems.
"""

from __future__ import annotations

import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

W, H = 1600, 1260
HERE = Path(__file__).resolve().parent
OUT = HERE / "valley-map.png"

FONTS = {
    "sans": Path("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"),
    "sans-bold": Path("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"),
    "serif": Path("/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"),
    "serif-bold": Path("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"),
}

SKY_TOP = (9, 14, 32)
SKY_BOT = (36, 48, 79)
STAR = (196, 208, 232)
MOON = (226, 233, 244)
MOON_GLOW = (150, 170, 200)
WEST_BASE = (30, 34, 42)
WEST_FACET = (41, 46, 56)
WEST_EDGE = (64, 71, 84)
EAST_BASE = (148, 140, 122)
EAST_FACET = (170, 161, 141)
EAST_EDGE = (202, 192, 168)
SOIL = (48, 52, 40)
SOIL_TOP = (66, 71, 53)
ROAD = (135, 126, 99)
RIVER = (86, 128, 160)
RIVER_HI = (152, 192, 216)
UNDER = (16, 18, 24)
LAYER2 = (25, 23, 35)
LAYER3 = (30, 23, 24)
TUNNEL = (44, 48, 60)
SUPPORT = (92, 68, 47)
WEB = (96, 106, 128)
CRYSTAL = (125, 214, 202)
WORM = (86, 62, 52)
AMBER = (222, 160, 86)
WINDOW = (240, 190, 104)
VILLAGE = (54, 46, 38)
ROOF = (82, 58, 46)
TITLE = (240, 233, 214)
TEXT = (232, 225, 207)
MUTED = (176, 169, 149)
SHADOW = (6, 8, 14)

WEST_RIDGE = [
    (0, 120), (70, 150), (130, 225), (200, 205), (260, 295), (325, 325),
    (380, 385), (420, 455), (450, 545), (468, 640), (474, 760),
]
WEST = WEST_RIDGE + [(474, 790), (0, 790)]

EAST_RIDGE = [
    (1600, 120), (1530, 150), (1470, 225), (1405, 205), (1345, 295),
    (1280, 325), (1225, 385), (1185, 455), (1155, 545), (1138, 640),
    (1132, 760),
]
EAST = EAST_RIDGE + [(1132, 790), (1600, 790)]

FLOOR_TOP = [
    (474, 706), (548, 700), (620, 706), (700, 701), (780, 706),
    (860, 701), (940, 706), (1020, 701), (1090, 706), (1132, 702),
]
FLOOR = FLOOR_TOP + [(1132, 790), (474, 790)]


def mix(a: tuple[int, int, int], b: tuple[int, int, int], t: float):
    t = max(0.0, min(1.0, t))
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def font(kind: str, size: int) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(FONTS[kind]), size)


def vgrad(draw: ImageDraw.ImageDraw, box, top, bottom):
    x0, y0, x1, y1 = box
    height = max(1, y1 - y0)
    for y in range(y0, y1):
        draw.line([(x0, y), (x1 - 1, y)], fill=mix(top, bottom, (y - y0) / height))


def label(draw, xy, text, *, kind="sans", size=18, fill=TEXT, anchor="lm",
          shadow=True):
    f = font(kind, size)
    if shadow:
        draw.text((xy[0] + 1, xy[1] + 2), text, font=f, fill=SHADOW, anchor=anchor)
    draw.text(xy, text, font=f, fill=fill, anchor=anchor)


def dashed(draw, points, fill, width=3, dash=16, gap=10):
    on = True
    left = dash
    for (x0, y0), (x1, y1) in zip(points, points[1:]):
        seg = math.hypot(x1 - x0, y1 - y0)
        pos = 0.0
        while pos < seg:
            step = min(left, seg - pos)
            t0, t1 = pos / seg, (pos + step) / seg
            if on:
                draw.line(
                    [(x0 + (x1 - x0) * t0, y0 + (y1 - y0) * t0),
                     (x0 + (x1 - x0) * t1, y0 + (y1 - y0) * t1)],
                    fill=fill, width=width,
                )
            pos += step
            left -= step
            if left <= 1e-6:
                on = not on
                left = dash if on else gap


def wavy_points(y, amp=7, seed=0, step=20):
    rng = random.Random(seed)
    return [
        (x, y + amp * math.sin(x / 93.0) + rng.uniform(-1.5, 1.5))
        for x in range(20, 1581, step)
    ]


def vertical_text(img, xy, text, *, kind="serif-bold", size=30, fill=MUTED):
    f = font(kind, size)
    box = f.getbbox(text)
    tw, th = box[2] - box[0], box[3] - box[1]
    tmp = Image.new("RGBA", (tw + 8, th + 8), (0, 0, 0, 0))
    td = ImageDraw.Draw(tmp)
    td.text((4 - box[0], 4 - box[1]), text, font=f, fill=fill + (255,))
    tmp = tmp.rotate(90, expand=True)
    img.paste(tmp, xy, tmp)


def draw_moon(draw):
    cx, cy, r = 1190, 152, 62
    bg = mix(SKY_TOP, SKY_BOT, cy / 430)
    for rr in range(150, r, -3):
        t = 1 - (rr - r) / (150 - r)
        draw.ellipse([cx - rr, cy - rr, cx + rr, cy + rr],
                     fill=mix(bg, MOON_GLOW, 0.4 * t * t))
    draw.ellipse([cx - r, cy - r, cx + r, cy + r], fill=MOON)
    for dx, dy, cr in [(-20, -10, 12), (18, 14, 9), (5, 28, 6), (-30, 20, 5)]:
        draw.ellipse([cx + dx - cr, cy + dy - cr, cx + dx + cr, cy + dy + cr],
                     fill=mix(MOON, (180, 190, 205), 0.35))


def starfield(draw):
    rng = random.Random(7)
    for _ in range(150):
        x = rng.uniform(36, W - 36)
        y = rng.uniform(28, 390)
        if math.hypot(x - 1190, y - 152) < 170:
            continue
        rad = rng.choice([0.6, 0.8, 1.0, 1.3])
        color = mix(SKY_BOT, STAR, rng.uniform(0.35, 0.9))
        draw.ellipse([x - rad, y - rad, x + rad, y + rad], fill=color)


def draw_west_wall(draw):
    draw.polygon(WEST, fill=WEST_BASE)
    draw.polygon([(0, 250), (120, 240), (180, 340), (80, 430)],
                 fill=mix(WEST_BASE, WEST_FACET, 0.6))
    draw.polygon([(0, 470), (90, 440), (150, 520), (60, 600)],
                 fill=mix(WEST_BASE, WEST_FACET, 0.4))
    draw.line(WEST_RIDGE, fill=WEST_EDGE, width=3, joint="curve")

    rng = random.Random(21)
    for _ in range(14):
        x = rng.randint(20, 430)
        y = rng.randint(220, 700)
        pts = [(x, y)]
        for _ in range(3):
            x += rng.randint(-26, 26)
            y += rng.randint(14, 40)
            pts.append((x, y))
        draw.line(pts, fill=(16, 18, 24), width=1)

    fx, fy = 168, 596
    for rr in range(74, 8, -4):
        t = 1 - (rr - 8) / 66
        draw.ellipse([fx - rr, fy - rr, fx + rr, fy + rr],
                     fill=mix(WEST_FACET, AMBER, 0.45 * t * t))
    draw.rectangle([156, 604, 182, 622], fill=AMBER)

    draw.pieslice([414, 596, 466, 648], 180, 360, fill=(10, 9, 10))
    draw.rectangle([414, 622, 466, 660], fill=(10, 9, 10))
    draw.arc([414, 596, 466, 648], 180, 360, fill=AMBER, width=2)


def draw_east_wall(draw):
    draw.polygon(EAST, fill=EAST_BASE)
    draw.polygon([(1240, 320), (1400, 280), (1500, 380), (1360, 430), (1260, 390)],
                 fill=mix(EAST_BASE, EAST_FACET, 0.6))
    draw.polygon([(1420, 470), (1560, 440), (1600, 560), (1460, 590)],
                 fill=mix(EAST_BASE, EAST_FACET, 0.45))
    draw.line(EAST_RIDGE, fill=EAST_EDGE, width=3, joint="curve")

    for i in range(9):
        t = i / 8
        x0 = 1134 + (1228 - 1134) * t
        y0 = 758 + (392 - 758) * t
        draw.line([(x0, y0), (x0 + 54, y0)], fill=EAST_EDGE, width=2)
        draw.line([(x0, y0 + 3), (x0 + 54, y0 + 3)],
                  fill=mix(EAST_BASE, (70, 64, 54), 0.5), width=1)

    for bx, by, bw, bh in [(1245, 470, 22, 64), (1272, 492, 18, 44),
                           (1296, 512, 16, 26)]:
        draw.rectangle([bx, by, bx + bw, by + bh],
                       fill=(176, 170, 152), outline=(120, 114, 100))
        for wy in range(by + 8, by + bh - 6, 12):
            draw.rectangle([bx + 5, wy, bx + 8, wy + 5], fill=(150, 205, 200))

    gx, gy = 1092, 628
    for rr in range(46, 6, -3):
        t = 1 - (rr - 6) / 40
        draw.ellipse([gx - rr, gy - rr, gx + rr, gy + rr],
                     fill=mix(EAST_BASE, (96, 150, 110), 0.5 * t * t))
    draw.ellipse([gx - 10, gy - 6, gx + 10, gy + 6], fill=(90, 160, 120))


def draw_floor(draw):
    draw.polygon(FLOOR, fill=SOIL)
    draw.line(FLOOR_TOP, fill=SOIL_TOP, width=3, joint="curve")
    rng = random.Random(13)
    for _ in range(70):
        x = rng.randint(486, 1120)
        y = rng.randint(710, 782)
        draw.line([(x, y), (x + rng.randint(-3, 3), y - rng.randint(2, 6))],
                  fill=mix(SOIL, SOIL_TOP, 0.7), width=1)


def draw_river_and_road(draw):
    river = [
        (352, 600), (392, 646), (438, 684), (486, 712), (540, 734),
        (640, 742), (740, 744), (840, 741), (940, 738), (1030, 730),
        (1080, 706), (1100, 668), (1094, 632),
    ]
    draw.line(river, fill=RIVER, width=15, joint="curve")
    draw.line(river, fill=RIVER_HI, width=5, joint="curve")

    dashed(draw, [(480, 758), (600, 760), (720, 758), (840, 760),
                  (960, 758), (1080, 760), (1124, 758)],
           ROAD, width=3, dash=16, gap=10)

    # bridge over the only ford
    draw.line([(756, 744), (756, 756)], fill=(170, 160, 130), width=2)
    draw.line([(808, 744), (808, 756)], fill=(170, 160, 130), width=2)
    draw.line([(752, 756), (812, 756)], fill=(180, 170, 140), width=3)


def draw_village(draw):
    houses = [
        (688, 716, 34, 22), (728, 713, 30, 20), (766, 714, 38, 24),
        (812, 713, 30, 20), (850, 716, 32, 22),
    ]
    for x, y, w, h in houses:
        draw.rectangle([x, y, x + w, y + h], fill=VILLAGE, outline=(34, 29, 24))
        draw.polygon([(x - 3, y), (x + w // 2, y - 12), (x + w + 3, y)], fill=ROOF)
        draw.rectangle([x + w // 2 - 3, y + h - 8, x + w // 2 + 3, y + h],
                       fill=(28, 23, 19))
        draw.rectangle([x + 5, y + 5, x + 10, y + 10], fill=WINDOW)


def draw_pit(draw):
    draw.ellipse([540, 748, 592, 772], fill=(14, 14, 18),
                 outline=(70, 66, 58), width=2)
    draw.polygon([(548, 764), (584, 764), (600, 906), (530, 906)],
                 fill=(12, 13, 17))
    draw.line([(548, 764), (530, 906)], fill=(62, 58, 50), width=2)
    draw.line([(584, 764), (600, 906)], fill=(62, 58, 50), width=2)
    for yy in range(788, 900, 18):
        t = (yy - 764) / 142
        draw.line([(548 + (530 - 548) * t, yy), (584 + (600 - 584) * t, yy)],
                  fill=(84, 70, 52), width=2)


def draw_market(draw):
    for cx in (946, 976, 1006):
        draw.polygon([(cx - 14, 854), (cx, 836), (cx + 14, 854)],
                     fill=(70, 52, 42), outline=(110, 82, 60))
        draw.ellipse([cx - 2, 849, cx + 2, 853], fill=AMBER)
    draw.line([(930, 856), (1022, 856)], fill=(90, 70, 52), width=2)


def arch(draw, cx, top, w, h, fill=TUNNEL):
    draw.rectangle([cx - w // 2, top + h // 3, cx + w // 2, top + h], fill=fill)
    draw.pieslice([cx - w // 2, top, cx + w // 2, top + 2 * h // 3],
                  180, 360, fill=fill)


def draw_galleries(draw):
    for cx, top, w, h in [(300, 812, 88, 56), (720, 806, 70, 46),
                          (1240, 842, 96, 54)]:
        arch(draw, cx, top, w, h)
        draw.line([(cx - w // 2 - 4, top + h * 0.35),
                   (cx - w // 2 - 4, top + h + 8)], fill=SUPPORT, width=4)
        draw.line([(cx + w // 2 + 4, top + h * 0.35),
                   (cx + w // 2 + 4, top + h + 8)], fill=SUPPORT, width=4)
        draw.line([(cx - w // 2 - 6, top + h * 0.35),
                   (cx + w // 2 + 6, top + h * 0.35)], fill=SUPPORT, width=4)


def draw_weavers(draw):
    for cx, cy in [(380, 972), (820, 982), (1280, 972)]:
        for k in range(8):
            a = k * math.pi / 4
            draw.line([(cx, cy), (cx + 62 * math.cos(a), cy + 40 * math.sin(a))],
                      fill=WEB, width=1)
        for rr in (16, 30, 44):
            draw.ellipse([cx - rr, cy - rr * 0.62, cx + rr, cy + rr * 0.62],
                         outline=WEB)
    rng = random.Random(31)
    for _ in range(16):
        x = rng.randint(250, 1500)
        y = rng.randint(930, 1030)
        s = rng.randint(4, 7)
        draw.polygon([(x, y - s), (x + s, y), (x, y + s), (x - s, y)],
                     fill=CRYSTAL, outline=(60, 110, 105))


def draw_wormways(draw):
    rng = random.Random(41)
    for _ in range(6):
        cx = rng.randint(360, 1480)
        cy = rng.randint(1085, 1155)
        rx = rng.randint(55, 95)
        ry = rng.randint(18, 28)
        draw.ellipse([cx - rx, cy - ry, cx + rx, cy + ry], fill=(36, 28, 26),
                     outline=WORM, width=3)
        draw.ellipse([cx - rx + 10, cy - ry + 7, cx + rx - 10, cy + ry - 7],
                     outline=(58, 42, 36), width=2)


def draw_labels(img, draw):
    vertical_text(img, (32, 830), "ГЛУБИНА", size=30, fill=(120, 116, 104))

    label(draw, (70, 56), "Долина Тихой Луны", kind="serif-bold", size=42,
          fill=TITLE)
    label(draw, (72, 108),
          "карта-разрез · лор-иллюстрация · черновик · без нейросетей",
          size=15, fill=MUTED)

    label(draw, (150, 430), "Карн-Дум", kind="serif-bold", size=26,
          fill=(238, 214, 178))
    label(draw, (150, 462), "кузни · Печь Сердца · западная стена", size=13,
          fill=MUTED)

    label(draw, (1300, 430), "Селенар", kind="serif-bold", size=26,
          fill=(226, 238, 212))
    label(draw, (1300, 462), "террасы · Сад Слезы · восточная стена", size=13,
          fill=MUTED)

    label(draw, (1190, 250), "Тихая Луна", size=16, fill=(196, 208, 230),
          anchor="mm")

    label(draw, (790, 684), "Ольховый Брод", kind="serif-bold", size=20,
          fill=TITLE, anchor="mm")
    label(draw, (620, 716), "Слеза", size=15, fill=RIVER_HI, anchor="mm")
    label(draw, (930, 778), "дорога бегунов", size=13, fill=MUTED)
    label(draw, (1040, 612), "Сад Слезы", size=14, fill=(160, 205, 170),
          anchor="rm")

    label(draw, (520, 798), "яма", kind="sans-bold", size=16,
          fill=(214, 206, 188), anchor="rm")
    label(draw, (520, 820), "вход в Глубину", size=13, fill=MUTED, anchor="rm")

    label(draw, (1032, 842), "Низкий рынок", size=15, fill=(224, 204, 176))

    label(draw, (86, 846), "Штольни", kind="serif-bold", size=21,
          fill=(200, 196, 180))
    label(draw, (86, 870), "брошенные крепи", size=13, fill=(140, 138, 126))
    label(draw, (86, 948), "Ткацкие залы", kind="serif-bold", size=21,
          fill=(200, 196, 180))
    label(draw, (86, 972), "лунная нить", size=13, fill=(140, 138, 126))
    label(draw, (86, 1090), "Червоточина", kind="serif-bold", size=21,
          fill=(200, 196, 180))
    label(draw, (86, 1114), "ходы червей", size=13, fill=(140, 138, 126))

    draw.ellipse([1494, 52, 1538, 96], outline=(90, 96, 112), width=2)
    draw.line([(1516, 90), (1516, 58)], fill=(200, 206, 220), width=2)
    draw.polygon([(1511, 64), (1516, 54), (1521, 64)], fill=(200, 206, 220))
    label(draw, (1516, 110), "С", size=14, fill=MUTED, anchor="mm")


def draw_legend(draw):
    draw.rectangle([0, 1200, W, 1260], fill=(11, 13, 18))
    draw.line([(0, 1200), (W - 1, 1200)], fill=(62, 57, 48), width=2)

    draw.rectangle([64, 1220, 80, 1232], fill=VILLAGE, outline=MUTED)
    draw.polygon([(61, 1220), (72, 1210), (83, 1220)], fill=ROOF)
    label(draw, (92, 1230), "город", size=14, fill=MUTED, shadow=False)

    draw.line([(240, 1230), (300, 1230)], fill=RIVER, width=4)
    label(draw, (310, 1230), "Слеза", size=14, fill=MUTED, shadow=False)

    draw.ellipse([440, 1222, 470, 1238], fill=(12, 13, 17), outline=MUTED)
    label(draw, (480, 1230), "яма", size=14, fill=MUTED, shadow=False)

    draw.rectangle([630, 1216, 660, 1222], fill=UNDER, outline=MUTED)
    draw.rectangle([630, 1224, 660, 1230], fill=LAYER2, outline=MUTED)
    draw.rectangle([630, 1232, 660, 1238], fill=LAYER3, outline=MUTED)
    label(draw, (670, 1230), "слои Глубины", size=14, fill=MUTED, shadow=False)

    label(draw, (1580, 1230), "только для лора · без нейросетей · черновик",
          size=13, fill=(150, 146, 132), anchor="rm", shadow=False)


def draw_frame(draw):
    draw.rectangle([18, 18, W - 19, 1194], outline=(74, 68, 56), width=2)
    draw.rectangle([24, 24, W - 25, 1188], outline=(44, 41, 34), width=1)


def render_valley_map() -> Image.Image:
    img = Image.new("RGB", (W, H), (8, 10, 16))
    draw = ImageDraw.Draw(img)

    vgrad(draw, (0, 0, W, 430), SKY_TOP, SKY_BOT)
    starfield(draw)
    draw_moon(draw)

    # hazy valley air below the sky; walls are drawn over it
    vgrad(draw, (0, 430, W, 790), (42, 52, 76), (58, 60, 48))

    draw.rectangle([0, 790, W, 1200], fill=UNDER)
    strata2 = wavy_points(906, amp=7, seed=3)
    draw.polygon(strata2 + [(1580, 1048), (20, 1048)], fill=LAYER2)
    strata3 = wavy_points(1048, amp=8, seed=5)
    draw.polygon(strata3 + [(1580, 1200), (20, 1200)], fill=LAYER3)
    draw.line(strata2, fill=(50, 46, 62), width=2, joint="curve")
    draw.line(strata3, fill=(62, 48, 44), width=2, joint="curve")

    draw_west_wall(draw)
    draw_east_wall(draw)
    draw_floor(draw)

    draw_river_and_road(draw)
    draw_village(draw)
    draw_pit(draw)
    draw_market(draw)

    draw_galleries(draw)
    draw_weavers(draw)
    draw_wormways(draw)

    draw_labels(img, draw)
    draw_frame(draw)
    draw_legend(draw)
    return img


def main() -> None:
    img = render_valley_map()
    img.save(OUT)
    print(f"wrote {OUT.relative_to(HERE.parent.parent)} ({img.width}x{img.height})")


if __name__ == "__main__":
    main()
