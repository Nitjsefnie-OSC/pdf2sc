"""Shared drawing primitives for tests/one-or-several (#360): tiny made-up sheets drawn on tests/drawings/pen.py.
Provenance: original code, no external packages; uses tests/drawings/pen.py of this repository.
"""

import importlib.util
import math
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("pen", HERE.parent / "drawings/pen.py")
pen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pen)

DIA = "\u00d8"
PAGE = (720, 480)
MM = pen.MM
# Stepped shaft pieces (length, diameter) in mm used in circle/BOM pairs.
SHAFT = ((20, 14), (16, 28), (30, 14), (14, 24), (18, 14))
SHAFT_L = sum(p[0] for p in SHAFT)
SHAFT_D = max(p[1] for p in SHAFT)


def sheet(title, proj="THIRD ANGLE", rows=(), notes=(), scale="1:1"):
    """Starts a clean 720 x 480 pt mm sheet at 1:1 with a small title block."""
    s = pen.Sheet(*PAGE, unit=MM, scale=1.0, words="gap", size=10)
    block = [("TITLE", title), ("DIMENSIONS IN", "MILLIMETERS")]
    if scale:
        block.append(("SCALE", scale))
    if proj:
        block.append(("PROJECTION", proj))
    block.extend(rows)
    s.frame(block, notes=notes)
    return s


def rect(s, w, h, width=1.0, dash=""):
    """Draws a rectangle from (0, 0) to (w, h) in the current view."""
    s.edge([(0, 0), (w, 0), (w, h), (0, h)], close=True, width=width, dash=dash)


def dashed_hole(s, x0, x1, cy, d):
    """Horizontal dashed lines of a through-hole centered at y=cy."""
    for y in (cy - d / 2, cy + d / 2):
        s.edge([(x0, y), (x1, y)], width=0.35, dash="4 2")


def vdashed_hole(s, y0, y1, cx, d):
    """Vertical dashed lines of a through-hole centered at x=cx."""
    for x in (cx - d / 2, cx + d / 2):
        s.edge([(x, y0), (x, y1)], width=0.35, dash="4 2")


def hatch(s, x0, y0, x1, y1, step=5.5):
    """Draws 45-degree thin hatching lines clipped inside (x0, y0)-(x1, y1) in view mm."""
    p0, p1 = s.at(x0, y0), s.at(x1, y1)
    lx, ly, rx, ry = p0[0], p0[1], p1[0], p1[1]
    k = ly - rx + step
    while k < ry - lx:
        # Line y = x + k intersected with [lx, rx] x [ly, ry]
        xa = max(lx, ly - k)
        xb = min(rx, ry - k)
        if xb - xa > 1.0:
            s.line(xa, xa + k, xb, xb + k, width=0.25)
        k += step


def label(s, cx, y, words, size=9):
    """Draws centered text at sheet coordinates (cx, y)."""
    s.text(cx - s.wide(words, size) / 2, y, words, size)


def vlabel(s, vx, vy, words, size=9):
    """Draws centered text at view coordinates (vx, vy)."""
    x, y = s.at(vx, vy)
    label(s, x, y, words, size)


def balloon(s, x, y, words, to=None, r=8.5):
    """A circled number at sheet (x, y), optionally with an arrowed leader to `to`."""
    s.arc(x, y, r, width=0.5)
    s.text(x - s.wide(words, 8.5) / 2, y - 3.0, words, 8.5)
    if to:
        way = math.atan2(to[1] - y, to[0] - x)
        s.line(x + r * math.cos(way), y + r * math.sin(way), *to, 0.35)
        s.arrow(*to, math.degrees(way))


def parts_list(s, rows, x=492, y=442):
    """Draws a compact ruled BOM table with top-left corner at (x, y)."""
    heads = ("ITEM", "QTY", "NAME", "MATL")
    wide, high = (34, 30, 62, 62), 15
    all_rows = [heads, *rows]
    for i, row in enumerate(all_rows):
        for k, words in enumerate(row):
            s.text(x + sum(wide[:k]) + 4, y - high * (i + 1) + 4, words, 8)
    for i in range(len(all_rows) + 1):
        s.line(x, y - high * i, x + sum(wide), y - high * i, 0.5)
    for k in range(len(wide) + 1):
        s.line(x + sum(wide[:k]), y, x + sum(wide[:k]), y - high * len(all_rows), 0.5)


def iso_block(s, ox, oy, scale=1.5):
    """Draws an un-dimensioned isometric wireframe of a 60x36x18 L-block (step 24x16)."""
    c, sn = math.cos(math.radians(30)) * scale, math.sin(math.radians(30)) * scale

    def pt(x, y, z):
        # x: down-right, y: down-left (depth), z: up
        return (ox + (x - y) * c, oy - (x + y) * sn + z * scale)

    # L-profile in XZ: (0,0)-(60,0)-(60,20)-(36,20)-(36,36)-(0,36) extruded along y in [0, 18].
    w, h, d, sx, sy = 60, 36, 18, 36, 20
    edges = [
        # Front face (y = d, closest to viewer)
        ((0, d, 0), (w, d, 0)), ((w, d, 0), (w, d, sy)), ((w, d, sy), (sx, d, sy)),
        ((sx, d, sy), (sx, d, h)), ((sx, d, h), (0, d, h)), ((0, d, h), (0, d, 0)),
        # Visible back edges (y = 0)
        ((0, 0, h), (sx, 0, h)), ((sx, 0, h), (sx, 0, sy)), ((sx, 0, sy), (w, 0, sy)),
        ((w, 0, sy), (w, 0, 0)),
        # Depth connectors (y = 0 -> d)
        ((0, 0, h), (0, d, h)), ((sx, 0, h), (sx, d, h)),
        ((sx, 0, sy), (sx, d, sy)), ((w, 0, sy), (w, d, sy)), ((w, 0, 0), (w, d, 0)),
    ]
    for a, b in edges:
        s.line(*pt(*a), *pt(*b), width=1.0)


def iso_cylinder(s, ox, oy, scale=1.5):
    """Draws an un-dimensioned isometric wireframe of a stepped cylinder (ellipses + tangents)."""
    # Axis runs up-right at 30 deg; ellipse major axis at 120 deg, flatness ratio = sin(30) = 0.5
    ax, ay = math.cos(math.radians(30)), math.sin(math.radians(30))
    ux, uy = -ay, ax  # major axis unit vector (perpendicular to cylinder axis)
    vx, vy = ax * 0.5, ay * 0.5  # foreshortened minor axis

    def ellipse(dist, r, start=0, end=360, steps=24):
        cx, cy = ox + dist * scale * ax, oy + dist * scale * ay
        pts = []
        for i in range(steps + 1):
            t = math.radians(start + (end - start) * i / steps)
            ct, st = math.cos(t) * r * scale, math.sin(t) * r * scale
            pts.append((cx + ct * ux + st * vx, cy + ct * uy + st * vy))
        for a, b in zip(pts, pts[1:]):
            s.line(*a, *b, width=1.0)

    def tangent(d0, d1, r):
        for sign in (-1, 1):
            x0 = ox + d0 * scale * ax + sign * r * scale * ux
            y0 = oy + d0 * scale * ay + sign * r * scale * uy
            x1 = ox + d1 * scale * ax + sign * r * scale * ux
            y1 = oy + d1 * scale * ay + sign * r * scale * uy
            s.line(x0, y0, x1, y1, width=1.0)

    # Front small end (d=0, r=9), step face (d=34, r=9 & r=16), back big end (d=52, r=16)
    ellipse(0, 9, 0, 360)
    tangent(0, 34, 9)
    ellipse(34, 9, 0, 180, 12)
    behind = math.degrees(math.acos(9 / 16))  # the small end hides this piece of the step's circle
    ellipse(34, 16, -behind, 180 + behind)
    tangent(34, 52, 16)
    ellipse(52, 16, 0, 180, 12)


def stepped_shaft(s, vx=128, vy=255):
    """Draws the 5-section stepped shaft side view + aligned circular end view."""
    s.view(vx, vy)
    x, top = 0, []
    for long, d in SHAFT:
        top += [(x, d / 2), (x + long, d / 2)]
        x += long
    s.edge(top + [(px, -py) for px, py in reversed(top)], close=True)
    for (px, a), (_, b) in zip(top[1::2], top[2::2]):
        s.edge([(px, -min(a, b)), (px, min(a, b))])
    s.line(*s.at(-4, 0), *s.at(SHAFT_L + 4, 0), 0.25, "8 2 2 2")
    x = 0
    for long, _ in SHAFT[:-1]:
        s.across((x, -SHAFT_D / 2), (x + long, -SHAFT_D / 2), -24, f"{long}", long)
        x += long
    s.across((0, -SHAFT_D / 2), (SHAFT_L, -SHAFT_D / 2), -60, f"{SHAFT_L}", SHAFT_L)
    x = 0
    for i, (long, d) in enumerate(SHAFT):
        if i in (0, 1, 3):
            at = x if i < 3 else x + long
            off = {0: 24, 1: 112, 3: -68}[i]
            s.across((at, -d / 2), (at, d / 2), off, f"{DIA}{d}", d)
        x += long
    s.view(vx + 360, vy)
    for d in sorted({p[1] for p in SHAFT}):
        s.hole(0, 0, d, centre=(d == SHAFT_D))
    s.view(vx, vy)
