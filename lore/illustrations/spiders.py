#!/usr/bin/env python3
"""Пещерные прядильщики в Ткацких залах.

Детерминированная иллюстрация для лора, Pillow, без нейросетей.
Пересборка: python3 lore/illustrations/spiders.py
"""

from __future__ import annotations

import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

from rats import (
    W, H, S, CW, CH,
    SERIF_BOLD, SANS_BOLD,
    mix, rgba, sc, sc_pts, new_layer, new_mask, comp,
    fill_gradient, catmull, curve_widths, stroke_closed, stroke_open,
    ellipse, arch_poly, filled_gradient_shape, paste_glow,
)
from lore_style import paper_base, draw_header, add_scene, add_tag, finish

HERE = Path(__file__).resolve().parent
OUT = HERE / "spiders.png"


def chain(d, pts, widths, color):
    for i in range(len(pts) - 1):
        p0, p1 = pts[i], pts[i + 1]
        w0, w1 = widths[i], widths[i + 1]
        dx, dy = p1[0] - p0[0], p1[1] - p0[1]
        length = math.hypot(dx, dy) or 1.0
        nx, ny = -dy / length, dx / length
        poly = [
            (p0[0] + nx * w0 / 2, p0[1] + ny * w0 / 2),
            (p0[0] - nx * w0 / 2, p0[1] - ny * w0 / 2),
            (p1[0] - nx * w1 / 2, p1[1] - ny * w1 / 2),
            (p1[0] + nx * w1 / 2, p1[1] + ny * w1 / 2),
        ]
        d.polygon(sc_pts(poly), fill=color)
    for p, w in zip(pts, widths):
        ellipse(d, p[0], p[1], w / 2, w / 2, fill=color)


def draw_leg(d, pts, widths, fill, ink, rnd):
    chain(d, pts, [w + 2.8 for w in widths], ink)
    chain(d, pts, widths, fill)
    # warm/dark joint bands
    for i in range(1, len(pts) - 1):
        p = pts[i]
        r = widths[i] * 0.34
        ellipse(d, p[0], p[1], r, r, fill=mix(fill, ink, 0.4) + (255,))
    # dense bristles
    for i in range(len(pts) - 1):
        p0, p1 = pts[i], pts[i + 1]
        w0, w1 = widths[i], widths[i + 1]
        dx, dy = p1[0] - p0[0], p1[1] - p0[1]
        length = math.hypot(dx, dy) or 1.0
        ux, uy = dx / length, dy / length
        nx, ny = -uy, ux
        n_hairs = 5
        for side in (-1, 1):
            for k in range(n_hairs):
                t = (k + 0.5) / n_hairs + rnd.uniform(-0.04, 0.04)
                if not 0.06 < t < 0.94:
                    continue
                bx = p0[0] + dx * t + nx * side * (w0 + (w1 - w0) * t) * 0.44
                by = p0[1] + dy * t + ny * side * (w0 + (w1 - w0) * t) * 0.44
                hlen = rnd.uniform(3.0, 7.2)
                back = rnd.uniform(-1.6, 1.2)
                ex = bx + nx * side * hlen + ux * back
                ey = by + ny * side * hlen + uy * back
                col = ((22, 18, 16, 255) if rnd.random() < 0.55
                       else (112, 95, 80, 255))
                d.line([sc((bx, by)), sc((ex, ey))], fill=col,
                       width=max(1, int(0.9 * S)))


def body_bristles(d, contour, center, rnd):
    for i in range(0, len(contour), 3):
        p = contour[i]
        vx, vy = p[0] - center[0], p[1] - center[1]
        ln = math.hypot(vx, vy) or 1.0
        ux, uy = vx / ln, vy / ln
        hlen = rnd.uniform(2.6, 6.2)
        ex = p[0] + ux * hlen + rnd.uniform(-1.5, 1.5)
        ey = p[1] + uy * hlen + rnd.uniform(-1.5, 1.5)
        col = (22, 18, 16, 255) if rnd.random() < 0.5 else (102, 87, 73, 255)
        d.line([sc(p), sc((ex, ey))], fill=col, width=max(1, int(0.9 * S)))


def draw_crystal_cluster(d, ox, oy, specs, light=(214, 236, 230, 255),
                         mid=(166, 202, 197, 255), dark=(112, 148, 146, 255),
                         ink=(36, 57, 57, 255)):
    # draw outer shards first
    for dx, dy, w in sorted(specs, key=lambda s: math.hypot(s[0], s[1]), reverse=True):
        length = math.hypot(dx, dy) or 1.0
        ux, uy = dx / length, dy / length
        nx, ny = -uy, ux
        baseL = (ox - nx * w * 0.38, oy - ny * w * 0.38)
        baseR = (ox + nx * w * 0.38, oy + ny * w * 0.38)
        shoulder = (ox + ux * length * 0.62, oy + uy * length * 0.62)
        shL = (shoulder[0] - nx * w * 0.52, shoulder[1] - ny * w * 0.52)
        shR = (shoulder[0] + nx * w * 0.52, shoulder[1] + ny * w * 0.52)
        tip = (ox + dx, oy + dy)
        sil = [baseL, shL, tip, shR, baseR]
        d.polygon(sc_pts(sil), fill=light)
        right_half = [(ox, oy), shL, tip, shR, baseR]
        d.polygon(sc_pts(right_half), fill=mid)
        ridge = [(ox, oy), shR, tip]
        d.polygon(sc_pts(ridge), fill=dark)
        stroke_closed(d, sil, ink, 1.3)
        stroke_open(d, [(ox, oy), shoulder, tip], (238, 248, 242, 255), 1.0)


def web_point(hub, anchor, f):
    return (hub[0] + (anchor[0] - hub[0]) * f,
            hub[1] + (anchor[1] - hub[1]) * f)


def draw_web(d, hub, anchors, rnd, col=(124, 151, 147, 255),
             accent=(185, 210, 203, 255)):
    # radials
    for a in anchors:
        mid = web_point(hub, a, 0.55)
        sag = ((mid[0] + hub[0]) / 2, (mid[1] + hub[1]) / 2 + 4)
        stroke_open(d, catmull([hub, sag, a], False, 8), col, 1.0)
    # concentric arcs, deliberately interrupted and moon-phased
    for ring_idx, f in enumerate((0.26, 0.46, 0.66, 0.84)):
        for i in range(len(anchors)):
            if (i + ring_idx) % 5 == 2:
                continue
            a0, a1 = anchors[i], anchors[(i + 1) % len(anchors)]
            p0, p1 = web_point(hub, a0, f), web_point(hub, a1, f)
            mid_angle_point = web_point(hub, (
                (a0[0] + a1[0]) / 2, (a0[1] + a1[1]) / 2), f * 0.90)
            stroke_open(d, catmull([p0, mid_angle_point, p1], False, 8), col, 0.95)
            # moon-phase marks embedded in the web
            if (i * 3 + ring_idx) % 7 == 0:
                mx = (p0[0] + p1[0]) / 2
                my = (p0[1] + p1[1]) / 2
                rr = 3.2 + ring_idx * 0.5
                phase = (i + ring_idx) % 4
                if phase == 0:
                    ellipse(d, mx, my, rr, rr, fill=accent)
                elif phase == 1:
                    ellipse(d, mx, my, rr, rr, fill=accent)
                    ellipse(d, mx + rr * 0.55, my, rr * 0.85, rr * 0.9,
                            fill=(33, 47, 49, 255))
                elif phase == 2:
                    ellipse(d, mx, my, rr, rr, outline=accent, width=1.1)
                    d.pieslice(
                        [(mx - rr) * S, (my - rr) * S, (mx + rr) * S, (my + rr) * S],
                        90, 270, fill=accent,
                    )
                else:
                    d.arc(
                        [(mx - rr) * S, (my - rr) * S, (mx + rr) * S, (my + rr) * S],
                        60, 300, fill=accent, width=max(1, int(1.4 * S)),
                    )


def draw_husk(d, cx, cy, scale=1.0, flip=1):
    # dry empty shell with curled leg fragments
    body = catmull(
        [(-16, 0), (-12, -10), (0, -14), (13, -11), (20, -3),
         (17, 7), (4, 13), (-10, 10)],
        True, 12,
    )
    body = [(cx + x * scale * flip, cy + y * scale) for x, y in body]
    d.polygon(sc_pts(body), fill=(150, 134, 104, 255))
    stroke_closed(d, body, (79, 66, 47, 255), 1.2)
    inner = catmull(
        [(-9, 0), (-5, -6), (3, -7), (10, -4), (11, 2), (4, 7), (-5, 5)],
        True, 10,
    )
    inner = [(cx + x * scale * flip, cy + y * scale) for x, y in inner]
    d.polygon(sc_pts(inner), fill=(48, 59, 57, 255))
    # dry curled legs
    for side in (-1, 1):
        for k, (dx, dy, bend) in enumerate([(-10, 14, 5), (2, 17, -4), (13, 15, 4)]):
            p0 = (cx + side * 6 * scale, cy + 2 * scale)
            p1 = (cx + side * dx * scale, cy + dy * scale)
            p2 = (cx + (dx + side * bend) * scale, cy + (dy + 5) * scale)
            stroke_open(d, catmull([p0, p1, p2], False, 8),
                        (128, 113, 85, 255), 1.3)


def draw_bone(d, pts, width=3.0):
    stroke_open(d, catmull(pts, False, 10), (198, 186, 160, 255), width + 1.6)
    stroke_open(d, catmull(pts, False, 10), (224, 214, 190, 255), width)


def draw_scene():
    scene = Image.new("RGBA", (CW, CH), (0, 0, 0, 255))
    d = ImageDraw.Draw(scene)
    rnd = random.Random(211)

    # cold halls
    fill_gradient(scene, 26, 88, 734, 492, [
        (0.0, (39, 52, 55)),
        (0.5, (31, 43, 46)),
        (1.0, (20, 29, 32)),
    ])

    # distant vault ribs
    for offset, col, width in [
        (0, (25, 35, 38), 12.0),
        (0, (64, 84, 85), 2.0),
    ]:
        for sign in (-1, 1):
            rib = [
                (380, 96 + offset),
                (380 + sign * 78, 116 + offset),
                (380 + sign * 200, 190 + offset),
                (380 + sign * 272, 308 + offset),
                (380 + sign * 306, 452 + offset),
            ]
            stroke_open(d, catmull(rib, False, 14), rgba(col, 255), width)
    # inner receding rib
    for sign in (-1, 1):
        rib = [
            (380, 132), (380 + sign * 58, 150), (380 + sign * 148, 212),
            (380 + sign * 202, 312), (380 + sign * 226, 448),
        ]
        stroke_open(d, catmull(rib, False, 12), (22, 32, 34, 255), 6.0)
        stroke_open(d, catmull(rib, False, 12), (55, 72, 74, 255), 1.1)

    # side pillars
    for x0, x1 in [(26, 66), (694, 734)]:
        d.rectangle([x0 * S, 130 * S, x1 * S, 452 * S], fill=(28, 39, 41, 255))
        for yy in range(150, 448, 38):
            d.line([((x0 + 3) * S, yy * S), ((x1 - 3) * S, yy * S)],
                   fill=(43, 57, 59, 255), width=max(1, int(1.4 * S)))
        d.line([(x1 * S if x0 < 100 else x0 * S, 130 * S),
                (x1 * S if x0 < 100 else x0 * S, 452 * S)],
               fill=(66, 86, 87, 255), width=max(1, int(1.4 * S)))

    # crystal clusters (glow first)
    for cx, cy, diam, peak in [(690, 325, 260, 60), (330, 112, 200, 42), (84, 365, 210, 44)]:
        scene = paste_glow(scene, cx, cy, diam, (170, 222, 214), peak=peak, power=1.9)
    d = ImageDraw.Draw(scene)
    # right wall cluster
    draw_crystal_cluster(d, 716, 392, [
        (-54, -72, 18), (-78, -36, 14), (-34, -104, 15),
        (-104, -58, 12), (-66, -124, 11), (-24, -64, 12),
    ])
    # ceiling cluster
    draw_crystal_cluster(d, 338, 104, [
        (8, 44, 10), (-14, 36, 8), (22, 32, 8), (-2, 54, 7),
    ])
    # left lower cluster
    draw_crystal_cluster(d, 58, 386, [
        (34, -58, 13), (54, -30, 11), (18, -78, 10), (66, -56, 8),
    ])

    # pale silk glow and webs
    scene = paste_glow(scene, 180, 172, 330, (168, 205, 197), peak=34, power=1.8)
    d = ImageDraw.Draw(scene)
    web_hub = (168, 166)
    anchors = [
        (42, 112), (96, 98), (160, 92), (228, 100), (280, 132),
        (304, 184), (286, 236), (236, 268), (166, 278), (100, 248), (54, 200),
    ]
    draw_web(d, web_hub, anchors, rnd)
    # small web in the upper right
    hub2 = (660, 148)
    anchors2 = [(576, 110), (636, 94), (700, 102), (728, 146),
                (722, 204), (672, 230), (608, 210), (582, 168)]
    draw_web(d, hub2, anchors2, rnd, col=(105, 130, 128, 255),
             accent=(162, 188, 182, 255))

    # hanging loose threads
    for sx, sy, ex, ey in [(520, 92, 512, 186), (556, 106, 568, 228),
                           (474, 90, 476, 150), (612, 94, 620, 160)]:
        stroke_open(d, catmull([(sx, sy), ((sx + ex) / 2 + 6, (sy + ey) / 2), (ex, ey)], False, 10),
                    (124, 151, 147, 255), 1.0)

    # floor
    floor = [
        (26, 452), (96, 448), (170, 454), (250, 449), (330, 455),
        (410, 451), (490, 456), (570, 451), (650, 456), (734, 451),
        (734, 492), (26, 492),
    ]
    d.polygon(sc_pts(floor), fill=(26, 36, 38, 255))
    stroke_open(d, catmull(floor[:10], False, 10), (70, 92, 92, 255), 1.3)
    # worn path across the hall
    path = [(190, 473), (300, 467), (420, 469), (540, 466), (620, 474),
            (540, 488), (360, 490), (230, 486)]
    d.polygon(sc_pts(path), fill=(37, 48, 49, 255))
    # flagstone seams and pebbles
    for x, y0, y1 in [(180, 456, 480), (290, 460, 490), (470, 460, 488), (610, 458, 484)]:
        d.line([(x * S, y0 * S), ((x - 14) * S, y1 * S)],
               fill=(21, 29, 31, 255), width=max(1, int(1.1 * S)))
    for _ in range(26):
        x = rnd.uniform(34, 726)
        y = rnd.uniform(462, 488)
        rx, ry = rnd.uniform(1.0, 3.4), rnd.uniform(0.7, 1.8)
        col = rnd.choice([(40, 54, 55), (18, 25, 27), (54, 70, 70)])
        d.ellipse([(x - rx) * S, (y - ry) * S, (x + rx) * S, (y + ry) * S],
                  fill=rgba(col, 255))

    # dry husks and old bones
    draw_husk(d, 306, 464, 1.0, 1)
    draw_husk(d, 558, 473, 0.78, -1)
    draw_bone(d, [(388, 478), (414, 469), (444, 470), (470, 480)], 2.6)
    draw_bone(d, [(622, 470), (648, 463), (676, 466)], 2.2)
    for rx, ry in [(364, 486), (642, 482), (238, 477)]:
        ellipse(d, rx, ry, 4.0, 2.2, outline=(150, 138, 115, 255), width=1.2)

    # soft shadow under the hanging spider
    scene = paste_glow(scene, 424, 462, 330, (7, 11, 13), peak=120, power=2.0)
    d = ImageDraw.Draw(scene)

    # ---------- cave weaver ----------
    ink = (17, 15, 14, 255)
    leg_fill = (57, 47, 41, 255)

    # thread from the ceiling to the spinnerets
    stroke_open(d, catmull([(447, 90), (444, 114), (449, 138), (446, 166)], False, 12),
                (197, 219, 213, 255), 2.0)
    stroke_open(d, [(447, 90), (447, 100)], (224, 238, 233, 255), 1.0)
    # ceiling anchor knot
    for ax, ay in [(428, 92), (466, 92), (440, 90), (458, 91)]:
        stroke_open(d, [(447, 96), (ax, ay)], (152, 180, 174, 255), 1.0)
    ellipse(d, 447, 96, 4.2, 3.4, fill=(204, 224, 217, 255),
            outline=(86, 114, 111, 255), width=1.0)

    # eight long legs
    legs = [
        ([(388, 278), (312, 214), (258, 180), (198, 160)], [10.5, 7.2, 4.6, 1.7]),
        ([(380, 292), (278, 282), (210, 262), (154, 238)], [11.0, 7.6, 4.8, 1.7]),
        ([(382, 310), (288, 344), (226, 382), (176, 414)], [11.0, 7.6, 4.8, 1.7]),
        ([(400, 324), (332, 386), (300, 428), (268, 452)], [10.5, 7.2, 4.4, 1.6]),
        ([(446, 274), (528, 212), (588, 178), (648, 158)], [10.5, 7.2, 4.6, 1.7]),
        ([(456, 290), (558, 278), (630, 258), (688, 236)], [11.0, 7.6, 4.8, 1.7]),
        ([(458, 310), (550, 348), (612, 386), (662, 416)], [11.0, 7.6, 4.8, 1.7]),
        ([(438, 324), (510, 384), (548, 428), (578, 452)], [10.5, 7.2, 4.4, 1.6]),
    ]
    for pts, widths in legs:
        draw_leg(d, pts, widths, leg_fill, ink, rnd)

    # abdomen (basin-sized)
    abdomen_local = [
        (0, -68), (34, -56), (56, -24), (64, 12), (50, 46),
        (22, 68), (-8, 72), (-38, 58), (-58, 28), (-62, -10),
        (-48, -44), (-24, -62),
    ]
    ax, ay = 448, 226
    abdomen_pts = [(ax + x, ay + y) for x, y in catmull(abdomen_local, True, 14)]
    filled_gradient_shape(scene, abdomen_pts, [
        (0.0, (68, 56, 47)),
        (0.45, (47, 39, 33)),
        (1.0, (31, 26, 23)),
    ])
    stroke_closed(d, abdomen_pts, ink, 2.3)
    body_bristles(d, abdomen_pts, (ax, ay), rnd)
    # abdomen sheen and soft markings
    stroke_open(d, catmull([(ax - 40, ay - 22), (ax - 26, ay - 46), (ax - 2, ay - 56)], False, 10),
                (108, 104, 92, 255), 2.0)
    # chitin plates and subtle chevrons
    for i, yy in enumerate([-32, -8, 18, 40]):
        spread = 18 + i * 3
        stroke_open(d, catmull([(ax - spread, ay + yy), (ax, ay + yy + 8),
                                (ax + spread, ay + yy)], False, 8),
                    (24, 20, 18, 255), 1.5)
        stroke_open(d, catmull([(ax - spread + 5, ay + yy + 3), (ax, ay + yy + 10),
                                (ax + spread - 5, ay + yy + 3)], False, 8),
                    (78, 66, 55, 255), 1.0)
    # few scattered pale bristle flecks
    for _ in range(22):
        ang = rnd.uniform(0, 2 * math.pi)
        rad = rnd.uniform(8, 50)
        px = ax + math.cos(ang) * rad * 0.85
        py = ay + math.sin(ang) * rad
        rr = rnd.uniform(0.5, 1.2)
        d.ellipse([(px - rr) * S, (py - rr) * S, (px + rr) * S, (py + rr) * S],
                  fill=(104, 91, 76, 255))

    # cephalothorax
    ceph_local = [
        (0, -40), (28, -30), (42, -6), (40, 20), (24, 36),
        (0, 42), (-24, 36), (-40, 20), (-42, -6), (-28, -30),
    ]
    cx, cy = 420, 296
    ceph_pts = [(cx + x, cy + y) for x, y in catmull(ceph_local, True, 14)]
    filled_gradient_shape(scene, ceph_pts, [
        (0.0, (72, 59, 49)),
        (0.55, (51, 42, 35)),
        (1.0, (36, 30, 26)),
    ])
    stroke_closed(d, ceph_pts, ink, 2.2)
    body_bristles(d, ceph_pts, (cx, cy), rnd)
    stroke_open(d, catmull([(cx - 24, cy - 16), (cx - 6, cy - 30), (cx + 12, cy - 28)], False, 10),
                (112, 98, 82, 255), 1.8)
    # almost no eyes: four faint dimples
    for ex, ey in [(cx - 14, cy + 20), (cx - 3, cy + 27), (cx + 10, cy + 24), (cx + 15, cy + 14)]:
        ellipse(d, ex, ey, 1.7, 1.5, fill=(23, 19, 17, 255),
                outline=(88, 75, 63, 255), width=0.8)

    # chelicerae and fangs
    for (bx, by, tx, ty) in [(406, 322, 390, 353), (424, 324, 430, 356)]:
        fang = catmull(
            [(bx - 7, by), (bx + 7, by), (bx + 5, by + 16),
             (tx + 2, ty), (tx - 2, ty), (bx - 4, by + 14)],
            True, 10,
        )
        d.polygon(sc_pts(fang), fill=(66, 37, 32, 255))
        stroke_closed(d, fang, ink, 1.5)
        stroke_open(d, catmull([(bx - 2, by + 4), (tx - 1, ty - 4)], False, 6),
                    (146, 102, 80, 255), 1.3)
    # venom bead
    ellipse(d, 392, 356, 2.2, 3.2, fill=(214, 164, 86, 255),
            outline=(104, 69, 36, 255), width=0.8)

    # a few fresh silk strands trailing from the spinnerets
    for ex, ey in [(470, 154), (424, 150), (486, 176)]:
        stroke_open(d, catmull([(448, 160), ((448 + ex) / 2 + 4, (160 + ey) / 2), (ex, ey)], False, 10),
                    (192, 214, 207, 255), 1.4)

    return scene


def draw_spider_icon(d, ox, oy, scale=1.0, color=(92, 78, 62, 255)):
    # tiny spider silhouette for the legend
    for side in (-1, 1):
        for i, (dx, dy, bend) in enumerate([(22, -17, -4), (27, 0, -3),
                                            (24, 17, 3), (16, 29, 5)]):
            p0 = (ox + side * 5 * scale, oy)
            p1 = (ox + side * (17) * scale, oy + (dy * 0.55) * scale)
            p2 = (ox + side * dx * scale, oy + dy * scale)
            stroke_open(d, [(p0[0], p0[1]), (p1[0], p1[1]), (p2[0], p2[1])],
                        color, max(1.0, 1.6 * scale))
    ellipse(d, ox, oy + 4 * scale, 8 * scale, 10 * scale, fill=color)
    ellipse(d, ox, oy - 9 * scale, 7 * scale, 7 * scale, fill=color)


def draw_moon_web_icon(d, ox, oy, scale=1.0):
    col = (96, 120, 117, 255)
    for dx, dy in [(-24, -16), (0, -26), (24, -16), (26, 8), (0, 24), (-26, 8)]:
        d.line([sc((ox, oy)), sc((ox + dx * scale, oy + dy * scale))],
               fill=col, width=max(1, int(1.0 * S)))
    for f in (0.45, 0.8):
        pts = []
        for k in range(13):
            a = math.pi * 2 * k / 12
            pts.append((ox + math.cos(a) * 25 * f * scale,
                        oy + math.sin(a) * 19 * f * scale))
        stroke_closed(d, pts, col, 1.0)
    ellipse(d, ox, oy, 4.2 * scale, 4.2 * scale, fill=(116, 142, 138, 255))


def main():
    base = paper_base(seed=13)
    base = draw_header(base, "ПЕЩЕРНЫЕ ПРЯДИЛЬЩИКИ", "ТКАЦКИЕ ЗАЛЫ  ·  ЛУННАЯ НИТЬ")
    base = add_scene(base, draw_scene())

    base = add_tag(base, 42, 104, "Ткацкие залы")
    base = add_tag(base, 540, 104, "Лунная нить")

    d = ImageDraw.Draw(base)
    d.line([(38 * S, 499 * S), ((W - 38) * S, 499 * S)],
           fill=(168, 149, 120, 255), width=max(1, int(0.9 * S)))
    draw_spider_icon(d, 76, 520, 1.0, (92, 78, 62, 255))
    legend_font = ImageFont.truetype(SANS_BOLD, int(13 * S))
    d.text((128 * S, 512 * S), "Пещерные прядильщики", font=legend_font, fill=(44, 39, 32, 255))
    d.line([(340 * S, 507 * S), (340 * S, 536 * S)],
           fill=(190, 173, 146, 255), width=max(1, int(1.0 * S)))
    draw_moon_web_icon(d, 372, 521, 0.86)
    d.text((414 * S, 512 * S), "Лунная нить", font=legend_font, fill=(44, 39, 32, 255))

    finish(base, OUT, grain_seed=20241209)


if __name__ == "__main__":
    main()
