#!/usr/bin/env python3
"""Render four schematic bestiary illustrations without neural networks.

The cards are deterministic Pillow drawings based on the descriptions in
``lore/bestiary/*.md``. They are lore-only and never become game assets:
in-game visuals stay code-drawn.

Usage:
    python3 lore/illustrations/bestiary.py

Requires Pillow and the DejaVu fonts shipped with most Linux systems.
"""

from __future__ import annotations

import math
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
OUT_WORMS = HERE / "cave-worms-old.png"
OUT_SPIDERS = HERE / "spiders-old.png"
OUT_RATS = HERE / "rats-old.png"
OUT_SNAKES = HERE / "snakes-old.png"

W, H = 760, 560
PANEL = (40, 116, 720, 462)

BG_TOP = (11, 13, 19)
BG_BOT = (17, 19, 27)
FRAME = (70, 64, 52)
INNER_FRAME = (42, 39, 32)
TITLE = (238, 231, 212)
MUTED = (170, 164, 148)
INK = (7, 9, 14)

FONTS = {
    "sans": Path("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"),
    "sans-bold": Path("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"),
    "serif": Path("/usr/share/fonts/truetype/dejavu/DejaVuSerif.ttf"),
    "serif-bold": Path("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"),
}

WORM_ACCENT = (198, 140, 80)
SPIDER_ACCENT = (150, 168, 180)
RAT_ACCENT = (170, 142, 120)
SNAKE_ACCENT = (190, 132, 82)


def mix(a, b, t):
    t = max(0.0, min(1.0, t))
    return tuple(round(a[i] + (b[i] - a[i]) * t) for i in range(3))


def font(kind, size):
    return ImageFont.truetype(str(FONTS[kind]), size)


def vgrad(draw, box, top, bottom):
    x0, y0, x1, y1 = box
    height = max(1, y1 - y0)
    for y in range(y0, y1):
        draw.line([(x0, y), (x1 - 1, y)], fill=mix(top, bottom, (y - y0) / height))


def label(draw, xy, text, *, kind="sans", size=16, fill=TITLE, anchor="lm",
          shadow=True):
    f = font(kind, size)
    if shadow:
        draw.text((xy[0] + 1, xy[1] + 2), text, font=f, fill=INK, anchor=anchor)
    draw.text(xy, text, font=f, fill=fill, anchor=anchor)


def glow(draw, cx, cy, radius, color, bg, strength=0.5):
    for rr in range(radius, 10, -2):
        t = 1 - rr / radius
        draw.ellipse([cx - rr, cy - rr, cx + rr, cy + rr],
                     fill=mix(bg, color, strength * t * t))


def card(accent):
    img = Image.new("RGB", (W, H), BG_TOP)
    d = ImageDraw.Draw(img)
    vgrad(d, (0, 0, W, H), BG_TOP, BG_BOT)
    d.rounded_rectangle([14, 14, W - 15, H - 15], radius=18,
                        fill=None, outline=FRAME, width=2)
    d.rounded_rectangle([20, 20, W - 21, H - 21], radius=14,
                        fill=None, outline=INNER_FRAME, width=1)
    d.rounded_rectangle(PANEL, radius=10, fill=(9, 11, 16),
                        outline=(50, 46, 38), width=2)
    return img, d


def header(d, title, subtitle, accent):
    label(d, (44, 54), title, kind="serif-bold", size=34, fill=TITLE)
    label(d, (46, 88), subtitle, size=15, fill=MUTED)
    d.line([(44, 104), (W - 44, 104)], fill=mix(BG_BOT, accent, 0.45), width=2)
    label(d, (W - 46, 54), "черновик", size=14, fill=muted_accent(accent),
          anchor="rm")


def muted_accent(accent):
    return mix(TITLE, accent, 0.45)


def footer(d, command):
    d.line([(40, 512), (W - 41, 512)], fill=(58, 53, 45), width=2)
    label(d, (44, 532), "схема, не канонический облик · подписи сверены с glossary.md",
          size=12, fill=(150, 146, 132), shadow=False)
    label(d, (W - 44, 532), command, size=12, fill=(150, 146, 132),
          anchor="rm", shadow=False)


def leader(d, points, color):
    d.line(points, fill=color, width=1)


def draw_worm_body(d, points, width, body, edge):
    """Thick rounded polyline built from circles so joins stay smooth."""
    for x, y in points:
        d.ellipse([x - width / 2, y - width / 2, x + width / 2, y + width / 2],
                  fill=body, outline=edge, width=2)
    for i in range(len(points) - 1):
        x0, y0 = points[i]
        x1, y1 = points[i + 1]
        d.line([(x0, y0), (x1, y1)], fill=body, width=width)


def cave_worms():
    img, d = card(WORM_ACCENT)
    header(d, "Глубинные черви",
           "Червоточина · То, Что Точит · огромные слепые точильщики камня",
           WORM_ACCENT)
    footer(d, "python3 lore/illustrations/bestiary.py")
    scene = img.copy()
    d = ImageDraw.Draw(scene)

    # Rock and the smooth warm bore the worms leave behind.
    d.rounded_rectangle(PANEL, radius=10, fill=(27, 24, 21), outline=(52, 46, 38),
                        width=2)
    for y in (150, 190, 430):
        d.line([(48, y), (712, y + 6)], fill=(33, 29, 25), width=3)
    bore = [(66, 300), (118, 236), (210, 212), (330, 220), (452, 202),
            (568, 216), (688, 258), (686, 366), (592, 396), (468, 382),
            (340, 402), (212, 386), (98, 372), (66, 330)]
    d.polygon(bore, fill=(15, 13, 13), outline=(60, 52, 43), width=3)
    d.line([(92, 288), (160, 250), (250, 238), (340, 246), (460, 230),
            (570, 244), (664, 282)], fill=(92, 74, 55), width=2)
    d.line([(92, 346), (190, 366), (300, 382), (430, 364), (548, 378),
            (660, 350)], fill=(78, 62, 47), width=2)

    # Water: the drip and the pool of Слеза.
    d.line([(366, 210), (366, 330)], fill=(74, 108, 132), width=3)
    d.ellipse([360, 214, 372, 226], fill=(110, 152, 170))
    d.ellipse([318, 392, 438, 418], fill=(44, 74, 98), outline=(88, 126, 146),
              width=2)
    for x, y in ((338, 400), (370, 404), (402, 400)):
        d.line([(x, y), (x + 10, y)], fill=(120, 160, 178), width=1)

    # The worm: segmented, blind, with a ring of hard plates instead of teeth.
    body = [(132, 328), (196, 308), (266, 322), (334, 302), (402, 316),
            (470, 294), (536, 306), (598, 286)]
    draw_worm_body(d, body, 44, (120, 104, 88), (74, 64, 54))
    draw_worm_body(d, body, 32, (140, 122, 102), (84, 72, 60))
    for i, (x, y) in enumerate(body[1:-1]):
        tilt = -10 + (i % 3) * 9
        d.line([(x - 3, y - 17 + tilt), (x + 3, y + 15 + tilt)],
               fill=(96, 84, 70), width=3)
    # Head with the plate ring; there are deliberately no eyes.
    d.ellipse([586, 260, 650, 314], fill=(146, 128, 108), outline=(84, 72, 60),
              width=3)
    for i in range(8):
        angle = -1.15 + i * 0.33
        x = 638 + math.cos(angle) * 18
        y = 287 + math.sin(angle) * 18
        d.polygon([(x, y - 5), (x + 10, y), (x, y + 5)],
                  fill=(176, 166, 146), outline=(92, 80, 64))
    # Tail tapers behind the body.
    d.polygon([(116, 312), (140, 300), (140, 352), (116, 344)],
              fill=(120, 104, 88), outline=(74, 64, 54))

    # Warm mineral pile from the worm's passage.
    glow(d, 664, 404, 54, (198, 140, 80), (27, 24, 21), 0.5)
    d.polygon([(626, 424), (648, 396), (676, 404), (704, 426)],
              fill=(92, 72, 48), outline=(128, 98, 62))
    for x, y in ((644, 415), (662, 408), (684, 417)):
        d.ellipse([x - 3, y - 3, x + 3, y + 3], fill=(206, 156, 92))

    # Labels use only glossary names.
    leader(d, [(86, 172), (118, 200), (150, 228)], (120, 108, 86))
    label(d, (86, 164), "Червоточина", size=16, fill=muted_accent(WORM_ACCENT))
    leader(d, [(356, 170), (362, 192), (364, 208)], (110, 140, 156))
    label(d, (356, 162), "Слеза", size=16, fill=mix(TITLE, (110, 152, 170), 0.45))
    leader(d, [(520, 252), (548, 274), (570, 286)], (150, 126, 96))
    label(d, (520, 244), "То, Что Точит", size=16, fill=muted_accent(WORM_ACCENT))

    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).rounded_rectangle(PANEL, radius=10, fill=255)
    img = Image.composite(scene, img, mask)
    img.save(OUT_WORMS)
    return img


def draw_spider(d, cx, cy, scale, silk_edge):
    # Abdomen and cephalothorax, with a faint crescent mark.
    d.ellipse([cx - 34 * scale, cy - 30 * scale, cx + 34 * scale, cy + 30 * scale],
              fill=(44, 36, 50), outline=(72, 60, 80), width=2)
    d.arc([cx - 22 * scale, cy - 24 * scale, cx + 18 * scale, cy + 18 * scale],
          200, 340, fill=silk_edge, width=2)
    d.ellipse([cx - 20 * scale, cy + 20 * scale, cx + 20 * scale, cy + 48 * scale],
              fill=(54, 44, 58), outline=(78, 64, 84), width=2)

    legs = [
        [(cx - 20, cy + 8), (cx - 52, cy - 4), (cx - 74, cy - 24)],
        [(cx - 22, cy + 18), (cx - 60, cy + 16), (cx - 86, cy + 2)],
        [(cx - 22, cy + 28), (cx - 58, cy + 36), (cx - 82, cy + 52)],
        [(cx - 18, cy + 38), (cx - 48, cy + 54), (cx - 64, cy + 76)],
        [(cx + 20, cy + 8), (cx + 52, cy - 4), (cx + 74, cy - 24)],
        [(cx + 22, cy + 18), (cx + 60, cy + 16), (cx + 86, cy + 2)],
        [(cx + 22, cy + 28), (cx + 58, cy + 36), (cx + 82, cy + 52)],
        [(cx + 18, cy + 38), (cx + 48, cy + 54), (cx + 64, cy + 76)],
    ]
    for leg in legs:
        d.line(leg, fill=(40, 34, 46), width=max(2, round(3 * scale)),
               joint="curve")
        for i in range(1, len(leg)):
            x, y = leg[i]
            d.line([(x, y), (x + 3, y + 5)], fill=(64, 54, 70), width=1)

    # Blind: only faint bristle marks where eyes would be.
    for dx in (-7, 7):
        d.line([(cx + dx, cy + 30), (cx + dx + 2, cy + 36)],
               fill=silk_edge, width=1)


def spiders():
    img, d = card(SPIDER_ACCENT)
    header(d, "Пещерные прядильщики",
           "Ткацкие залы · лунная нить · слепые охотники на потолке",
           SPIDER_ACCENT)
    footer(d, "python3 lore/illustrations/bestiary.py")
    scene = img.copy()
    d = ImageDraw.Draw(scene)

    bg = (14, 18, 28)
    d.rounded_rectangle(PANEL, radius=10, fill=bg, outline=(48, 46, 44), width=2)

    # Vaulted stone hall.
    for y in (440, 452):
        d.line([(46, y), (714, y)], fill=(32, 34, 42), width=2)
    arch = [(54, 440), (120, 300), (226, 202), (380, 164), (534, 202),
            (640, 300), (706, 440)]
    d.line(arch, fill=(44, 46, 54), width=18, joint="curve")
    d.line([(62, 440), (126, 310), (230, 216), (380, 180), (530, 216),
            (634, 310), (698, 440)], fill=(26, 29, 38), width=8, joint="curve")
    for i in range(1, len(arch) - 1):
        x, y = arch[i]
        d.line([(x, y), (x + 6, y + 24)], fill=(58, 60, 68), width=2)

    # Web: crescent phases woven into the silk, as the text describes.
    silk = mix(bg, (150, 180, 194), 0.34)
    silk_bright = mix(bg, (170, 198, 210), 0.55)
    web_center = (150, 154)
    for radius in (40, 70, 100, 130, 160):
        box = [web_center[0] - radius, web_center[1] - radius,
               web_center[0] + radius, web_center[1] + radius]
        d.arc(box, 18, 150, fill=silk, width=1)
    for angle in (24, 52, 80, 108, 136):
        rad = math.radians(angle)
        x = web_center[0] + math.cos(rad) * 168
        y = web_center[1] + math.sin(rad) * 168
        d.line([web_center, (x, y)], fill=silk, width=1)
    for cx, cy, r in ((104, 108, 12), (150, 86, 8), (198, 112, 10)):
        d.arc([cx - r, cy - r, cx + r, cy + r], 200, 340, fill=silk_bright,
              width=3)

    # Hanging spider on a thread above the path.
    d.line([(438, 150), (438, 232)], fill=silk, width=2)
    draw_spider(d, 438, 270, 1.0, silk_bright)

    # Dry shells on the floor.
    for x, y, r in ((300, 440, 8), (318, 444, 5), (560, 442, 7)):
        d.ellipse([x - r, y - r * 0.6, x + r, y + r * 0.6],
                  fill=(72, 68, 62), outline=(96, 92, 84))

    # A torch at the edge: the spiders avoid light.
    glow(d, 86, 344, 76, (198, 140, 80), bg, 0.5)
    d.polygon([(86, 336), (96, 312), (104, 336), (96, 350)],
              fill=(222, 152, 76), outline=(150, 96, 48))
    d.polygon([(90, 336), (96, 322), (101, 336), (96, 344)],
              fill=(246, 220, 150))

    # Labels use only glossary names.
    leader(d, [(540, 140), (500, 176), (466, 208)], (118, 138, 148))
    label(d, (540, 132), "Ткацкие залы", size=16, fill=muted_accent(SPIDER_ACCENT))
    leader(d, [(96, 292), (120, 252), (136, 220)], (118, 138, 148))
    label(d, (96, 284), "Лунная нить", size=16, fill=muted_accent(SPIDER_ACCENT))

    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).rounded_rectangle(PANEL, radius=10, fill=255)
    img = Image.composite(scene, img, mask)
    img.save(OUT_SPIDERS)
    return img


def draw_rat(d, cx, cy, scale, fur, edge, eye, tube=False):
    # Tail first, so the body overlaps its root.
    d.line([(cx - 26 * scale, cy + 4 * scale),
            (cx - 54 * scale, cy + 16 * scale),
            (cx - 78 * scale, cy + 8 * scale)],
           fill=edge, width=max(2, round(2 * scale)), joint="curve")
    d.ellipse([cx - 30 * scale, cy - 18 * scale, cx + 30 * scale, cy + 18 * scale],
              fill=fur, outline=edge, width=2)
    d.ellipse([cx + 22 * scale, cy - 16 * scale, cx + 50 * scale, cy + 10 * scale],
              fill=fur, outline=edge, width=2)
    d.ellipse([cx + 28 * scale, cy - 24 * scale, cx + 42 * scale, cy - 10 * scale],
              fill=mix(fur, edge, 0.35), outline=edge, width=2)
    d.ellipse([cx + 46 * scale, cy - 2 * scale, cx + 54 * scale, cy + 5 * scale],
              fill=(150, 110, 108), outline=edge)
    d.ellipse([cx + 34 * scale, cy - 11 * scale, cx + 41 * scale, cy - 4 * scale],
              fill=eye)
    for dy in (-4, 0, 4):
        d.line([(cx + 50 * scale, cy + 1 * scale),
                (cx + 64 * scale, cy + dy * scale)],
               fill=mix(edge, (230, 225, 210), 0.55), width=1)
    d.line([(cx - 6 * scale, cy + 14 * scale), (cx - 10 * scale, cy + 24 * scale)],
           fill=edge, width=2)
    d.line([(cx + 14 * scale, cy + 14 * scale), (cx + 18 * scale, cy + 24 * scale)],
           fill=edge, width=2)
    if tube:
        d.rectangle([cx - 18 * scale, cy + 8 * scale, cx - 6 * scale, cy + 16 * scale],
                    fill=(214, 204, 176), outline=(126, 114, 92))
        d.line([(cx - 12 * scale, cy + 8 * scale), (cx - 12 * scale, cy + 16 * scale)],
               fill=(126, 114, 92), width=1)


def rats():
    img, d = card(RAT_ACCENT)
    header(d, "Крысы",
           "Глубинные крысы · Низкий рынок · стаи под полом",
           RAT_ACCENT)
    footer(d, "python3 lore/illustrations/bestiary.py")
    scene = img.copy()
    d = ImageDraw.Draw(scene)

    bg = (25, 21, 20)
    d.rounded_rectangle(PANEL, radius=10, fill=bg, outline=(52, 46, 38), width=2)
    d.rectangle([48, 250, 350, 440], fill=(30, 25, 23))
    d.line([(48, 400), (712, 400)], fill=(54, 44, 36), width=3)
    for x in (70, 120, 310):
        d.rectangle([x, 200, x + 14, 400], fill=(46, 36, 28),
                    outline=(64, 50, 38))

    # City cellar: crates and sacks.
    d.rectangle([150, 310, 240, 400], fill=(66, 50, 36),
                outline=(96, 74, 52), width=2)
    d.line([(150, 355), (240, 355)], fill=(96, 74, 52), width=2)
    d.line([(195, 310), (195, 400)], fill=(96, 74, 52), width=2)
    d.ellipse([84, 340, 150, 400], fill=(78, 70, 54), outline=(106, 96, 72))
    d.ellipse([250, 350, 300, 400], fill=(72, 64, 50), outline=(100, 90, 68))
    for yy in (220, 232, 244):
        d.line([(300, yy), (320, yy)], fill=(196, 190, 170), width=2)

    # The tunnel mouth to the Глубина.
    arch = [(340, 400), (360, 300), (430, 240), (520, 240), (590, 300), (610, 400)]
    d.line(arch, fill=(44, 42, 40), width=16, joint="curve")
    d.line([(352, 400), (370, 310), (432, 254), (518, 254), (582, 310), (598, 400)],
           fill=(18, 17, 17), width=7, joint="curve")

    draw_rat(d, 200, 370, 0.8, (118, 104, 90), (74, 64, 54), (24, 20, 18))
    draw_rat(d, 500, 360, 1.45, (82, 76, 72), (48, 44, 42), (30, 26, 24), tube=True)
    draw_rat(d, 640, 382, 0.65, (100, 90, 80), (60, 54, 48), (26, 22, 20))

    leader(d, [(84, 160), (112, 196), (138, 230)], (120, 108, 88))
    label(d, (84, 152), "Низкий рынок", size=16, fill=muted_accent(RAT_ACCENT))
    leader(d, [(560, 190), (548, 240), (522, 320)], (120, 108, 88))
    label(d, (560, 182), "Глубинные крысы", size=16, fill=muted_accent(RAT_ACCENT))

    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).rounded_rectangle(PANEL, radius=10, fill=255)
    img = Image.composite(scene, img, mask)
    img.save(OUT_RATS)
    return img


def snakes():
    img, d = card(SNAKE_ACCENT)
    header(d, "Печные змеи",
           "Печь Сердца · Карн-Дум · тепло кузниц и жаровен",
           SNAKE_ACCENT)
    footer(d, "python3 lore/illustrations/bestiary.py")
    scene = img.copy()
    d = ImageDraw.Draw(scene)

    bg = (30, 22, 18)
    d.rounded_rectangle(PANEL, radius=10, fill=bg, outline=(58, 44, 32), width=2)
    d.rectangle([48, 392, 712, 470], fill=(38, 30, 26))
    d.line([(48, 392), (712, 392)], fill=(70, 54, 40), width=3)
    for y in (140, 180, 220):
        d.line([(48, y), (712, y + 3)], fill=(40, 32, 26), width=2)

    # Forge of the Печь Сердца.
    glow(d, 600, 330, 110, (210, 120, 44), bg, 0.55)
    d.rounded_rectangle([520, 230, 700, 410], radius=30, fill=(24, 18, 16),
                        outline=(78, 54, 34), width=4)
    d.rounded_rectangle([545, 260, 675, 410], radius=24, fill=(84, 38, 20),
                        outline=(140, 74, 36), width=3)
    for x, y, r in ((575, 390, 14), (610, 382, 18), (650, 392, 12)):
        d.ellipse([x - r, y - r * 0.6, x + r, y + r * 0.6],
                  fill=(210, 92, 38), outline=(250, 160, 70))

    # Vent pipes and a little steam.
    d.line([(70, 160), (240, 160), (260, 190)], fill=(64, 52, 40), width=8,
           joint="curve")
    d.line([(70, 160), (240, 160), (260, 190)], fill=(96, 78, 58), width=3,
           joint="curve")
    for x, y in ((280, 210), (300, 195), (320, 212)):
        d.arc([x - 8, y - 8, x + 8, y + 8], 200, 340, fill=(180, 150, 110), width=2)

    # Warm slab where the snake basks.
    d.rectangle([150, 330, 420, 352], fill=(64, 46, 34), outline=(98, 72, 48),
                width=2)
    body = [(170, 326), (210, 310), (260, 300), (310, 306), (350, 322),
            (370, 342), (340, 356), (300, 350), (270, 334)]
    draw_worm_body(d, body, 26, (92, 70, 56), (54, 40, 30))
    draw_worm_body(d, body, 18, (120, 88, 64), (64, 46, 34))
    for i in range(1, len(body) - 1):
        x, y = body[i]
        d.line([(x - 2, y - 8), (x + 2, y + 8)], fill=(168, 112, 62), width=2)

    # Raised head with a vertical pupil and a forked tongue.
    d.polygon([(270, 334), (252, 300), (268, 286), (292, 304), (296, 326)],
              fill=(108, 80, 60), outline=(58, 42, 32))
    d.ellipse([264, 296, 276, 306], fill=(214, 176, 88), outline=(90, 66, 36))
    d.line([(270, 298), (270, 304)], fill=(30, 24, 18), width=2)
    d.line([(258, 296), (242, 288)], fill=(190, 80, 80), width=2)
    d.line([(242, 288), (236, 282)], fill=(190, 80, 80), width=1)
    d.line([(242, 288), (236, 294)], fill=(190, 80, 80), width=1)

    # A small rat near the forge, already dinner-shaped.
    d.ellipse([478, 386, 506, 402], fill=(58, 48, 42), outline=(38, 30, 26))
    d.ellipse([502, 384, 516, 396], fill=(58, 48, 42), outline=(38, 30, 26))
    d.line([(478, 396), (462, 400), (452, 394)], fill=(38, 30, 26), width=2)

    leader(d, [(540, 160), (574, 196), (596, 232)], (150, 110, 70))
    label(d, (540, 152), "Печь Сердца", size=16, fill=muted_accent(SNAKE_ACCENT))
    leader(d, [(90, 160), (110, 200), (128, 230)], (120, 100, 80))
    label(d, (90, 152), "Карн-Дум", size=16, fill=muted_accent(SNAKE_ACCENT))

    mask = Image.new("L", (W, H), 0)
    ImageDraw.Draw(mask).rounded_rectangle(PANEL, radius=10, fill=255)
    img = Image.composite(scene, img, mask)
    img.save(OUT_SNAKES)
    return img


def main():
    cards = [cave_worms(), rats(), spiders(), snakes()]
    poster = Image.new("RGB", (W * 2 + 24, H * 2 + 24), BG_TOP)
    positions = [(0, 0), (W + 24, 0), (0, H + 24), (W + 24, H + 24)]
    for img, (x, y) in zip(cards, positions):
        poster.paste(img, (x, y))
    poster.save(HERE / "bestiary-old.png")
    print(f"wrote {OUT_WORMS.relative_to(HERE.parent.parent)}, "
          f"{OUT_SPIDERS.relative_to(HERE.parent.parent)}, "
          f"{OUT_RATS.relative_to(HERE.parent.parent)}, "
          f"{OUT_SNAKES.relative_to(HERE.parent.parent)} and bestiary-old.png")


if __name__ == "__main__":
    main()
