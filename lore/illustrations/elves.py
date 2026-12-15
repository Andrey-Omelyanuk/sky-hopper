#!/usr/bin/env python3
"""Эльфы Селенара: лунный диск, длинные уши, серебристые волосы."""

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
OUT = HERE / "races" / "elves.png"


def leaf(d, cx, cy, length, angle, fill=(112, 138, 115, 255),
         ink=(55, 78, 64, 255)):
    pts = catmull(
        [(0, 0), (length * 0.45, -length * 0.24), (length, 0),
         (length * 0.45, length * 0.24)],
        True, 10,
    )
    pts = rot_local(pts, cx, cy, angle)
    d.polygon(sc_pts(pts), fill=fill)
    stroke_closed(d, pts, ink, 1.0)
    tip = rot_local([(length * 0.9, 0)], cx, cy, angle)[0]
    stroke_open(d, [(cx, cy), tip], ink, 0.9)


def vine(d, pts, rnd, col=(91, 118, 95, 255)):
    smooth = catmull(pts, False, 12)
    stroke_open(d, smooth, col, 1.8)
    for i in range(5, len(smooth) - 3, 9):
        x, y = smooth[i]
        dx = smooth[i + 1][0] - smooth[i - 1][0]
        dy = smooth[i + 1][1] - smooth[i - 1][1]
        ang = math.atan2(dy, dx)
        side = -1 if (i // 9) % 2 else 1
        leaf(d, x, y, rnd.uniform(8, 12), ang + side * rnd.uniform(0.8, 1.2))


def blossom(d, cx, cy, r=7, col=(142, 102, 126, 255),
            center=(214, 190, 176, 255)):
    for k in range(5):
        a = k * math.pi * 2 / 5 + 0.3
        px = cx + math.cos(a) * r * 0.62
        py = cy + math.sin(a) * r * 0.62
        ellipse(d, px, py, r * 0.48, r * 0.40, fill=col,
                outline=(88, 61, 82, 255), width=0.8)
    ellipse(d, cx, cy, r * 0.26, r * 0.26, fill=center)


def draw_scene():
    scene = Image.new("RGBA", (CW, CH), (0, 0, 0, 255))
    d = ImageDraw.Draw(scene)
    rnd = random.Random(503)

    # night sky over Selenar
    fill_gradient(scene, 26, 88, 734, 492, [
        (0.0, (24, 37, 47)),
        (0.45, (35, 52, 61)),
        (1.0, (18, 29, 35)),
    ])
    for _ in range(70):
        x = rnd.uniform(34, 726)
        y = rnd.uniform(94, 300)
        rr = rnd.uniform(0.5, 1.4)
        col = rnd.choice([(190, 206, 205), (129, 156, 160), (224, 226, 212)])
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=rgba(col, 255))

    # terraces of Selenar
    for i, (yy, col) in enumerate([
        (352, (30, 45, 47)), (382, (35, 51, 52)), (414, (28, 42, 43)),
        (444, (23, 35, 36)),
    ]):
        pts = [(26, yy + 12)]
        for x in range(60, 735, 60):
            pts.append((x, yy + math.sin(x * 0.02 + i * 1.4) * 8))
        pts.extend([(734, yy + 12), (734, 492), (26, 492)])
        d.polygon(sc_pts(pts), fill=rgba(col, 255))
        stroke_open(d, catmull(pts[:13], False, 8), rgba(mix(col, (130, 166, 158), 0.35), 255), 1.1)
    # terrace walls with arched niches, left and right
    for x0, x1, y0 in [(28, 186, 352), (588, 732, 346)]:
        d.polygon(sc_pts([(x0, y0), (x1, y0 - 8), (x1, y0 + 64), (x0, y0 + 70)]),
                  fill=(43, 60, 61, 255))
        for k in range(3):
            ax = x0 + 26 + k * 46
            arch = arch_poly(ax, ax + 30, y0 + 52, y0 + 28)
            d.polygon(sc_pts(arch), fill=(22, 34, 36, 255))
            stroke_open(d, catmull(arch[:12], False, 6), (72, 98, 96, 255), 1.0)
    # Sleza waterfall on the right terrace
    fall = [(636, 286), (648, 286), (654, 350), (646, 420), (626, 420),
            (630, 350)]
    d.polygon(sc_pts(fall), fill=(108, 140, 144, 255))
    stroke_closed(d, fall, (56, 82, 86, 255), 1.2)
    for fx in (638, 644, 648):
        stroke_open(d, catmull([(fx, 294), (fx + 2, 350), (fx - 1, 412)], False, 10),
                    (152, 182, 181, 255), 1.1)
    pool = [(604, 430), (650, 422), (694, 430), (682, 452), (632, 458), (600, 448)]
    d.polygon(sc_pts(pool), fill=(66, 94, 98, 255))
    stroke_closed(d, pool, (39, 60, 64, 255), 1.3)
    for rx, ry in [(24, 6), (14, 3.4)]:
        ellipse(d, 650, 440, rx, ry, outline=(118, 150, 151, 255), width=1.1)
    # hanging lunar threads, upper right
    for tx, ty, ex, ey in [(566, 88, 580, 176), (604, 96, 596, 194),
                           (690, 90, 676, 162), (716, 112, 708, 206)]:
        pts = catmull([(tx, ty), ((tx + ex) / 2 + 5, (ty + ey) / 2), (ex, ey)], False, 10)
        stroke_open(d, pts, (158, 190, 188, 255), 1.1)
        ellipse(d, ex, ey, 1.8, 2.6, fill=(203, 226, 221, 255))
    scene = paste_glow(scene, 664, 280, 200, (140, 188, 184), peak=34, power=1.9)
    d = ImageDraw.Draw(scene)

    # big pale moon disk behind the head
    mx, my, mr = 390, 258, 126
    scene = paste_glow(scene, mx, my, 380, (196, 215, 212), peak=86, power=1.9)
    d = ImageDraw.Draw(scene)
    ellipse(d, mx, my, mr, mr, fill=(212, 214, 204, 255),
            outline=(113, 131, 133, 255), width=2.4)
    ellipse(d, mx, my, mr - 12, mr - 12, outline=(190, 197, 188, 255), width=1.2)
    for cx, cy, rx, ry, col in [
        (mx - 42, my - 32, 24, 17, (190, 196, 186, 255)),
        (mx + 34, my - 12, 17, 22, (196, 201, 190, 255)),
        (mx - 12, my + 46, 21, 12, (186, 193, 184, 255)),
        (mx + 52, my + 50, 12, 9, (196, 201, 190, 255)),
    ]:
        ellipse(d, cx, cy, rx, ry, fill=col)
    ellipse(d, mx - 48, my + 4, 9, 9, outline=(173, 183, 174, 255), width=1.2)

    # ---------- elf portrait ----------
    ink = (46, 56, 60, 255)
    # back hair
    hair_back = catmull(
        [(388, 146), (452, 162), (502, 210), (524, 286), (512, 370),
         (486, 438), (430, 474), (350, 470), (292, 440), (262, 372),
         (252, 286), (272, 208), (322, 160)],
        True, 16,
    )
    filled_gradient_shape(scene, hair_back, [
        (0.0, (203, 205, 201)),
        (0.55, (160, 169, 173)),
        (1.0, (117, 130, 138)),
    ])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, hair_back, ink, 2.2)

    # robe / layered linen shoulders
    robe = catmull(
        [(160, 494), (186, 438), (266, 404), (340, 420), (388, 442),
         (436, 420), (512, 404), (592, 438), (620, 494)],
        True, 14,
    )
    filled_gradient_shape(scene, robe, [(0.0, (176, 186, 184)), (1.0, (118, 136, 138))])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, robe, ink, 2.2)

    # neck
    neck = [(360, 322), (420, 322), (432, 416), (350, 416)]
    d.polygon(sc_pts(neck), fill=(151, 157, 160, 255))
    stroke_open(d, [(362, 338), (354, 410)], (112, 122, 127, 255), 1.4)
    stroke_open(d, [(418, 338), (426, 410)], (112, 122, 127, 255), 1.4)

    # long pointed ears
    ear_l = catmull(
        [(350, 240), (322, 226), (292, 202), (270, 176), (286, 214),
         (302, 246), (328, 270), (350, 274)],
        True, 12,
    )
    ear_r = catmull(
        [(430, 240), (460, 224), (492, 200), (514, 172), (500, 212),
         (482, 246), (456, 270), (430, 274)],
        True, 12,
    )
    for ear, inner in [
        (ear_l, [(342, 246), (312, 226), (286, 198), (306, 238), (332, 260)]),
        (ear_r, [(438, 246), (470, 224), (498, 194), (478, 238), (450, 260)]),
    ]:
        d.polygon(sc_pts(ear), fill=(177, 180, 181, 255))
        stroke_closed(d, ear, ink, 2.0)
        d.polygon(sc_pts(catmull(inner, True, 10)), fill=(141, 138, 151, 255))
    # small hoops / thread ring at ear
    ellipse(d, 316, 252, 4.2, 5.2, outline=(184, 198, 197, 255), width=1.2)

    # face
    face = catmull(
        [(389, 180), (420, 188), (436, 218), (438, 256), (430, 296),
         (414, 328), (389, 340), (364, 328), (348, 296), (340, 256),
         (342, 216), (358, 188)],
        True, 16,
    )
    filled_gradient_shape(scene, face, [
        (0.0, (191, 190, 187)),
        (0.55, (172, 174, 175)),
        (1.0, (141, 147, 152)),
    ])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, face, ink, 2.1)
    # cheekbone shadows
    ellipse(d, 352, 276, 12, 18, fill=(157, 159, 164, 255))
    ellipse(d, 428, 276, 12, 18, fill=(157, 159, 164, 255))
    # forehead tiny jewel mark? no, keep clean

    # silver hair front locks
    lock_l = catmull(
        [(358, 182), (336, 208), (320, 264), (310, 344), (300, 420),
         (312, 470), (340, 462), (344, 396), (348, 320), (356, 250),
         (376, 204), (386, 184)],
        True, 12,
    )
    lock_r = catmull(
        [(420, 182), (442, 206), (460, 262), (470, 342), (482, 420),
         (468, 470), (440, 462), (436, 396), (430, 320), (418, 250),
         (398, 204), (390, 184)],
        True, 12,
    )
    for lock, base in [(lock_l, (193, 197, 196)), (lock_r, (181, 188, 190))]:
        filled_gradient_shape(scene, lock, [(0.0, base), (1.0, (126, 140, 148))])
        d = ImageDraw.Draw(scene)
        stroke_closed(d, lock, ink, 1.9)

    # top hair swept from center
    top_hair = catmull(
        [(354, 196), (348, 164), (376, 144), (410, 144), (432, 164),
         (428, 198), (406, 172), (384, 168), (366, 180)],
        True, 12,
    )
    d.polygon(sc_pts(top_hair), fill=(198, 201, 198, 255))
    stroke_closed(d, top_hair, ink, 1.8)
    for strand in [
        [(360, 180), (382, 154), (412, 154)],
        [(372, 190), (392, 164), (424, 170)],
        [(388, 148), (390, 176)],
    ]:
        stroke_open(d, catmull(strand, False, 8), (146, 156, 160, 255), 1.2)

    # hair strand lines
    for strand in [
        [(330, 250), (322, 330), (316, 420)],
        [(342, 270), (338, 350), (332, 444)],
        [(458, 250), (464, 334), (470, 424)],
        [(448, 274), (452, 356), (458, 446)],
    ]:
        stroke_open(d, catmull(strand, False, 10), (122, 137, 145, 255), 1.2)

    # thin braid with thread rings on the right
    braid_ctrl = [(466, 264), (490, 320), (502, 382), (496, 436), (480, 464)]
    poly, braid_centers, _, _, _ = curve_widths(braid_ctrl, [11, 10, 9, 8, 5], 14)
    d.polygon(sc_pts(poly), fill=(168, 178, 181, 255))
    stroke_closed(d, poly, ink, 1.4)
    for idx in (14, 28, 42):
        if idx < len(braid_centers):
            x, y = braid_centers[idx]
            ellipse(d, x, y, 2.2, 5.2, fill=(205, 220, 218, 255),
                    outline=(88, 108, 112, 255), width=0.9)
    # plum blossoms in hair
    blossom(d, 322, 348, 8.5)
    blossom(d, 306, 380, 7.0)
    blossom(d, 480, 300, 7.5)
    # leaves along the braid
    leaf(d, 492, 350, 12, 0.4)
    leaf(d, 500, 394, 11, 2.6)

    # eyebrows, moonstone eyes, nose, mouth
    stroke_open(d, catmull([(346, 236), (366, 228), (384, 231)], False, 10),
                (104, 112, 118, 255), 2.6)
    stroke_open(d, catmull([(396, 231), (414, 226), (434, 234)], False, 10),
                (104, 112, 118, 255), 2.6)
    for ex, ey, rx in [(364, 252, 11.0), (416, 251, 11.0)]:
        ellipse(d, ex, ey, rx, 6.6, fill=(224, 228, 222, 255), outline=ink, width=1.4)
        ellipse(d, ex, ey, 5.6, 5.6, fill=(178, 208, 211, 255))
        ellipse(d, ex, ey, 4.4, 4.4, fill=(204, 228, 228, 255))
        ellipse(d, ex, ey, 2.3, 2.3, fill=(32, 40, 43, 255))
        ellipse(d, ex - 1.7, ey - 1.7, 1.2, 1.2, fill=(248, 250, 240, 255))
        stroke_open(d, catmull([(ex - rx, ey - 2), (ex, ey - 7), (ex + rx, ey - 2)], False, 8),
                    ink, 1.4)
    # slender nose
    stroke_open(d, catmull([(388, 244), (391, 268), (395, 286)], False, 8),
                (130, 134, 140, 255), 1.6)
    stroke_open(d, catmull([(385, 290), (391, 295), (400, 292)], False, 8),
                (74, 78, 86, 255), 1.4)
    # mouth
    stroke_open(d, catmull([(370, 312), (388, 315), (408, 311)], False, 10),
                (108, 88, 102, 255), 2.0)
    stroke_open(d, catmull([(378, 320), (389, 323), (400, 320)], False, 8),
                (165, 148, 160, 255), 1.3)

    # layered linen collar
    for pts, col in [
        ([(300, 420), (388, 462), (470, 418), (486, 448), (390, 494), (284, 450)],
         (194, 200, 194, 255)),
        ([(330, 402), (388, 436), (444, 400), (456, 426), (388, 464), (318, 428)],
         (162, 178, 176, 255)),
    ]:
        layer = catmull(pts, True, 12)
        d.polygon(sc_pts(layer), fill=col)
        stroke_closed(d, layer, (74, 91, 95, 255), 1.5)
    # stitched seam lines
    for seam in [[(310, 438), (388, 478), (468, 436)],
                 [(340, 420), (388, 450), (438, 418)]]:
        stroke_open(d, catmull(seam, False, 10), (108, 127, 130, 255), 1.0)

    # river-stone brooch
    scene = paste_glow(scene, 388, 452, 60, (196, 224, 220), peak=40, power=2.0)
    d = ImageDraw.Draw(scene)
    ellipse(d, 388, 452, 13, 10, fill=(126, 155, 160, 255),
            outline=(49, 66, 70, 255), width=1.8)
    ellipse(d, 386, 449, 6.5, 3.8, fill=(190, 214, 212, 255))
    stroke_open(d, [(388, 436), (388, 424)], (74, 91, 95, 255), 1.3)

    # living vines over the shoulders
    vine(d, [(170, 482), (232, 438), (304, 418), (350, 440)], rnd)
    vine(d, [(604, 478), (562, 440), (512, 422), (474, 438)], rnd)

    # shallow bowl of water and slender hand with thread rings
    bowl_cx, bowl_cy = 552, 438
    ellipse(d, bowl_cx, bowl_cy + 8, 48, 11, fill=(66, 87, 92, 255))
    bowl = catmull(
        [(504, 432), (520, 446), (552, 452), (586, 446), (602, 432),
         (586, 438), (552, 442), (520, 438)],
        True, 12,
    )
    d.polygon(sc_pts(bowl), fill=(154, 176, 174, 255))
    stroke_closed(d, bowl, (49, 65, 68, 255), 1.7)
    ellipse(d, bowl_cx, bowl_cy - 1, 49, 12, fill=(135, 166, 166, 255),
            outline=(49, 65, 68, 255), width=1.6)
    ellipse(d, bowl_cx, bowl_cy - 1, 41, 8, fill=(188, 212, 208, 255))
    # reflected moon in water
    ellipse(d, bowl_cx - 4, bowl_cy - 1, 12, 3.6, fill=(235, 232, 216, 255))
    ellipse(d, bowl_cx - 4, bowl_cy - 1, 6, 2.0, fill=(216, 218, 208, 255))
    # hand cradling the bowl from the right
    hand = catmull(
        [(628, 494), (604, 470), (584, 452), (566, 440), (560, 446),
         (570, 460), (548, 456), (536, 452), (534, 460), (558, 472),
         (576, 478), (592, 494)],
        True, 12,
    )
    d.polygon(sc_pts(hand), fill=(170, 174, 176, 255))
    stroke_closed(d, hand, ink, 1.8)
    for fx, fy in [(566, 447), (552, 454), (572, 462)]:
        stroke_open(d, [(fx, fy - 3), (fx + 5, fy + 4)], (111, 122, 128, 255), 1.1)
    # thread rings on fingers
    for rx, ry in [(562, 448), (550, 455), (570, 463)]:
        ellipse(d, rx, ry, 4.2, 2.6, outline=(205, 222, 219, 255), width=1.3)
        ellipse(d, rx, ry, 2.4, 1.4, outline=(132, 160, 160, 255), width=0.8)
    # sleeve cuff
    cuff = catmull(
        [(604, 494), (590, 470), (602, 458), (620, 468), (632, 494)],
        True, 10,
    )
    d.polygon(sc_pts(cuff), fill=(132, 148, 148, 255))
    stroke_closed(d, cuff, ink, 1.7)

    return scene


def legend_thread(d, cx, cy):
    # spool of pale lunar thread
    spool = [(cx - 11, cy - 10), (cx + 5, cy - 10), (cx + 5, cy + 10), (cx - 11, cy + 10)]
    d.polygon(sc_pts(spool), fill=(196, 216, 212, 255))
    stroke_closed(d, spool, (70, 88, 90, 255), 1.3)
    for yy in (-6, -2, 2, 6):
        d.line([((cx - 9) * S, (cy + yy) * S), ((cx + 3) * S, (cy + yy) * S)],
               fill=(112, 140, 140, 255), width=max(1, int(0.9 * S)))
    ellipse(d, cx - 11, cy, 3.0, 11, fill=(106, 100, 84, 255),
            outline=(58, 51, 40, 255), width=1.1)
    stroke_open(d, catmull([(cx + 5, cy - 4), (cx + 16, cy - 10), (cx + 22, cy - 16)], False, 8),
                (152, 182, 180, 255), 1.3)


def legend_wreath(d, cx, cy):
    col = (98, 124, 102, 255)
    ink = (55, 78, 64, 255)
    ellipse(d, cx, cy, 13, 13, outline=col, width=2.4)
    for k in range(6):
        a = k * math.pi * 2 / 6 + 0.2
        px = cx + math.cos(a) * 13
        py = cy + math.sin(a) * 13
        leaf(d, px, py, 8, a + 0.8, (132, 156, 131, 255), ink)
    ellipse(d, cx, cy, 3.0, 3.0, fill=(188, 204, 194, 255))


def main():
    build_card(
        OUT, seed=23,
        title="ЭЛЬФЫ",
        subtitle="СЕЛЕНАР  ·  ЛУННАЯ НИТЬ",
        scene=draw_scene(),
        tags=[(42, 104, "Селенар"), (556, 104, "Тихая Луна")],
        legend_entries=[
            (legend_thread, 92, 148, "Лунная нить", None),
            (legend_wreath, 356, 414, "Круг Ветвей", 312),
        ],
        grain_seed=20241213,
    )


if __name__ == "__main__":
    main()
