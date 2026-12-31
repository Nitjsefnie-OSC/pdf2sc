"""The faces of a STEP part that no school surface fits (#415), for step_part.py: a rounding that the file has as a spline, such as the one between
a round boss and a round bar, has a radius when it bends alike everywhere; then it is read. Every other one stays unread, and a part with it gets
no sheet. A ball that rolls along two faces leaves a surface that bends with the radius of the ball across its way, wherever one asks.
Original code."""

import numpy as np

FLAW = 0.1  # mm: a strip that is narrower is a flaw of the file; no sheet shows it
EVEN = 0.02  # mm: so much the radius may differ from place to place on one rounding, as ALIKE in step_check.py; or
SHARE = 0.015  # of the radius: a kernel makes such splines only nearly round (measured between a boss and a bar: up to 0.012)
READ = 0.002  # of the radius: so exactly it is read from them (measured: 0.0012)
PLAIN = (1.0, 0.5, 25.4 / 16, 0.1, 2.54, 0.254, 0.05, 0.127)  # mm: the steps of usual radii in mm and in inches
GRID = np.linspace(0.04, 0.96, 12)  # where a face is asked, as shares of its two parameters
ACROSS = 0.1  # the neighbours hold a rounding when their normals are at least 11 degrees apart: the tangent of half of that


def width(face):
    """The mean width of a face when it is a strip: its area by half of the way round it."""
    return 2 * face.area / max(sum(e.length for e in face.edges()), 1e-12)


def inner(face):
    """Places (u, v) within the borders of the face."""
    return [(float(u), float(v)) for u in GRID for v in GRID if face.is_inside(float(u), float(v))]


def bends(face, u, v, step=1e-3):
    """How the outer normal turns for a step on the face, 1/mm: the two principal curvatures, more than 0 where the material lies on the inner side.
    By small steps: the curvatures that the kernel hands to Python (nanocct 8.0.2.2) are 0 wherever they should be more than 0."""
    ways = ((step, 0), (0, step))
    def moved(ask):
        return np.array([np.subtract(tuple(ask(u + a, v + b)), tuple(ask(u - a, v - b))) for a, b in ways])
    return np.linalg.eigvals(moved(face.normal_at) @ np.linalg.pinv(moved(face.position_at))).real


def bend(face):
    """(radius, +1 when the material lies on the inner side, else -1) of a face that bends alike everywhere in one direction, or None."""
    found, places = [], inner(face)
    every = np.array([bends(face, u, v) for u, v in places])
    for side in (1.0, -1.0):  # a saddle bends both ways
        most = (side * every).max(1) if len(places) >= 4 else np.zeros(1)
        if most.min() > 1e-6 and np.ptp(1 / most) < max(EVEN, SHARE / most.max()):
            found.append((float(np.median(1 / most)), side))
    return min(found, default=None)


def meant(r, have):
    """The radius that was meant: one that the part has at another face, or else a plain number, when it is as near as the reading is exact."""
    near = lambda n: n > 0 and abs(n - r) < READ * r
    return next((n for n in (*have, *(round(r / step) * step for step in PLAIN)) if near(n)), r)


def read(part):
    """Gives each spline rounding of one radius its `r`, `out` and unknown. `unread`: is a face neither read nor a flaw of the file?"""
    held = {}
    for e, pair, smooth, _ in part.edges:
        if smooth and "free" in (pair[0].kind, pair[1].kind) and pair[0].kind != pair[1].kind:
            f, g = pair if pair[0].kind == "free" else pair[::-1]
            held.setdefault(f.index, []).append([g.normal(np.array(tuple(e.position_at(t)))) for t in (0, 0.35, 0.65, 1)])
    for f in part.faces:
        f.unread = False
        if f.kind != "free" or width(f.face) < FLAW:
            continue
        f.unread = True
        # What it touches smoothly has to hold it in two directions; the end of a slot, between two parallel walls, can still slide.
        edges = held.get(f.index, [])
        if len(edges) < 2:
            continue
        spread = np.linalg.svd(np.concatenate(edges), compute_uv=False)
        if spread[1] < ACROSS * spread[0]:
            continue
        if found := bend(f.face):
            r, f.out = found
            f.r = meant(r, [g.r for g in part.faces if g.kind != "free"])
            f.own, f.unread = {"r": part.shared("spline", f.r)}, False
