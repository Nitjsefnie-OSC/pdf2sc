"""The corners of an outline in true size (#8): from the read sizes, and where a round meets a line or another round from the
round itself. Plane geometry of our own. Original code."""

import math

from linework import NotBuilt, near
from places import AGREE
from shape import VIEWS


def spot(solver, view, p):
    """A point of the page in the paper's directions of its view, in true size."""
    out = []
    for k in (0, 1):
        axis, value = solver.true(view, k, p[k])
        out.append(VIEWS[view.role][k][1] * value)
    return out


def joint(solver, view, loop, i, rounds):
    """A corner of an outline. Where a round meets a straight side, it has to lie on that round: two places that look
    like one on paper are told apart by it, and a corner without a size of its own follows from it."""
    p, after, _ = loop[i]
    before = loop[i - 1][1]
    at = smooth(solver, view, loop, i, rounds)
    if at:
        return at
    failed = at = None
    try:
        at = spot(solver, view, p)
    except NotBuilt as why:
        failed = why
    for arc, other, q in ((after, before, loop[i - 1][0]), (before, after, loop[(i + 1) % len(loop)][0])):
        if not arc:
            continue
        c, r = spot(solver, view, arc["centre"]), next(x[1] for x in rounds if x[0] is arc)
        if at and abs(math.dist(at, c) - r) < AGREE:
            continue
        k = next((k for k in (0, 1) if near(p[k], q[k], 0.1)), None)
        if other or k is None:
            raise failed or NotBuilt("sizes that do not add up")
        side = VIEWS[view.role][k][1] * solver.true(view, k, p[k])[1]
        half = r * r - (side - c[k]) ** 2
        if half < 0:
            raise NotBuilt("sizes that do not add up")
        half = math.sqrt(half) * (1 if (p[1 - k] > arc["centre"][1 - k]) == (k == 1) else -1)
        at = [side, c[1] + half] if k == 0 else [c[0] + half, side]
        failed = None
    if failed:
        raise failed
    return at


def smooth(solver, view, loop, i, rounds):
    """A corner where a round runs without a bend into a slanted line or into another round: it follows from the round
    and from what lies at the other end of the line. The page only says on which side the line touches."""
    (p, after, _), (o, before, _) = loop[i], loop[i - 1]
    n = loop[(i + 1) % len(loop)][0]
    true = lambda arc: (spot(solver, view, arc["centre"]), next(x[1] for x in rounds if x[0] is arc))
    if before and after:
        if not near(abs(math.dist(before["centre"], after["centre"]) - before["radius"]), after["radius"], 0.1) and not near(math.dist(before["centre"], after["centre"]) + before["radius"], after["radius"], 0.1):
            return None
        (c, r), (d, s) = true(before), true(after)
        long = math.dist(c, d)
        if long < AGREE:
            return None
        side = 1 if sum((a - b) * (x - b) for a, b, x in zip(p, before["centre"], after["centre"])) > 0 else -1
        at = [a + side * r * (b - a) / long for a, b in zip(c, d)]
        if abs(math.dist(at, d) - s) > AGREE:
            raise NotBuilt("sizes that do not add up")
        return at
    arc, far, k = (after, o, i - 1) if after else (before, n, (i + 1) % len(loop))
    if not arc or min(abs(p[0] - far[0]), abs(p[1] - far[1])) < 0.1 or not touches(arc, p, far):
        return None
    other = loop[k - 1][1] if after else loop[k][1]
    c, r = true(arc)
    if other and touches(other, far, p):
        d, s = true(other)
        beyond = [(a - b) for a, b in zip(far, other["centre"])]
    else:
        d, s, beyond = joint(solver, view, loop, k, rounds), 0.0, (0, 0)
    look = [(p[0] - arc["centre"][0]) / arc["radius"], (arc["centre"][1] - p[1]) / arc["radius"]]  # the paper's y goes down
    s *= 1 if beyond[0] * look[0] - beyond[1] * look[1] > 0 else -1
    way = [b - a for a, b in zip(c, d)]
    long, gap = math.hypot(*way), r - s
    if long <= abs(gap):
        raise NotBuilt("sizes that do not add up")
    across = math.sqrt(long * long - gap * gap)
    ways = [[(gap * way[0] - t * way[1]) / long ** 2, (gap * way[1] + t * way[0]) / long ** 2] for t in (across, -across)]
    best = min(ways, key=lambda w: math.dist(w, look))
    return [c[0] + r * best[0], c[1] + r * best[1]]


def touches(arc, p, far):
    """Does the line from p, an end of the arc, to `far` go on without a bend?"""
    (x, y), long = arc["centre"], math.dist(p, far)
    return long > 0 and abs((p[0] - x) * (far[0] - p[0]) + (p[1] - y) * (far[1] - p[1])) / long < 0.03 * arc["radius"] + 0.05


def outline(solver, view, loop, rounds):
    if isinstance(loop, dict):
        return [("circle", spot(solver, view, loop["centre"]), next(r[1] for r in rounds if r[0] is loop))]
    out = []
    points = [joint(solver, view, loop, i, rounds) for i in range(len(loop))]
    for i, (_, arc, forward) in enumerate(loop):
        p, q = points[i], points[(i + 1) % len(points)]
        out.append(("line", p, q) if arc is None else ("arc", spot(solver, view, arc["centre"]), p, q, forward))
    return out
