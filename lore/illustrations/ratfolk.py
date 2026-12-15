#!/usr/bin/env python3
"""Крысолюди Низкого рынка: морда, усы, костяные бирки и слоистое пальто."""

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
OUT = HERE / "races" / "ratfolk.png"


def draw_lantern(d, cx, cy, s=1.0):
    stroke_open(d, [(cx, cy - 22 * s), (cx, cy - 14 * s)], (44, 34, 25, 255), 2.0)
    cap = [(cx - 8 * s, cy - 14 * s), (cx + 8 * s, cy - 14 * s),
           (cx + 10 * s, cy - 8 * s), (cx - 10 * s, cy - 8 * s)]
    d.polygon(sc_pts(cap), fill=(88, 66, 46, 255))
    stroke_closed(d, cap, (37, 29, 22, 255), 1.3)
    body = [(cx - 7 * s, cy - 8 * s), (cx + 7 * s, cy - 8 * s),
            (cx + 6 * s, cy + 9 * s), (cx - 6 * s, cy + 9 * s)]
    d.polygon(sc_pts(body), fill=(240, 194, 112, 255))
    stroke_closed(d, body, (42, 33, 24, 255), 1.4)
    ellipse(d, cx, cy + 1 * s, 3.0 * s, 5.0 * s, fill=(255, 236, 182, 255))
    stroke_open(d, [(cx - 3.6 * s, cy - 4 * s), (cx - 3.6 * s, cy + 7 * s)],
                (48, 37, 27, 255), 1.0)
    stroke_open(d, [(cx + 3.6 * s, cy - 4 * s), (cx + 3.6 * s, cy + 7 * s)],
                (48, 37, 27, 255), 1.0)


def draw_bone_tag(d, cx, cy, w, h, angle, ink=(68, 54, 39, 255)):
    tag = rot_local([(-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2)],
                    cx, cy, angle)
    d.polygon(sc_pts(tag), fill=(220, 208, 180, 255))
    stroke_closed(d, tag, ink, 1.3)
    # hole and notches
    hole = rot_local([(0, -h / 2 + 3)], cx, cy, angle)[0]
    ellipse(d, hole[0], hole[1], 1.4, 1.4, fill=ink)
    for k in range(2):
        yy = 1 + k * 4
        p0, p1 = rot_local([(-w * 0.28, yy), (w * 0.22, yy)], cx, cy, angle)
        stroke_open(d, [p0, p1], (104, 84, 58, 255), 1.0)
    stroke_open(d, rot_local([(-w * 0.2, -1), (w * 0.16, -1)], cx, cy, angle),
                (104, 84, 58, 255), 1.0)


def draw_scene():
    scene = Image.new("RGBA", (CW, CH), (0, 0, 0, 255))
    d = ImageDraw.Draw(scene)
    rnd = random.Random(907)

    # Low Market interior
    fill_gradient(scene, 26, 88, 734, 492, [
        (0.0, (52, 39, 30)),
        (0.5, (65, 46, 34)),
        (1.0, (36, 27, 22)),
    ])
    scene = paste_glow(scene, 176, 236, 280, (238, 170, 90), peak=64, power=1.9)
    scene = paste_glow(scene, 652, 300, 260, (236, 168, 90), peak=52, power=1.9)
    d = ImageDraw.Draw(scene)

    # brick wall
    for row, y in enumerate(range(96, 360, 22)):
        x = 26 - (24 if row % 2 else 0)
        while x < 734:
            col = rnd.choice([(78, 53, 39), (62, 44, 34), (90, 60, 42)])
            if rnd.random() < 0.4:
                d.rectangle([(x + 1) * S, (y + 1) * S, (x + 47) * S, (y + 21) * S],
                            fill=rgba(col, 255))
            x += 48
        d.line([(26 * S, (y + 22) * S), (734 * S, (y + 22) * S)],
               fill=(43, 31, 24, 255), width=max(1, int(1.1 * S)))
        x = 26 - (24 if row % 2 else 0)
        while x < 734:
            d.line([(x * S, y * S), (x * S, (y + 22) * S)],
                   fill=(43, 31, 24, 255), width=max(1, int(1.1 * S)))
            x += 48

    # arch on the left
    outer_left = arch_poly(26, 236, 458, 340)
    d.polygon(sc_pts(outer_left), fill=(96, 67, 46, 255))
    inner_left = arch_poly(46, 216, 458, 350)
    d.polygon(sc_pts(inner_left), fill=(49, 33, 24, 255))
    stroke_open(d, catmull(inner_left[:22], False, 6), (146, 102, 66, 255), 1.8)
    # crates/sacks silhouettes inside the left arch
    d.polygon(sc_pts([(66, 396), (124, 390), (130, 448), (70, 452)]),
              fill=(73, 51, 36, 255))
    stroke_closed(d, [(66, 396), (124, 390), (130, 448), (70, 452)],
                  (39, 28, 20, 255), 1.4)
    d.line([(70 * S, 424 * S), (127 * S, 419 * S)], fill=(45, 32, 23, 255),
           width=max(1, int(1.2 * S)))
    d.polygon(sc_pts([(126, 414), (178, 410), (182, 452), (130, 456)]),
              fill=(66, 46, 33, 255))
    stroke_closed(d, [(126, 414), (178, 410), (182, 452), (130, 456)],
                  (39, 28, 20, 255), 1.4)
    # hanging rope with lamps
    rope = catmull([(250, 112), (360, 132), (500, 126), (700, 140)], False, 14)
    stroke_open(d, rope, (77, 59, 43, 255), 1.6)
    for lx, ly, s in [(300, 132, 0.85), (662, 140, 0.95)]:
        stroke_open(d, [(lx, ly), (lx, ly + 12)], (55, 41, 30, 255), 1.4)
        scene = paste_glow(scene, lx, ly + 32, 90, (246, 196, 112), peak=76, power=2.0)
        d = ImageDraw.Draw(scene)
        draw_lantern(d, lx, ly + 30, s)

    # crates on the right background
    crate = [(612, 354), (710, 348), (714, 446), (616, 452)]
    d.polygon(sc_pts(crate), fill=(103, 73, 47, 255))
    stroke_closed(d, crate, (44, 32, 22, 255), 1.6)
    for yy in (380, 412):
        d.line([(616 * S, yy * S), (712 * S, (yy - 3) * S)],
               fill=(61, 43, 29, 255), width=max(1, int(1.4 * S)))
    d.line([(620 * S, 360 * S), (706 * S, 444 * S)],
           fill=(64, 45, 30, 255), width=max(1, int(2.0 * S)))
    d.polygon(sc_pts([(590, 324), (668, 320), (672, 366), (594, 370)]),
              fill=(116, 82, 53, 255))
    stroke_closed(d, [(590, 324), (668, 320), (672, 366), (594, 370)],
                  (44, 32, 22, 255), 1.5)
    # straw/grain spills
    for _ in range(16):
        x = rnd.uniform(512, 604)
        y = rnd.uniform(430, 456)
        d.line([sc((x, y)), sc((x + rnd.uniform(-7, 7), y + rnd.uniform(-4, 4)))],
               fill=(186, 154, 96, 255), width=max(1, int(1.2 * S)))

    # hanging dried mushrooms upper right
    for mx, my in [(556, 150), (574, 160), (548, 166)]:
        stroke_open(d, [(mx, my - 16), (mx, my - 2)], (64, 48, 34, 255), 1.3)
        ellipse(d, mx, my, 8, 4.5, fill=(134, 96, 70, 255),
                outline=(58, 40, 29, 255), width=1.1)

    # ---------- ratfolk portrait ----------
    ink = (42, 33, 27, 255)
    # coat shoulders
    coat = catmull(
        [(118, 494), (154, 434), (244, 398), (326, 392), (390, 410),
         (458, 392), (540, 398), (626, 436), (664, 494)],
        True, 14,
    )
    filled_gradient_shape(scene, coat, [(0.0, (108, 74, 68)), (1.0, (66, 47, 46))])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, coat, ink, 2.3)
    # coat seams and patches
    for seam in [[(172, 486), (208, 444), (262, 424)],
                 [(612, 486), (576, 446), (524, 426)]]:
        stroke_open(d, catmull(seam, False, 10), (49, 34, 31, 255), 1.6)
    patch = [(206, 442), (252, 426), (270, 460), (222, 478)]
    d.polygon(sc_pts(patch), fill=(112, 98, 66, 255))
    stroke_closed(d, patch, (48, 39, 26, 255), 1.4)
    for sx, sy in [(212, 446), (248, 432), (262, 456), (226, 474)]:
        d.line([sc((sx - 2, sy - 2)), sc((sx + 3, sy + 3))], fill=(194, 174, 130, 255),
               width=max(1, int(1.1 * S)))
    # high fur collar
    collar = catmull(
        [(266, 382), (316, 356), (382, 368), (444, 354), (496, 384),
         (512, 436), (456, 466), (382, 476), (308, 462), (250, 434)],
        True, 14,
    )
    d.polygon(sc_pts(collar), fill=(126, 108, 88, 255))
    stroke_closed(d, collar, ink, 2.0)
    for fx in range(280, 500, 22):
        yy = 460 + math.sin(fx * 0.08) * 6
        stroke_open(d, [(fx, yy - 10), (fx + 3, yy + 6)], (158, 138, 114, 255), 1.2)

    # chest fur and neck
    chest = catmull(
        [(328, 330), (450, 336), (472, 420), (398, 456), (312, 424)],
        True, 12,
    )
    d.polygon(sc_pts(chest), fill=(194, 178, 156, 255))
    stroke_closed(d, chest, ink, 1.8)
    for fx in range(344, 460, 18):
        stroke_open(d, [(fx, 356), (fx - 4, 410)], (160, 142, 120, 255), 1.2)

    # ears behind the head
    ear_l = catmull(
        [(304, 196), (288, 148), (302, 116), (332, 122), (348, 156),
         (346, 196)],
        True, 12,
    )
    ear_r = catmull(
        [(414, 190), (432, 144), (458, 116), (482, 130), (478, 166),
         (456, 200)],
        True, 12,
    )
    for ear, inner in [
        (ear_l, [(306, 186), (300, 148), (312, 128), (330, 140), (336, 178)]),
        (ear_r, [(422, 184), (436, 146), (458, 128), (468, 144), (452, 184)]),
    ]:
        d.polygon(sc_pts(ear), fill=(126, 108, 96, 255))
        stroke_closed(d, ear, ink, 2.0)
        d.polygon(sc_pts(catmull(inner, True, 10)), fill=(128, 96, 94, 255))
    # notch in the right ear
    d.polygon(sc_pts([(462, 136), (474, 130), (468, 146)]), fill=(49, 36, 29, 255))

    # head: long muzzle facing right
    head = catmull(
        [(374, 162), (416, 170), (444, 194), (454, 224), (480, 246),
         (502, 266), (512, 286), (504, 306), (480, 320), (448, 330),
         (402, 336), (358, 328), (322, 306), (300, 270), (296, 228),
         (316, 190), (342, 168)],
        True, 16,
    )
    filled_gradient_shape(scene, head, [
        (0.0, (152, 136, 120)),
        (0.55, (130, 114, 100)),
        (1.0, (100, 86, 76)),
    ])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, head, ink, 2.2)
    # lighter muzzle and cheek
    muzzle = catmull(
        [(420, 250), (462, 258), (496, 274), (508, 290), (498, 306),
         (470, 318), (436, 318), (408, 302), (400, 274)],
        True, 14,
    )
    d.polygon(sc_pts(muzzle), fill=(203, 188, 168, 255))
    # darker mask around the eyes
    ellipse(d, 364, 246, 28, 22, fill=(112, 98, 88, 255))
    ellipse(d, 430, 244, 24, 20, fill=(112, 98, 88, 255))
    # fur strokes on cheeks and forehead
    for _ in range(38):
        x = rnd.uniform(308, 484)
        y = rnd.uniform(180, 324)
        if (x - 398) ** 2 / 122 ** 2 + (y - 250) ** 2 / 96 ** 2 < 1.05:
            dx = rnd.uniform(3, 8) * (1 if x > 380 else -1)
            dy = rnd.uniform(-3, 3)
            col = rnd.choice([(154, 138, 122), (104, 90, 80), (184, 168, 148)])
            stroke_open(d, [(x, y), (x + dx, y + dy)], col, 1.0)
    # cheek fluff tufts
    for tx, ty, dx, dy in [(304, 284, -12, 4), (316, 304, -10, 6),
                           (454, 190, 9, -7), (440, 174, 6, -9)]:
        d.polygon(sc_pts([(tx, ty), (tx + dx, ty + dy), (tx + 4, ty + 5)]),
                  fill=(140, 124, 108, 255))

    # forehead fur tuft
    tuft = catmull(
        [(352, 180), (368, 158), (390, 150), (410, 162), (422, 182),
         (398, 172), (374, 176)],
        True, 10,
    )
    d.polygon(sc_pts(tuft), fill=(135, 120, 106, 255))
    stroke_closed(d, tuft, ink, 1.6)

    # eyes: dark, clever, bright glint
    for ex, ey in [(366, 244), (430, 242)]:
        ellipse(d, ex, ey, 17.5, 12.5, fill=(46, 36, 29, 255))
        ellipse(d, ex, ey, 13.6, 10.0, fill=(214, 196, 164, 255))
        ellipse(d, ex, ey, 8.8, 8.2, fill=(96, 66, 40, 255))
        ellipse(d, ex, ey, 4.0, 5.0, fill=(22, 17, 13, 255))
        ellipse(d, ex - 3.0, ey - 3.0, 2.2, 2.2, fill=(252, 245, 224, 255))
        stroke_open(d, catmull([(ex - 16, ey - 5), (ex, ey - 13), (ex + 16, ey - 5)], False, 8),
                    ink, 1.8)
    # brow tufts
    stroke_open(d, catmull([(340, 224), (364, 216), (388, 220)], False, 8),
                (84, 70, 58, 255), 3.8)
    stroke_open(d, catmull([(408, 218), (430, 214), (452, 224)], False, 8),
                (84, 70, 58, 255), 3.8)

    # nose
    ellipse(d, 508, 291, 9.0, 7.0, fill=(154, 102, 94, 255),
            outline=ink, width=1.8)
    ellipse(d, 506, 288, 3.4, 2.4, fill=(222, 176, 160, 255))
    ellipse(d, 503, 294, 2.4, 1.8, fill=(70, 42, 40, 255))
    ellipse(d, 514, 293, 2.0, 1.6, fill=(70, 42, 40, 255))

    # mouth and incisors
    stroke_open(d, catmull([(500, 303), (482, 313), (458, 319), (440, 322)], False, 10),
                (62, 42, 34, 255), 2.2)
    for tx, ty, w, h in [(486, 304, 8, 12), (474, 309, 8, 11)]:
        tooth = [(tx, ty), (tx + w, ty - 1), (tx + w - 1, ty + h), (tx + 1, ty + h)]
        d.polygon(sc_pts(tooth), fill=(242, 234, 210, 255))
        stroke_closed(d, tooth, (96, 79, 58, 255), 1.1)
    # slight smile crease
    stroke_open(d, catmull([(450, 322), (462, 328), (478, 325)], False, 6),
                (96, 76, 62, 255), 1.2)

    # whiskers
    for start, end, sag in [
        ((496, 286), (568, 268), -8),
        ((502, 294), (582, 292), -2),
        ((494, 302), (566, 316), 6),
        ((482, 310), (548, 338), 8),
        ((476, 290), (540, 262), -7),
        ((466, 306), (524, 344), 10),
    ]:
        mid = ((start[0] + end[0]) / 2, (start[1] + end[1]) / 2 + sag)
        stroke_open(d, catmull([start, mid, end], False, 10), (236, 226, 204, 255), 1.35)
    # shorter dark whiskers near cheek
    for start, end in [((330, 300), (296, 322)), ((336, 312), (306, 342))]:
        stroke_open(d, catmull([start, ((start[0] + end[0]) / 2, start[1] + 4), end], False, 8),
                    (210, 192, 168, 255), 1.1)

    # lapels and pocket layers
    lapel_l = [(276, 386), (342, 420), (380, 472), (330, 486), (268, 432)]
    lapel_r = [(486, 386), (432, 420), (396, 470), (448, 486), (506, 432)]
    for lap, col in [(lapel_l, (92, 65, 60, 255)), (lapel_r, (86, 60, 56, 255))]:
        d.polygon(sc_pts(lap), fill=col)
        stroke_closed(d, lap, ink, 1.8)
    # big pockets with flaps
    for px, py in [(270, 444), (478, 442)]:
        pocket = [(px, py), (px + 52, py - 4), (px + 54, py + 32), (px + 2, py + 36)]
        d.polygon(sc_pts(pocket), fill=(78, 56, 52, 255))
        stroke_closed(d, pocket, ink, 1.7)
        flap = [(px - 3, py - 2), (px + 55, py - 6), (px + 52, py + 8), (px - 1, py + 12)]
        d.polygon(sc_pts(flap), fill=(112, 82, 74, 255))
        stroke_closed(d, flap, ink, 1.5)
        ellipse(d, px + 26, py + 5, 2.2, 2.2, fill=(200, 174, 128, 255),
                outline=(56, 42, 30, 255), width=0.8)
    # rolled map in the right pocket
    roll = [(508, 438), (556, 418), (566, 434), (518, 456)]
    d.polygon(sc_pts(roll), fill=(226, 214, 186, 255))
    stroke_closed(d, roll, (84, 68, 48, 255), 1.4)
    ellipse(d, 562, 426, 6.5, 10.0, fill=(210, 196, 166, 255),
            outline=(84, 68, 48, 255), width=1.2)
    ellipse(d, 562, 426, 2.4, 5.0, fill=(128, 104, 72, 255))
    stroke_open(d, [(528, 430), (544, 438)], (158, 86, 66, 255), 1.5)

    # small lamp clipped to the left lapel
    scene = paste_glow(scene, 302, 428, 80, (246, 196, 112), peak=76, power=2.0)
    d = ImageDraw.Draw(scene)
    draw_lantern(d, 302, 432, 0.72)
    stroke_open(d, [(302, 420), (302, 396)], (56, 42, 30, 255), 1.5)

    # bone tags on cords across the chest
    for cord in [[(366, 392), (356, 430), (348, 454)],
                 [(372, 392), (386, 438), (402, 462)],
                 [(376, 392), (414, 430), (436, 450)]]:
        stroke_open(d, catmull(cord, False, 8), (64, 47, 34, 255), 1.6)
    draw_bone_tag(d, 344, 458, 16, 27, -0.24)
    draw_bone_tag(d, 404, 466, 18, 30, 0.10)
    draw_bone_tag(d, 438, 450, 14, 24, 0.34)
    ellipse(d, 382, 450, 3.4, 3.4, fill=(154, 76, 58, 255),
            outline=(64, 36, 28, 255), width=1.0)

    # clawed hand holding the map at lower right
    sleeve = catmull(
        [(590, 494), (578, 454), (602, 438), (634, 450), (648, 494)],
        True, 10,
    )
    d.polygon(sc_pts(sleeve), fill=(84, 60, 56, 255))
    stroke_closed(d, sleeve, ink, 1.9)
    hand = catmull(
        [(544, 456), (568, 446), (594, 452), (602, 470), (584, 486),
         (560, 486), (544, 472)],
        True, 10,
    )
    d.polygon(sc_pts(hand), fill=(146, 130, 114, 255))
    stroke_closed(d, hand, ink, 1.8)
    for fx, fy, dx, dy in [(552, 462, -14, 5), (558, 474, -15, 11), (574, 480, 8, 12)]:
        claw = [(fx, fy), (fx + dx, fy + dy), (fx + dx + 2, fy + dy + 4), (fx + 2, fy + 4)]
        d.polygon(sc_pts(claw), fill=(52, 42, 34, 255))
        ellipse(d, fx + dx, fy + dy + 2, 2.0, 1.8, fill=(196, 180, 156, 255))

    return scene


def legend_ratfolk(d, cx, cy):
    # small furry head with ears and whiskers
    ink = (52, 40, 32, 255)
    for ex in (cx - 11, cx + 11):
        ellipse(d, ex, cy - 11, 7.0, 9.0, fill=(132, 114, 98, 255),
                outline=ink, width=1.3)
        ellipse(d, ex, cy - 11, 3.4, 5.0, fill=(144, 104, 102, 255))
    head = catmull(
        [(cx - 14, cy), (cx - 10, cy - 8), (cx, cy - 10), (cx + 12, cy - 5),
         (cx + 18, cy + 2), (cx + 11, cy + 9), (cx, cy + 12), (cx - 10, cy + 9)],
        True, 10,
    )
    d.polygon(sc_pts(head), fill=(152, 136, 120, 255))
    stroke_closed(d, head, ink, 1.4)
    ellipse(d, cx + 17, cy + 2, 2.8, 2.4, fill=(154, 102, 94, 255),
            outline=ink, width=0.8)
    ellipse(d, cx + 2, cy - 1, 2.2, 2.2, fill=(32, 24, 18, 255))
    for side in (-1, 1):
        stroke_open(d, [(cx + 12, cy + 3), (cx + 12 + side * 12, cy + 2 + side * 5)],
                    (224, 214, 192, 255), 1.0)


def legend_song(d, cx, cy):
    col = (104, 82, 62, 255)
    for r in (9, 15, 21):
        pts = [(cx - 10 + math.cos(a) * r, cy + 2 + math.sin(a) * r * 0.72)
               for a in (-0.85, -0.42, 0.0, 0.42, 0.85)]
        stroke_open(d, pts, col, 1.7)
    ellipse(d, cx + 5, cy + 5, 3.4, 2.4, fill=col)
    stroke_open(d, [(cx + 8, cy + 4), (cx + 8, cy - 11)], col, 1.6)
    stroke_open(d, catmull([(cx + 8, cy - 11), (cx + 14, cy - 9), (cx + 13, cy - 5)], False, 6),
                col, 1.5)


def main():
    build_card(
        OUT, seed=31,
        title="КРЫСОЛЮДИ",
        subtitle="НИЗКИЙ РЫНОК  ·  МАТЬ-НОРА",
        scene=draw_scene(),
        tags=[(42, 104, "Низкий рынок"), (552, 104, "Долг Норы")],
        legend_entries=[
            (legend_ratfolk, 92, 140, "Крысолюди", None),
            (legend_song, 338, 382, "Норные песни", 304),
        ],
        grain_seed=20241217,
    )


if __name__ == "__main__":
    main()
