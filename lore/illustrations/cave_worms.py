#!/usr/bin/env python3
"""Глубинные черви в Червоточине у воды Слезы.

Детерминированная иллюстрация для лора, Pillow, без нейросетей.
Пересборка: python3 lore/illustrations/cave_worms.py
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
OUT = HERE / "cave-worms.png"


def teardrop(cx, cy, w, h):
    return catmull(
        [(cx, cy - h), (cx + w * 0.55, cy - h * 0.05), (cx + w * 0.5, cy + h * 0.62),
         (cx, cy + h), (cx - w * 0.5, cy + h * 0.62), (cx - w * 0.55, cy - h * 0.05)],
        True, 12,
    )


def rot_local(points, cx, cy, angle):
    c, s = math.cos(angle), math.sin(angle)
    return [(cx + u * c - v * s, cy + u * s + v * c) for u, v in points]


def body_ribbon(centers, side, f0, f1):
    a = [(c[0] + (p[0] - c[0]) * f0, c[1] + (p[1] - c[1]) * f0)
         for c, p in zip(centers, side)]
    b = [(c[0] + (p[0] - c[0]) * f1, c[1] + (p[1] - c[1]) * f1)
         for c, p in zip(centers, side)]
    return a + b[::-1]


def draw_scene():
    scene = Image.new("RGBA", (CW, CH), (0, 0, 0, 255))
    d = ImageDraw.Draw(scene)
    rnd = random.Random(107)

    # warm polished galleries of Chervotochina
    fill_gradient(scene, 26, 88, 734, 492, [
        (0.0, (57, 41, 31)),
        (0.45, (78, 54, 38)),
        (1.0, (44, 32, 24)),
    ])
    scene = paste_glow(scene, 360, 250, 560, (198, 130, 76), peak=42, power=1.8)
    scene = paste_glow(scene, 650, 250, 320, (222, 150, 84), peak=54, power=1.9)

    # polished wall strata
    for i in range(9):
        y0 = 110 + i * 39 + rnd.uniform(-6, 6)
        pts = [(26, y0)]
        for x in range(80, 735, 70):
            pts.append((x, y0 + math.sin(x * 0.017 + i) * 11 + rnd.uniform(-3, 3)))
        pts.extend([(734, y0), (734, y0 + 20), (26, y0 + 20)])
        tone = rnd.choice([(88, 62, 44), (64, 45, 33), (74, 51, 37)])
        d.polygon(sc_pts(pts), fill=rgba(tone, 255))
        stroke_open(d, catmull(pts[:10], False, 8),
                    rgba(mix(tone, (172, 122, 82), 0.35), 255), 1.0)

    # left gallery mouth
    mouth_outer = arch_poly(26, 196, 462, 382)
    d.polygon(sc_pts(mouth_outer), fill=(46, 32, 23, 255))
    for inset, col in [(10, (95, 66, 46)), (20, (57, 39, 28)), (30, (36, 24, 17))]:
        d.polygon(sc_pts(arch_poly(26 + inset, 196 - inset, 462, 382)),
                  fill=rgba(col, 255))
    stroke_open(
        d,
        catmull(arch_poly(42, 180, 460, 390)[:22], False, 6),
        (132, 94, 64, 255), 1.6,
    )

    # right rock face where the worm is grinding
    wall_face = [
        (676, 88), (734, 88), (734, 492), (626, 492),
        (642, 410), (662, 352), (656, 306), (666, 262), (660, 212), (670, 152),
    ]
    d.polygon(sc_pts(wall_face), fill=(104, 71, 48, 255))
    wall_light = [
        (690, 180), (734, 160), (734, 350), (694, 360), (678, 292), (690, 236),
    ]
    d.polygon(sc_pts(wall_light), fill=(124, 85, 56, 255))
    stroke_closed(d, wall_face, (47, 32, 23, 255), 1.6)
    # fresh scrape grooves on the wall
    for rr, col, width in [
        (58, (70, 47, 33), 5.0),
        (48, (141, 99, 66), 3.0),
        (38, (74, 49, 34), 4.0),
        (28, (158, 113, 77), 2.4),
    ]:
        x = 676
        pts = []
        for k in range(19):
            a = -1.05 + 2.1 * k / 18
            pts.append((x + math.cos(a) * rr * 0.55, 258 + math.sin(a) * rr))
        stroke_open(d, pts, rgba(col, 255), width)

    # floor
    floor = [
        (26, 452), (100, 450), (180, 456), (260, 452), (340, 458),
        (420, 454), (500, 459), (580, 455), (660, 459), (734, 454),
        (734, 492), (26, 492),
    ]
    d.polygon(sc_pts(floor), fill=(48, 34, 25, 255))
    stroke_open(d, catmull(floor[:10], False, 10), (104, 75, 52, 255), 1.2)

    # water pool of Sleza
    pool = catmull(
        [(56, 462), (98, 453), (164, 450), (232, 453), (292, 460),
         (308, 474), (284, 486), (216, 490), (146, 489), (88, 482)],
        True, 14,
    )
    d.polygon(sc_pts(pool), fill=(58, 93, 92, 255))
    stroke_closed(d, pool, (32, 55, 55, 255), 1.6)
    stroke_open(d, catmull([(78, 464), (140, 456), (212, 457), (272, 464)], False, 10),
                (118, 155, 150, 255), 1.4)
    for rx, ry in [(30, 9), (20, 6), (10, 3.4)]:
        ellipse(d, 268, 472, rx, ry, outline=(126, 163, 157, 255), width=1.1)
    stroke_open(d, catmull([(112, 478), (156, 474), (194, 477)], False, 8),
                (92, 129, 126, 255), 1.2)
    # warm reflection on water
    for x0, x1, yy in [(92, 142, 472), (146, 190, 480), (72, 106, 466)]:
        d.line([(x0 * S, yy * S), (x1 * S, yy * S)],
               fill=(158, 126, 92, 255), width=max(1, int(1.2 * S)))

    # ceiling water beads and falling drops
    stroke_open(d, catmull([(196, 99), (252, 96), (316, 100), (386, 95)], False, 10),
                (104, 138, 133, 255), 1.2)
    for bx, by, bw, bh in [(236, 103, 5, 6.5), (268, 100, 4.4, 6), (306, 104, 4.8, 6.5)]:
        ellipse(d, bx, by, bw, bh, fill=(150, 188, 182, 255),
                outline=(60, 96, 94, 255), width=1.0)
    for dx, dy, dw, dh in [(252, 170, 4.6, 8.6), (274, 250, 5.2, 9.6), (294, 330, 4.6, 8.8)]:
        drop = teardrop(dx, dy, dw, dh)
        d.polygon(sc_pts(drop), fill=(156, 194, 188, 255))
        stroke_closed(d, drop, (56, 91, 89, 255), 1.2)
        ellipse(d, dx - dw * 0.18, dy + dh * 0.1, 1.0, 1.8, fill=(223, 239, 234, 255))

    # mineral dump with sprouts
    dump = catmull(
        [(506, 492), (520, 470), (548, 449), (586, 438), (622, 437),
         (656, 446), (688, 460), (712, 477), (724, 492)],
        True, 14,
    )
    d.polygon(sc_pts(dump), fill=(142, 94, 59, 255))
    stroke_closed(d, dump, (64, 41, 27, 255), 1.6)
    inner_dump = catmull(
        [(548, 486), (562, 464), (592, 450), (622, 449), (650, 458),
         (674, 474), (682, 488)],
        True, 12,
    )
    d.polygon(sc_pts(inner_dump), fill=(172, 116, 69, 255))
    for _ in range(30):
        x = rnd.uniform(528, 706)
        y = rnd.uniform(448, 486)
        rx = rnd.uniform(1.2, 4.0)
        ry = rnd.uniform(0.8, 2.2)
        col = rnd.choice([(112, 75, 48), (196, 142, 84), (88, 72, 58), (152, 128, 94)])
        d.ellipse([(x - rx) * S, (y - ry) * S, (x + rx) * S, (y + ry) * S],
                  fill=rgba(col, 255))
    # mineral crystals
    for cx, cy, cw, ch in [(572, 462, 5, 12), (604, 470, 6, 14), (654, 464, 5, 11)]:
        shard = [(cx, cy - ch), (cx + cw, cy), (cx + cw * 0.4, cy + ch * 0.5),
                 (cx - cw * 0.6, cy + ch * 0.4)]
        d.polygon(sc_pts(shard), fill=(194, 202, 182, 255))
        stroke_closed(d, shard, (92, 102, 88, 255), 1.0)
    # sprouts
    for sx, sy, h, lean in [(555, 462, 22, -6), (592, 452, 27, 4), (632, 455, 24, -4),
                            (672, 470, 20, 6)]:
        stem = catmull([(sx, sy), (sx + lean * 0.4, sy - h * 0.55), (sx + lean, sy - h)], False, 10)
        stroke_open(d, stem, (126, 154, 106, 255), 1.7)
        for f, side in [(0.55, -1), (0.78, 1), (1.0, 0)]:
            px = sx + lean * f
            py = sy - h * f
            if side == 0:
                ellipse(d, px, py, 3.0, 2.0, fill=(166, 190, 130, 255),
                        outline=(84, 108, 70, 255), width=0.9)
            else:
                leaf = catmull(
                    [(px, py), (px + side * 9, py - 5), (px + side * 12, py - 1),
                     (px + side * 4, py + 3)], True, 8,
                )
                d.polygon(sc_pts(leaf), fill=(156, 182, 122, 255))
                stroke_closed(d, leaf, (84, 108, 70, 255), 0.9)
    # warm vapour over the dump
    for vx, vy, vh in [(580, 432, 46), (626, 428, 58), (672, 438, 42)]:
        stroke_open(d, catmull([(vx, vy), (vx - 5, vy - vh * 0.45),
                                (vx + 6, vy - vh * 0.75), (vx, vy - vh)], False, 10),
                    (130, 103, 78, 255), 1.5)

    # ---------- giant blind worm ----------
    spine = [
        (48, 426), (76, 418), (104, 409), (168, 412), (242, 402),
        (320, 384), (400, 356), (474, 328), (538, 302), (584, 286),
    ]
    widths = [12, 30, 48, 72, 92, 100, 98, 88, 74, 60]
    body_poly, centers, w_out, left, right = curve_widths(spine, widths, 18)
    d.polygon(sc_pts(body_poly), fill=(136, 86, 71, 255))

    # lower shadow ribbon and upper wet highlight
    shadow_band = body_ribbon(centers, left, 0.30, 0.97)
    d.polygon(sc_pts(shadow_band), fill=(104, 62, 53, 255))
    hi_band = body_ribbon(centers, right, 0.42, 0.96)
    d.polygon(sc_pts(hi_band), fill=(164, 110, 91, 255))
    sheen_band = body_ribbon(centers, right, 0.72, 0.93)
    d.polygon(sc_pts(sheen_band), fill=(191, 138, 114, 255))

    # segment grooves
    for idx in range(10, len(centers) - 8, 9):
        p1, p2 = left[idx], right[idx]
        d.line([sc(p1), sc(p2)], fill=(84, 49, 42, 255), width=max(1, int(2.0 * S)))
        if idx + 2 < len(left):
            d.line([sc(left[idx + 2]), sc(right[idx + 2])],
                   fill=(168, 116, 96, 255), width=max(1, int(0.9 * S)))
        # small wrinkle accent near the ring
        c = centers[idx]
        d.line([sc((c[0], c[1])), sc((c[0] + 1.5, c[1] + 1.5))],
               fill=(102, 61, 52, 255), width=max(1, int(1.0 * S)))

    stroke_closed(d, body_poly, (47, 28, 23, 255), 2.2)

    # skin pores and mucus flecks
    for _ in range(46):
        idx = rnd.randrange(10, len(centers) - 10)
        c, l, r = centers[idx], left[idx], right[idx]
        f = rnd.uniform(-0.55, 0.55)
        px = c[0] + (r[0] - c[0]) * f
        py = c[1] + (r[1] - c[1]) * f
        rr = rnd.uniform(0.5, 1.4)
        col = rnd.choice([(190, 136, 112), (108, 66, 55), (154, 102, 84)])
        d.ellipse([(px - rr) * S, (py - rr) * S, (px + rr) * S, (py + rr) * S],
                  fill=rgba(col, 255))
    for _ in range(14):
        idx = rnd.randrange(14, len(centers) - 14)
        c, r = centers[idx], right[idx]
        px = c[0] + (r[0] - c[0]) * rnd.uniform(0.45, 0.8)
        py = c[1] + (r[1] - c[1]) * rnd.uniform(0.45, 0.8)
        rr = rnd.uniform(0.7, 1.5)
        d.ellipse([(px - rr) * S, (py - rr * 0.8) * S,
                   (px + rr) * S, (py + rr * 0.8) * S], fill=(223, 182, 158, 255))

    # head at the end of the body, no eyes
    end = spine[-1]
    prev = spine[-2]
    dx, dy = end[0] - prev[0], end[1] - prev[1]
    ln = math.hypot(dx, dy) or 1.0
    ux, uy = dx / ln, dy / ln
    angle = math.atan2(uy, ux)
    if angle > math.pi / 2:
        angle -= math.pi
    if angle < -math.pi / 2:
        angle += math.pi
    hx, hy = end[0] + ux * 26, end[1] + uy * 26
    head_local = [
        (-48, -30), (-34, -43), (-10, -45), (16, -41), (40, -33),
        (56, -21), (64, -7), (62, 10), (52, 23), (36, 31),
        (12, 35), (-14, 35), (-34, 29), (-46, 15), (-51, -6),
    ]
    head_pts = rot_local(catmull(head_local, True, 14), hx, hy, angle)
    filled_gradient_shape(scene, head_pts, [(0, (158, 104, 86)), (1, (112, 69, 58))])
    stroke_closed(d, head_pts, (47, 28, 23, 255), 2.2)
    # head wet ridge
    ridge_local = [(-32, -34), (-10, -40), (16, -36), (38, -28)]
    stroke_open(d, rot_local(catmull(ridge_local, False, 10), hx, hy, angle),
                (190, 136, 112, 255), 1.8)

    # ring of hard plates instead of teeth
    mx, my = hx + ux * 62, hy + uy * 62
    mouth_outer = rot_local(
        [(22 * math.cos(a), 35 * math.sin(a)) for a in
         [math.pi * k / 36 for k in range(72)]],
        mx, my, angle,
    )
    d.polygon(sc_pts(mouth_outer), fill=(176, 156, 132, 255))
    stroke_closed(d, mouth_outer, (50, 33, 25, 255), 1.8)
    mouth_inner_local = [(14 * math.cos(a), 24 * math.sin(a)) for a in
                         [math.pi * k / 32 for k in range(64)]]
    mouth_inner = rot_local(mouth_inner_local, mx, my, angle)
    d.polygon(sc_pts(mouth_inner), fill=(34, 20, 17, 255))
    # hard plates around the mouth
    n_plates = 12
    for i in range(n_plates):
        a = 2 * math.pi * i / n_plates + 0.12
        da = 2 * math.pi / n_plates * 0.36
        outer = (22 * math.cos(a - da), 35 * math.sin(a - da))
        outer2 = (22 * math.cos(a + da), 35 * math.sin(a + da))
        inner = (10.5 * math.cos(a), 17.5 * math.sin(a))
        plate = rot_local([outer, outer2, inner], mx, my, angle)
        col = (203, 187, 160, 255) if i % 2 == 0 else (152, 136, 113, 255)
        d.polygon(sc_pts(plate), fill=col)
        stroke_closed(d, plate, (55, 37, 27, 255), 1.1)
    # dark throat slit
    throat = rot_local(
        catmull([(4, -10), (6, 0), (4, 10), (-2, 6), (-4, 0), (-2, -6)], True, 10),
        mx, my, angle,
    )
    d.polygon(sc_pts(throat), fill=(22, 13, 11, 255))

    # rock chips and dust at the bite
    for _ in range(34):
        px = rnd.uniform(654, 730)
        py = rnd.uniform(196, 332)
        rr = rnd.uniform(0.6, 2.4)
        col = rnd.choice([(206, 164, 124), (152, 108, 74), (102, 70, 48), (228, 196, 156)])
        if rnd.random() < 0.45:
            tri = [(px, py - rr), (px + rr, py + rr * 0.6), (px - rr * 0.8, py + rr * 0.4)]
            d.polygon(sc_pts(tri), fill=rgba(col, 255))
        else:
            d.ellipse([(px - rr) * S, (py - rr) * S, (px + rr) * S, (py + rr) * S],
                      fill=rgba(col, 255))
    # occasional droplets of mucus on the head/body
    for px, py, rr in [(hx - 4, hy - 20, 2.0), (hx + 14, hy + 12, 1.6), (hx - 18, hy + 8, 1.4)]:
        ellipse(d, px, py, rr, rr * 0.8, fill=(216, 172, 148, 255))

    return scene


def draw_worm_icon(d, ox, oy, scale=1.0, color=(96, 78, 58, 255)):
    pts = [(ox + (-30 + i * 10) * scale,
            oy + (6 * math.sin(i * 1.15) - i * 0.8) * scale) for i in range(7)]
    widths = [5 * scale, 8 * scale, 10 * scale, 10 * scale, 9 * scale, 7 * scale, 3 * scale]
    poly, _, _, _, _ = curve_widths(pts, widths, 10)
    d.polygon(sc_pts(poly), fill=color)


def main():
    base = paper_base(seed=9)
    base = draw_header(base, "ГЛУБИННЫЕ ЧЕРВИ", "ЧЕРВОТОЧИНА  ·  СЛЕЗА")
    base = add_scene(base, draw_scene())

    base = add_tag(base, 42, 104, "Червоточина")
    base = add_tag(base, 42, 136, "Слеза")
    base = add_tag(base, 534, 104, "То, Что Точит")

    d = ImageDraw.Draw(base)
    d.line([(38 * S, 499 * S), ((W - 38) * S, 499 * S)],
           fill=(168, 149, 120, 255), width=max(1, int(0.9 * S)))
    draw_worm_icon(d, 76, 520, 1.0, (104, 82, 60, 255))
    legend_font = ImageFont.truetype(SANS_BOLD, int(13 * S))
    d.text((132 * S, 512 * S), "Глубинные черви", font=legend_font, fill=(44, 39, 32, 255))
    d.line([(318 * S, 507 * S), (318 * S, 536 * S)],
           fill=(190, 173, 146, 255), width=max(1, int(1.0 * S)))
    # droplet icon
    drop = teardrop(356, 521, 8, 12)
    d.polygon(sc_pts(drop), fill=(104, 138, 134, 255))
    stroke_closed(d, drop, (58, 84, 81, 255), 1.0)
    ellipse(d, 354, 522, 1.3, 2.2, fill=(236, 246, 241, 255))
    d.text((384 * S, 512 * S), "Слеза", font=legend_font, fill=(44, 39, 32, 255))

    finish(base, OUT, grain_seed=20241208)


if __name__ == "__main__":
    main()
