#!/usr/bin/env python3
"""Гномы Карн-Дума: фартук, борода с кольцами, тяжёлые брови."""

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
OUT = HERE / "races" / "dwarves.png"


def braid(d, ctrl, widths, base, dark, ring_cols, rnd, ink=(35, 28, 24, 255)):
    poly, centers, _, left, right = curve_widths(ctrl, widths, 14)
    d.polygon(sc_pts(poly), fill=base)
    # chevron braid strands
    for i in range(4, len(centers) - 4, 7):
        c, l, r = centers[i], left[i], right[i]
        mx = (l[0] + r[0]) / 2
        my = (l[1] + r[1]) / 2
        p1 = (c[0] + (l[0] - c[0]) * 0.55, c[1] + (l[1] - c[1]) * 0.55)
        p2 = (c[0] + (r[0] - c[0]) * 0.55, c[1] + (r[1] - c[1]) * 0.55)
        anchor = (mx + (c[0] - mx) * 0.25, my + (c[1] - my) * 0.25 + 4)
        stroke_open(d, catmull([p1, anchor, p2], False, 6), dark, 1.4)
    stroke_closed(d, poly, ink, 1.8)
    # metal rings
    for j, idx in enumerate(range(12, len(centers) - 8, 28)):
        if idx >= len(centers):
            continue
        c, l, r = centers[idx], left[idx], right[idx]
        ring_col = ring_cols[j % len(ring_cols)]
        w = math.hypot(r[0] - l[0], r[1] - l[1]) * 0.56
        ang = math.atan2(r[1] - l[1], r[0] - l[0])
        ring_pts = rot_local(
            [(w * math.cos(a), w * 0.26 * math.sin(a)) for a in
             [math.pi * k / 14 for k in range(28)]],
            c[0], c[1], ang,
        )
        d.polygon(sc_pts(ring_pts), fill=ring_col)
        stroke_closed(d, ring_pts, ink, 1.3)
        ridge = rot_local([(w * 0.85, -0.4), (-w * 0.85, -0.4)], c[0], c[1], ang)
        stroke_open(d, ridge, (236, 230, 212, 255), 1.0)


def draw_scene():
    scene = Image.new("RGBA", (CW, CH), (0, 0, 0, 255))
    d = ImageDraw.Draw(scene)
    rnd = random.Random(601)

    # Karn-Dum basalt hall
    fill_gradient(scene, 26, 88, 734, 492, [
        (0.0, (38, 32, 30)),
        (0.5, (48, 38, 34)),
        (1.0, (27, 22, 21)),
    ])
    scene = paste_glow(scene, 118, 360, 320, (236, 150, 76), peak=82, power=1.9)
    scene = paste_glow(scene, 660, 260, 240, (120, 158, 170), peak=24, power=1.8)
    d = ImageDraw.Draw(scene)

    # basalt block seams
    for row, y in enumerate(range(100, 440, 44)):
        d.line([(26 * S, y * S), (734 * S, y * S)],
               fill=(29, 24, 23, 255), width=max(1, int(1.2 * S)))
        x = 26 + (28 if row % 2 else 0)
        while x < 734:
            d.line([(x * S, y * S), (x * S, (y + 44) * S)],
                   fill=(29, 24, 23, 255), width=max(1, int(1.0 * S)))
            x += 58
    for _ in range(70):
        x = rnd.uniform(34, 726)
        y = rnd.uniform(96, 440)
        rr = rnd.uniform(0.6, 2.0)
        col = rnd.choice([(60, 48, 42), (32, 26, 24), (68, 52, 44)])
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=rgba(col, 255))

    # furnace arch on the left with warm fire and a blue accent
    for outer_x0, outer_x1, col in [(34, 224, (62, 51, 46)), (50, 208, (40, 33, 30))]:
        arch = arch_poly(outer_x0, outer_x1, 458, 360)
        d.polygon(sc_pts(arch), fill=rgba(col, 255))
    inner = arch_poly(66, 192, 456, 368)
    d.polygon(sc_pts(inner), fill=(32, 22, 17, 255))
    # fire inside
    for pts, col in [
        ([(74, 452), (82, 404), (100, 366), (114, 396), (128, 344),
          (144, 398), (160, 370), (176, 414), (186, 452)], (226, 108, 46, 255)),
        ([(90, 452), (98, 416), (114, 386), (128, 414), (140, 376),
          (154, 418), (170, 452)], (246, 170, 82, 255)),
        ([(112, 450), (118, 424), (130, 402), (142, 426), (150, 450)],
         (255, 220, 142, 255)),
    ]:
        d.polygon(sc_pts(pts), fill=col)
    # blue heart flame
    ellipse(d, 130, 432, 9, 17, fill=(126, 176, 186, 255))
    ellipse(d, 130, 432, 4.4, 11, fill=(204, 232, 230, 255))
    scene = paste_glow(scene, 126, 404, 190, (250, 170, 92), peak=58, power=1.9)
    d = ImageDraw.Draw(scene)
    stroke_open(d, catmull(inner[:22], False, 6), (174, 98, 54, 255), 1.8)
    # embers
    for _ in range(26):
        x = rnd.uniform(58, 232)
        y = rnd.uniform(300, 440)
        rr = rnd.uniform(0.5, 1.6)
        col = rnd.choice([(255, 200, 112), (238, 144, 72), (255, 236, 178)])
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=rgba(col, 255))

    # memory-knot stone tablet on the right
    tablet = [(566, 154), (726, 146), (730, 382), (574, 390)]
    d.polygon(sc_pts(tablet), fill=(63, 56, 53, 255))
    stroke_closed(d, tablet, (26, 22, 21, 255), 1.8)
    inner_tab = [(580, 168), (712, 162), (716, 368), (588, 374)]
    d.polygon(sc_pts(inner_tab), fill=(52, 47, 45, 255))
    stroke_closed(d, inner_tab, (31, 27, 26, 255), 1.3)
    # relief memory cords: knots and wavy strands
    for row, yy in enumerate((206, 262, 318)):
        pts = [(594, yy)]
        for x in range(620, 712, 22):
            pts.append((x, yy + math.sin((x + row * 30) * 0.08) * 10))
        smooth = catmull(pts, False, 12)
        stroke_open(d, smooth, (28, 24, 23, 255), 6.0)
        stroke_open(d, smooth, (104, 94, 84, 255), 3.4)
        stroke_open(d, shifted := [(p[0] - 1, p[1] - 1.4) for p in smooth],
                    (144, 132, 116, 255), 1.1)
        # knot loops
        for kx in (612, 656, 700):
            ky = yy + math.sin((kx + row * 30) * 0.08) * 10
            ellipse(d, kx, ky, 10, 7.5, outline=(28, 24, 23, 255), width=4.0)
            ellipse(d, kx, ky, 10, 7.5, outline=(114, 102, 90, 255), width=1.8)
            ellipse(d, kx, ky, 3.0, 2.4, fill=(138, 126, 110, 255))
    # few chiselled marks
    for _ in range(18):
        x = rnd.uniform(664, 706)
        y = rnd.uniform(346, 370)
        rr = rnd.uniform(0.6, 1.2)
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=(142, 130, 114, 255))

    # hanging iron chain near the forge
    for i, yy in enumerate(range(92, 158, 9)):
        if i % 2 == 0:
            ellipse(d, 252, yy, 3.4, 5.6, outline=(26, 22, 21, 255), width=2.0)
        else:
            ellipse(d, 252, yy, 5.0, 3.0, outline=(26, 22, 21, 255), width=2.0)

    # ---------- dwarf portrait ----------
    ink = (33, 26, 23, 255)
    # broad shoulders and scorched jacket
    jacket = catmull(
        [(92, 494), (132, 440), (218, 408), (310, 400), (390, 416),
         (470, 400), (562, 408), (650, 440), (684, 494)],
        True, 14,
    )
    filled_gradient_shape(scene, jacket, [(0.0, (94, 72, 58)), (1.0, (58, 44, 36))])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, jacket, ink, 2.3)
    for seam in [[(150, 478), (198, 442), (258, 428)],
                 [(632, 478), (584, 442), (526, 428)]]:
        stroke_open(d, catmull(seam, False, 10), (42, 32, 26, 255), 1.6)

    # leather apron bib and straps
    bib = [(300, 402), (480, 402), (512, 494), (268, 494)]
    filled_gradient_shape(scene, bib, [(0.0, (124, 86, 60)), (1.0, (86, 58, 42))])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, bib, ink, 2.1)
    stroke_open(d, catmull([(312, 408), (300, 434), (286, 470)], False, 8),
                (48, 34, 25, 255), 2.0)
    stroke_open(d, catmull([(468, 408), (480, 434), (494, 470)], False, 8),
                (48, 34, 25, 255), 2.0)
    # stitching on apron
    for off in (8,):
        stroke_open(d, catmull([(302, 420), (390, 414), (478, 420)], False, 10),
                    (162, 120, 85, 255), 1.1)
    for px, py in [(278, 424), (500, 424), (272, 470), (506, 470)]:
        ellipse(d, px, py, 2.2, 2.2, fill=(188, 158, 110, 255),
                outline=(58, 43, 30, 255), width=0.8)
    # apron pocket
    pocket = [(430, 438), (496, 438), (494, 478), (432, 478)]
    d.polygon(sc_pts(pocket), fill=(102, 69, 48, 255))
    stroke_closed(d, pocket, ink, 1.6)
    # chalk stick in the pocket
    chalk = [(466, 472), (474, 438), (483, 440), (476, 474)]
    d.polygon(sc_pts(chalk), fill=(226, 221, 205, 255))
    stroke_closed(d, chalk, (79, 69, 55, 255), 1.2)
    # small hammer tucked at left
    d.line([(314 * S, 484 * S), (340 * S, 438 * S)],
           fill=(108, 74, 46, 255), width=max(1, int(4.4 * S)))
    head = [(330, 434), (354, 424), (360, 437), (338, 448)]
    d.polygon(sc_pts(head), fill=(74, 77, 79, 255))
    stroke_closed(d, head, ink, 1.4)
    stroke_open(d, [(334, 436), (354, 428)], (142, 145, 145, 255), 1.1)

    # neck
    neck = [(332, 318), (450, 318), (462, 408), (320, 408)]
    d.polygon(sc_pts(neck), fill=(126, 115, 106, 255))

    # hair behind head
    hair = catmull(
        [(298, 266), (294, 196), (330, 150), (390, 132), (452, 148),
         (486, 194), (482, 268), (464, 212), (430, 180), (390, 172),
         (350, 180), (316, 212)],
        True, 14,
    )
    filled_gradient_shape(scene, hair, [(0.0, (82, 73, 67)), (1.0, (51, 45, 42))])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, hair, ink, 2.1)
    for strand in [[(330, 176), (360, 158), (398, 152)],
                   [(380, 148), (392, 176)],
                   [(440, 178), (414, 158), (384, 154)]]:
        stroke_open(d, catmull(strand, False, 8), (104, 94, 86, 255), 1.3)

    # ears
    for ex in (300, 482):
        ellipse(d, ex, 266, 12, 18, fill=(139, 128, 119, 255),
                outline=ink, width=1.8)
        ellipse(d, ex + (2 if ex > 390 else -2), 267, 5, 9,
                fill=(107, 96, 88, 255))

    # granite face
    face = catmull(
        [(390, 172), (438, 180), (468, 214), (476, 266), (466, 310),
         (436, 340), (390, 350), (344, 340), (314, 310), (304, 266),
         (312, 214), (342, 180)],
        True, 16,
    )
    filled_gradient_shape(scene, face, [
        (0.0, (166, 151, 140)),
        (0.55, (148, 133, 123)),
        (1.0, (118, 104, 96)),
    ])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, face, ink, 2.2)
    # stone cracks and speckles
    for crack in [[(334, 226), (344, 238), (338, 252)],
                  [(444, 288), (452, 300), (448, 314)],
                  [(358, 204), (372, 210), (384, 206)],
                  [(406, 218), (418, 224), (428, 220)]]:
        stroke_open(d, catmull(crack, False, 6), (104, 90, 82, 255), 1.3)
    for _ in range(44):
        x = rnd.uniform(318, 462)
        y = rnd.uniform(184, 336)
        rr = rnd.uniform(0.4, 1.2)
        col = rnd.choice([(176, 162, 150), (112, 98, 89), (132, 117, 107)])
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=rgba(col, 255))

    # heavy brow ridge
    brow_ridge = catmull(
        [(316, 244), (344, 228), (390, 224), (436, 228), (466, 244),
         (462, 258), (434, 246), (390, 242), (346, 246), (320, 258)],
        True, 12,
    )
    d.polygon(sc_pts(brow_ridge), fill=(130, 116, 106, 255))
    stroke_closed(d, brow_ridge, ink, 1.8)
    # deep-set eyes under the ridge
    for ex, ey in [(350, 266), (430, 264)]:
        ellipse(d, ex, ey, 16, 10, fill=(82, 71, 64, 255))
    draw_eye(d, 350, 266, 8.0, 5.8, (132, 94, 58, 255), (26, 21, 18, 255))
    draw_eye(d, 430, 264, 8.0, 5.8, (132, 94, 58, 255), (26, 21, 18, 255))
    # bushy eyebrows
    for pts in [
        [(322, 246), (348, 236), (376, 238)],
        [(404, 236), (432, 234), (458, 244)],
    ]:
        smooth = catmull(pts, False, 10)
        stroke_open(d, smooth, (57, 48, 43, 255), 7.0)
        for i in range(0, len(smooth), 4):
            x, y = smooth[i]
            d.line([sc((x, y)), sc((x + rnd.uniform(-3, 3), y - rnd.uniform(4, 8)))],
                   fill=(78, 67, 59, 255), width=max(1, int(1.2 * S)))

    # broad nose
    nose = catmull(
        [(380, 250), (380, 284), (368, 300), (378, 312), (402, 314),
         (416, 304), (408, 286), (404, 250)],
        True, 12,
    )
    d.polygon(sc_pts(nose), fill=(156, 140, 128, 255))
    stroke_closed(d, nose, (86, 72, 64, 255), 1.6)
    ellipse(d, 390, 288, 9, 6, fill=(178, 162, 148, 255))
    ellipse(d, 374, 306, 4.2, 2.8, fill=(64, 51, 44, 255))
    ellipse(d, 408, 306, 4.2, 2.8, fill=(64, 51, 44, 255))
    stroke_open(d, catmull([(374, 314), (390, 320), (408, 313)], False, 8),
                (92, 73, 62, 255), 1.5)

    # beard base
    beard = catmull(
        [(318, 318), (348, 302), (390, 310), (432, 302), (464, 318),
         (486, 372), (478, 432), (444, 470), (390, 482), (336, 470),
         (300, 432), (294, 372)],
        True, 14,
    )
    filled_gradient_shape(scene, beard, [
        (0.0, (112, 98, 88)),
        (0.55, (86, 75, 68)),
        (1.0, (57, 50, 46)),
    ])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, beard, ink, 2.2)

    # side braids
    silver = (188, 184, 172, 255)
    brass = (176, 132, 78, 255)
    braid(d, [(334, 352), (322, 396), (322, 438), (334, 462)],
          [30, 27, 23, 15], (98, 85, 76, 255), (56, 48, 43, 255),
          [silver, brass], rnd, ink)
    braid(d, [(450, 352), (464, 396), (464, 438), (452, 462)],
          [30, 27, 23, 15], (94, 82, 74, 255), (54, 46, 41, 255),
          [brass, silver], rnd, ink)
    # central braid
    braid(d, [(390, 334), (390, 386), (390, 436), (390, 478)],
          [44, 40, 34, 22], (104, 90, 80, 255), (58, 50, 45, 255),
          [silver, brass, silver], rnd, ink)

    # mustache curls with rings
    for side, ctrl, widths in [
        (-1, [(388, 304), (360, 312), (334, 330), (326, 348)], [20, 17, 13, 7]),
        (1, [(404, 304), (432, 310), (458, 328), (466, 346)], [20, 17, 13, 7]),
    ]:
        poly, centers, _, _, _ = curve_widths(ctrl, widths, 12)
        d.polygon(sc_pts(poly), fill=(102, 88, 78, 255))
        stroke_closed(d, poly, ink, 1.7)
        for i in range(6, len(centers) - 4, 8):
            c = centers[i]
            ellipse(d, c[0], c[1], 1.6, 4.6, fill=(58, 50, 44, 255))
        c = centers[-9]
        ellipse(d, c[0], c[1], 4.0, 4.6, fill=brass, outline=ink, width=1.1)
    # small braid ring at left hair
    ellipse(d, 300, 286, 3.8, 5.4, fill=silver, outline=ink, width=1.1)

    # bundle of bone/wood tags on the right chest
    cord = catmull([(498, 408), (512, 434), (516, 456)], False, 8)
    stroke_open(d, cord, (56, 42, 31, 255), 1.6)
    for i, (tx, ty, ang) in enumerate([(500, 460, 0.2), (518, 466, -0.15), (532, 458, 0.3)]):
        tag = rot_local([(-6, -14), (6, -14), (7, 14), (-5, 14)], tx, ty, ang)
        d.polygon(sc_pts(tag), fill=(214, 202, 176, 255))
        stroke_closed(d, tag, (84, 69, 51, 255), 1.2)
        ellipse(d, tx, ty - 11, 1.6, 1.6, fill=(74, 58, 42, 255))
        stroke_open(d, rot_local([(-3, -2), (3, -2)], tx, ty, ang),
                    (112, 92, 66, 255), 1.0)
        stroke_open(d, rot_local([(-3, 3), (3, 3)], tx, ty, ang),
                    (112, 92, 66, 255), 1.0)
    stroke_open(d, cord, (56, 42, 31, 255), 1.4)

    return scene


def legend_anvil(d, cx, cy):
    col = (92, 76, 60, 255)
    ink = (46, 38, 30, 255)
    top = [(cx - 18, cy - 8), (cx + 12, cy - 10), (cx + 18, cy - 4),
           (cx + 6, cy + 1), (cx - 16, cy + 1)]
    d.polygon(sc_pts(top), fill=col)
    stroke_closed(d, top, ink, 1.4)
    base = [(cx - 8, cy + 1), (cx + 4, cy + 1), (cx + 10, cy + 11),
            (cx - 12, cy + 11)]
    d.polygon(sc_pts(base), fill=col)
    stroke_closed(d, base, ink, 1.4)
    stroke_open(d, [(cx - 15, cy - 6), (cx + 8, cy - 8)], (160, 134, 104, 255), 1.0)


def legend_flame(d, cx, cy):
    outer = catmull(
        [(cx, cy - 15), (cx + 8, cy - 2), (cx + 9, cy + 8), (cx, cy + 13),
         (cx - 8, cy + 8), (cx - 7, cy - 2)],
        True, 10,
    )
    d.polygon(sc_pts(outer), fill=(188, 102, 52, 255))
    inner = catmull(
        [(cx, cy - 7), (cx + 4, cy + 2), (cx + 4, cy + 8), (cx, cy + 11),
         (cx - 4, cy + 8), (cx - 3, cy + 2)],
        True, 10,
    )
    d.polygon(sc_pts(inner), fill=(240, 190, 106, 255))
    ellipse(d, cx, cy + 5, 2.4, 4.0, fill=(140, 190, 196, 255))


def main():
    build_card(
        OUT, seed=25,
        title="ГНОМЫ",
        subtitle="КАРН-ДУМ  ·  ПАМЯТЬ КАМНЯ",
        scene=draw_scene(),
        tags=[(42, 104, "Карн-Дум"), (552, 104, "Память камня")],
        legend_entries=[
            (legend_anvil, 92, 148, "Трон Наковальни", None),
            (legend_flame, 356, 400, "Печь Сердца", 312),
        ],
        grain_seed=20241214,
    )


if __name__ == "__main__":
    main()
