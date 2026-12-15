#!/usr/bin/env python3
"""Гоблины Глубины: большие уши, острые зубы, эхо-рожок и меловые метки."""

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
OUT = HERE / "races" / "goblins.png"


def chalk_mark(d, pts, width=2.4, col=(226, 224, 210, 255), rnd=None):
    if len(pts) > 2:
        pts = catmull(pts, False, 10)
    d.line(sc_pts(pts), fill=col, width=max(1, int(round(width * S))), joint="curve")
    if rnd:
        for x, y in pts[::2]:
            rr = rnd.uniform(0.4, 0.9)
            ox, oy = rnd.uniform(-1.4, 1.4), rnd.uniform(-1.4, 1.4)
            d.ellipse([(x + ox - rr) * S, (y + oy - rr) * S,
                       (x + ox + rr) * S, (y + oy + rr) * S], fill=col)


def mushroom(d, cx, cy, s=1.0, cap=(152, 102, 72, 255),
             stem=(208, 194, 164, 255), ink=(61, 43, 31, 255)):
    stem_pts = [(cx - 3 * s, cy + 10 * s), (cx - 2 * s, cy),
                (cx + 2 * s, cy), (cx + 3 * s, cy + 10 * s)]
    d.polygon(sc_pts(stem_pts), fill=stem)
    stroke_closed(d, stem_pts, ink, 1.2)
    cap_pts = catmull(
        [(cx - 12 * s, cy + 1 * s), (cx - 9 * s, cy - 7 * s), (cx, cy - 11 * s),
         (cx + 9 * s, cy - 7 * s), (cx + 12 * s, cy + 1 * s), (cx, cy + 3 * s)],
        True, 12,
    )
    d.polygon(sc_pts(cap_pts), fill=cap)
    stroke_closed(d, cap_pts, ink, 1.4)
    for dx, dy in [(-5, -4), (0, -6), (5, -3)]:
        ellipse(d, cx + dx * s, cy + dy * s, 1.5 * s, 1.5 * s, fill=(222, 202, 170, 255))


def draw_scene():
    scene = Image.new("RGBA", (CW, CH), (0, 0, 0, 255))
    d = ImageDraw.Draw(scene)
    rnd = random.Random(701)

    # damp tunnel of the Depths
    fill_gradient(scene, 26, 88, 734, 492, [
        (0.0, (31, 42, 40)),
        (0.5, (25, 35, 34)),
        (1.0, (16, 23, 23)),
    ])
    scene = paste_glow(scene, 262, 190, 250, (156, 182, 140), peak=30, power=1.8)
    scene = paste_glow(scene, 560, 300, 360, (186, 200, 158), peak=32, power=1.8)
    d = ImageDraw.Draw(scene)

    # rough tunnel rock
    for rock in [
        [(26, 88), (150, 88), (120, 168), (60, 204), (26, 200)],
        [(26, 330), (80, 306), (112, 348), (92, 420), (26, 446)],
        [(734, 88), (630, 88), (654, 160), (706, 196), (734, 190)],
        [(734, 378), (686, 352), (662, 408), (684, 466), (734, 472)],
    ]:
        d.polygon(sc_pts(rock), fill=(23, 32, 31, 255))
        stroke_closed(d, rock, (14, 21, 21, 255), 1.3)
    # strata and cracks
    for yy, x0, x1 in [(150, 40, 220), (310, 52, 206), (390, 600, 720)]:
        stroke_open(d, catmull([(x0, yy), ((x0 + x1) / 2, yy - 8), (x1, yy + 4)], False, 10),
                    (48, 62, 58, 255), 1.5)
    for crack in [[(618, 210), (630, 242), (620, 270), (634, 300)],
                  [(72, 230), (86, 256), (78, 288)]]:
        stroke_open(d, crack, (13, 19, 19, 255), 1.5)

    # old gnomish ventilation grate in the left wall
    grate = [(60, 132), (150, 136), (152, 236), (62, 232)]
    d.polygon(sc_pts(grate), fill=(34, 38, 36, 255))
    stroke_closed(d, grate, (18, 22, 21, 255), 2.0)
    for gx in range(74, 148, 12):
        d.line([(gx * S, 140 * S), ((gx + 2) * S, 230 * S)],
               fill=(16, 20, 20, 255), width=max(1, int(3.0 * S)))
        d.line([((gx + 1) * S, 142 * S), ((gx + 3) * S, 228 * S)],
               fill=(62, 74, 66, 255), width=max(1, int(0.9 * S)))
    ellipse(d, 90, 148, 2.0, 2.0, fill=(96, 88, 66, 255))
    ellipse(d, 140, 150, 2.0, 2.0, fill=(96, 88, 66, 255))

    # chalk marks on the wall
    rnd_chalk = random.Random(71)
    chalk_col = (222, 222, 208, 255)
    for x, y0, y1 in [(182, 196, 232), (192, 192, 230), (202, 198, 234)]:
        chalk_mark(d, [(x, y0), (x - 0.6, y1)], 2.4, chalk_col, rnd_chalk)
    chalk_mark(d, [(174, 216), (192, 214), (210, 213)], 2.2, chalk_col, rnd_chalk)
    diamond = [(226, 204), (238, 216), (226, 228), (214, 216)]
    d.line(sc_pts(diamond + [diamond[0]]), fill=chalk_col, width=max(1, int(2.0 * S)),
           joint="curve")
    ellipse(d, 226, 216, 2.2, 2.2, fill=chalk_col)
    chalk_mark(d, [(184, 270), (202, 264), (220, 258)], 2.2, chalk_col, rnd_chalk)
    chalk_mark(d, [(206, 248), (222, 258), (208, 270)], 2.2, chalk_col, rnd_chalk)

    # mushroom shelf lower left
    shelf = [(26, 412), (92, 404), (160, 410), (166, 424), (110, 434), (26, 432)]
    d.polygon(sc_pts(shelf), fill=(45, 55, 49, 255))
    stroke_closed(d, shelf, (21, 28, 25, 255), 1.4)
    mushroom(d, 62, 398, 1.05, (150, 100, 72, 255))
    mushroom(d, 88, 404, 0.82, (134, 92, 74, 255))
    mushroom(d, 118, 396, 0.95, (162, 114, 82, 255))
    mushroom(d, 142, 406, 0.72, (126, 98, 88, 255))

    # small heatless glowworm lamp hanging on a cord
    stroke_open(d, [(300, 88), (300, 118)], (41, 33, 26, 255), 1.6)
    scene = paste_glow(scene, 300, 144, 120, (208, 220, 158), peak=58, power=2.0)
    d = ImageDraw.Draw(scene)
    lamp = [(288, 124), (312, 124), (316, 152), (284, 152)]
    d.polygon(sc_pts(lamp), fill=(110, 106, 72, 255))
    stroke_closed(d, lamp, (35, 31, 23, 255), 1.5)
    ellipse(d, 300, 138, 8, 9, fill=(228, 232, 170, 255))
    ellipse(d, 300, 137, 4, 5, fill=(248, 246, 208, 255))
    for yy in (130, 142, 150):
        d.line([(286 * S, yy * S), (314 * S, yy * S)],
               fill=(45, 40, 28, 255), width=max(1, int(0.9 * S)))

    # ---------- goblin portrait ----------
    ink = (35, 47, 37, 255)
    # narrow wiry shoulders with patched leather and cloth
    coat = catmull(
        [(160, 494), (196, 442), (276, 414), (342, 420), (390, 438),
         (438, 420), (510, 414), (594, 444), (624, 494)],
        True, 14,
    )
    filled_gradient_shape(scene, coat, [(0.0, (92, 76, 56)), (1.0, (56, 46, 36))])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, coat, ink, 2.2)
    # patch on the left shoulder
    patch = [(206, 446), (258, 428), (274, 462), (222, 482)]
    d.polygon(sc_pts(patch), fill=(112, 86, 62, 255))
    stroke_closed(d, patch, (54, 39, 28, 255), 1.4)
    for sx, sy in [(210, 450), (252, 434), (268, 460), (226, 478)]:
        d.line([sc((sx - 2, sy - 2)), sc((sx + 3, sy + 3))], fill=(192, 170, 130, 255),
               width=max(1, int(1.1 * S)))
        d.line([sc((sx + 2, sy - 2)), sc((sx - 2, sy + 3))], fill=(192, 170, 130, 255),
               width=max(1, int(1.1 * S)))

    # neck
    neck = [(348, 322), (412, 322), (430, 420), (336, 420)]
    d.polygon(sc_pts(neck), fill=(112, 128, 98, 255))
    stroke_open(d, [(354, 340), (350, 408)], (78, 94, 70, 255), 1.4)
    stroke_open(d, [(408, 340), (414, 408)], (78, 94, 70, 255), 1.4)

    # big ears behind the head
    ear_l = catmull(
        [(330, 242), (286, 222), (236, 194), (204, 174), (218, 212),
         (244, 254), (282, 286), (322, 292)],
        True, 12,
    )
    ear_r = catmull(
        [(430, 242), (476, 220), (528, 192), (560, 172), (546, 212),
         (520, 254), (482, 284), (440, 292)],
        True, 12,
    )
    for ear, inner in [
        (ear_l, [(322, 252), (278, 234), (234, 208), (252, 246), (286, 274), (316, 280)]),
        (ear_r, [(438, 252), (484, 232), (530, 206), (512, 244), (478, 272), (446, 280)]),
    ]:
        d.polygon(sc_pts(ear), fill=(127, 145, 112, 255))
        stroke_closed(d, ear, ink, 2.0)
        d.polygon(sc_pts(catmull(inner, True, 10)), fill=(101, 95, 104, 255))
        stroke_open(d, catmull([inner[0], inner[3]], False, 6), (72, 84, 68, 255), 1.2)
    # notches on ears
    for notch in [[(246, 228), (262, 234), (252, 246)], [(518, 210), (502, 216), (512, 228)]]:
        d.polygon(sc_pts(notch), fill=(26, 36, 34, 255))

    # head
    face = catmull(
        [(372, 190), (408, 196), (426, 220), (428, 254), (416, 288),
         (398, 318), (372, 332), (346, 318), (328, 288), (316, 254),
         (318, 216), (338, 194)],
        True, 16,
    )
    filled_gradient_shape(scene, face, [
        (0.0, (150, 164, 130)),
        (0.55, (126, 144, 110)),
        (1.0, (92, 110, 84)),
    ])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, face, ink, 2.1)
    # cheek hollows, warts, wrinkles
    ellipse(d, 338, 282, 9, 13, fill=(110, 128, 99, 255))
    ellipse(d, 402, 280, 9, 13, fill=(110, 128, 99, 255))
    for _ in range(18):
        x = rnd.uniform(330, 414)
        y = rnd.uniform(272, 312)
        rr = rnd.uniform(0.5, 1.2)
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=(105, 121, 92, 255))
    for wrinkle in [[(332, 244), (342, 246), (350, 250)],
                    [(396, 250), (406, 246), (416, 244)],
                    [(354, 232), (370, 228), (386, 232)]]:
        stroke_open(d, catmull(wrinkle, False, 6), (78, 94, 70, 255), 1.2)

    # big reflective eyes
    for ex, ey in [(344, 256), (398, 254)]:
        ellipse(d, ex, ey, 17.5, 12.0, fill=(50, 55, 38, 255))
        ellipse(d, ex, ey, 15.5, 10.2, fill=(224, 224, 184, 255))
        ellipse(d, ex, ey, 9.0, 8.0, fill=(152, 166, 92, 255))
        ellipse(d, ex, ey, 4.2, 5.8, fill=(24, 28, 19, 255))
        ellipse(d, ex - 3.4, ey - 3.0, 2.4, 2.4, fill=(252, 249, 224, 255))
        ellipse(d, ex + 3.0, ey + 2.4, 1.4, 1.4, fill=(204, 214, 160, 255))
        # heavy upper lid
        stroke_open(d, catmull([(ex - 16, ey - 4), (ex, ey - 13), (ex + 16, ey - 4)], False, 8),
                    ink, 2.0)
    # wiry eyebrows
    stroke_open(d, catmull([(322, 234), (342, 226), (362, 230)], False, 8),
                (59, 73, 53, 255), 3.4)
    stroke_open(d, catmull([(382, 228), (400, 224), (420, 232)], False, 8),
                (59, 73, 53, 255), 3.4)

    # long pointed nose
    nose = catmull(
        [(368, 250), (368, 282), (378, 300), (394, 302), (402, 290),
         (392, 268), (390, 248)],
        True, 12,
    )
    d.polygon(sc_pts(nose), fill=(142, 158, 124, 255))
    stroke_closed(d, nose, (62, 79, 57, 255), 1.6)
    ellipse(d, 391, 292, 4.4, 3.0, fill=(58, 74, 53, 255))
    stroke_open(d, catmull([(370, 296), (378, 302), (386, 299)], False, 6),
                (62, 79, 57, 255), 1.3)

    # wide sharp-toothed grin
    mouth = catmull(
        [(334, 310), (354, 320), (378, 322), (402, 316), (414, 304),
         (404, 316), (378, 332), (350, 328)],
        True, 12,
    )
    d.polygon(sc_pts(mouth), fill=(54, 36, 31, 255))
    stroke_closed(d, mouth, ink, 1.7)
    # sharp teeth
    for tx, ty, s in [(342, 312, 1), (354, 318, 1), (366, 321, 1),
                      (380, 322, 1), (394, 319, 1), (406, 312, 1)]:
        tooth = [(tx - 4, ty), (tx + 4, ty), (tx + (0.5 if tx < 378 else -0.5), ty + 8)]
        d.polygon(sc_pts(tooth), fill=(234, 230, 206, 255))
        stroke_closed(d, tooth, (89, 80, 60, 255), 0.9)
    # small lower fang
    fang = [(362, 328), (368, 328), (365, 318)]
    d.polygon(sc_pts(fang), fill=(234, 230, 206, 255))
    stroke_closed(d, fang, (89, 80, 60, 255), 0.9)
    # chin crease
    stroke_open(d, catmull([(360, 338), (372, 342), (386, 338)], False, 6),
                (62, 78, 57, 255), 1.2)

    # collar and scarf layers
    collar = catmull(
        [(270, 414), (322, 396), (378, 406), (432, 394), (490, 410),
         (512, 448), (458, 474), (382, 484), (306, 472), (252, 448)],
        True, 14,
    )
    d.polygon(sc_pts(collar), fill=(104, 88, 64, 255))
    stroke_closed(d, collar, ink, 2.0)
    for fold in [[(282, 438), (336, 454), (396, 456)],
                 [(486, 430), (438, 452), (382, 462)]]:
        stroke_open(d, catmull(fold, False, 10), (70, 58, 42, 255), 1.5)

    # chest strap with pouches: mushrooms, chalk, oil flask
    strap = catmull([(300, 420), (360, 448), (438, 466), (510, 456)], False, 12)
    stroke_open(d, strap, (57, 41, 29, 255), 7.0)
    stroke_open(d, strap, (114, 82, 54, 255), 4.2)
    for bx, by in [(326, 432), (370, 450), (414, 460), (458, 462)]:
        ellipse(d, bx, by, 2.0, 2.0, fill=(188, 158, 108, 255),
                outline=(58, 42, 29, 255), width=0.8)
    # pouch 1 with mushrooms at lower left
    pouch1 = catmull(
        [(266, 454), (312, 450), (324, 478), (310, 494), (276, 494), (258, 476)],
        True, 10,
    )
    d.polygon(sc_pts(pouch1), fill=(118, 86, 58, 255))
    stroke_closed(d, pouch1, (48, 34, 24, 255), 1.7)
    mushroom(d, 280, 446, 0.7, (158, 108, 78, 255))
    mushroom(d, 298, 448, 0.58, (136, 98, 82, 255))
    # pouch 2 with chalk sticks at bottom center
    pouch2 = catmull(
        [(356, 464), (404, 462), (414, 494), (352, 494)],
        True, 10,
    )
    d.polygon(sc_pts(pouch2), fill=(110, 80, 56, 255))
    stroke_closed(d, pouch2, (48, 34, 24, 255), 1.7)
    for cx in (368, 378, 390):
        stick = [(cx, 466), (cx + 4, 466), (cx + 5, 442), (cx + 1, 440)]
        d.polygon(sc_pts(stick), fill=(228, 224, 208, 255))
        stroke_closed(d, stick, (82, 72, 57, 255), 1.1)
    # oil flask at lower right
    flask = catmull(
        [(448, 452), (466, 448), (478, 462), (476, 486), (456, 490), (442, 474)],
        True, 10,
    )
    d.polygon(sc_pts(flask), fill=(86, 104, 92, 255))
    stroke_closed(d, flask, (31, 40, 34, 255), 1.6)
    d.rectangle([456 * S, 436 * S, 468 * S, 452 * S], fill=(80, 66, 46, 255),
                outline=(35, 28, 21, 255), width=max(1, int(1.2 * S)))
    ellipse(d, 459, 462, 4.4, 7.0, fill=(154, 174, 142, 255))

    # ---------- echo horn in hand ----------
    ink_h = (32, 26, 21, 255)
    # horn body: curved, flaring to the right
    horn_ctrl = [(494, 410), (520, 404), (548, 384), (574, 354), (598, 326)]
    horn_widths = [9, 12, 17, 25, 40]
    horn_poly, horn_centers, _, horn_l, horn_r = curve_widths(horn_ctrl, horn_widths, 14)
    filled_gradient_shape(scene, horn_poly, [(0.0, (148, 108, 70)), (1.0, (104, 74, 48))])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, horn_poly, ink_h, 2.0)
    # horn bands
    for idx in (16, 30, 44):
        if idx < len(horn_centers):
            d.line([sc(horn_l[idx]), sc(horn_r[idx])], fill=(62, 45, 30, 255),
                   width=max(1, int(2.0 * S)))
            d.line([sc(horn_l[idx + 2]), sc(horn_r[idx + 2])],
                   fill=(198, 162, 108, 255), width=max(1, int(1.0 * S)))
    # bell rim
    bx, by = horn_ctrl[-1]
    ang = math.atan2(horn_ctrl[-1][1] - horn_ctrl[-2][1],
                     horn_ctrl[-1][0] - horn_ctrl[-2][0])
    bell_outer = rot_local(
        [(5 * math.cos(a), 20 * math.sin(a)) for a in
         [math.pi * k / 24 for k in range(48)]],
        bx, by, ang,
    )
    d.polygon(sc_pts(bell_outer), fill=(172, 132, 84, 255))
    stroke_closed(d, bell_outer, ink_h, 2.0)
    bell_inner = rot_local(
        [(2 * math.cos(a), 14.5 * math.sin(a)) for a in
         [math.pi * k / 24 for k in range(48)]],
        bx + 1, by, ang,
    )
    d.polygon(sc_pts(bell_inner), fill=(42, 31, 23, 255))
    # mouthpiece
    mx, my = horn_ctrl[0]
    ellipse(d, mx - 2, my, 5.4, 4.2, fill=(54, 41, 29, 255),
            outline=ink_h, width=1.4)
    # goblin hand gripping the horn from lower right
    sleeve = catmull(
        [(566, 494), (556, 450), (582, 430), (608, 448), (622, 494)],
        True, 12,
    )
    d.polygon(sc_pts(sleeve), fill=(82, 68, 50, 255))
    stroke_closed(d, sleeve, ink, 2.0)
    hand = catmull(
        [(548, 430), (532, 414), (516, 404), (508, 412), (518, 424),
         (506, 420), (500, 430), (518, 440), (534, 448), (552, 456),
         (566, 448)],
        True, 12,
    )
    d.polygon(sc_pts(hand), fill=(130, 146, 112, 255))
    stroke_closed(d, hand, ink, 1.9)
    # long clawed fingers over the horn
    for fx, fy, dx, dy in [(522, 412, -12, -7), (514, 424, -14, -3), (518, 438, -12, 4)]:
        claw = [(fx, fy), (fx + dx, fy + dy), (fx + dx - 2, fy + dy + 5), (fx + 2, fy + 5)]
        d.polygon(sc_pts(claw), fill=(142, 158, 122, 255))
        stroke_closed(d, claw, ink, 1.4)
        ellipse(d, fx + dx - 2, fy + dy + 1, 1.8, 1.5, fill=(214, 202, 166, 255))

    # echo arcs radiating from the horn bell
    for rr, alpha_col, width in [
        (40, (152, 178, 156, 255), 2.4),
        (62, (132, 160, 142, 255), 2.0),
        (86, (112, 140, 126, 255), 1.7),
        (110, (96, 122, 112, 255), 1.4),
    ]:
        pts = []
        for k in range(17):
            a = -1.25 + 2.0 * k / 16
            pts.append((bx + math.cos(a + ang - 1.57) * rr,
                        by + math.sin(a + ang - 1.57) * rr))
        stroke_open(d, pts, alpha_col, width)
    # small echo ticks near the wall
    for px, py in [(694, 284), (704, 300), (700, 322)]:
        stroke_open(d, [(px, py), (px - 9, py + 4)], (116, 142, 130, 255), 1.4)

    return scene


def legend_goblin(d, cx, cy):
    # big ear and bright eye
    ear = catmull(
        [(cx - 4, cy + 4), (cx - 18, cy - 6), (cx - 24, cy - 16),
         (cx - 14, cy - 4), (cx - 2, cy + 8)],
        True, 10,
    )
    d.polygon(sc_pts(ear), fill=(113, 132, 100, 255))
    stroke_closed(d, ear, (47, 61, 43, 255), 1.3)
    ellipse(d, cx + 8, cy, 8.0, 6.0, fill=(218, 220, 180, 255),
            outline=(47, 61, 43, 255), width=1.2)
    ellipse(d, cx + 9, cy, 3.2, 4.2, fill=(32, 38, 26, 255))
    ellipse(d, cx + 15, cy - 4, 2.0, 2.0, fill=(153, 170, 100, 255))


def legend_horn(d, cx, cy):
    ctrl = [(cx - 20, cy + 6), (cx - 6, cy + 2), (cx + 8, cy - 6), (cx + 18, cy - 15)]
    poly, _, _, _, _ = curve_widths(ctrl, [4, 6, 9, 16], 10)
    d.polygon(sc_pts(poly), fill=(142, 104, 68, 255))
    stroke_closed(d, poly, (46, 35, 25, 255), 1.3)
    ellipse(d, cx + 19, cy - 16, 9.0, 4.6, fill=(172, 132, 84, 255),
            outline=(46, 35, 25, 255), width=1.2)
    ellipse(d, cx + 20, cy - 16, 5.6, 2.4, fill=(42, 31, 23, 255))
    for rr in (15, 23):
        pts = [(cx + 21 + math.cos(-0.9 + 1.4 * k / 8) * rr,
                cy - 13 + math.sin(-0.9 + 1.4 * k / 8) * rr) for k in range(9)]
        stroke_open(d, pts, (110, 135, 122, 255), 1.2)


def main():
    build_card(
        OUT, seed=27,
        title="ГОБЛИНЫ",
        subtitle="ГЛУБИНА  ·  ЭХО-РОЖОК",
        scene=draw_scene(),
        tags=[(42, 104, "Глубина"), (552, 104, "Эхо-рожок")],
        legend_entries=[
            (legend_goblin, 92, 136, "Гоблины", None),
            (legend_horn, 330, 374, "Эхо-рожок", 300),
        ],
        grain_seed=20241215,
    )


if __name__ == "__main__":
    main()
