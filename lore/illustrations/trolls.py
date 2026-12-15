#!/usr/bin/env python3
"""Тролли: каменная кожа, лишайник, клыки, Старая Луна и каменные козы."""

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
OUT = HERE / "races" / "trolls.png"


def lichen_patch(d, cx, cy, r, rnd, tone=0):
    cols = [
        ((150, 158, 124, 255), (120, 132, 102, 255), (184, 186, 146, 255)),
        ((164, 156, 112, 255), (132, 124, 88, 255), (196, 186, 140, 255)),
        ((128, 146, 120, 255), (98, 116, 96, 255), (160, 174, 140, 255)),
    ][tone % 3]
    for _ in range(int(10 + r * 0.8)):
        a = rnd.uniform(0, math.tau)
        rr = rnd.uniform(0, r)
        px = cx + math.cos(a) * rr
        py = cy + math.sin(a) * rr * 0.75
        er = rnd.uniform(r * 0.18, r * 0.42)
        d.ellipse([(px - er) * S, (py - er * 0.75) * S,
                   (px + er) * S, (py + er * 0.75) * S],
                  fill=rnd.choice(cols))
    # tiny rosette dots
    for _ in range(int(r * 0.35)):
        a = rnd.uniform(0, math.tau)
        rr = rnd.uniform(0, r * 0.9)
        px = cx + math.cos(a) * rr
        py = cy + math.sin(a) * rr * 0.75
        d.ellipse([(px - 1.4) * S, (py - 1.2) * S, (px + 1.4) * S, (py + 1.2) * S],
                  fill=cols[2])


def draw_goat(d, ox, oy, scale=1.0, direction=1,
              body=(110, 112, 104, 255), light=(146, 148, 138, 255),
              ink=(47, 51, 46, 255)):
    def P(pts):
        return [(ox + x * scale * direction, oy + y * scale) for x, y in pts]

    # legs
    for lx, top_y, bot_y in [(-17, 14, 42), (-5, 15, 40), (10, 15, 42), (20, 13, 40)]:
        leg = [(lx - 3.5, top_y), (lx + 3.5, top_y), (lx + 2.8, bot_y), (lx - 2.8, bot_y)]
        d.polygon(sc_pts(P(leg)), fill=body)
        stroke_closed(d, P(leg), ink, 1.4)
        hoof = [(lx - 3.2, bot_y - 4), (lx + 3.2, bot_y - 4), (lx + 3.0, bot_y + 2),
                (lx - 3.0, bot_y + 2)]
        d.polygon(sc_pts(P(hoof)), fill=ink)
    # tail
    stroke_open(d, P([(-27, 2), (-34, -5), (-35, -12)]), ink, 3.0)
    # body
    body_pts = catmull(
        [(-28, 2), (-22, -12), (-4, -16), (16, -14), (28, -6),
         (26, 8), (12, 15), (-8, 16), (-24, 12)],
        True, 12,
    )
    d.polygon(sc_pts(P(body_pts)), fill=body)
    stroke_closed(d, P(body_pts), ink, 1.8)
    # wool/stone tufts on back
    for tx, ty in [(-18, -12), (-8, -16), (4, -16), (16, -12)]:
        c = P([(tx, ty)])[0]
        ellipse(d, c[0], c[1], 6.5 * scale, 4.0 * scale, fill=light)
    # neck and head
    neck = catmull(
        [(20, -8), (30, -16), (38, -24), (45, -20), (38, -8), (28, 4)],
        True, 10,
    )
    d.polygon(sc_pts(P(neck)), fill=body)
    stroke_closed(d, P(neck), ink, 1.7)
    head = catmull(
        [(34, -24), (44, -28), (55, -22), (59, -15), (52, -10),
         (42, -11), (34, -16)],
        True, 10,
    )
    d.polygon(sc_pts(P(head)), fill=body)
    stroke_closed(d, P(head), ink, 1.7)
    # beard
    stroke_open(d, P([(53, -11), (50, -4), (45, 0)]), light, 3.0)
    # horns curling back
    for off, w in [(0, 5.0), (0, 3.2)]:
        horn = catmull(
            [(40 + off, -27), (34, -35), (24, -37), (16, -32), (14, -25)],
            False, 10,
        )
        stroke_open(d, P(horn), ink, w + 1.2)
        if w < 4:
            stroke_open(d, P(horn), (182, 174, 148, 255), w - 0.6)
    # ear
    ear = [(48, -22), (54, -26), (56, -20), (50, -18)]
    d.polygon(sc_pts(P(ear)), fill=light)
    # eye
    e = P([(49, -20)])[0]
    ellipse(d, e[0], e[1], 2.0 * scale, 1.8 * scale, fill=(230, 214, 154, 255),
            outline=ink, width=0.8)
    ellipse(d, e[0] + 0.4 * scale * direction, e[1], 0.8 * scale, 1.4 * scale,
            fill=ink)


def draw_scene():
    scene = Image.new("RGBA", (CW, CH), (0, 0, 0, 255))
    d = ImageDraw.Draw(scene)
    rnd = random.Random(801)

    # old night over the valley
    fill_gradient(scene, 26, 88, 734, 492, [
        (0.0, (27, 38, 48)),
        (0.45, (43, 57, 65)),
        (1.0, (21, 29, 32)),
    ])
    for _ in range(58):
        x = rnd.uniform(34, 726)
        y = rnd.uniform(94, 304)
        rr = rnd.uniform(0.5, 1.4)
        col = rnd.choice([(188, 202, 200), (130, 151, 156), (224, 224, 208)])
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=rgba(col, 255))

    # the Old Moon: bigger and brighter in troll memory
    mx, my, mr = 590, 204, 90
    scene = paste_glow(scene, mx, my, 360, (226, 214, 174), peak=96, power=1.85)
    d = ImageDraw.Draw(scene)
    ellipse(d, mx, my, mr, mr, fill=(235, 229, 202, 255),
            outline=(126, 126, 108, 255), width=2.4)
    ellipse(d, mx, my, mr - 11, mr - 11, outline=(210, 204, 178, 255), width=1.2)
    for cx, cy, rx, ry, col in [
        (mx - 30, my - 22, 19, 14, (214, 208, 182, 255)),
        (mx + 26, my - 4, 15, 18, (218, 211, 186, 255)),
        (mx - 8, my + 34, 17, 9, (211, 205, 179, 255)),
        (mx + 36, my + 38, 9, 7, (218, 211, 186, 255)),
    ]:
        ellipse(d, cx, cy, rx, ry, fill=col)
    # memory rings around the moon
    for rr in (mr + 14, mr + 28):
        ellipse(d, mx, my, rr, rr, outline=(113, 127, 126, 255), width=1.0)

    # distant peaks
    peaks = [(26, 330), (100, 288), (166, 318), (244, 274), (326, 326),
             (420, 286), (506, 322), (620, 276), (734, 314),
             (734, 380), (26, 380)]
    d.polygon(sc_pts(peaks), fill=(36, 48, 54, 255))
    peaks2 = [(26, 350), (140, 322), (250, 346), (370, 318), (500, 344),
              (620, 312), (734, 340), (734, 392), (26, 392)]
    d.polygon(sc_pts(peaks2), fill=(29, 40, 44, 255))

    # old stone bridge with stone goats on top
    bridge_deck = [(342, 344), (734, 328), (734, 352), (352, 366)]
    d.polygon(sc_pts(bridge_deck), fill=(67, 76, 76, 255))
    stroke_closed(d, bridge_deck, (28, 35, 36, 255), 1.8)
    for ax0, ax1 in [(376, 472), (486, 586), (600, 704)]:
        arch = arch_poly(ax0, ax1, 414, 378)
        d.polygon(sc_pts(arch), fill=(57, 66, 67, 255))
        stroke_closed(d, arch, (27, 34, 35, 255), 1.5)
        inner = arch_poly(ax0 + 12, ax1 - 12, 414, 386)
        d.polygon(sc_pts(inner), fill=(33, 56, 64, 255))
    # bridge block seams
    for bx in range(370, 728, 34):
        d.line([(bx * S, 342 * S), ((bx - 2) * S, 362 * S)],
               fill=(43, 50, 50, 255), width=max(1, int(1.1 * S)))
    # small stone goats on the bridge
    draw_goat(d, 446, 318, 0.42, 1, (86, 92, 90, 255), (108, 114, 108, 255),
              (32, 39, 39, 255))
    draw_goat(d, 540, 312, 0.36, 1, (80, 86, 84, 255), (102, 108, 102, 255),
              (32, 39, 39, 255))
    draw_goat(d, 662, 306, 0.34, -1, (84, 90, 86, 255), (106, 112, 104, 255),
              (32, 39, 39, 255))

    # standing stones (Council of Stones) on the left slope
    for sx, sy, sw, sh in [(48, 292, 28, 96), (88, 276, 34, 112), (136, 300, 24, 88)]:
        stone = [(sx, sy + sh), (sx - 4, sy + 18), (sx + sw * 0.35, sy),
                 (sx + sw * 0.82, sy + 8), (sx + sw, sy + 34), (sx + sw + 2, sy + sh)]
        d.polygon(sc_pts(stone), fill=(70, 80, 78, 255))
        stroke_closed(d, stone, (32, 40, 40, 255), 1.6)
        for yy in range(sy + 24, sy + sh - 8, 22):
            stroke_open(d, catmull([(sx + 4, yy), (sx + sw * 0.5, yy - 5),
                                    (sx + sw - 4, yy + 2)], False, 8),
                        (110, 118, 108, 255), 1.3)
        ellipse(d, sx + sw * 0.48, sy + 22, 2.2, 2.2, fill=(46, 55, 53, 255))

    # foreground crag at the right for the hand
    crag = [(468, 494), (496, 452), (548, 432), (620, 434), (680, 452),
            (718, 476), (734, 494)]
    d.polygon(sc_pts(crag), fill=(47, 56, 55, 255))
    stroke_closed(d, crag, (22, 28, 28, 255), 1.8)
    stroke_open(d, catmull([(500, 460), (560, 442), (640, 444)], False, 10),
                (86, 98, 94, 255), 1.4)
    # small moss on crag
    lichen_patch(d, 640, 470, 18, rnd, 2)
    # foreground rock on the left with a stone goat
    rock_l = [(26, 494), (36, 436), (86, 412), (154, 420), (190, 452),
              (196, 494)]
    d.polygon(sc_pts(rock_l), fill=(51, 60, 59, 255))
    stroke_closed(d, rock_l, (23, 29, 29, 255), 1.8)
    stroke_open(d, catmull([(46, 446), (94, 424), (156, 432)], False, 10),
                (88, 100, 96, 255), 1.4)
    draw_goat(d, 104, 410, 0.92, 1, (112, 114, 106, 255), (148, 149, 138, 255),
              (43, 47, 43, 255))
    lichen_patch(d, 82, 398, 12, rnd, 0)

    # ---------- troll portrait ----------
    ink = (41, 46, 43, 255)
    # massive shoulders and torso
    torso = catmull(
        [(30, 494), (58, 446), (140, 416), (226, 404), (310, 418),
         (392, 404), (476, 412), (556, 436), (610, 468), (636, 494)],
        True, 14,
    )
    filled_gradient_shape(scene, torso, [(0.0, (134, 139, 127)), (1.0, (86, 94, 88))])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, torso, ink, 2.4)

    # weathered granite cracks on the shoulders
    for crack in [[(92, 452), (118, 472), (108, 492)],
                  [(474, 432), (496, 456), (488, 490)],
                  [(554, 458), (570, 478)]]:
        stroke_open(d, catmull(crack, False, 8), (66, 74, 69, 255), 1.6)
    # lichen on the left shoulder
    lichen_patch(d, 146, 446, 42, rnd, 0)
    lichen_patch(d, 206, 424, 24, rnd, 1)
    lichen_patch(d, 112, 482, 22, rnd, 2)

    # rough wool wrap across the chest and left arm
    wrap = catmull(
        [(54, 494), (86, 442), (166, 414), (246, 426), (284, 458),
         (266, 494)],
        True, 12,
    )
    d.polygon(sc_pts(wrap), fill=(96, 84, 68, 255))
    stroke_closed(d, wrap, (45, 38, 30, 255), 2.0)
    for stripe in [[(96, 462), (156, 440), (214, 446)],
                   [(84, 482), (154, 460), (238, 470)]]:
        stroke_open(d, catmull(stripe, False, 10), (128, 112, 88, 255), 1.5)
    for fx in (66, 82, 100, 120, 142):
        stroke_open(d, [(fx, 486), (fx + 4, 494)], (52, 44, 34, 255), 1.4)

    # thick neck
    neck = [(248, 318), (392, 318), (430, 424), (216, 424)]
    d.polygon(sc_pts(neck), fill=(112, 118, 108, 255))

    # blunt stone ears
    for ex in (232, 408):
        ellipse(d, ex, 262, 16, 25, fill=(116, 122, 112, 255),
                outline=ink, width=2.0)
        ellipse(d, ex + (3 if ex > 320 else -3), 263, 7, 13,
                fill=(86, 93, 85, 255))

    # head: broad and heavy, like a boulder
    head = catmull(
        [(320, 166), (374, 174), (406, 204), (418, 252), (412, 306),
         (386, 344), (320, 360), (256, 346), (228, 306), (220, 252),
         (232, 204), (264, 174)],
        True, 16,
    )
    filled_gradient_shape(scene, head, [
        (0.0, (150, 154, 140)),
        (0.55, (130, 136, 124)),
        (1.0, (96, 103, 96)),
    ])
    d = ImageDraw.Draw(scene)
    stroke_closed(d, head, ink, 2.4)
    # stone cracks across face
    for crack in [[(248, 222), (262, 236), (256, 254)],
                  [(390, 288), (402, 304), (394, 322)],
                  [(338, 188), (352, 198), (350, 214)],
                  [(294, 336), (308, 346), (326, 342)]]:
        stroke_open(d, catmull(crack, False, 8), (76, 84, 79, 255), 1.6)
    # stone pores
    for _ in range(46):
        x = rnd.uniform(234, 404)
        y = rnd.uniform(182, 342)
        rr = rnd.uniform(0.5, 1.4)
        col = rnd.choice([(160, 162, 148), (100, 106, 98), (120, 125, 114)])
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=rgba(col, 255))
    # lichen on scalp and cheek
    lichen_patch(d, 302, 174, 26, rnd, 1)
    lichen_patch(d, 382, 214, 17, rnd, 0)
    lichen_patch(d, 252, 302, 20, rnd, 2)

    # heavy brow ridge and deep-set small eyes
    brow = catmull(
        [(228, 232), (272, 212), (326, 208), (382, 212), (414, 230),
         (408, 248), (378, 232), (326, 228), (276, 234), (234, 250)],
        True, 12,
    )
    d.polygon(sc_pts(brow), fill=(116, 122, 112, 255))
    stroke_closed(d, brow, ink, 2.0)
    for ex, ey in [(282, 258), (360, 256)]:
        ellipse(d, ex, ey, 17, 11, fill=(68, 75, 69, 255))
        ellipse(d, ex, ey, 8.5, 6.4, fill=(198, 186, 142, 255))
        ellipse(d, ex, ey, 3.6, 3.6, fill=(29, 33, 27, 255))
        ellipse(d, ex - 2.2, ey - 2.0, 1.6, 1.6, fill=(248, 242, 214, 255))
        stroke_open(d, catmull([(ex - 16, ey - 4), (ex, ey - 10), (ex + 16, ey - 4)], False, 8),
                    ink, 1.8)

    # wide flat nose
    nose = catmull(
        [(310, 250), (306, 286), (286, 304), (300, 320), (334, 322),
         (352, 310), (336, 286), (334, 250)],
        True, 12,
    )
    d.polygon(sc_pts(nose), fill=(137, 142, 130, 255))
    stroke_closed(d, nose, (72, 80, 74, 255), 1.9)
    ellipse(d, 320, 292, 11, 7, fill=(161, 163, 148, 255))
    ellipse(d, 294, 312, 5.6, 3.6, fill=(62, 69, 63, 255))
    ellipse(d, 342, 312, 5.6, 3.6, fill=(62, 69, 63, 255))

    # wide mouth and lower tusks
    mouth = catmull(
        [(258, 328), (290, 342), (322, 346), (356, 340), (382, 324),
         (374, 344), (330, 358), (280, 350)],
        True, 12,
    )
    d.polygon(sc_pts(mouth), fill=(58, 52, 45, 255))
    stroke_closed(d, mouth, ink, 1.9)
    # lower fangs
    for tx, ty, tw, th, lean in [(284, 342, 13, 26, -3), (360, 338, 12, 23, 4)]:
        tusk = catmull(
            [(tx - tw / 2, ty + 2), (tx - tw * 0.32, ty - th * 0.6),
             (tx + lean, ty - th), (tx + tw * 0.42, ty - th * 0.5),
             (tx + tw / 2, ty + 2)],
            True, 10,
        )
        d.polygon(sc_pts(tusk), fill=(226, 216, 188, 255))
        stroke_closed(d, tusk, (94, 86, 68, 255), 1.5)
        stroke_open(d, [(tx - 2, ty - 2), (tx + lean * 0.6, ty - th * 0.72)],
                    (250, 242, 218, 255), 1.0)
    # small teeth line
    for tx in (304, 318, 332, 344):
        tooth = [(tx - 3.5, 338), (tx + 3.5, 338), (tx, 347)]
        d.polygon(sc_pts(tooth), fill=(220, 211, 184, 255))
        stroke_closed(d, tooth, (94, 86, 68, 255), 0.8)

    # huge shovel-like hand resting on the crag
    forearm = catmull(
        [(606, 494), (588, 454), (604, 430), (646, 426), (684, 448),
         (706, 494)],
        True, 12,
    )
    d.polygon(sc_pts(forearm), fill=(104, 112, 101, 255))
    stroke_closed(d, forearm, ink, 2.2)
    hand = catmull(
        [(512, 474), (522, 448), (552, 432), (590, 430), (612, 446),
         (604, 468), (574, 478), (546, 486)],
        True, 12,
    )
    d.polygon(sc_pts(hand), fill=(128, 134, 121, 255))
    stroke_closed(d, hand, ink, 2.2)
    # thick fingers with blunt nails
    for i, (fx, fy, ex, ey) in enumerate([
        (526, 466, 486, 474), (548, 478, 504, 486),
        (574, 478, 540, 488), (596, 468, 574, 482),
    ]):
        finger = catmull(
            [(fx, fy - 10), (fx + 6, fy), ((fx + ex) / 2, (fy + ey) / 2 + 4),
             (ex, ey + 4), (ex - 2, ey + 10), ((fx + ex) / 2, (fy + ey) / 2 + 10),
             (fx - 2, fy + 10)],
            True, 10,
        )
        d.polygon(sc_pts(finger), fill=(130, 136, 123, 255))
        stroke_closed(d, finger, ink, 1.9)
        ellipse(d, ex, ey + 4, 4.2, 3.2, fill=(182, 176, 152, 255),
                outline=(82, 82, 72, 255), width=1.0)
    stroke_open(d, catmull([(552, 448), (570, 456), (584, 470)], False, 8),
                (84, 92, 84, 255), 1.5)
    lichen_patch(d, 604, 460, 13, rnd, 2)

    return scene


def legend_troll(d, cx, cy):
    col = (106, 112, 98, 255)
    ink = (46, 52, 46, 255)
    head = catmull(
        [(cx - 13, cy + 2), (cx - 14, cy - 8), (cx - 6, cy - 15),
         (cx + 7, cy - 14), (cx + 14, cy - 6), (cx + 12, cy + 6),
         (cx + 4, cy + 14), (cx - 6, cy + 13)],
        True, 10,
    )
    d.polygon(sc_pts(head), fill=col)
    stroke_closed(d, head, ink, 1.4)
    ellipse(d, cx - 5, cy - 3, 2.4, 1.8, fill=(226, 214, 164, 255),
            outline=ink, width=0.7)
    ellipse(d, cx + 4, cy - 3, 2.4, 1.8, fill=(226, 214, 164, 255),
            outline=ink, width=0.7)
    for tx in (cx - 4, cx + 4):
        tusk = [(tx - 1.6, cy + 9), (tx + 1.6, cy + 9), (tx, cy + 2)]
        d.polygon(sc_pts(tusk), fill=(230, 220, 192, 255))
    lichen_patch(d, cx - 7, cy - 10, 4.5, random.Random(9), 0)


def legend_goat(d, cx, cy):
    col = (110, 112, 102, 255)
    ink = (45, 49, 44, 255)
    # simple goat silhouette for the legend
    body = catmull(
        [(cx - 17, cy + 1), (cx - 13, cy - 8), (cx - 1, cy - 11),
         (cx + 10, cy - 9), (cx + 16, cy - 3), (cx + 14, cy + 5),
         (cx + 2, cy + 9), (cx - 11, cy + 8)],
        True, 10,
    )
    d.polygon(sc_pts(body), fill=col)
    stroke_closed(d, body, ink, 1.4)
    for lx in (-11, -3, 6, 13):
        d.line([sc((cx + lx, cy + 6)), sc((cx + lx - 1, cy + 15))],
               fill=ink, width=max(1, int(2.2 * S)))
    neck = [(cx + 10, cy - 4), (cx + 17, cy - 12), (cx + 24, cy - 10),
            (cx + 22, cy - 2), (cx + 15, cy + 2)]
    d.polygon(sc_pts(neck), fill=col)
    stroke_closed(d, neck, ink, 1.3)
    # horns and beard
    stroke_open(d, catmull([(cx + 15, cy - 11), (cx + 10, cy - 17),
                            (cx + 3, cy - 17), (cx, cy - 12)], False, 8), ink, 2.4)
    stroke_open(d, [(cx + 22, cy - 8), (cx + 23, cy - 1)], ink, 1.8)
    ellipse(d, cx + 20, cy - 8, 1.5, 1.3, fill=(228, 214, 162, 255))


def main():
    build_card(
        OUT, seed=29,
        title="ТРОЛЛИ",
        subtitle="СОВЕТ КАМНЕЙ  ·  СТАРАЯ ЛУНА",
        scene=draw_scene(),
        tags=[(42, 104, "Совет Камней"), (552, 104, "Старая Луна")],
        legend_entries=[
            (legend_troll, 92, 138, "Тролли", None),
            (legend_goat, 350, 388, "Каменные козы", 306),
        ],
        grain_seed=20241216,
    )


if __name__ == "__main__":
    main()
