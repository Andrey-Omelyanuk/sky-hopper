#!/usr/bin/env python3
"""Крысы: Низкий рынок и Глубина.

Детерминированная иллюстрация для лора: ручная векторная композиция
средствами Pillow, без нейросетей. Пересборка:

    python3 lore/illustrations/rats.py
"""

from __future__ import annotations

import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
OUT = HERE / "rats.png"

W, H = 760, 560
S = 3
CW, CH = W * S, H * S

SERIF_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf"
SANS_BOLD = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf"
SANS = "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"


def rgb(value: str):
    value = value.lstrip("#")
    return tuple(int(value[i:i + 2], 16) for i in (0, 2, 4))


def mix(c1, c2, t: float):
    return tuple(round(c1[i] + (c2[i] - c1[i]) * t) for i in range(3))


def rgba(c, a=255):
    return (c[0], c[1], c[2], a)


def sc(p):
    return (p[0] * S, p[1] * S)


def sc_pts(points):
    return [(x * S, y * S) for x, y in points]


def new_layer():
    return Image.new("RGBA", (CW, CH), (0, 0, 0, 0))


def new_mask():
    return Image.new("L", (CW, CH), 0)


def comp(base, layer):
    # Compose in place so existing ImageDraw objects stay attached to the canvas.
    base.paste(Image.alpha_composite(base, layer), (0, 0))
    return base


def grad_color(stops, t):
    t = max(0.0, min(1.0, t))
    for i in range(len(stops) - 1):
        t0, c0 = stops[i]
        t1, c1 = stops[i + 1]
        if t <= t1:
            u = (t - t0) / (t1 - t0) if t1 > t0 else 0.0
            return mix(c0, c1, u)
    return stops[-1][1]


def fill_gradient(img, x0, y0, x1, y1, stops):
    d = ImageDraw.Draw(img)
    yy0 = int(round(y0 * S))
    yy1 = int(round(y1 * S))
    xa = int(round(x0 * S))
    xb = int(round(x1 * S))
    for yy in range(yy0, yy1):
        t = (yy / S - y0) / (y1 - y0) if y1 > y0 else 0.0
        col = grad_color(stops, t)
        fill = rgba(col, 255) if img.mode == "RGBA" else col
        d.line([(xa, yy), (xb, yy)], fill=fill)


def catmull(points, closed=True, samples=14):
    n = len(points)
    out = []

    def seg(p0, p1, p2, p3, include_last=False):
        for s in range(samples):
            t = s / samples
            t2 = t * t
            t3 = t2 * t
            x = 0.5 * (
                2 * p1[0]
                + (-p0[0] + p2[0]) * t
                + (2 * p0[0] - 5 * p1[0] + 4 * p2[0] - p3[0]) * t2
                + (-p0[0] + 3 * p1[0] - 3 * p2[0] + p3[0]) * t3
            )
            y = 0.5 * (
                2 * p1[1]
                + (-p0[1] + p2[1]) * t
                + (2 * p0[1] - 5 * p1[1] + 4 * p2[1] - p3[1]) * t2
                + (-p0[1] + 3 * p1[1] - 3 * p2[1] + p3[1]) * t3
            )
            out.append((x, y))
        if include_last:
            out.append(p2)

    if closed:
        for i in range(n):
            seg(
                points[(i - 1) % n],
                points[i],
                points[(i + 1) % n],
                points[(i + 2) % n],
            )
    else:
        for i in range(n - 1):
            seg(
                points[max(i - 1, 0)],
                points[i],
                points[i + 1],
                points[min(i + 2, n - 1)],
                include_last=(i == n - 2),
            )
    return out


def curve_widths(points, widths, samples=18):
    """Smooth open curve with a tapered polygon and ring access data."""
    n = len(points)
    left, right, centers, w_out = [], [], [], []

    for i in range(n - 1):
        p0 = points[max(i - 1, 0)]
        p1 = points[i]
        p2 = points[i + 1]
        p3 = points[min(i + 2, n - 1)]
        for s in range(samples):
            t = s / samples
            t2 = t * t
            t3 = t2 * t
            x = 0.5 * (
                2 * p1[0]
                + (-p0[0] + p2[0]) * t
                + (2 * p0[0] - 5 * p1[0] + 4 * p2[0] - p3[0]) * t2
                + (-p0[0] + 3 * p1[0] - 3 * p2[0] + p3[0]) * t3
            )
            y = 0.5 * (
                2 * p1[1]
                + (-p0[1] + p2[1]) * t
                + (2 * p0[1] - 5 * p1[1] + 4 * p2[1] - p3[1]) * t2
                + (-p0[1] + 3 * p1[1] - 3 * p2[1] + p3[1]) * t3
            )
            dx = 0.5 * (
                (p2[0] - p0[0])
                + 2 * (2 * p0[0] - 5 * p1[0] + 4 * p2[0] - p3[0]) * t
                + 3 * (-p0[0] + 3 * p1[0] - 3 * p2[0] + p3[0]) * t2
            )
            dy = 0.5 * (
                (p2[1] - p0[1])
                + 2 * (2 * p0[1] - 5 * p1[1] + 4 * p2[1] - p3[1]) * t
                + 3 * (-p0[1] + 3 * p1[1] - 3 * p2[1] + p3[1]) * t2
            )
            length = math.hypot(dx, dy) or 1.0
            nx, ny = -dy / length, dx / length
            w = widths[i] + (widths[i + 1] - widths[i]) * t
            centers.append((x, y))
            w_out.append(w)
            left.append((x + nx * w / 2, y + ny * w / 2))
            right.append((x - nx * w / 2, y - ny * w / 2))

    p1, p2 = points[-2], points[-1]
    dx, dy = p2[0] - p1[0], p2[1] - p1[1]
    length = math.hypot(dx, dy) or 1.0
    nx, ny = -dy / length, dx / length
    w = widths[-1]
    centers.append(p2)
    w_out.append(w)
    left.append((p2[0] + nx * w / 2, p2[1] + ny * w / 2))
    right.append((p2[0] - nx * w / 2, p2[1] - ny * w / 2))
    return left + right[::-1], centers, w_out, left, right


def xf(points, ox, oy, scale=1.0, flip=1):
    return [(ox + x * scale * flip, oy + y * scale) for x, y in points]


def stroke_closed(d, pts, color, width=1.5):
    p = sc_pts(pts + [pts[0]])
    d.line(p, fill=color, width=max(1, int(round(width * S))), joint="curve")


def stroke_open(d, pts, color, width=1.5):
    d.line(sc_pts(pts), fill=color, width=max(1, int(round(width * S))), joint="curve")


def ellipse(d, cx, cy, rx, ry, fill=None, outline=None, width=1.2):
    d.ellipse(
        [(cx - rx) * S, (cy - ry) * S, (cx + rx) * S, (cy + ry) * S],
        fill=fill,
        outline=outline,
        width=max(1, int(round(width * S))),
    )


def arch_poly(x0, x1, y_base, spring_y):
    cx = (x0 + x1) / 2
    r = (x1 - x0) / 2
    pts = [(x1, y_base), (x1, spring_y)]
    steps = 28
    for i in range(steps + 1):
        a = math.pi * i / steps
        pts.append((cx + r * math.cos(a), spring_y - r * math.sin(a)))
    pts.append((x0, y_base))
    return pts


def filled_gradient_shape(layer, poly, stops):
    mask = new_mask()
    ImageDraw.Draw(mask).polygon(sc_pts(poly), fill=255)
    bbox = mask.getbbox()
    if not bbox:
        return
    shade = new_layer()
    d = ImageDraw.Draw(shade)
    y0, y1 = bbox[1] / S, bbox[3] / S
    for yy in range(bbox[1], bbox[3]):
        t = (yy / S - y0) / (y1 - y0) if y1 > y0 else 0.0
        d.line([(bbox[0], yy), (bbox[2], yy)], fill=rgba(grad_color(stops, t), 255))
    layer.paste(shade, (0, 0), mask)


def radial_mask(diam, power=2.0, peak=220):
    r = 96
    m = Image.new("L", (r * 2, r * 2), 0)
    px = m.load()
    for yy in range(r * 2):
        for xx in range(r * 2):
            dx = (xx - r) / r
            dy = (yy - r) / r
            dist = math.hypot(dx, dy)
            if dist < 1.0:
                a = int(peak * ((1.0 - dist) ** power))
                if a > 0:
                    px[xx, yy] = max(px[xx, yy], a)
    return m.resize((int(diam * S), int(diam * S)), Image.LANCZOS)


def paste_glow(target, cx, cy, diam, color, peak=120, power=2.0):
    mask = radial_mask(diam, power, peak)
    solid = Image.new("RGBA", mask.size, rgba(color, 255))
    solid.putalpha(mask)
    layer = new_layer()
    layer.paste(
        solid,
        (int((cx - diam / 2) * S), int((cy - diam / 2) * S)),
        solid,
    )
    return comp(target, layer)


def chalk_line(d, pts, width=2.2, color=(233, 227, 210, 255), rnd=None, closed=False):
    if len(pts) > 2:
        smooth = catmull(pts, closed=False, samples=12)
    else:
        smooth = pts
    line = sc_pts(smooth)
    if closed:
        line = line + [line[0]]
    d.line(line, fill=color, width=max(1, int(round(width * S))), joint="curve")
    if rnd:
        for x, y in smooth[::2]:
            for _ in range(2):
                ox = rnd.uniform(-width * 0.9, width * 0.9)
                oy = rnd.uniform(-width * 0.9, width * 0.9)
                rr = rnd.uniform(0.35, 0.85)
                d.ellipse(
                    [
                        (x + ox - rr) * S,
                        (y + oy - rr) * S,
                        (x + ox + rr) * S,
                        (y + oy + rr) * S,
                    ],
                    fill=color,
                )


def silhouette_rat(draw, ox, oy, scale=1.0, flip=1, color=(58, 52, 44, 255), rim=None):
    def P(points):
        return xf(points, ox, oy, scale, flip)

    tail_local = [(-30, 2), (-46, 7), (-60, 3), (-72, -7), (-84, -3)]
    tail_w = [3.2 * scale, 2.8 * scale, 2.3 * scale, 1.8 * scale, 0.8 * scale]
    tail_pts = P(tail_local)
    tail_poly, _, _, _, _ = curve_widths(tail_pts, tail_w, 10)
    draw.polygon(sc_pts(tail_poly), fill=color)

    for lx, ly, rx, ry in [(-12, 15, 5, 6), (10, 14, 5, 5)]:
        px, py = P([(lx, ly)])[0]
        ellipse(draw, px, py, rx * scale, ry * scale, fill=color)

    body_local = [
        (-30, -2), (-25, -12), (-11, -17), (3, -16), (15, -12),
        (23, -9), (34, -4), (42, 0), (40, 5), (33, 7), (25, 8),
        (17, 10), (5, 13), (-10, 13), (-24, 10), (-32, 6),
    ]
    body = P(catmull(body_local, closed=True, samples=12))
    draw.polygon(sc_pts(body), fill=color)

    for ex, ey, er in [(12, -17, 4.3), (21, -15, 3.8)]:
        px, py = P([(ex, ey)])[0]
        ellipse(draw, px, py, er * scale, er * scale, fill=color)

    if rim is not None:
        back_local = [(-22, -12), (-9, -16), (4, -15), (17, -10), (26, -6)]
        stroke_open(draw, P(catmull(back_local, closed=False, samples=10)), rim, max(0.8, 1.0 * scale))


def draw_city_rat(layer, ox, oy, scale=1.12):
    d = ImageDraw.Draw(layer)
    ink = (43, 39, 33, 255)

    def P(points):
        return xf(points, ox, oy, scale)

    # tail
    tail_local = [(-72, 2), (-98, 12), (-126, 12), (-152, 2), (-168, -16), (-186, -28)]
    tail_w = [9, 8.2, 7.2, 5.8, 4.2, 1.6]
    tail_pts = P(tail_local)
    tail_poly, _, _, left, right = curve_widths(
        tail_pts, [w * scale for w in tail_w], 16
    )
    d.polygon(sc_pts(tail_poly), fill=(176, 139, 123, 255))
    stroke_closed(d, tail_poly, ink, 1.5)
    ring_col = (141, 107, 94, 255)
    for idx in range(8, len(left) - 6, 9):
        d.line([sc(left[idx]), sc(right[idx])], fill=ring_col, width=max(1, int(0.9 * S)))

    # far limbs
    far_hind = catmull(
        [(-52, 16), (-34, 20), (-24, 32), (-20, 40), (-8, 42),
         (-10, 46), (-30, 46), (-46, 38), (-58, 26)],
        True, 12,
    )
    d.polygon(sc_pts(P(far_hind)), fill=(111, 104, 91, 255))
    far_front = catmull(
        [(58, 20), (68, 22), (72, 32), (76, 40), (72, 44), (60, 43), (58, 32)],
        True, 12,
    )
    d.polygon(sc_pts(P(far_front)), fill=(111, 104, 91, 255))

    # far ear
    c = P([(64, -29)])[0]
    ellipse(d, c[0], c[1], 10 * scale, 11 * scale,
            fill=(137, 120, 112, 255), outline=ink, width=1.3)

    # body
    body_local = [
        (-74, -6), (-64, -30), (-34, -43), (2, -44), (32, -37),
        (50, -24), (62, -22), (72, -18), (88, -10), (100, 0),
        (102, 5), (96, 11), (86, 14), (74, 19), (60, 24),
        (42, 28), (18, 34), (-14, 37), (-44, 34), (-66, 24), (-76, 10),
    ]
    body = P(catmull(body_local, True, 16))
    filled_gradient_shape(
        layer, body,
        [(0.0, (112, 102, 89)),
         (0.55, (148, 136, 117)),
         (1.0, (190, 178, 156))],
    )
    stroke_closed(d, body, ink, 1.7)

    # belly
    belly = P(catmull(
        [(54, 16), (36, 24), (10, 29), (-18, 31), (-46, 28), (-60, 19),
         (-50, 12), (-18, 16), (16, 17), (42, 11)],
        True, 12,
    ))
    d.polygon(sc_pts(belly), fill=(204, 193, 172, 255))

    # near ear
    c = P([(48, -36)])[0]
    ellipse(d, c[0], c[1], 14 * scale, 15 * scale,
            fill=(166, 141, 129, 255), outline=ink, width=1.6)
    ellipse(d, c[0] + 1 * scale, c[1] + 1 * scale, 8 * scale, 9 * scale,
            fill=(127, 98, 91, 255))
    stroke_open(d, P(catmull([(43, -43), (50, -41), (54, -34)], False, 8)),
                (96, 71, 65, 255), 1.0)

    # near hind leg
    haunch = P(catmull(
        [(-52, 6), (-30, 2), (-10, 12), (-8, 28), (-18, 38), (-36, 38), (-52, 26)],
        True, 12,
    ))
    d.polygon(sc_pts(haunch), fill=(145, 133, 114, 255))
    stroke_closed(d, haunch, ink, 1.5)
    foot = P(catmull(
        [(-22, 38), (-6, 38), (10, 41), (16, 45), (14, 48),
         (-8, 47), (-24, 46), (-28, 42)],
        True, 12,
    ))
    d.polygon(sc_pts(foot), fill=(170, 157, 136, 255))
    stroke_closed(d, foot, ink, 1.5)
    for tx, ty in [(15, 45), (13, 47), (10, 47)]:
        p = P([(tx, ty)])[0]
        ellipse(d, p[0], p[1], 1.4 * scale, 1.0 * scale, fill=(208, 196, 172, 255))

    # near front leg
    front = P(catmull(
        [(46, 20), (60, 18), (68, 26), (68, 36), (72, 41),
         (70, 45), (56, 45), (52, 38), (50, 28)],
        True, 12,
    ))
    d.polygon(sc_pts(front), fill=(151, 139, 120, 255))
    stroke_closed(d, front, ink, 1.5)
    for tx, ty in [(71, 42), (69, 44), (66, 44)]:
        p = P([(tx, ty)])[0]
        ellipse(d, p[0], p[1], 1.4 * scale, 1.0 * scale, fill=(208, 196, 172, 255))

    # note tube tied to front paw
    tube_c = (82, 34)
    angle = math.radians(-28)
    ux, uy = math.cos(angle), math.sin(angle)
    half = 13
    e1 = (tube_c[0] - ux * half, tube_c[1] - uy * half)
    e2 = (tube_c[0] + ux * half, tube_c[1] + uy * half)
    g1, g2 = P([e1])[0], P([e2])[0]
    tube_r = 4.4 * scale
    wide_outline = max(1, int(round((2 * tube_r + 2.4) * S)))
    wide_fill = max(1, int(round(2 * tube_r * S)))
    d.line([sc(g1), sc(g2)], fill=ink, width=wide_outline)
    ellipse(d, g1[0], g1[1], tube_r + 1.2, tube_r + 1.2, fill=ink)
    ellipse(d, g2[0], g2[1], tube_r + 1.2, tube_r + 1.2, fill=ink)
    d.line([sc(g1), sc(g2)], fill=(231, 221, 196, 255), width=wide_fill)
    ellipse(d, g1[0], g1[1], tube_r, tube_r, fill=(231, 221, 196, 255))
    ellipse(d, g2[0], g2[1], tube_r, tube_r, fill=(216, 204, 177, 255))
    # paper slip peeking from tube end
    slip_local = [
        (e2[0] - 1.5, e2[1] - 2.0),
        (e2[0] + 7.0, e2[1] - 5.5),
        (e2[0] + 8.5, e2[1] - 1.5),
        (e2[0] + 0.5, e2[1] + 2.6),
    ]
    slip = P(slip_local)
    d.polygon(sc_pts(slip), fill=(244, 236, 216, 255))
    stroke_closed(d, slip, ink, 1.0)
    # red thread band
    mid = (tube_c[0] - ux * 2, tube_c[1] - uy * 2)
    px, py = -uy, ux
    band = [
        (mid[0] + px * 4.5, mid[1] + py * 4.5),
        (mid[0] - px * 4.5, mid[1] - py * 4.5),
    ]
    stroke_open(d, P(band), (154, 79, 59, 255), 2.0)
    # string to paw
    paw = (63, 41)
    knot = (74, 38)
    stroke_open(
        d,
        P(catmull([paw, (68, 40), knot], False, 8)),
        (91, 70, 54, 255), 1.2,
    )
    loop_c = P([paw])[0]
    d.arc(
        [(loop_c[0] - 5.0 * scale) * S, (loop_c[1] - 3.8 * scale) * S,
         (loop_c[0] + 5.0 * scale) * S, (loop_c[1] + 4.2 * scale) * S],
        200, 520, fill=(91, 70, 54, 255), width=max(1, int(1.1 * S)),
    )

    # eye, nose, mouth, whiskers
    e = P([(82, -4)])[0]
    ellipse(d, e[0], e[1], 3.4 * scale, 3.4 * scale, fill=(28, 24, 20, 255))
    ellipse(d, e[0] + 1.1 * scale, e[1] - 1.2 * scale,
            1.0 * scale, 1.0 * scale, fill=(245, 238, 218, 255))
    n = P([(100.5, 4)])[0]
    ellipse(d, n[0], n[1], 2.6 * scale, 2.4 * scale, fill=(92, 60, 55, 255))
    stroke_open(
        d,
        P(catmull([(98, 8), (91, 12), (86, 13)], False, 8)),
        ink, 1.2,
    )
    for end in [(120, -2), (128, 5), (126, 13), (118, 19), (108, 22)]:
        pts = P(catmull([(94, 6), ((94 + end[0]) / 2, (6 + end[1]) / 2 - 2), end], False, 8))
        stroke_open(d, pts, (66, 58, 48, 255), 0.95)

    # fur strokes
    back_strokes = [
        (-54, -16), (-42, -26), (-28, -33), (-12, -36), (5, -36),
        (22, -33), (37, -28), (49, -20), (-20, -18), (2, -22),
        (24, -20), (-36, -4), (-18, -8), (6, -9), (-26, 8),
        (-42, 12), (8, 8), (30, 6),
    ]
    rnd = random.Random(11)
    for x, y in back_strokes:
        dx = rnd.uniform(-3.0, 3.0)
        dy = rnd.uniform(-3.0, 1.8)
        col = (98, 90, 78, 255) if rnd.random() < 0.5 else (174, 162, 142, 255)
        stroke_open(d, P([(x, y), (x + dx, y + dy)]), col, 0.9)


def draw_deep_rat(layer, ox, oy, scale=1.0):
    d = ImageDraw.Draw(layer)
    ink = (18, 16, 14, 255)

    def P(points):
        return xf(points, ox, oy, scale)

    # tail
    tail_local = [
        (-92, 4), (-120, 15), (-150, 19), (-178, 12),
        (-198, -4), (-216, -14), (-234, -8),
    ]
    tail_w = [13, 12, 10.5, 9, 7.2, 5, 1.8]
    tail_poly, _, _, left, right = curve_widths(
        P(tail_local), [w * scale for w in tail_w], 16
    )
    d.polygon(sc_pts(tail_poly), fill=(142, 116, 105, 255))
    stroke_closed(d, tail_poly, ink, 1.8)
    ring_col = (99, 78, 70, 255)
    for idx in range(9, len(left) - 6, 9):
        d.line([sc(left[idx]), sc(right[idx])], fill=ring_col, width=max(1, int(1.0 * S)))

    # far limbs
    far_hind = catmull(
        [(-68, 26), (-48, 28), (-34, 40), (-28, 48), (-12, 50),
         (-14, 55), (-42, 54), (-62, 44), (-76, 34)],
        True, 12,
    )
    d.polygon(sc_pts(P(far_hind)), fill=(42, 39, 35, 255))
    far_front = catmull(
        [(72, 24), (86, 26), (90, 38), (98, 48), (92, 53),
         (78, 52), (74, 40)],
        True, 12,
    )
    d.polygon(sc_pts(P(far_front)), fill=(42, 39, 35, 255))

    # far ear
    c = P([(76, -48)])[0]
    ellipse(d, c[0], c[1], 11 * scale, 12 * scale,
            fill=(64, 51, 46, 255), outline=ink, width=1.4)

    # body
    body_local = [
        (-96, -2), (-88, -30), (-64, -52), (-28, -60), (12, -58),
        (48, -48), (72, -34), (86, -30), (100, -28), (116, -20),
        (130, -8), (138, 2), (140, 8), (134, 16), (126, 20),
        (112, 22), (98, 28), (82, 34), (58, 38), (28, 46),
        (-12, 50), (-52, 48), (-80, 40), (-94, 24), (-100, 10),
    ]
    body = P(catmull(body_local, True, 16))
    filled_gradient_shape(
        layer, body,
        [(0.0, (40, 36, 32)),
         (0.52, (59, 53, 47)),
         (1.0, (96, 87, 75))],
    )
    stroke_closed(d, body, ink, 1.9)

    # belly
    belly = P(catmull(
        [(82, 28), (60, 33), (30, 40), (-6, 42), (-44, 40), (-72, 34),
         (-64, 26), (-30, 30), (10, 31), (46, 27), (72, 22)],
        True, 12,
    ))
    d.polygon(sc_pts(belly), fill=(88, 79, 68, 255))

    # near ear
    c = P([(58, -52)])[0]
    ellipse(d, c[0], c[1], 15 * scale, 16 * scale,
            fill=(86, 68, 60, 255), outline=ink, width=1.8)
    ellipse(d, c[0] + 1 * scale, c[1] + 1 * scale, 9 * scale, 10 * scale,
            fill=(46, 36, 32, 255))
    stroke_open(d, P(catmull([(52, -61), (60, -58), (66, -49)], False, 8)),
                (124, 96, 84, 255), 1.0)

    # near hind leg
    haunch = P(catmull(
        [(-70, 10), (-44, 4), (-18, 14), (-10, 30),
         (-18, 44), (-42, 46), (-66, 34)],
        True, 12,
    ))
    d.polygon(sc_pts(haunch), fill=(56, 50, 44, 255))
    stroke_closed(d, haunch, ink, 1.7)
    foot = P(catmull(
        [(-32, 44), (-12, 43), (10, 46), (24, 50), (22, 55),
         (-6, 54), (-34, 53), (-40, 48)],
        True, 12,
    ))
    d.polygon(sc_pts(foot), fill=(73, 65, 56, 255))
    stroke_closed(d, foot, ink, 1.7)
    for tx, ty in [(22, 50), (24, 52), (19, 54)]:
        p = P([(tx, ty)])[0]
        ellipse(d, p[0], p[1], 2.0 * scale, 1.5 * scale,
                fill=(183, 170, 150, 255), outline=(34, 30, 26, 255), width=0.8)

    # near front leg
    front = P(catmull(
        [(56, 26), (74, 22), (84, 32), (86, 44), (94, 50),
         (90, 55), (70, 54), (64, 44), (60, 34)],
        True, 12,
    ))
    d.polygon(sc_pts(front), fill=(60, 54, 47, 255))
    stroke_closed(d, front, ink, 1.7)
    for tx, ty in [(90, 50), (92, 53), (86, 54)]:
        p = P([(tx, ty)])[0]
        ellipse(d, p[0], p[1], 2.0 * scale, 1.5 * scale,
                fill=(183, 170, 150, 255), outline=(34, 30, 26, 255), width=0.8)

    # cool rim light on the back, painted as short fur strokes
    rim = P(catmull(
        [(-82, -26), (-64, -48), (-30, -57), (10, -56), (46, -47), (74, -33)],
        False, 12,
    ))
    rnd_rim = random.Random(41)
    for i in range(5, len(rim) - 4, 4):
        x, y = rim[i]
        stroke_open(
            d,
            [(x, y), (x + rnd_rim.uniform(-1.4, 1.4), y + rnd_rim.uniform(2.6, 4.8))],
            (93, 111, 105, 255),
            1.15,
        )

    # eye: pale, unafraid of light
    e = P([(112, -12)])[0]
    ellipse(d, e[0], e[1], 6.0 * scale, 5.5 * scale,
            fill=(24, 21, 18, 255))
    ellipse(d, e[0], e[1], 4.5 * scale, 4.4 * scale,
            fill=(214, 206, 185, 255))
    ellipse(d, e[0] + 0.3 * scale, e[1] + 0.3 * scale,
            1.7 * scale, 2.7 * scale, fill=(37, 33, 29, 255))
    ellipse(d, e[0] + 1.3 * scale, e[1] - 1.5 * scale,
            1.1 * scale, 1.1 * scale, fill=(250, 246, 232, 255))

    # nose, mouth, incisors, chalk crumb
    n = P([(139, 7)])[0]
    ellipse(d, n[0], n[1], 3.2 * scale, 2.8 * scale, fill=(46, 36, 32, 255))
    ellipse(d, n[0] + 0.9 * scale, n[1] - 0.9 * scale,
            0.9 * scale, 0.9 * scale, fill=(141, 120, 110, 255))
    stroke_open(
        d,
        P(catmull([(137, 12), (126, 18), (116, 19)], False, 8)),
        ink, 1.4,
    )
    for tri in [
        [(130, 14), (134, 18), (129, 19)],
        [(135, 13), (138, 17), (133, 18)],
    ]:
        d.polygon(sc_pts(P(tri)), fill=(232, 222, 200, 255))
    crumb = P([(136.5, 19.5)])[0]
    ellipse(d, crumb[0], crumb[1], 1.6 * scale, 1.3 * scale,
            fill=(233, 227, 210, 255))

    # whiskers
    for end in [(158, 4), (164, 12), (160, 22), (150, 29)]:
        pts = P(catmull([(128, 10), ((128 + end[0]) / 2, (10 + end[1]) / 2 - 2), end], False, 8))
        stroke_open(d, pts, (180, 173, 160, 255), 1.25)

    # fur strokes
    strokes = [
        (-80, -18), (-68, -34), (-52, -44), (-34, -52), (-16, -55),
        (2, -55), (20, -53), (38, -47), (54, -40), (68, -32),
        (-62, -12), (-42, -22), (-22, -28), (-2, -30), (18, -28),
        (-48, 2), (-28, -6), (-8, -10), (12, -10), (32, -8),
        (-58, 20), (-38, 14), (-18, 12), (4, 12), (-74, 30),
    ]
    rnd = random.Random(23)
    for x, y in strokes:
        dx = rnd.uniform(-4.0, 2.5)
        dy = rnd.uniform(-3.0, 3.5)
        col = (88, 80, 68, 255) if rnd.random() < 0.5 else (36, 32, 28, 255)
        stroke_open(d, P([(x, y), (x + dx, y + dy)]), col, 1.1)


def draw_scene():
    scene = Image.new("RGBA", (CW, CH), (0, 0, 0, 255))
    d = ImageDraw.Draw(scene)
    rnd = random.Random(7)

    # ---------- upper: Low Market ----------
    warm_stops = [
        (0.0, (224, 202, 166)),
        (0.55, (203, 176, 138)),
        (1.0, (168, 138, 101)),
    ]
    fill_gradient(scene, 26, 88, 734, 322, warm_stops)

    # plaster speckle and stains
    for _ in range(220):
        x = rnd.uniform(30, 730)
        y = rnd.uniform(92, 300)
        t = (y - 88) / (322 - 88)
        base = grad_color(warm_stops, t)
        col = mix(base, rnd.choice([(245, 231, 205), (142, 114, 80)]), rnd.uniform(0.04, 0.09))
        r = rnd.uniform(0.5, 1.8)
        d.ellipse([(x - r) * S, (y - r) * S, (x + r) * S, (y + r) * S], fill=rgba(col, 255))

    # brick wall
    mortar = (138, 111, 78, 255)
    row_h = 21
    brick_w = 48
    y = 93
    row = 0
    while y < 302:
        x = 26 - (brick_w // 2 if row % 2 else 0)
        while x < 734:
            t = max(0.0, min(1.0, (y + row_h / 2 - 88) / (322 - 88)))
            base = grad_color(warm_stops, t)
            tint = rnd.choice([(150, 112, 78), (232, 207, 170), (177, 142, 100)])
            col = mix(base, tint, rnd.uniform(0.05, 0.13))
            d.rectangle([x * S, y * S, (x + brick_w) * S, (y + row_h) * S], fill=rgba(col, 255))
            x += brick_w
        d.line([(26 * S, (y + row_h) * S), (734 * S, (y + row_h) * S)],
               fill=mortar, width=max(1, int(1.1 * S)))
        x = 26 - (brick_w // 2 if row % 2 else 0)
        while x < 734:
            d.line([(x * S, y * S), (x * S, (y + row_h) * S)],
                   fill=mortar, width=max(1, int(1.1 * S)))
            x += brick_w
        y += row_h
        row += 1

    # big brick arch
    outer = arch_poly(100, 410, 322, 246)
    d.polygon(sc_pts(outer), fill=(170, 138, 98, 255))
    cx, cy = 255, 246
    r_out, r_in = 155, 132
    for i in range(16):
        a0 = math.pi * i / 16
        a1 = math.pi * (i + 1) / 16
        outer_arc = [(cx + r_out * math.cos(a), cy - r_out * math.sin(a)) for a in (a0, a1)]
        inner_arc = [(cx + r_in * math.cos(a), cy - r_in * math.sin(a)) for a in (a1, a0)]
        tint = (190, 157, 114) if i % 2 == 0 else (150, 119, 83)
        col = mix((170, 138, 98), tint, 0.34)
        d.polygon(sc_pts(outer_arc + inner_arc), fill=rgba(col, 255))
        p_in = (cx + r_in * math.cos(a0), cy - r_in * math.sin(a0))
        p_out = (cx + r_out * math.cos(a0), cy - r_out * math.sin(a0))
        d.line([sc(p_in), sc(p_out)], fill=(112, 88, 60, 255),
               width=max(1, int(1.3 * S)))
    # arch legs
    for x0, x1 in [(100, 123), (387, 410)]:
        d.rectangle([x0 * S, 246 * S, x1 * S, 322 * S], fill=(166, 134, 95, 255))
        for yy in range(262, 322, 18):
            d.line([(x0 * S, yy * S), (x1 * S, yy * S)],
                   fill=(112, 88, 60, 255), width=max(1, int(1.2 * S)))
    # keystone accent
    keystone = [
        (238, 91), (272, 91), (267, 114), (243, 114),
    ]
    d.polygon(sc_pts(keystone), fill=(196, 163, 120, 255))
    stroke_closed(d, keystone, (112, 88, 60, 255), 1.1)

    # interior of the arch
    inner_poly = arch_poly(123, 387, 322, 246)
    imask = new_mask()
    ImageDraw.Draw(imask).polygon(sc_pts(inner_poly), fill=255)
    interior = new_layer()
    fill_gradient(interior, 123, 114, 387, 322, [
        (0.0, (58, 42, 29)),
        (0.55, (84, 60, 39)),
        (1.0, (108, 79, 49)),
    ])
    scene.paste(interior, (0, 0), imask)

    # distant arch inside
    far_outer = arch_poly(194, 316, 322, 258)
    d.polygon(sc_pts(far_outer), fill=(46, 33, 22, 255))
    far_inner = arch_poly(212, 298, 322, 268)
    d.polygon(sc_pts(far_inner), fill=(32, 23, 15, 255))
    # tiny distant lamps
    for lx, ly in [(236, 254), (272, 242)]:
        scene = paste_glow(scene, lx, ly, 26, (242, 200, 122), peak=90, power=2.0)
        ellipse(d, lx, ly, 1.7, 2.2, fill=(248, 217, 150, 255))
    # distant crates silhouette
    d.polygon(sc_pts([(216, 302), (242, 302), (242, 322), (216, 322)]), fill=(25, 17, 11, 255))
    d.polygon(sc_pts([(246, 308), (282, 308), (282, 322), (246, 322)]), fill=(25, 17, 11, 255))
    # distant tiny rat silhouette
    silhouette_rat(d, 272, 300, 0.25, -1, (20, 14, 9, 255))

    # hanging lamp glow and lamp
    scene = paste_glow(scene, 255, 198, 176, (246, 205, 126), peak=92, power=2.2)
    scene = paste_glow(scene, 255, 200, 44, (255, 228, 166), peak=150, power=2.0)
    # chain
    d.line([(255 * S, 92 * S), (255 * S, 184 * S)], fill=(48, 36, 25, 255),
           width=max(1, int(1.5 * S)))
    for yy in range(102, 182, 10):
        ellipse(d, 255, yy, 2.0, 1.1, outline=(48, 36, 25, 255), width=0.9)
    # shade
    shade = [(239, 184), (271, 184), (280, 203), (230, 203)]
    d.polygon(sc_pts(shade), fill=(142, 91, 60, 255))
    stroke_closed(d, shade, (46, 32, 23, 255), 1.5)
    d.line([(250 * S, 186 * S), (248 * S, 202 * S)], fill=(108, 66, 43, 255),
           width=max(1, int(1.0 * S)))
    # flame
    ellipse(d, 255, 207, 6.5, 7.5, fill=(246, 217, 146, 255))
    ellipse(d, 255, 205, 3.2, 4.5, fill=(255, 242, 198, 255))
    d.line([(230 * S, 203 * S), (280 * S, 203 * S)], fill=(46, 32, 23, 255),
           width=max(1, int(1.6 * S)))

    # rope with hanging goods (upper right)
    rope = catmull([(430, 98), (520, 119), (600, 123), (680, 111), (728, 100)], False, 14)
    stroke_open(d, rope, (86, 69, 51, 255), 1.5)
    for bx, by, kind in [(500, 118, "mush"), (570, 122, "mush"), (640, 114, "lamp")]:
        d.line([(bx * S, by * S), (bx * S, (by + 10) * S)],
               fill=(86, 69, 51, 255), width=max(1, int(1.2 * S)))
        if kind == "mush":
            for dx, dy, rr in [(-4, 13, 4.5), (2, 15, 5.0), (6, 11, 3.5)]:
                ellipse(d, bx + dx, by + dy, rr, rr * 0.7,
                        fill=(126, 92, 64, 255), outline=(67, 47, 32, 255), width=1.0)
        else:
            scene = paste_glow(scene, bx, by + 20, 40, (243, 197, 120), peak=80, power=2.0)
            lantern = [(bx - 6, by + 12), (bx + 6, by + 12), (bx + 8, by + 26), (bx - 8, by + 26)]
            d.polygon(sc_pts(lantern), fill=(176, 125, 73, 255))
            stroke_closed(d, lantern, (58, 41, 28, 255), 1.2)
            ellipse(d, bx, by + 20, 2.4, 4.2, fill=(248, 219, 150, 255))

    # floor of Low Market
    floor_pts = [
        (26, 300), (80, 298), (140, 301), (200, 299), (270, 302),
        (340, 299), (410, 301), (480, 299), (550, 302), (620, 299),
        (690, 301), (734, 300), (734, 322), (26, 322),
    ]
    d.polygon(sc_pts(floor_pts), fill=(143, 119, 88, 255))
    stroke_open(d, catmull(floor_pts[:12], False, 10), (180, 154, 116, 255), 1.2)
    # pebbles and grain on floor
    for _ in range(40):
        x = rnd.uniform(34, 726)
        y = rnd.uniform(305, 319)
        col = rnd.choice([(121, 99, 72), (166, 141, 106), (96, 78, 57)])
        r = rnd.uniform(0.6, 1.8)
        d.ellipse([(x - r) * S, (y - r * 0.7) * S, (x + r) * S, (y + r * 0.7) * S],
                  fill=rgba(col, 255))
    for _ in range(26):
        x = rnd.uniform(418, 480)
        y = rnd.uniform(308, 320)
        r = rnd.uniform(0.6, 1.1)
        d.ellipse([(x - r) * S, (y - r) * S, (x + r) * S, (y + r) * S],
                  fill=(208, 187, 126, 255))

    # grain sack
    sack = catmull(
        [(462, 311), (455, 296), (458, 278), (470, 264), (486, 256),
         (486, 244), (500, 244), (502, 254), (514, 262), (526, 280),
         (532, 298), (528, 312), (510, 317), (482, 317)],
        True, 14,
    )
    d.polygon(sc_pts(sack), fill=(184, 163, 126, 255))
    stroke_closed(d, sack, (79, 64, 44, 255), 1.7)
    # sack folds and tie
    stroke_open(d, catmull([(470, 272), (492, 284), (514, 308)], False, 10),
                (137, 116, 86, 255), 1.1)
    stroke_open(d, catmull([(488, 262), (506, 280), (522, 308)], False, 10),
                (137, 116, 86, 255), 1.0)
    stroke_open(d, catmull([(500, 262), (512, 286), (518, 310)], False, 10),
                (205, 187, 154, 255), 1.0)
    d.line([(484 * S, 246 * S), (503 * S, 247 * S)], fill=(86, 62, 42, 255),
           width=max(1, int(1.8 * S)))
    stroke_open(d, catmull([(503, 247), (512, 252), (508, 259)], False, 8),
                (86, 62, 42, 255), 1.4)
    # patch on sack
    patch = [(478, 292), (494, 288), (497, 300), (481, 304)]
    d.polygon(sc_pts(patch), fill=(150, 107, 76, 255))
    stroke_closed(d, patch, (72, 50, 34, 255), 1.1)
    # spilled grain heap
    heap = catmull([(438, 317), (442, 309), (451, 305), (460, 309), (464, 317)], True, 10)
    d.polygon(sc_pts(heap), fill=(205, 183, 125, 255))
    stroke_closed(d, heap, (111, 91, 57, 255), 1.0)

    # crates
    front_a = [(558, 274), (654, 274), (654, 318), (558, 318)]
    d.polygon(sc_pts(front_a), fill=(124, 93, 63, 255))
    top_a = [(558, 274), (570, 262), (666, 262), (654, 274)]
    d.polygon(sc_pts(top_a), fill=(150, 114, 79, 255))
    side_a = [(654, 274), (666, 262), (666, 306), (654, 318)]
    d.polygon(sc_pts(side_a), fill=(103, 77, 52, 255))
    for p in (front_a, top_a, side_a):
        stroke_closed(d, p, (60, 44, 29, 255), 1.4)
    # planks and brace on front
    for yy in (288, 303):
        d.line([(558 * S, yy * S), (654 * S, yy * S)],
               fill=(85, 63, 42, 255), width=max(1, int(1.0 * S)))
    d.line([(562 * S, 276 * S), (650 * S, 316 * S)],
           fill=(85, 63, 42, 255), width=max(1, int(1.5 * S)))
    for nx, ny in [(563, 279), (649, 313), (563, 313), (649, 279)]:
        ellipse(d, nx, ny, 1.3, 1.3, fill=(201, 181, 143, 255))

    front_b = [(584, 236), (646, 236), (646, 272), (584, 272)]
    d.polygon(sc_pts(front_b), fill=(133, 100, 68, 255))
    top_b = [(584, 236), (594, 226), (656, 226), (646, 236)]
    d.polygon(sc_pts(top_b), fill=(159, 122, 85, 255))
    side_b = [(646, 236), (656, 226), (656, 262), (646, 272)]
    d.polygon(sc_pts(side_b), fill=(110, 82, 56, 255))
    for p in (front_b, top_b, side_b):
        stroke_closed(d, p, (60, 44, 29, 255), 1.4)
    d.line([(584 * S, 254 * S), (646 * S, 254 * S)],
           fill=(85, 63, 42, 255), width=max(1, int(1.0 * S)))
    d.line([(588 * S, 238 * S), (642 * S, 270 * S)],
           fill=(85, 63, 42, 255), width=max(1, int(1.3 * S)))
    for nx, ny in [(588, 240), (642, 268), (588, 268), (642, 240)]:
        ellipse(d, nx, ny, 1.2, 1.2, fill=(201, 181, 143, 255))
    # tiny courier rat on crate top
    silhouette_rat(d, 615, 219, 0.34, -1, (65, 48, 34, 255), (170, 137, 95, 255))

    # shadow + hero city rat
    scene = paste_glow(scene, 264, 316, 220, (92, 68, 44), peak=115, power=2.0)
    city_layer = new_layer()
    draw_city_rat(city_layer, 272, 266, 1.12)
    scene = comp(scene, city_layer)

    # ---------- cutaway earth band ----------
    fill_gradient(scene, 26, 322, 734, 346, [
        (0.0, (108, 88, 67)),
        (1.0, (74, 59, 44)),
    ])
    # stones and root traces
    for _ in range(26):
        x = rnd.uniform(34, 726)
        y = rnd.uniform(326, 342)
        rx = rnd.uniform(1.5, 5.0)
        ry = rnd.uniform(1.0, 2.8)
        col = rnd.choice([(139, 117, 90), (59, 46, 34), (94, 77, 58)])
        d.ellipse([(x - rx) * S, (y - ry) * S, (x + rx) * S, (y + ry) * S],
                  fill=rgba(col, 255))
    stroke_open(d, catmull([(90, 332), (160, 337), (230, 331), (300, 338)], False, 10),
                (62, 47, 34, 255), 1.3)
    stroke_open(d, catmull([(430, 330), (510, 337), (590, 331), (668, 338)], False, 10),
                (62, 47, 34, 255), 1.3)
    stroke_open(d, catmull([(190, 342), (230, 333), (262, 326)], False, 8),
                (62, 47, 34, 255), 1.0)
    # border lines
    d.line([(26 * S, 322 * S), (734 * S, 322 * S)], fill=(52, 40, 29, 255),
           width=max(1, int(1.4 * S)))
    d.line([(26 * S, 346 * S), (734 * S, 346 * S)], fill=(22, 29, 28, 255),
           width=max(1, int(1.6 * S)))

    # ---------- lower: the Depths ----------
    fill_gradient(scene, 26, 346, 734, 492, [
        (0.0, (45, 59, 57)),
        (0.5, (35, 47, 46)),
        (1.0, (21, 29, 28)),
    ])

    # distant tunnel mouth on the left
    tunnel_outer = arch_poly(60, 244, 458, 424)
    d.polygon(sc_pts(tunnel_outer), fill=(23, 35, 33, 255))
    tunnel_mid = arch_poly(78, 226, 458, 430)
    d.polygon(sc_pts(tunnel_mid), fill=(15, 24, 23, 255))
    tunnel_in = arch_poly(100, 204, 458, 436)
    d.polygon(sc_pts(tunnel_in), fill=(10, 16, 15, 255))
    # subtle rock outline of tunnel
    stroke_open(d, catmull(tunnel_outer[:20], False, 6), (56, 73, 69, 255), 1.2)

    # cave ceiling rocks
    ceiling = [
        (26, 346), (90, 354), (150, 349), (220, 359), (290, 351),
        (360, 362), (430, 353), (500, 361), (570, 350), (640, 358),
        (700, 350), (734, 356), (734, 346),
    ]
    d.polygon(sc_pts(ceiling), fill=(38, 51, 49, 255))
    stroke_open(d, catmull([(26, 353), (120, 356), (220, 358), (330, 360)], False, 10),
                (62, 80, 76, 255), 1.1)

    # right wall face for chalk marks
    wall_face = [
        (606, 346), (734, 346), (734, 460), (636, 460),
        (608, 446), (598, 420), (606, 392), (600, 366),
    ]
    d.polygon(sc_pts(wall_face), fill=(53, 69, 65, 255))
    # lighter facets / cracks on wall
    d.polygon(sc_pts([(628, 350), (688, 350), (676, 392), (634, 386)]),
              fill=(59, 77, 73, 255))
    d.polygon(sc_pts([(650, 398), (716, 388), (720, 448), (650, 450)]),
              fill=(48, 63, 60, 255))
    stroke_closed(d, wall_face, (20, 28, 26, 255), 1.3)
    for crack in [
        [(690, 352), (682, 372), (692, 390)],
        [(622, 386), (630, 404), (624, 420)],
        [(700, 412), (688, 430), (694, 448)],
    ]:
        stroke_open(d, catmull(crack, False, 8), (30, 42, 40, 255), 1.1)

    # hanging roots from the ceiling
    for root in [
        [(282, 352), (276, 378), (286, 402), (280, 420)],
        [(316, 356), (322, 374), (314, 392)],
        [(86, 350), (92, 372), (84, 390)],
    ]:
        stroke_open(d, catmull(root, False, 10), (94, 80, 57, 255), 1.6)

    # chalk glow
    scene = paste_glow(scene, 664, 398, 120, (225, 220, 200), peak=26, power=2.0)
    rnd_chalk = random.Random(31)
    chalk_col = (232, 226, 208, 255)
    # tallies
    for x, y0, y1 in [(636, 368, 394), (644, 366, 393), (652, 370, 395)]:
        chalk_line(d, [(x, y0), (x - 0.6, (y0 + y1) / 2), (x, y1)], 2.0, chalk_col, rnd_chalk)
    chalk_line(d, [(630, 381), (645, 380), (658, 379)], 1.9, chalk_col, rnd_chalk)
    ellipse(d, 644, 402, 1.7, 1.7, fill=chalk_col)
    # diamond
    diamond = [(684, 371), (694, 381), (684, 391), (674, 381)]
    chalk_line(d, diamond, 2.1, chalk_col, rnd_chalk, closed=True)
    ellipse(d, 684, 381, 2.0, 2.0, fill=chalk_col)
    # arrow
    chalk_line(d, [(626, 421), (640, 417), (656, 411)], 2.0, chalk_col, rnd_chalk)
    chalk_line(d, [(646, 403), (662, 411), (648, 421)], 2.0, chalk_col, rnd_chalk)
    # dotted trail to the tunnel
    for idx, (dx, dy, rr) in enumerate([
        (620, 433, 1.8), (609, 437, 1.5), (598, 440, 1.3), (587, 438, 1.0),
    ]):
        ellipse(d, dx, dy, rr, rr, fill=chalk_col)
    # gnawed mark near the deep rat's mouth
    for _ in range(9):
        x = rnd_chalk.uniform(600, 618)
        y = rnd_chalk.uniform(414, 426)
        rr = rnd_chalk.uniform(0.5, 1.3)
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S], fill=chalk_col)
    chalk_line(d, [(602, 419), (608, 416), (615, 414)], 1.7, chalk_col, rnd_chalk)

    # cave floor
    floor_low = [
        (26, 456), (90, 453), (160, 457), (230, 454), (300, 459),
        (370, 455), (440, 458), (510, 454), (580, 458), (650, 455),
        (700, 458), (734, 455), (734, 492), (26, 492),
    ]
    d.polygon(sc_pts(floor_low), fill=(32, 42, 40, 255))
    stroke_open(d, catmull(floor_low[:12], False, 10), (76, 99, 93, 255), 1.3)
    for _ in range(30):
        x = rnd.uniform(34, 726)
        y = rnd.uniform(462, 488)
        rx = rnd.uniform(1.2, 4.2)
        ry = rnd.uniform(0.8, 2.2)
        col = rnd.choice([(48, 62, 58), (22, 30, 28), (64, 82, 77)])
        d.ellipse([(x - rx) * S, (y - ry) * S, (x + rx) * S, (y + ry) * S],
                  fill=rgba(col, 255))
    # puddle
    puddle = catmull(
        [(150, 478), (176, 470), (222, 469), (266, 474), (288, 481),
         (262, 487), (214, 488), (172, 485)],
        True, 12,
    )
    d.polygon(sc_pts(puddle), fill=(43, 61, 59, 255))
    stroke_closed(d, puddle, (68, 92, 87, 255), 1.0)
    stroke_open(d, catmull([(186, 476), (220, 474), (252, 477)], False, 8),
                (94, 121, 114, 255), 1.0)
    # chalk dust pile under the marks
    dust = catmull(
        [(636, 459), (648, 453), (668, 452), (684, 456), (694, 460), (664, 462)],
        True, 10,
    )
    d.polygon(sc_pts(dust), fill=(198, 193, 178, 255))
    stroke_closed(d, dust, (133, 130, 118, 255), 1.0)
    for _ in range(34):
        x = rnd.uniform(612, 704)
        y = rnd.uniform(446, 464)
        rr = rnd.uniform(0.4, 1.1)
        d.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                  fill=(222, 217, 201, 255))

    # distant pack running into the tunnel
    silhouette_rat(d, 128, 431, 1.0, -1, (7, 12, 11, 255), (61, 80, 75, 255))
    silhouette_rat(d, 180, 438, 0.76, -1, (7, 12, 11, 255), (61, 80, 75, 255))
    silhouette_rat(d, 216, 434, 0.55, -1, (7, 12, 11, 255), (61, 80, 75, 255))

    # shadow + hero deep rat
    scene = paste_glow(scene, 438, 451, 330, (7, 11, 11), peak=155, power=2.0)
    deep_layer = new_layer()
    draw_deep_rat(deep_layer, 470, 408, 1.0)
    scene = comp(scene, deep_layer)

    # chalk dust around snout, in front of rat
    d_chalk = ImageDraw.Draw(scene)
    for _ in range(12):
        x = rnd.uniform(590, 620)
        y = rnd.uniform(415, 432)
        rr = rnd.uniform(0.5, 1.1)
        d_chalk.ellipse([(x - rr) * S, (y - rr) * S, (x + rr) * S, (y + rr) * S],
                        fill=(226, 220, 203, 255))

    return scene


def draw_tag(base, x, y, text, font):
    tmp = ImageDraw.Draw(base)
    bbox = tmp.textbbox((0, 0), text, font=font)
    tw, th = (bbox[2] - bbox[0]) / S, (bbox[3] - bbox[1]) / S
    pad_x, pad_y = 10, 6
    w = tw + pad_x * 2
    h = th + pad_y * 2 + 2
    # soft shadow
    sh = new_layer()
    ds = ImageDraw.Draw(sh)
    ds.rounded_rectangle(
        [(x + 1.5) * S, (y + 2.5) * S, (x + w + 1.5) * S, (y + h + 2.5) * S],
        radius=5 * S, fill=(42, 33, 22, 80),
    )
    base = comp(base, sh)
    d = ImageDraw.Draw(base)
    d.rounded_rectangle(
        [x * S, y * S, (x + w) * S, (y + h) * S],
        radius=5 * S, fill=(239, 231, 212, 255), outline=(60, 51, 39, 255),
        width=max(1, int(1.4 * S)),
    )
    d.text(
        ((x + pad_x) * S - bbox[0], (y + pad_y) * S - bbox[1]),
        text, font=font, fill=(43, 38, 31, 255),
    )
    return base, w, h


def main():
    base = Image.new("RGBA", (CW, CH), (239, 231, 212, 255))

    # paper gradient
    fill_gradient(base, 0, 0, W, H, [
        (0.0, (241, 234, 219)),
        (0.5, (234, 225, 207)),
        (1.0, (224, 213, 193)),
    ])

    # soft paper blotches
    rnd_paper = random.Random(5)
    for _ in range(10):
        cx = rnd_paper.uniform(40, 720)
        cy = rnd_paper.uniform(40, 520)
        diam = rnd_paper.uniform(120, 300)
        col = rnd_paper.choice([(215, 202, 178), (248, 242, 229)])
        base = paste_glow(base, cx, cy, diam, col, peak=rnd_paper.uniform(18, 34), power=1.6)

    # paper fibres and specks
    d = ImageDraw.Draw(base)
    for _ in range(1500):
        x = rnd_paper.uniform(0, W)
        y = rnd_paper.uniform(0, H)
        col = mix((232, 223, 205), rnd_paper.choice([(157, 138, 111), (255, 250, 238)]),
                  rnd_paper.uniform(0.06, 0.20))
        r = rnd_paper.uniform(0.35, 1.1)
        d.ellipse([(x - r) * S, (y - r) * S, (x + r) * S, (y + r) * S], fill=rgba(col, 255))
    for _ in range(160):
        x = rnd_paper.uniform(10, W - 10)
        y = rnd_paper.uniform(10, H - 10)
        ln = rnd_paper.uniform(2.0, 6.0)
        ang = rnd_paper.uniform(0, math.pi)
        col = mix((232, 223, 205), (148, 129, 102), rnd_paper.uniform(0.06, 0.16))
        d.line([(x * S, y * S), ((x + math.cos(ang) * ln) * S, (y + math.sin(ang) * ln) * S)],
               fill=rgba(col, 255), width=max(1, int(0.6 * S)))

    # outer frame
    d.rounded_rectangle(
        [14 * S, 14 * S, (W - 14) * S, (H - 14) * S],
        radius=9 * S, outline=(142, 122, 94, 255), width=max(1, int(1.2 * S)),
    )
    d.rounded_rectangle(
        [20 * S, 20 * S, (W - 20) * S, (H - 20) * S],
        radius=6 * S, outline=(184, 167, 139, 255), width=max(1, int(1.0 * S)),
    )

    # header
    title_font = ImageFont.truetype(SERIF_BOLD, int(38 * S))
    sub_font = ImageFont.truetype(SANS_BOLD, int(10.5 * S))
    d.text((38 * S, 20 * S), "КРЫСЫ", font=title_font, fill=(41, 36, 29, 255))
    d.text((41 * S, 65 * S), "НИЗКИЙ РЫНОК  ·  ГЛУБИНА", font=sub_font, fill=(109, 93, 71, 255))
    d.line([(38 * S, 84 * S), ((W - 38) * S, 84 * S)],
           fill=(156, 136, 107, 255), width=max(1, int(1.0 * S)))
    ellipse(d, W - 44, 62, 3.0, 3.0, fill=(154, 116, 82, 255))
    ellipse(d, W - 54, 62, 1.6, 1.6, fill=(154, 116, 82, 255))

    # scene shadow + clipped scene
    shadow = new_layer()
    ds = ImageDraw.Draw(shadow)
    ds.rounded_rectangle(
        [(28) * S, (92) * S, (738) * S, (496) * S],
        radius=17 * S, fill=(61, 48, 33, 74),
    )
    base = comp(base, shadow)

    scene = draw_scene()
    mask = new_mask()
    ImageDraw.Draw(mask).rounded_rectangle(
        [26 * S, 88 * S, (W - 26) * S, (H - 68) * S],
        radius=16 * S, fill=255,
    )
    scene_masked = new_layer()
    scene_masked.paste(scene, (0, 0), mask)
    base = comp(base, scene_masked)
    d = ImageDraw.Draw(base)
    d.rounded_rectangle(
        [26 * S, 88 * S, (W - 26) * S, (H - 68) * S],
        radius=16 * S, outline=(58, 50, 39, 255), width=max(1, int(1.6 * S)),
    )

    # in-scene labels
    tag_font = ImageFont.truetype(SANS_BOLD, int(11.5 * S))
    base, _, _ = draw_tag(base, 42, 102, "Низкий рынок", tag_font)
    base, _, _ = draw_tag(base, 42, 352, "Глубина", tag_font)

    # bottom legend: scale silhouettes
    d = ImageDraw.Draw(base)
    d.line([(38 * S, 499 * S), ((W - 38) * S, 499 * S)],
           fill=(168, 149, 120, 255), width=max(1, int(0.9 * S)))
    silhouette_rat(d, 88, 518, 0.60, 1, (96, 78, 58, 255))
    legend_font = ImageFont.truetype(SANS_BOLD, int(13 * S))
    d.text((130 * S, 512 * S), "Крысы", font=legend_font, fill=(44, 39, 32, 255))
    d.line([(252 * S, 507 * S), (252 * S, 536 * S)],
           fill=(190, 173, 146, 255), width=max(1, int(1.0 * S)))
    silhouette_rat(d, 356, 512, 1.02, 1, (53, 48, 42, 255))
    d.text((436 * S, 512 * S), "Глубинные крысы", font=legend_font, fill=(44, 39, 32, 255))

    # final downsample and subtle deterministic grain
    final = base.convert("RGB").resize((W, H), Image.LANCZOS)
    rnd_grain = random.Random(20241207)
    noise_bytes = bytes(rnd_grain.randrange(256) for _ in range(W * H))
    noise = Image.frombytes("L", (W, H), noise_bytes)
    noise_rgb = Image.merge("RGB", (noise, noise, noise))
    final = Image.blend(final, noise_rgb, 0.028)
    final.save(OUT, "PNG", optimize=True)
    print(f"wrote {OUT}")


if __name__ == "__main__":
    main()
