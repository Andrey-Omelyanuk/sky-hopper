"""Общие помощники для карточек расс."""

from __future__ import annotations

import math

from PIL import Image, ImageDraw, ImageFont

from rats import (
    W, H, S, CW, CH,
    SERIF_BOLD, SANS_BOLD,
    mix, rgba, sc, sc_pts, new_layer, new_mask, comp,
    fill_gradient, catmull, curve_widths, xf, stroke_closed, stroke_open,
    ellipse, arch_poly, filled_gradient_shape, paste_glow,
)
from lore_style import paper_base, draw_header, add_scene, add_tag, finish


def rot_local(points, cx, cy, angle):
    c, s = math.cos(angle), math.sin(angle)
    return [(cx + u * c - v * s, cy + u * s + v * c) for u, v in points]


def draw_eye(d, cx, cy, rx, ry, iris, pupil=None, slit=False,
             outline=(30, 27, 24, 255), highlight=(250, 244, 226, 255)):
    ellipse(d, cx, cy, rx, ry, fill=outline)
    ellipse(d, cx, cy, rx * 0.82, ry * 0.82, fill=iris)
    if pupil is not None:
        if slit:
            ellipse(d, cx, cy, rx * 0.20, ry * 0.72, fill=pupil)
        else:
            ellipse(d, cx, cy, rx * 0.36, ry * 0.36, fill=pupil)
    ellipse(d, cx - rx * 0.28, cy - ry * 0.30, rx * 0.20, ry * 0.20, fill=highlight)


def build_card(out, seed, title, subtitle, scene, tags, legend_entries, grain_seed):
    """Assemble a standard 760x560 lore card.

    legend_entries: list of tuples
      (icon_callable, icon_cx, text_x, text, divider_x_or_None)
    icon_callable(draw, cx, cy)
    """
    base = paper_base(seed=seed)
    base = draw_header(base, title, subtitle)
    base = add_scene(base, scene)
    for x, y, text in tags:
        base = add_tag(base, x, y, text)

    d = ImageDraw.Draw(base)
    d.line([(38 * S, 499 * S), ((W - 38) * S, 499 * S)],
           fill=(168, 149, 120, 255), width=max(1, int(0.9 * S)))
    legend_font = ImageFont.truetype(SANS_BOLD, int(13 * S))
    for icon_fn, icon_cx, text_x, text, divider_x in legend_entries:
        if divider_x is not None:
            d.line([(divider_x * S, 507 * S), (divider_x * S, 536 * S)],
                   fill=(190, 173, 146, 255), width=max(1, int(1.0 * S)))
        icon_fn(d, icon_cx, 520)
        d.text((text_x * S, 512 * S), text, font=legend_font,
               fill=(44, 39, 32, 255))
    finish(base, out, grain_seed=grain_seed)
