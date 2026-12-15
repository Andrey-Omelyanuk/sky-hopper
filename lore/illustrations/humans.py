#!/usr/bin/env python3
"""Люди Ольхова Брода: бегун в капюшоне, красный шарф и два знака-пропуска."""

from __future__ import annotations

import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from rats import (
    W, H, S, CW, CH,
    mix, rgba, sc, sc_pts, new_layer, new_mask, comp,
    fill_gradient, catmull, curve_widths, stroke_closed, stroke_open,
    ellipse, arch_poly, filled_gradient_shape, paste_glow,
)
from race_common import rot_local, draw_eye, build_card

HERE = Path(__file__).resolve().parent
OUT = HERE / "races" / "humans.png"


def draw_knot_icon(d, cx, cy, r=11, col=(196, 198, 190, 255), ink=(67, 63, 53, 255)):
    ellipse(d, cx, cy, r, r, fill=col, outline=ink, width=1.4)
    ellipse(d, cx, cy, r * 0.72, r * 0.72, outline=ink, width=1.1)
    for k in range(3):
        a = k * math.pi * 2 / 3 + 0.4
        pts = catmull([
            (cx + math.cos(a) * r * 0.5, cy + math.sin(a) * r * 0.5),
            (cx + math.cos(a + 1.1) * r * 0.28, cy + math.sin(a + 1.1) * r * 0.28),
            (cx + math.cos(a + 2.0) * r * 0.48, cy + math.sin(a + 2.0) * r * 0.48),
        ], False, 10)
        stroke_open(d, pts, ink, 1.2)
    ellipse(d, cx, cy, r * 0.20, r * 0.20, fill=ink)


def draw_weight_icon(d, cx, cy, s=1.0, col=(82, 86, 88, 255), ink=(39, 36, 33, 255)):
    body = [
        (cx - 7 * s, cy - 6 * s), (cx + 7 * s, cy - 6 * s),
        (cx + 9 * s, cy + 8 * s), (cx - 9 * s, cy + 8 * s),
    ]
    d.polygon(sc_pts(body), fill=col)
    stroke_closed(d, body, ink, 1.4)
    ellipse(d, cx, cy - 8 * s, 3.4 * s, 3.4 * s, outline=ink, width=1.4)
    stroke_open(d, [(cx - 5 * s, cy + 4 * s), (cx + 5 * s, cy + 4 * s)],
                (144, 148, 147, 255), 1.0)
    stroke_open(d, [(cx - 4.5 * s, cy - 4 * s), (cx - 6 * s, cy + 6 * s)],
                (144, 148, 147, 255), 0.9)


def draw_lantern(d, cx, cy, s=1.0):
    scene_glow = None
    # hook and cap
    stroke_open(d, [(cx, cy - 26 * s), (cx, cy - 18 * s)], (47, 38, 29, 255), 2.0)
    cap = [(cx - 9 * s, cy - 18 * s), (cx + 9 * s, cy - 18 * s),
           (cx + 12 * s, cy - 11 * s), (cx - 12 * s, cy - 11 * s)]
    d.polygon(sc_pts(cap), fill=(86, 66, 47, 255))
    stroke_closed(d, cap, (37, 30, 23, 255), 1.4)
    body = [(cx - 8 * s, cy - 11 * s), (cx + 8 * s, cy - 11 * s),
            (cx + 7 * s, cy + 9 * s), (cx - 7 * s, cy + 9 * s)]
    d.polygon(sc_pts(body), fill=(242, 199, 118, 255))
    stroke_closed(d, body, (44, 35, 26, 255), 1.5)
    ellipse(d, cx, cy + 1 * s, 3.2 * s, 5.0 * s, fill=(255, 238, 186, 255))
    stroke_open(d, [(cx - 4 * s, cy - 5 * s), (cx - 4 * s, cy + 6 * s)],
                (50, 39, 28, 255), 1.0)
    stroke_open(d, [(cx + 4 * s, cy - 5 * s), (cx + 4 * s, cy + 6 * s)],
                (50, 39, 28, 255), 1.0)
    base = [(cx - 10 * s, cy + 9 * s), (cx + 10 * s, cy + 9 * s),
            (cx + 8 * s, cy + 14 * s), (cx - 8 * s, cy + 14 * s)]
    d.polygon(sc_pts(base), fill=(80, 62, 45, 255))
    stroke_closed(d, base, (37, 30, 23, 255), 1.3)


def draw_scene():
    scene = Image.new("RGBA", (CW, CH), (0, 0, 0, 255))
    d = ImageDraw.Draw(scene)
    rnd = random.Random(401)

    # dusk sky over the valley
    fill_gradient(scene, 26, 88, 734, 492, [
        (0.0, (83, 102, 115)),
        (0.35, (132, 130, 128)),
        (0.62, (184, 148, 116)),
        (1.0, (104, 81, 62)),
    ])
    scene = paste_glow(scene, 664, 316, 220, (244, 190, 108), peak=66, power=1.9)
    d = ImageDraw.Draw(scene)

    # distant valley walls
    left_wall = [(26, 88), (150, 88), (220, 190), (206, 330), (150, 400),
                 (90, 420), (26, 430)]
    d.polygon(sc_pts(left_wall), fill=(78, 79, 80, 255))
    left_wall_in = [(26, 120), (118, 112), (178, 206), (160, 330), (104, 390),
                    (26, 410)]
    d.polygon(sc_pts(left_wall_in), fill=(92, 92, 90, 255))
    right_wall = [(734, 88), (628, 88), (590, 196), (624, 320), (686, 402),
                  (734, 418)]
    d.polygon(sc_pts(right_wall), fill=(72, 74, 76, 255))
    right_wall_in = [(734, 132), (668, 132), (638, 226), (658, 326), (704, 380),
                     (734, 392)]
    d.polygon(sc_pts(right_wall_in), fill=(86, 87, 88, 255))
    # far ridge
    ridge = [(26, 300), (120, 278), (220, 296), (320, 282), (430, 302),
             (534, 284), (628, 300), (734, 290), (734, 350), (26, 350)]
    d.polygon(sc_pts(ridge), fill=(70, 74, 74, 255))

    # river Sleza
    river = [(26, 356), (140, 350), (260, 358), (380, 352), (500, 358),
             (620, 350), (734, 356), (734, 428), (26, 428)]
    d.polygon(sc_pts(river), fill=(72, 102, 108, 255))
    for yy in (366, 382, 400, 416):
        stroke_open(d, catmull([(40, yy), (170, yy - 4), (310, yy + 2),
                                (450, yy - 3), (590, yy + 3), (720, yy - 2)], False, 10),
                    (103, 134, 138, 255), 1.2)
    for _ in range(14):
        x = rnd.uniform(48, 712)
        y = rnd.uniform(362, 420)
        ln = rnd.uniform(12, 34)
        d.line([(x * S, y * S), ((x + ln) * S, y * S)],
               fill=(132, 159, 158, 255), width=max(1, int(0.9 * S)))

    # river banks
    d.polygon(sc_pts([(26, 404), (170, 392), (310, 410), (250, 448), (26, 452)]),
              fill=(64, 60, 46, 255))
    d.polygon(sc_pts([(734, 402), (600, 390), (470, 408), (520, 452), (734, 456)]),
              fill=(60, 57, 45, 255))

    # Olhovy Brod house with warm window and hearth smoke
    house = [(50, 332), (56, 268), (146, 248), (178, 280), (174, 332)]
    d.polygon(sc_pts(house), fill=(84, 68, 53, 255))
    stroke_closed(d, house, (43, 35, 28, 255), 1.5)
    roof = [(38, 274), (148, 238), (192, 280), (176, 286), (146, 258), (54, 280)]
    d.polygon(sc_pts(roof), fill=(96, 70, 53, 255))
    stroke_closed(d, roof, (43, 35, 28, 255), 1.5)
    win = [(98, 288), (130, 284), (132, 314), (100, 318)]
    d.polygon(sc_pts(win), fill=(239, 196, 118, 255))
    stroke_closed(d, win, (52, 40, 29, 255), 1.4)
    d.line([(115 * S, 286 * S), (116 * S, 316 * S)], fill=(52, 40, 29, 255),
           width=max(1, int(1.2 * S)))
    d.line([(99 * S, 302 * S), (132 * S, 299 * S)], fill=(52, 40, 29, 255),
           width=max(1, int(1.2 * S)))
    # chimney smoke
    stroke_open(d, catmull([(140, 250), (150, 228), (140, 208), (154, 188),
                            (148, 164), (162, 146)], False, 10),
                (176, 170, 162, 255), 3.2)
    # mill wheel hint
    ellipse(d, 58, 362, 22, 22, outline=(70, 52, 38, 255), width=3.2)
    for k in range(4):
        a = k * math.pi / 4
        d.line([sc((58 - math.cos(a) * 18, 362 - math.sin(a) * 18)),
                sc((58 + math.cos(a) * 18, 362 + math.sin(a) * 18))],
               fill=(70, 52, 38, 255), width=max(1, int(1.8 * S)))

    # wooden bridge over the river, with courier lantern on a post
    deck = [(438, 334), (734, 322), (734, 340), (448, 350)]
    d.polygon(sc_pts(deck), fill=(93, 71, 51, 255))
    stroke_closed(d, deck, (43, 32, 23, 255), 1.6)
    for x in range(462, 730, 32):
        d.line([(x * S, 333 * S), ((x + 4) * S, 348 * S)],
               fill=(57, 43, 31, 255), width=max(1, int(1.4 * S)))
    # bridge arch
    arch = arch_poly(472, 700, 404, 364)
    d.polygon(sc_pts(arch), fill=(62, 46, 33, 255))
    d.polygon(sc_pts(arch_poly(494, 678, 404, 374)), fill=(64, 84, 88, 255))
    stroke_closed(d, arch, (40, 30, 22, 255), 1.6)
    # railing posts
    for px in (456, 520, 590, 660, 728):
        d.line([(px * S, 308 * S), (px * S, 334 * S)],
               fill=(74, 55, 39, 255), width=max(1, int(3.2 * S)))
    stroke_open(d, [(450, 310), (734, 300)], (72, 54, 38, 255), 2.6)
    # lantern post at right end
    d.line([(650 * S, 252 * S), (650 * S, 328 * S)],
           fill=(51, 39, 29, 255), width=max(1, int(4.4 * S)))
    stroke_open(d, [(650, 254), (664, 254), (664, 264)], (51, 39, 29, 255), 2.4)
    scene = paste_glow(scene, 664, 288, 84, (248, 198, 116), peak=110, power=2.1)
    d = ImageDraw.Draw(scene)
    draw_lantern(d, 664, 286, 1.15)
    # reeds and bank grass
    for gx in range(46, 220, 15):
        h = rnd.uniform(10, 24)
        stroke_open(d, [(gx, 438), (gx + rnd.uniform(-4, 4), 438 - h)],
                    (74, 80, 52, 255), 1.2)
    for gx in range(540, 720, 18):
        h = rnd.uniform(9, 20)
        stroke_open(d, [(gx, 452), (gx + rnd.uniform(-4, 4), 452 - h)],
                    (72, 78, 52, 255), 1.2)

    # ---------- human courier portrait ----------
    ink = (47, 37, 28, 255)
    # cloak shoulders
    cloak = catmull(
        [(146, 494), (176, 432), (254, 394), (336, 408), (384, 432),
         (432, 408), (506, 394), (584, 432), (612, 494)],
        True, 14,
    )
    d.polygon(sc_pts(cloak), fill=(84, 80, 58, 255))
    stroke_closed(d, cloak, ink, 2.2)
    for fold in [[(206, 488), (238, 438), (280, 414)],
                 [(552, 488), (520, 438), (480, 414)],
                 [(190, 466), (240, 454), (290, 458)]]:
        stroke_open(d, catmull(fold, False, 10), (60, 57, 41, 255), 1.5)

    # hood back
    hood = catmull(
        [(384, 130), (446, 154), (494, 214), (514, 300), (500, 388),
         (460, 448), (384, 472), (306, 448), (264, 388), (248, 300),
         (268, 214), (320, 154)],
        True, 16,
    )
    filled_gradient_shape(scene, hood, [(0.0, (118, 97, 73)), (1.0, (76, 61, 45))])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, hood, ink, 2.4)
    # hood inner shadow
    inner_hood = catmull(
        [(384, 158), (436, 182), (472, 236), (482, 312), (466, 382),
         (436, 424), (384, 442), (332, 424), (296, 382), (280, 312),
         (292, 236), (332, 182)],
        True, 14,
    )
    d.polygon(sc_pts(inner_hood), fill=(58, 45, 34, 255))

    # neck
    neck = [(348, 322), (424, 322), (438, 404), (332, 404)]
    d.polygon(sc_pts(neck), fill=(145, 108, 82, 255))

    # face
    face = catmull(
        [(388, 186), (428, 196), (454, 236), (458, 286), (446, 322),
         (420, 346), (382, 350), (344, 336), (322, 304), (316, 260),
         (330, 216), (356, 194)],
        True, 16,
    )
    filled_gradient_shape(scene, face, [
        (0.0, (201, 162, 129)),
        (0.55, (187, 145, 112)),
        (1.0, (158, 115, 87)),
    ])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, face, ink, 2.2)

    # stubble and weathering
    stubble = catmull(
        [(332, 302), (352, 316), (384, 324), (420, 320), (446, 304),
         (448, 320), (420, 344), (382, 348), (346, 336), (324, 314)],
        True, 12,
    )
    d.polygon(sc_pts(stubble), fill=(156, 119, 93, 255))
    for _ in range(34):
        x = rnd.uniform(334, 446)
        y = rnd.uniform(308, 344)
        if (x - 390) ** 2 / 80 ** 2 + (y - 326) ** 2 / 26 ** 2 < 1.0:
            rr = rnd.uniform(0.4, 0.8)
            d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                      fill=(104, 77, 58, 255))
    # forehead lines and cheek flush
    stroke_open(d, catmull([(356, 212), (386, 208), (416, 212)], False, 8),
                (154, 113, 85, 255), 1.2)
    stroke_open(d, catmull([(360, 222), (386, 219), (412, 222)], False, 8),
                (164, 123, 94, 255), 1.0)
    ellipse(d, 344, 282, 14, 9, fill=(182, 131, 106, 255))
    ellipse(d, 432, 278, 13, 8, fill=(182, 131, 106, 255))

    # hair under hood
    hair = catmull(
        [(336, 222), (334, 192), (360, 174), (398, 168), (430, 180),
         (444, 208), (436, 220), (416, 202), (390, 194), (364, 202)],
        True, 12,
    )
    d.polygon(sc_pts(hair), fill=(62, 47, 37, 255))
    stroke_closed(d, hair, ink, 1.7)
    for strand in [[(356, 190), (368, 206), (368, 220)],
                   [(388, 176), (392, 194), (390, 218)],
                   [(418, 184), (412, 202), (414, 218)]]:
        stroke_open(d, catmull(strand, False, 8), (88, 67, 52, 255), 1.2)

    # eyebrows, eyes, nose, mouth
    stroke_open(d, catmull([(342, 238), (364, 231), (382, 236)], False, 10),
                (64, 46, 34, 255), 4.0)
    stroke_open(d, catmull([(400, 235), (420, 229), (438, 236)], False, 10),
                (64, 46, 34, 255), 4.0)
    # eye whites
    ellipse(d, 362, 254, 11.5, 7.0, fill=(227, 217, 198, 255), outline=ink, width=1.5)
    ellipse(d, 416, 252, 11.5, 7.0, fill=(227, 217, 198, 255), outline=ink, width=1.5)
    for ex, ey in [(364, 254), (418, 252)]:
        ellipse(d, ex, ey, 5.4, 5.4, fill=(82, 56, 38, 255))
        ellipse(d, ex, ey, 2.4, 2.4, fill=(24, 20, 16, 255))
        ellipse(d, ex - 1.8, ey - 1.8, 1.4, 1.4, fill=(250, 243, 224, 255))
    # eyelid lines
    stroke_open(d, catmull([(350, 248), (362, 244), (374, 248)], False, 8),
                ink, 1.4)
    stroke_open(d, catmull([(404, 246), (416, 242), (428, 246)], False, 8),
                ink, 1.4)
    # nose
    stroke_open(d, catmull([(388, 248), (392, 270), (398, 288)], False, 8),
                (133, 95, 70, 255), 1.8)
    stroke_open(d, catmull([(386, 292), (394, 298), (404, 294)], False, 8),
                (67, 46, 34, 255), 1.7)
    stroke_open(d, catmull([(382, 296), (384, 302), (390, 303)], False, 6),
                (85, 59, 43, 255), 1.2)
    stroke_open(d, catmull([(404, 293), (406, 299), (401, 301)], False, 6),
                (85, 59, 43, 255), 1.2)
    # mouth
    stroke_open(d, catmull([(364, 318), (386, 322), (410, 316)], False, 10),
                (94, 57, 44, 255), 2.2)
    stroke_open(d, catmull([(372, 326), (388, 329), (404, 325)], False, 8),
                (161, 111, 90, 255), 1.5)
    # small scar on cheek
    stroke_open(d, [(340, 270), (350, 281)], (153, 103, 80, 255), 1.3)
    stroke_open(d, [(344, 271), (352, 278)], (153, 103, 80, 255), 1.1)

    # hood front rims framing the face
    rim_left = catmull(
        [(250, 286), (264, 206), (316, 152), (364, 138), (346, 174),
         (320, 226), (312, 292), (324, 358), (352, 402), (310, 398),
         (272, 344)],
        True, 12,
    )
    rim_right = catmull(
        [(516, 286), (500, 206), (448, 152), (400, 138), (420, 174),
         (446, 226), (454, 292), (442, 358), (414, 402), (456, 398),
         (494, 344)],
        True, 12,
    )
    d.polygon(sc_pts(rim_left), fill=(124, 101, 76, 255))
    stroke_closed(d, rim_left, ink, 1.8)
    d.polygon(sc_pts(rim_right), fill=(116, 94, 70, 255))
    stroke_closed(d, rim_right, ink, 1.8)
    stroke_open(d, catmull([(268, 232), (292, 176), (340, 148)], False, 10),
                (154, 127, 97, 255), 1.5)
    stroke_open(d, catmull([(498, 232), (472, 176), (424, 148)], False, 10),
                (147, 121, 92, 255), 1.5)

    # red scarf around the neck
    scarf = catmull(
        [(286, 394), (334, 378), (384, 372), (434, 378), (480, 398),
         (476, 438), (436, 464), (384, 470), (332, 462), (292, 436)],
        True, 14,
    )
    d.polygon(sc_pts(scarf), fill=(154, 74, 57, 255))
    stroke_closed(d, scarf, (62, 31, 25, 255), 2.1)
    for fold in [[(306, 404), (356, 398), (412, 402)],
                 [(316, 426), (374, 438), (438, 426)],
                 [(330, 450), (384, 456), (432, 447)]]:
        stroke_open(d, catmull(fold, False, 10), (118, 51, 40, 255), 1.5)
    # scarf tail on the left shoulder
    tail = catmull(
        [(304, 414), (268, 436), (236, 468), (216, 492), (258, 492),
         (284, 458), (326, 432)],
        True, 12,
    )
    d.polygon(sc_pts(tail), fill=(146, 68, 53, 255))
    stroke_closed(d, tail, (62, 31, 25, 255), 2.0)
    for fx in (226, 238, 250):
        stroke_open(d, [(fx, 474), (fx - 4, 492)], (62, 31, 25, 255), 1.2)

    # cord and the two pass signs: elven knot and dwarven weight
    cord_l = catmull([(354, 436), (342, 452), (332, 464)], False, 8)
    cord_r = catmull([(414, 436), (430, 452), (444, 466)], False, 8)
    stroke_open(d, cord_l, (61, 43, 31, 255), 1.6)
    stroke_open(d, cord_r, (61, 43, 31, 255), 1.6)
    scene = paste_glow(scene, 332, 466, 46, (220, 214, 180), peak=44, power=2.0)
    draw_knot_icon(d, 332, 474, 12.5)
    draw_weight_icon(d, 446, 476, 1.1)

    return scene


def legend_knot(d, cx, cy):
    draw_knot_icon(d, cx - 8, cy, 8.5, (196, 198, 190, 255), (67, 63, 53, 255))
    draw_weight_icon(d, cx + 10, cy - 1, 0.7)


def legend_courier(d, cx, cy):
    # letter and courier lamp
    env = [(cx - 17, cy - 7), (cx + 1, cy - 7), (cx + 1, cy + 8), (cx - 17, cy + 8)]
    d.polygon(sc_pts(env), fill=(232, 220, 192, 255))
    stroke_closed(d, env, (84, 68, 48, 255), 1.2)
    stroke_open(d, [(cx - 17, cy - 7), (cx - 8, cy + 1), (cx + 1, cy - 7)],
                (132, 109, 77, 255), 1.2)
    draw_lantern(d, cx + 15, cy - 1, 0.42)


def main():
    build_card(
        OUT, seed=21,
        title="ЛЮДИ",
        subtitle="ОЛЬХОВЫЙ БРОД  ·  БЕГУНЫ МОСТА",
        scene=draw_scene(),
        tags=[(42, 104, "Ольховый Брод"), (556, 104, "Лампа курьера")],
        legend_entries=[
            (legend_knot, 96, 152, "Мостовая присяга", None),
            (legend_courier, 344, 398, "Бегуны Моста", 304),
        ],
        grain_seed=20241212,
    )


if __name__ == "__main__":
    main()
