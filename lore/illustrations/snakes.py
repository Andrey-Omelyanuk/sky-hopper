#!/usr/bin/env python3
"""Печные змеи у Печи Сердца в Карн-Думе.

Детерминированная иллюстрация для лора, Pillow, без нейросетей.
Пересборка: python3 lore/illustrations/snakes.py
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
OUT = HERE / "snakes.png"


def rot_local(points, cx, cy, angle):
    c, s = math.cos(angle), math.sin(angle)
    return [(cx + u * c - v * s, cy + u * s + v * c) for u, v in points]


def body_ribbon(centers, side, f0, f1):
    a = [(c[0] + (p[0] - c[0]) * f0, c[1] + (p[1] - c[1]) * f0)
         for c, p in zip(centers, side)]
    b = [(c[0] + (p[0] - c[0]) * f1, c[1] + (p[1] - c[1]) * f1)
         for c, p in zip(centers, side)]
    return a + b[::-1]


def teardrop(cx, cy, w, h):
    return catmull(
        [(cx, cy - h), (cx + w * 0.55, cy - h * 0.05), (cx + w * 0.5, cy + h * 0.62),
         (cx, cy + h), (cx - w * 0.5, cy + h * 0.62), (cx - w * 0.55, cy - h * 0.05)],
        True, 12,
    )


def draw_small_snake(d, ox, oy):
    # coiled background snake on a ledge by the glowing crack
    ellipse(d, ox + 2, oy + 16, 58, 9, fill=(28, 22, 20, 255))
    # tapered tail leaving the outer coil
    tail_pts = [(ox - 54, oy + 5), (ox - 74, oy + 9), (ox - 92, oy + 14)]
    tail_poly, _, _, _, _ = curve_widths(tail_pts, [8, 5, 1.5], 10)
    d.polygon(sc_pts(tail_poly), fill=(86, 46, 35, 255))
    stroke_closed(d, tail_poly, (36, 23, 19, 255), 1.1)
    ellipse(d, ox - 4, oy + 2, 58, 18, outline=(86, 46, 35, 255), width=8.5)
    ellipse(d, ox - 4, oy + 2, 56, 15, outline=(132, 77, 51, 255), width=1.4)
    ellipse(d, ox - 14, oy - 8, 38, 12, outline=(102, 56, 40, 255), width=7.5)
    ellipse(d, ox - 14, oy - 8, 36, 10, outline=(148, 88, 57, 255), width=1.2)
    # scale ticks along the coils
    for ring, (rcx, rcy, rx, ry, rad) in enumerate([
        (ox - 4, oy + 2, 58, 18, 4.2), (ox - 14, oy - 8, 38, 12, 3.6)
    ]):
        for deg in range(0, 360, 22):
            a = math.radians(deg)
            px = rcx + math.cos(a) * (rx - 2)
            py = rcy + math.sin(a) * (ry - 1)
            dxn, dyn = math.cos(a) * rad, math.sin(a) * rad * 0.6
            col = (168, 102, 66, 255) if (deg // 22 + ring) % 2 == 0 else (52, 30, 23, 255)
            d.line([sc((px - dxn, py - dyn)), sc((px + dxn, py + dyn))],
                   fill=col, width=max(1, int(0.9 * S)))
    neck_pts = [(ox + 36, oy - 4), (ox + 52, oy - 16), (ox + 64, oy - 25)]
    poly, _, _, _, _ = curve_widths(neck_pts, [13, 10, 8], 12)
    d.polygon(sc_pts(poly), fill=(99, 55, 40, 255))
    stroke_closed(d, poly, (36, 23, 19, 255), 1.4)
    head = catmull(
        [(0, -5), (10, -5.5), (20, -2), (24, 1), (20, 4.5),
         (10, 6), (0, 5), (-4, 0)],
        True, 10,
    )
    hx, hy = ox + 74, oy - 30
    angle = -0.45
    hp = rot_local(head, hx, hy, angle)
    d.polygon(sc_pts(hp), fill=(112, 62, 43, 255))
    stroke_closed(d, hp, (36, 23, 19, 255), 1.3)
    e = rot_local([(12, -2)], hx, hy, angle)[0]
    ellipse(d, e[0], e[1], 1.8, 1.5, fill=(208, 148, 66, 255),
            outline=(38, 25, 18, 255), width=0.7)
    ellipse(d, e[0] + 0.3, e[1], 0.45, 1.2, fill=(24, 18, 14, 255))


def draw_scene():
    scene = Image.new("RGBA", (CW, CH), (0, 0, 0, 255))
    d = ImageDraw.Draw(scene)
    rnd = random.Random(307)

    # basalt forge interior
    fill_gradient(scene, 26, 88, 734, 492, [
        (0.0, (38, 32, 31)),
        (0.48, (46, 37, 34)),
        (1.0, (29, 24, 23)),
    ])
    scene = paste_glow(scene, 626, 332, 540, (228, 140, 70), peak=62, power=1.9)
    scene = paste_glow(scene, 636, 392, 240, (255, 190, 106), peak=72, power=1.9)
    d = ImageDraw.Draw(scene)

    # basalt block seams on the dark wall
    for row, y in enumerate(range(104, 430, 46)):
        d.line([(26 * S, y * S), (734 * S, y * S)],
               fill=(30, 26, 25, 255), width=max(1, int(1.2 * S)))
        x = 26 + (30 if row % 2 else 0)
        while x < 734:
            d.line([(x * S, y * S), (x * S, (y + 46) * S)],
                   fill=(30, 26, 25, 255), width=max(1, int(1.1 * S)))
            x += 62
    for _ in range(90):
        x = rnd.uniform(34, 530)
        y = rnd.uniform(96, 420)
        rr = rnd.uniform(0.6, 2.0)
        col = rnd.choice([(58, 47, 42), (33, 28, 26), (63, 49, 42)])
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=rgba(col, 255))

    # warm glowing cracks in the left wall
    for gx, gy, diam, peak in [(112, 366, 200, 72), (88, 278, 130, 46)]:
        scene = paste_glow(scene, gx, gy, diam, (232, 132, 60), peak=peak, power=1.9)
    d = ImageDraw.Draw(scene)
    cracks = [
        [(48, 296), (64, 310), (70, 334), (86, 344), (94, 368),
         (112, 380), (120, 404), (146, 416), (160, 438)],
        [(70, 334), (84, 352), (82, 374), (96, 392)],
        [(94, 368), (110, 362), (126, 370)],
        [(58, 240), (72, 250), (78, 268), (94, 278), (102, 296)],
    ]
    for crack in cracks:
        d.line(sc_pts(crack), fill=(72, 31, 21, 255),
               width=max(1, int(4.8 * S)), joint="curve")
        d.line(sc_pts(crack), fill=(232, 126, 56, 255),
               width=max(1, int(2.2 * S)), joint="curve")
        for i in range(len(crack) - 1):
            if i % 2 == 0:
                d.line([sc(crack[i]), sc(crack[i + 1])],
                       fill=(255, 214, 138, 255), width=max(1, int(1.0 * S)))
        for x, y in crack[1:-1]:
            for _ in range(2):
                rx = x + rnd.uniform(-5, 5)
                ry = y + rnd.uniform(-5, 5)
                rr = rnd.uniform(0.5, 1.2)
                d.ellipse([(rx - rr) * S, (ry - rr) * S, (rx + rr) * S, (ry + rr) * S],
                          fill=(244, 170, 88, 255))

    # ledge with the second coiled snake
    ledge = [(52, 392), (110, 386), (190, 388), (252, 394),
             (258, 406), (220, 411), (64, 409)]
    d.polygon(sc_pts(ledge), fill=(54, 46, 42, 255))
    stroke_open(d, catmull(ledge[:5], False, 8), (152, 92, 54, 255), 1.5)
    stroke_closed(d, ledge, (27, 22, 20, 255), 1.4)
    draw_small_snake(d, 140, 378)

    # hanging chain and hook
    for i, yy in enumerate(range(96, 176, 10)):
        if i % 2 == 0:
            ellipse(d, 486, yy, 3.6, 6.0, outline=(27, 23, 22, 255), width=2.2)
            ellipse(d, 486.8, yy, 3.0, 5.4, outline=(122, 82, 54, 255), width=0.8)
        else:
            ellipse(d, 486, yy, 5.2, 3.2, outline=(27, 23, 22, 255), width=2.2)
            ellipse(d, 486.8, yy, 4.6, 2.6, outline=(122, 82, 54, 255), width=0.8)
    hook = catmull([(486, 176), (486, 188), (492, 196), (502, 196), (508, 188)], False, 10)
    stroke_open(d, hook, (26, 22, 21, 255), 5.0)
    stroke_open(d, hook, (116, 78, 52, 255), 1.5)

    # ---------- furnace of the Heart ----------
    outer = arch_poly(526, 746, 458, 300)
    inner = arch_poly(562, 710, 458, 300)
    # outer stone ring
    d.polygon(sc_pts(outer), fill=(70, 59, 54, 255))
    cx, cy = 636, 300
    r_out, r_in = 110, 74
    for i in range(16):
        a0 = math.pi * i / 16
        a1 = math.pi * (i + 1) / 16
        outer_arc = [(cx + r_out * math.cos(a), cy - r_out * math.sin(a)) for a in (a0, a1)]
        inner_arc = [(cx + r_in * math.cos(a), cy - r_in * math.sin(a)) for a in (a1, a0)]
        tint = (92, 76, 67) if i % 2 == 0 else (54, 45, 41)
        col = mix((70, 59, 54), tint, 0.5)
        d.polygon(sc_pts(outer_arc + inner_arc), fill=rgba(col, 255))
        p_in = (cx + r_in * math.cos(a0), cy - r_in * math.sin(a0))
        p_out = (cx + r_out * math.cos(a0), cy - r_out * math.sin(a0))
        d.line([sc(p_in), sc(p_out)], fill=(33, 27, 25, 255),
               width=max(1, int(1.5 * S)))
    for x0, x1 in [(526, 562), (710, 746)]:
        d.rectangle([x0 * S, 300 * S, x1 * S, 458 * S], fill=(67, 56, 51, 255))
        for yy in range(320, 458, 24):
            d.line([(x0 * S, yy * S), (x1 * S, yy * S)],
                   fill=(34, 28, 26, 255), width=max(1, int(1.3 * S)))
    # furnace hood
    hood = [(568, 190), (708, 190), (686, 136), (588, 136)]
    d.polygon(sc_pts(hood), fill=(38, 33, 32, 255))
    stroke_closed(d, hood, (21, 18, 17, 255), 1.5)
    for yy in (154, 172):
        d.line([(576 * S, yy * S), (700 * S, yy * S)],
               fill=(26, 22, 21, 255), width=max(1, int(1.2 * S)))
    stroke_open(d, [(588, 136), (568, 190)], (84, 65, 53, 255), 1.3)

    # fire inside the mouth
    mask = new_mask()
    ImageDraw.Draw(mask).polygon(sc_pts(inner), fill=255)
    fire = new_layer()
    fill_gradient(fire, 562, 226, 710, 458, [
        (0.0, (248, 212, 132)),
        (0.45, (244, 164, 80)),
        (1.0, (150, 60, 29)),
    ])
    scene.paste(fire, (0, 0), mask)
    d = ImageDraw.Draw(scene)
    # layered flames
    for pts, col in [
        ([(580, 458), (586, 404), (604, 362), (620, 390), (636, 336),
          (652, 384), (668, 358), (684, 410), (696, 458)], (222, 100, 40, 255)),
        ([(596, 458), (604, 414), (622, 380), (636, 408), (650, 366),
          (664, 408), (678, 392), (686, 458)], (246, 156, 66, 255)),
        ([(612, 458), (620, 424), (634, 396), (648, 418), (660, 392),
          (670, 458)], (255, 214, 126, 255)),
        ([(628, 458), (634, 430), (644, 408), (654, 438), (660, 458)],
         (255, 247, 208, 255)),
    ]:
        d.polygon(sc_pts(pts), fill=col)
    # coals at the base
    for _ in range(22):
        x = rnd.uniform(576, 696)
        y = rnd.uniform(440, 456)
        rx, ry = rnd.uniform(2.0, 5.5), rnd.uniform(1.4, 3.0)
        col = rnd.choice([(84, 32, 23), (186, 78, 36), (246, 158, 70), (118, 44, 26)])
        d.ellipse([(x - rx) * S, (y - ry) * S, (x + rx) * S, (y + ry) * S],
                  fill=rgba(col, 255))
    # iron grate
    for bx in (588, 616, 660, 686):
        d.line([(bx * S, 322 * S), (bx * S, 456 * S)],
               fill=(28, 23, 22, 255), width=max(1, int(6.4 * S)))
        d.line([((bx + 2.2) * S, 324 * S), ((bx + 2.2) * S, 454 * S)],
               fill=(136, 85, 48, 255), width=max(1, int(1.2 * S)))
    d.line([(566 * S, 398 * S), (706 * S, 398 * S)],
           fill=(28, 23, 22, 255), width=max(1, int(5.0 * S)))
    d.line([(566 * S, 396 * S), (706 * S, 396 * S)],
           fill=(126, 79, 45, 255), width=max(1, int(1.0 * S)))
    for bx, by in [(588, 398), (616, 398), (660, 398), (686, 398)]:
        ellipse(d, bx, by, 2.4, 2.4, fill=(108, 69, 42, 255),
                outline=(25, 20, 19, 255), width=0.8)
    # hot inner rim of the stone
    stroke_open(d, catmull(inner[:22], False, 6), (186, 104, 54, 255), 2.0)

    # furnace glow halo over the frame
    scene = paste_glow(scene, 636, 328, 380, (250, 158, 78), peak=70, power=1.9)
    scene = paste_glow(scene, 636, 396, 180, (255, 214, 142), peak=80, power=2.0)
    d = ImageDraw.Draw(scene)

    # floating embers and sparks
    for _ in range(44):
        x = rnd.uniform(500, 730)
        y = rnd.uniform(120, 448)
        rr = rnd.uniform(0.5, 1.7)
        col = rnd.choice([(255, 198, 108), (236, 142, 70), (255, 233, 170),
                          (206, 104, 48)])
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=rgba(col, 255))

    # ---------- hearth slab ----------
    slab_top = [(44, 438), (118, 426), (430, 422), (552, 434),
                (530, 450), (86, 456)]
    d.polygon(sc_pts(slab_top), fill=(74, 62, 56, 255))
    stroke_closed(d, slab_top, (31, 25, 23, 255), 1.5)
    slab_front = [(86, 456), (530, 450), (530, 488), (92, 490)]
    d.polygon(sc_pts(slab_front), fill=(47, 40, 37, 255))
    stroke_closed(d, slab_front, (24, 20, 19, 255), 1.5)
    stroke_open(d, [(86, 456), (530, 450)], (164, 104, 62, 255), 2.0)
    # iron band and rivets on the front
    d.line([(94 * S, 472 * S), (528 * S, 468 * S)],
           fill=(27, 23, 22, 255), width=max(1, int(4.2 * S)))
    d.line([(94 * S, 470.5 * S), (528 * S, 466.5 * S)],
           fill=(116, 76, 48, 255), width=max(1, int(1.0 * S)))
    for bx in range(116, 520, 46):
        ellipse(d, bx, 471, 2.0, 2.0, fill=(104, 72, 48, 255),
                outline=(25, 21, 20, 255), width=0.7)
    for crack in [[(150, 456), (142, 474), (154, 488)],
                  [(350, 452), (362, 470), (352, 486)]]:
        stroke_open(d, catmull(crack, False, 8), (28, 23, 22, 255), 1.2)
    # warm bounce on right half of the slab
    d.line([(430 * S, 452 * S), (528 * S, 449 * S)],
           fill=(154, 95, 52, 255), width=max(1, int(1.6 * S)))

    # floor at the sides
    left_floor = [(26, 456), (90, 450), (94, 492), (26, 492)]
    d.polygon(sc_pts(left_floor), fill=(31, 27, 26, 255))
    right_floor = [(530, 456), (734, 458), (734, 492), (530, 492)]
    d.polygon(sc_pts(right_floor), fill=(34, 28, 26, 255))
    stroke_open(d, [(534, 458), (734, 460)], (114, 72, 44, 255), 1.2)

    # shadow under the hero snake
    scene = paste_glow(scene, 310, 440, 380, (8, 6, 6), peak=145, power=2.0)
    d = ImageDraw.Draw(scene)

    # ---------- hero furnace snake ----------
    spine = [
        (84, 448), (112, 452), (148, 444), (192, 433),
        (242, 424), (296, 418), (346, 410), (382, 386),
        (398, 350), (396, 312), (408, 276), (436, 248), (486, 232),
    ]
    widths = [4, 9, 18, 28, 36, 40, 40, 37, 33, 29, 26, 23, 21]
    body_poly, centers, w_out, left, right = curve_widths(spine, widths, 18)
    d.polygon(sc_pts(body_poly), fill=(102, 56, 39, 255))

    # body bands: underside shadow, belly plates, copper back, sheen
    d.polygon(sc_pts(body_ribbon(centers, left, 0.76, 1.0)), fill=(64, 35, 27, 255))
    d.polygon(sc_pts(body_ribbon(centers, left, 0.34, 0.76)), fill=(158, 99, 67, 255))
    d.polygon(sc_pts(body_ribbon(centers, right, 0.36, 0.96)), fill=(132, 75, 49, 255))
    d.polygon(sc_pts(body_ribbon(centers, right, 0.64, 0.92)), fill=(186, 112, 67, 255))
    d.polygon(sc_pts(body_ribbon(centers, right, 0.80, 0.95)), fill=(214, 142, 88, 255))

    # belly plates
    for idx in range(8, len(centers) - 8, 6):
        c, l = centers[idx], left[idx]
        p0 = (c[0] + (l[0] - c[0]) * 0.36, c[1] + (l[1] - c[1]) * 0.36)
        p1 = (c[0] + (l[0] - c[0]) * 0.80, c[1] + (l[1] - c[1]) * 0.80)
        d.line([sc(p0), sc(p1)], fill=(117, 65, 44, 255),
               width=max(1, int(1.0 * S)))

    # scale rows and diamonds on the back
    for idx in range(10, len(centers) - 10, 5):
        c, r = centers[idx], right[idx]
        # fine row line
        p0 = (c[0] + (r[0] - c[0]) * 0.06, c[1] + (r[1] - c[1]) * 0.06)
        p1 = (c[0] + (r[0] - c[0]) * 0.92, c[1] + (r[1] - c[1]) * 0.92)
        d.line([sc(p0), sc(p1)], fill=(76, 41, 30, 255),
               width=max(1, int(0.85 * S)))
        prev, nxt = centers[max(idx - 1, 0)], centers[min(idx + 1, len(centers) - 1)]
        tx, ty = nxt[0] - prev[0], nxt[1] - prev[1]
        ln = math.hypot(tx, ty) or 1.0
        ux, uy = tx / ln, ty / ln
        nx, ny = -uy, ux
        for k, f in enumerate((0.14, 0.38, 0.62, 0.84)):
            if (k + idx // 5) % 3 == 2:
                continue
            px = c[0] + (r[0] - c[0]) * f
            py = c[1] + (r[1] - c[1]) * f
            if (k + idx // 5) % 2 == 0:
                col = (176, 104, 65, 255)
            else:
                col = (66, 35, 26, 255)
            dia = [
                (px + ux * 2.3, py + uy * 2.3),
                (px + nx * 1.6, py + ny * 1.6),
                (px - ux * 2.3, py - uy * 2.3),
                (px - nx * 1.6, py - ny * 1.6),
            ]
            d.polygon(sc_pts(dia), fill=col)

    stroke_closed(d, body_poly, (30, 18, 15, 255), 2.2)

    # head
    end, prev = spine[-1], spine[-2]
    dx, dy = end[0] - prev[0], end[1] - prev[1]
    ln = math.hypot(dx, dy) or 1.0
    ux, uy = dx / ln, dy / ln
    angle = math.atan2(uy, ux)
    hx, hy = end[0] + ux * 20, end[1] + uy * 20
    head_local = [
        (-24, -9), (-14, -14), (0, -15), (14, -13), (28, -10), (40, -6),
        (48, -1), (46, 5), (38, 9), (26, 11), (12, 12), (-2, 12),
        (-14, 9), (-24, 2),
    ]
    head_pts = rot_local(catmull(head_local, True, 14), hx, hy, angle)
    filled_gradient_shape(scene, head_pts, [(0, (126, 71, 47)), (1, (74, 40, 30))])
    stroke_closed(d, head_pts, (30, 18, 15, 255), 2.1)
    # copper sheen and head plates
    stroke_open(d, rot_local(catmull([(-18, -9), (2, -12), (22, -9)], False, 10), hx, hy, angle),
                (204, 130, 78, 255), 1.8)
    for u, v0, v1 in [(4, -13, 6), (18, -11, 8), (32, -8, 7)]:
        p0, p1 = rot_local([(u, v0), (u, v1)], hx, hy, angle)
        stroke_open(d, [p0, p1], (58, 31, 23, 255), 1.1)
    # eye with vertical pupil
    e = rot_local([(13, -4)], hx, hy, angle)[0]
    ellipse(d, e[0], e[1], 5.0, 4.3, fill=(24, 18, 15, 255))
    ellipse(d, e[0], e[1], 4.2, 3.6, fill=(216, 156, 68, 255))
    ellipse(d, e[0] + 0.2, e[1], 1.1, 3.1, fill=(28, 20, 15, 255))
    ellipse(d, e[0] - 1.2, e[1] - 1.4, 1.0, 1.0, fill=(252, 236, 198, 255))
    # brow ridge
    b0, b1 = rot_local([(7, -8.5), (21, -8.5)], hx, hy, angle)
    stroke_open(d, [b0, b1], (72, 38, 27, 255), 1.5)
    # nostril, heat pits, mouth line
    n = rot_local([(43, -1)], hx, hy, angle)[0]
    ellipse(d, n[0], n[1], 1.2, 1.0, fill=(30, 20, 16, 255))
    for u in (34, 30, 26):
        p = rot_local([(u, 1.5)], hx, hy, angle)[0]
        ellipse(d, p[0], p[1], 0.9, 0.8, fill=(63, 35, 26, 255))
    mouth = rot_local(catmull([(46, 4), (34, 8), (20, 9), (6, 8)], False, 10), hx, hy, angle)
    stroke_open(d, mouth, (34, 20, 15, 255), 1.3)
    # forked tongue
    tongue_base = rot_local([(47, 4)], hx, hy, angle)[0]
    tip1 = rot_local([(68, 1)], hx, hy, angle)[0]
    tip2 = rot_local([(71, -3)], hx, hy, angle)[0]
    tip3 = rot_local([(70, 6)], hx, hy, angle)[0]
    fork = rot_local([(65, 3)], hx, hy, angle)[0]
    stroke_open(d, catmull([tongue_base, ((tongue_base[0] + fork[0]) / 2, (tongue_base[1] + fork[1]) / 2 + 1), fork], False, 8),
                (156, 62, 52, 255), 1.5)
    d.line([sc(fork), sc(tip2)], fill=(156, 62, 52, 255), width=max(1, int(1.3 * S)))
    d.line([sc(fork), sc(tip3)], fill=(156, 62, 52, 255), width=max(1, int(1.3 * S)))

    # foreground sparks near the forge
    for _ in range(12):
        x = rnd.uniform(520, 720)
        y = rnd.uniform(150, 430)
        rr = rnd.uniform(0.6, 1.9)
        col = rnd.choice([(255, 205, 122), (240, 148, 74), (255, 240, 190)])
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=rgba(col, 255))

    return scene


def draw_snake_icon(d, ox, oy, scale=1.0, color=(104, 82, 60, 255)):
    pts = [(ox + (-28 + i * 9) * scale,
            oy + (5 * math.sin(i * 1.1) - (i - 3) * 1.8) * scale) for i in range(7)]
    widths = [2.0 * scale, 4.4 * scale, 6.0 * scale, 6.6 * scale,
              6.2 * scale, 5.4 * scale, 4.6 * scale]
    poly, _, _, _, _ = curve_widths(pts, widths, 10)
    d.polygon(sc_pts(poly), fill=color)
    hx, hy = pts[-1]
    ellipse(d, hx + 3 * scale, hy, 5.0 * scale, 3.4 * scale, fill=color)


def draw_flame_icon(d, cx, cy, scale=1.0):
    outer = teardrop(cx, cy - 1 * scale, 10 * scale, 13 * scale)
    d.polygon(sc_pts(outer), fill=(198, 112, 56, 255))
    inner = teardrop(cx, cy + 2 * scale, 5.4 * scale, 8.0 * scale)
    d.polygon(sc_pts(inner), fill=(238, 178, 96, 255))


def main():
    base = paper_base(seed=17)
    base = draw_header(base, "ПЕЧНЫЕ ЗМЕИ", "КАРН-ДУМ  ·  ПЕЧЬ СЕРДЦА")
    base = add_scene(base, draw_scene())

    base = add_tag(base, 42, 104, "Карн-Дум")
    base = add_tag(base, 556, 104, "Печь Сердца")

    d = ImageDraw.Draw(base)
    d.line([(38 * S, 499 * S), ((W - 38) * S, 499 * S)],
           fill=(168, 149, 120, 255), width=max(1, int(0.9 * S)))
    draw_snake_icon(d, 74, 519, 1.0, (104, 82, 60, 255))
    legend_font = ImageFont.truetype(SANS_BOLD, int(13 * S))
    d.text((130 * S, 512 * S), "Печные змеи", font=legend_font, fill=(44, 39, 32, 255))
    d.line([(304 * S, 507 * S), (304 * S, 536 * S)],
           fill=(190, 173, 146, 255), width=max(1, int(1.0 * S)))
    draw_flame_icon(d, 344, 521, 1.0)
    d.text((372 * S, 512 * S), "Печь Сердца", font=legend_font, fill=(44, 39, 32, 255))

    finish(base, OUT, grain_seed=20241210)


if __name__ == "__main__":
    main()
