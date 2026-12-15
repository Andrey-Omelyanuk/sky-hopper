#!/usr/bin/env python3
"""Render schematic race portraits without neural networks.

Six deterministic Pillow medallions drawn from the descriptions in
``lore/races/*.md``. Outputs individual cards plus one poster. Lore-only:
no image becomes a game asset, in-game visuals stay code-drawn.

Usage:
    python3 lore/illustrations/races.py
"""

from __future__ import annotations

from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
OUT_POSTER = HERE / "race-portraits-old.png"
OUT_DIR = HERE / "races"

D = 400
CARD_W, CARD_H = 440, 520
CARD_BG = (13, 16, 22)
CARD_EDGE = (48, 44, 38)
TITLE = (238, 231, 212)
MUTED = (170, 164, 148)
SHADOW = (6, 8, 14)

FONTS = {
    "sans": Path("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"),
    "sans-bold": Path("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"),
    "serif-bold": Path("/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"),
}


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


def label(draw, xy, text, *, kind="sans", size=18, fill=TITLE, anchor="lm",
          shadow=True):
    f = font(kind, size)
    if shadow:
        draw.text((xy[0] + 1, xy[1] + 2), text, font=f, fill=SHADOW, anchor=anchor)
    draw.text(xy, text, font=f, fill=fill, anchor=anchor)


def ell(draw, box, fill, outline=None, width=2):
    draw.ellipse(box, fill=fill, outline=outline, width=width)


def poly(draw, points, fill, outline=None, width=2):
    draw.polygon(points, fill=fill, outline=outline, width=width)


def glow(draw, cx, cy, radius, color, bg, strength=0.5):
    for rr in range(radius, 12, -2):
        t = 1 - rr / radius
        draw.ellipse([cx - rr, cy - rr, cx + rr, cy + rr],
                     fill=mix(bg, color, strength * t * t))


def draw_humans(d):
    bg = (46, 34, 28)
    glow(d, 200, 190, 150, (130, 84, 52), bg, 0.55)

    poly(d, [(200, 92), (138, 126), (120, 198), (124, 294), (152, 332),
             (248, 332), (276, 294), (280, 198), (262, 126)],
         (64, 48, 36), (42, 32, 24), 3)  # hood
    poly(d, [(44, 400), (78, 318), (132, 298), (168, 318), (232, 318),
             (268, 298), (322, 318), (356, 400)],
         (56, 46, 38), (92, 78, 62), 3)  # cloak
    d.rectangle([180, 262, 220, 326], fill=(172, 134, 108),
                outline=(118, 88, 68), width=2)

    poly(d, [(128, 316), (272, 316), (284, 352), (116, 352)],
         (150, 62, 52), (100, 40, 34), 2)  # scarf
    poly(d, [(238, 346), (262, 346), (272, 392), (242, 382)],
         (150, 62, 52), (100, 40, 34), 2)

    ell(d, [148, 138, 252, 272], (176, 138, 112), (110, 82, 62), 3)  # face
    d.pieslice([148, 130, 252, 208], 180, 360, fill=(60, 42, 32))  # hair

    for ex in (180, 220):
        ell(d, [ex - 8, 196, ex + 8, 208], (34, 26, 22))
        ell(d, [ex - 2, 199, ex + 2, 203], (224, 214, 194))
    d.line([(200, 208), (196, 232), (207, 235)], fill=(130, 98, 76), width=2)
    d.line([(184, 248), (216, 248)], fill=(110, 70, 58), width=2)

    # two signs: elven knot and dwarven weight
    ell(d, [164, 334, 184, 354], None, (196, 196, 184), 2)
    d.rectangle([206, 336, 224, 354], outline=(198, 140, 80), width=2)
    d.line([(174, 326), (174, 336)], fill=(120, 100, 80), width=1)
    d.line([(215, 326), (215, 336)], fill=(120, 100, 80), width=1)


def draw_elves(d):
    bg = (40, 52, 48)
    glow(d, 200, 180, 150, (120, 150, 138), bg, 0.45)
    d.ellipse([78, 78, 322, 322], fill=mix(bg, (160, 182, 170), 0.18),
              outline=mix(bg, (180, 200, 190), 0.5), width=2)

    poly(d, [(46, 400), (78, 318), (132, 298), (162, 322), (238, 322),
             (268, 298), (322, 318), (354, 400)],
         (54, 68, 62), (90, 108, 100), 3)
    poly(d, [(148, 344), (168, 286), (232, 286), (252, 344), (252, 372),
             (148, 372)], (66, 82, 74), (98, 118, 108), 2)  # high collar
    d.rectangle([182, 258, 218, 322], fill=(196, 193, 184),
                outline=(122, 126, 118), width=2)

    poly(d, [(160, 192), (108, 160), (148, 232)], (196, 193, 184),
         (122, 126, 118), 2)  # left ear
    poly(d, [(240, 192), (292, 160), (252, 232)], (196, 193, 184),
         (122, 126, 118), 2)  # right ear

    ell(d, [158, 132, 242, 276], (198, 195, 186), (124, 128, 120), 3)
    d.pieslice([156, 124, 244, 210], 180, 360, fill=(204, 206, 200))
    poly(d, [(152, 152), (128, 246), (140, 332), (160, 332), (160, 220)],
         (204, 206, 200), (150, 156, 148), 2)  # hair locks
    poly(d, [(248, 152), (272, 246), (260, 332), (240, 332), (240, 220)],
         (204, 206, 200), (150, 156, 148), 2)

    for ex in (181, 219):
        ell(d, [ex - 9, 194, ex + 9, 204], (150, 180, 172), (86, 108, 102), 2)
        ell(d, [ex - 2, 196, ex + 2, 202], (42, 58, 54))
    d.line([(200, 206), (200, 232)], fill=(150, 150, 142), width=2)
    d.line([(186, 248), (214, 248)], fill=(132, 108, 106), width=2)
    ell(d, [190, 318, 200, 328], None, (196, 200, 194), 1)


def draw_dwarves(d):
    bg = (60, 40, 26)
    glow(d, 200, 200, 150, (150, 96, 44), bg, 0.55)

    poly(d, [(42, 400), (72, 312), (128, 292), (162, 312), (238, 312),
             (272, 292), (328, 312), (358, 400)],
         (74, 54, 38), (108, 82, 56), 3)  # shoulders
    poly(d, [(156, 312), (244, 312), (250, 400), (150, 400)],
         (88, 64, 44), (112, 84, 58), 2)  # apron
    d.line([(162, 312), (156, 348)], fill=(122, 90, 60), width=3)
    d.line([(238, 312), (244, 348)], fill=(122, 90, 60), width=3)
    d.rectangle([182, 252, 218, 320], fill=(150, 124, 102),
                outline=(94, 74, 58), width=2)

    ell(d, [142, 140, 258, 278], (150, 124, 102), (94, 74, 58), 3)
    d.pieslice([142, 132, 258, 212], 180, 360, fill=(86, 66, 50))
    ell(d, [128, 188, 148, 212], (150, 124, 102), (94, 74, 58), 2)
    ell(d, [252, 188, 272, 212], (150, 124, 102), (94, 74, 58), 2)

    d.line([(160, 190), (190, 194)], fill=(78, 58, 44), width=6)
    d.line([(210, 194), (240, 190)], fill=(78, 58, 44), width=6)
    for ex in (180, 220):
        ell(d, [ex - 7, 202, ex + 7, 212], (34, 30, 26))
        ell(d, [ex - 2, 204, ex + 2, 208], (216, 200, 170))
    ell(d, [182, 204, 218, 244], (138, 110, 88), (92, 70, 54), 2)  # nose

    poly(d, [(146, 232), (154, 316), (200, 356), (246, 316), (254, 232),
             (232, 254), (168, 254)], (96, 76, 60), (62, 48, 38), 3)  # beard
    poly(d, [(172, 236), (200, 254), (228, 236), (226, 260), (200, 270),
             (174, 260)], (96, 76, 60), (62, 48, 38), 2)  # mustache
    for bx in (164, 236):
        d.line([(bx, 304), (bx, 364)], fill=(82, 64, 50), width=7)
        ell(d, [bx - 8, 342, bx + 8, 354], None, (200, 160, 96), 2)
    d.line([(176, 262), (200, 276), (224, 262)], fill=(120, 96, 74), width=2)


def draw_goblins(d):
    bg = (40, 50, 30)
    glow(d, 200, 190, 145, (120, 146, 70), bg, 0.5)
    for rr in (86, 112, 138):
        d.arc([200 - rr, 190 - rr, 200 + rr, 190 + rr], 205, 335,
              fill=mix(bg, (150, 176, 86), 0.3), width=2)

    poly(d, [(58, 400), (84, 326), (130, 304), (162, 326), (238, 326),
             (270, 304), (316, 326), (342, 400)],
         (56, 58, 42), (92, 96, 64), 3)  # rags
    d.rectangle([96, 344, 124, 366], fill=(74, 78, 50), outline=(108, 112, 72))
    d.rectangle([278, 352, 306, 372], fill=(74, 78, 50), outline=(108, 112, 72))
    d.rectangle([186, 258, 214, 318], fill=(122, 140, 96),
                outline=(70, 84, 54), width=2)

    poly(d, [(166, 194), (82, 148), (138, 252)], (122, 140, 96),
         (70, 84, 54), 3)  # left ear
    poly(d, [(234, 194), (318, 148), (262, 252)], (122, 140, 96),
         (70, 84, 54), 3)  # right ear
    poly(d, [(152, 196), (104, 168), (136, 230)], (96, 112, 76), None)
    poly(d, [(248, 196), (296, 168), (264, 230)], (96, 112, 76), None)

    ell(d, [162, 150, 238, 268], (122, 140, 96), (70, 84, 54), 3)
    poly(d, [(200, 210), (228, 244), (202, 246)], (100, 116, 78),
         (66, 78, 50), 2)  # nose

    for ex in (182, 218):
        ell(d, [ex - 11, 188, ex + 11, 208], (190, 210, 120), (60, 70, 40), 2)
        ell(d, [ex - 3, 192, ex + 3, 204], (34, 40, 26))
    ell(d, [166, 138, 196, 168], None, (92, 82, 50), 3)  # goggles
    ell(d, [204, 138, 234, 168], None, (92, 82, 50), 3)
    d.line([(150, 153), (166, 153)], fill=(92, 82, 50), width=3)
    d.line([(234, 153), (250, 153)], fill=(92, 82, 50), width=3)
    d.line([(196, 153), (204, 153)], fill=(92, 82, 50), width=3)

    d.line([(180, 250), (220, 250)], fill=(64, 54, 44), width=2)
    for tx in (190, 210):
        poly(d, [(tx - 4, 250), (tx + 4, 250), (tx, 240)], (216, 210, 184))
    poly(d, [(140, 312), (260, 312), (268, 338), (132, 338)],
         (74, 76, 50), (108, 108, 72), 2)  # scarf


def draw_trolls(d):
    bg = (38, 46, 38)
    glow(d, 200, 190, 145, (96, 118, 74), bg, 0.45)
    for yy in (110, 300):
        d.line([(70, yy), (330, yy + 8)], fill=mix(bg, (110, 124, 96), 0.18),
               width=3, joint="curve")

    poly(d, [(28, 400), (62, 302), (118, 278), (168, 302), (232, 302),
             (282, 278), (338, 302), (372, 400)],
         (86, 94, 80), (52, 60, 50), 3)  # massive shoulders
    d.rectangle([168, 252, 232, 320], fill=(122, 126, 112),
                outline=(78, 82, 70), width=2)

    ell(d, [130, 106, 270, 286], (130, 134, 120), (78, 82, 70), 3)
    ell(d, [104, 192, 126, 220], (130, 134, 120), (78, 82, 70), 2)
    ell(d, [274, 192, 296, 220], (130, 134, 120), (78, 82, 70), 2)

    for mx, my, mr in [(150, 128, 18), (232, 120, 14), (282, 292, 22),
                       (106, 300, 16)]:
        ell(d, [mx - mr, my - mr * 0.7, mx + mr, my + mr * 0.7],
            (96, 118, 82), (66, 84, 58), 2)

    d.line([(154, 184), (190, 180)], fill=(102, 106, 94), width=7)
    d.line([(210, 180), (246, 184)], fill=(102, 106, 94), width=7)
    for ex in (180, 220):
        ell(d, [ex - 8, 194, ex + 8, 208], (30, 32, 28))
        ell(d, [ex - 2, 197, ex + 2, 201], (176, 182, 160))
    ell(d, [178, 202, 222, 248], (118, 122, 108), (76, 80, 68), 2)

    d.line([(168, 260), (232, 260)], fill=(58, 54, 46), width=3)
    for tx in (178, 222):
        poly(d, [(tx - 7, 262), (tx + 7, 262), (tx + 3, 240)], (206, 200, 178),
             (120, 116, 100), 1)

    d.line([(146, 150), (156, 166), (148, 180)], fill=(94, 98, 86), width=2)
    d.line([(252, 230), (244, 244), (250, 256)], fill=(94, 98, 86), width=2)
    d.line([(138, 240), (146, 252)], fill=(94, 98, 86), width=2)


def draw_ratfolk(d):
    bg = (48, 36, 44)
    glow(d, 200, 190, 145, (120, 88, 100), bg, 0.5)
    d.arc([76, 96, 324, 420], 180, 360, fill=mix(bg, (130, 104, 112), 0.25),
          width=3)  # tunnel arch

    poly(d, [(56, 400), (84, 322), (136, 302), (162, 324), (238, 324),
             (264, 302), (316, 322), (344, 400)],
         (72, 58, 58), (112, 88, 86), 3)
    poly(d, [(150, 318), (176, 300), (224, 300), (250, 318), (250, 352),
             (150, 352)], (84, 66, 66), (116, 92, 90), 2)
    d.rectangle([184, 256, 216, 318], fill=(120, 98, 88),
                outline=(74, 56, 50), width=2)

    for cx in (156, 244):
        ell(d, [cx - 28, 124, cx + 28, 180], (120, 98, 88), (74, 56, 50), 3)
        ell(d, [cx - 14, 138, cx + 14, 166], (156, 112, 108), (98, 68, 64), 1)

    ell(d, [156, 148, 244, 258], (120, 98, 88), (74, 56, 50), 3)
    ell(d, [178, 202, 234, 264], (150, 126, 112), (90, 70, 60), 3)  # snout
    ell(d, [202, 244, 216, 258], (44, 34, 32))  # nose

    for ex in (182, 218):
        ell(d, [ex - 6, 190, ex + 6, 204], (36, 28, 26))
        ell(d, [ex - 1, 193, ex + 1, 196], (220, 210, 190))
    for sx, sy in [(-1, 246), (-1, 256), (1, 246), (1, 256)]:
        d.line([(206, sy), (206 + sx * 48, sy - 8 + (sy % 3))],
               fill=(180, 170, 160), width=1)
    for tx in (200, 210):
        poly(d, [(tx - 3, 258), (tx + 3, 258), (tx, 268)], (216, 208, 186))

    for tx, ty in [(176, 330), (204, 340), (232, 332)]:
        d.line([(tx, 318), (tx, ty)], fill=(120, 104, 84), width=1)
        poly(d, [(tx - 6, ty), (tx + 6, ty), (tx + 4, ty + 14),
                 (tx - 4, ty + 14)], (200, 192, 170), (110, 100, 84), 1)
    ell(d, [286, 336, 298, 348], (222, 170, 90), (120, 90, 50), 2)


RACES = [
    ("humans", "Люди", "мостовой народ · курьеры", draw_humans,
     (36, 28, 26), (58, 40, 32), (176, 92, 74)),
    ("elves", "Эльфы", "Селенар · лунное плетение", draw_elves,
     (24, 36, 34), (42, 56, 50), (150, 178, 158)),
    ("dwarves", "Гномы", "Карн-Дум · память камня", draw_dwarves,
     (40, 28, 20), (66, 44, 28), (198, 138, 78)),
    ("goblins", "Гоблины", "туннели · слухачи", draw_goblins,
     (28, 36, 24), (44, 54, 32), (150, 176, 86)),
    ("trolls", "Тролли", "скальный народ · мосты", draw_trolls,
     (28, 34, 30), (42, 50, 40), (124, 146, 104)),
    ("ratfolk", "Крысолюди", "Низкий рынок · карты", draw_ratfolk,
     (34, 26, 34), (52, 38, 46), (170, 128, 138)),
]


def medallion(bg_top, bg_bottom, draw_fn):
    img = Image.new("RGB", (D, D), bg_top)
    d = ImageDraw.Draw(img)
    vgrad(d, (0, 0, D, D), bg_top, bg_bottom)
    draw_fn(d)
    mask = Image.new("L", (D, D), 0)
    ImageDraw.Draw(mask).ellipse([0, 0, D - 1, D - 1], fill=255)
    clipped = Image.new("RGB", (D, D), CARD_BG)
    clipped.paste(img, (0, 0), mask)
    return clipped


def card(name, keywords, med, accent):
    img = Image.new("RGB", (CARD_W, CARD_H), CARD_BG)
    d = ImageDraw.Draw(img)
    d.rounded_rectangle([0, 0, CARD_W - 1, CARD_H - 1], radius=18,
                        fill=CARD_BG, outline=CARD_EDGE, width=2)
    x = (CARD_W - D) // 2
    img.paste(med, (x, 20))
    d.ellipse([x, 20, x + D - 1, 20 + D - 1], outline=accent, width=3)
    d.ellipse([x + 5, 25, x + D - 6, 20 + D - 6],
              outline=mix(accent, (0, 0, 0), 0.55), width=1)
    label(d, (CARD_W // 2, 458), name, kind="serif-bold", size=26,
          fill=TITLE, anchor="mm")
    label(d, (CARD_W // 2, 492), keywords, size=13, fill=MUTED, anchor="mm")
    return img


def compose(cards):
    W, H = 1600, 1260
    poster = Image.new("RGB", (W, H), (12, 14, 20))
    d = ImageDraw.Draw(poster)
    vgrad(d, (0, 0, W, H), (12, 14, 20), (18, 20, 28))

    label(d, (60, 64), "Народы Долины Тихой Луны", kind="serif-bold", size=40,
          fill=TITLE)
    label(d, (62, 112),
          "схематические портреты · лор-иллюстрация · черновик · без нейросетей",
          size=15, fill=MUTED)

    positions = [(60, 150), (580, 150), (1100, 150),
                 (60, 686), (580, 686), (1100, 686)]
    for img, (x, y) in zip(cards, positions):
        poster.paste(img, (x, y))

    d.rectangle([18, 18, W - 19, 1214], outline=(70, 64, 52), width=2)
    d.rectangle([24, 24, W - 25, 1208], outline=(42, 39, 32), width=1)

    d.line([(0, 1222), (W - 1, 1222)], fill=(62, 57, 48), width=2)
    label(d, (60, 1242), "схема, не канонический облик · подписи сверены с glossary.md",
          size=13, fill=(150, 146, 132), shadow=False)
    label(d, (W - 60, 1242), "перегенерация: python3 lore/illustrations/races.py",
          size=13, fill=(150, 146, 132), anchor="rm", shadow=False)
    return poster


def main():
    OUT_DIR.mkdir(exist_ok=True)
    cards = []
    for slug, name, keywords, draw_fn, bg_top, bg_bottom, accent in RACES:
        med = medallion(bg_top, bg_bottom, draw_fn)
        img = card(name, keywords, med, accent)
        img.save(OUT_DIR / f"{slug}-old.png")
        cards.append(img)

    poster = compose(cards)
    poster.save(OUT_POSTER)
    print(f"wrote {OUT_POSTER.relative_to(HERE.parent.parent)} and "
          f"{len(cards)} cards in {OUT_DIR.relative_to(HERE.parent.parent)}/")


if __name__ == "__main__":
    main()
