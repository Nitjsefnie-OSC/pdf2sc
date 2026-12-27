"""The views of a drawing from its lines alone (#8): which lines are outlines, which belong together, the outer loop of
a view and the round loops inside. Takes what read.mjs gives, in points of the page, y down. Plane geometry of our
own; the way round an outline is the usual walk along the outer face of a plane graph. Original code."""

import math

TOUCH = 0.6  # points
SMALL = 20  # points: marks of a section line and the like are smaller, and so can a view be
WIDE = 0.9  # a share of the page: as wide as the frame of the sheet


class NotBuilt(Exception):
    """The builder does not know this kind, or a size is missing. The text is the reason that is counted."""


class View:
    def __init__(self, lines, arcs):
        self.lines, self.arcs = lines, joined(arcs)
        spots = [p for a, b in lines for p in (a, b)] + [p for c in arcs for p in arc_box(c)]
        self.x0, self.x1 = min(p[0] for p in spots), max(p[0] for p in spots)
        self.y0, self.y1 = min(p[1] for p in spots), max(p[1] for p in spots)
        self.dashed, self.middles, self.role = [], [], None  # hidden lines, middle lines

    @property
    def size(self):
        return self.x1 - self.x0, self.y1 - self.y0


def joined(arcs):
    """Arcs of one circle that follow each other are one arc: many programs cut a circle at its seam."""
    out = [dict(c) for c in arcs]
    grown = True
    while grown:
        grown = False
        for c in out:
            for d in out:
                if c is d or whole(c) or whole(d) or math.dist(c["centre"], d["centre"]) > 0.3 or not near(c["radius"], d["radius"], 0.1):
                    continue
                if math.dist(end_of(c, c["sweep"]), end_of(d, 0)) < 0.3 and c["sweep"] + d["sweep"] < 2 * math.pi + 0.02:
                    c["sweep"] += d["sweep"]
                    out = [x for x in out if x is not d]
                    grown = True
                    break
            if grown:
                break
    return out


def arc_box(c):
    (x, y), r = c["centre"], c["radius"]
    out = [end_of(c, 0), end_of(c, c["sweep"])]
    k = math.ceil(c["from"] / (math.pi / 2))
    while k * math.pi / 2 < c["from"] + c["sweep"]:
        out.append((x + r * math.cos(k * math.pi / 2), y + r * math.sin(k * math.pi / 2)))
        k += 1
    return out


def end_of(c, along):
    a = c["from"] + along
    return (c["centre"][0] + c["radius"] * math.cos(a), c["centre"][1] + c["radius"] * math.sin(a))


def whole(c):
    return c["sweep"] > 2 * math.pi - 0.02


def near(a, b, by=TOUCH):
    return abs(a - b) < by


def outlines(got):
    """The width whose lines the read sizes point at: that of the outlines. Thin lines (hidden, middle and extension
    lines) lie at the same places, so the widest one with a fair share of the sizes is taken."""
    found = []
    lengths = [s["points"] for s in got["read"]["sizes"] if s["kind"] == "length" and len(s["points"]) == 2]
    circles = [s["points"] for s in got["read"]["sizes"] if s["kind"] in ("diameter", "radius") and len(s["points"]) == 3]
    for group in got["drawn"]:
        lines = [(a, b) for a, b, dash in group["lines"] if not dash]
        arcs = [c for c in group["arcs"] if not c["dash"]]
        upright, level = [a[0] for a, b in lines if near(a[0], b[0], 0.05)], [a[1] for a, b in lines if near(a[1], b[1], 0.05)]
        hits = 0
        for p, q in lengths:
            places, k = (upright, 0) if near(p[1], q[1], 0.05) else (level, 1)
            hits += sum(any(near(at, e[k], 0.3) for at in places) for e in (p, q))
        hits += sum(any(near(math.dist(p, c["centre"]), c["radius"], 0.3) for c in arcs) for p, _, _ in circles)
        found.append((hits, group["width"], lines, arcs))
    most = max((f[0] for f in found), default=0)
    if not most:
        raise NotBuilt("no outlines that the sizes belong to")
    return max((f for f in found if f[0] >= 0.3 * most), key=lambda f: f[1])[1:]


def boxes_touch(a, b, by=1.0):
    return a[0] - by < b[2] and b[0] - by < a[2] and a[1] - by < b[3] and b[1] - by < a[3]


def line_up(a, b):
    """Do two boxes begin and end at the same places along the paper's x or y, one beside the other?"""
    return any(near(a[k], b[k], 1) and near(a[k + 2], b[k + 2], 1) and (a[3 - k] < b[1 - k] or b[3 - k] < a[1 - k]) for k in (0, 1))


def encloses_nothing(lines, arcs):
    """Do all lines go in one direction, as a centering mark does?"""
    ways = [((b[0] - a[0]) / math.dist(a, b), (b[1] - a[1]) / math.dist(a, b)) for a, b in lines if math.dist(a, b) > 0.05]
    return not arcs and all(abs(ways[0][0] * w[1] - ways[0][1] * w[0]) < 0.01 for w in ways)


def closed(lines, arcs):
    """Does each end meet something else, as in the outline of a view? An arrow or a letter has loose ends."""
    items = [([a, b], [a, b]) for a, b in lines]
    items += [([end_of(c, c["sweep"] * n / 16) for n in range(17)], [end_of(c, 0), end_of(c, c["sweep"])]) for c in arcs if not whole(c)]
    met = lambda i, p: any(off(p, a, b) < TOUCH for k, (path, _) in enumerate(items) if k != i for a, b in zip(path, path[1:]))
    return all(met(i, p) for i, (_, ends) in enumerate(items) for p in ends)


def off(p, a, b):
    """How far a point is from a straight line with two ends."""
    way = (b[0] - a[0], b[1] - a[1])
    t = min(1, max(0, ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / max(way[0] ** 2 + way[1] ** 2, 1e-12)))
    return math.dist(p, (a[0] + way[0] * t, a[1] + way[1] * t))


def views_among(groups, wide):
    """The groups of lines that are views (#78). What lines up with a view is one, however small it is; a closed shape that
    nobody can place is a question. Lines that enclose nothing and small marks with loose ends belong to the sheet."""
    shapes = [(box, mine) for box, mine in groups if not encloses_nothing(*mine)]
    if any(box[2] - box[0] >= WIDE * wide for box, _ in shapes):
        raise NotBuilt("a shape as wide as the page")
    is_large = lambda box: max(box[2] - box[0], box[3] - box[1]) > SMALL
    large = [g for g in shapes if is_large(g[0])]
    out = list(large)
    for box, mine in shapes:
        if is_large(box):
            continue
        # Where all is small there is no large view to line up with, and each closed shape is a view.
        if any(line_up(b, box) for b, _ in large) or not large and closed(*mine):
            out.append((box, mine))
        elif closed(*mine):
            raise NotBuilt("a small shape that lines up with no view")
    return out


def views_of(got):
    """The views as the outlines form them, each with the dashed lines inside of it."""
    width, lines, arcs = outlines(got)
    groups = []
    for kind, items in (("line", lines), ("arc", arcs)):
        for item in items:
            spots = item if kind == "line" else arc_box(item)
            box = [min(p[0] for p in spots), min(p[1] for p in spots), max(p[0] for p in spots), max(p[1] for p in spots)]
            mine = ([item], []) if kind == "line" else ([], [item])
            grown = True
            while grown:
                grown = False
                for g in groups:
                    if boxes_touch(g[0], box):
                        box = [min(box[0], g[0][0]), min(box[1], g[0][1]), max(box[2], g[0][2]), max(box[3], g[0][3])]
                        mine = (mine[0] + g[1][0], mine[1] + g[1][1])
                        groups.remove(g)
                        grown = True
                        break
            groups.append((box, mine))
    views = [View(*mine) for _, mine in views_among(groups, got["page"]["width"])]
    for v in views:
        for group in got["drawn"]:
            if group["width"] < width:
                into = v.middles if group.get("chain") else v.dashed
                into += [(a, b) for a, b, dash in group["lines"] if dash and all(v.x0 - 1 < p[0] < v.x1 + 1 and v.y0 - 1 < p[1] < v.y1 + 1 for p in (a, b))]
    if not views:
        raise NotBuilt("no views found")
    return views


def split(view):
    """The outlines as pieces between the points where they meet: (from, to, arc or None, way round)."""
    ends = [p for a, b in view.lines for p in (a, b)] + [p for c in view.arcs if not whole(c) for p in (end_of(c, 0), end_of(c, c["sweep"]))]
    corners = []

    def corner(p):
        for i, q in enumerate(corners):
            if math.dist(p, q) < TOUCH:
                return i
        corners.append(tuple(p))
        return len(corners) - 1

    pieces = set()
    for a, b in view.lines:
        long = math.dist(a, b)
        if long < 0.05:
            continue
        on = [(0.0, a), (long, b)]
        for p in ends:
            t = ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / long
            if TOUCH < t < long - TOUCH and abs((p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])) / long < 0.3:
                on.append((t, p))
        on = [corner(p) for _, p in sorted(on, key=lambda x: x[0])]
        for i, k in zip(on, on[1:]):
            if i != k:
                pieces.add((min(i, k), max(i, k), None))
    for n, c in enumerate(view.arcs):
        if not whole(c):
            i, k = corner(end_of(c, 0)), corner(end_of(c, c["sweep"]))
            if i != k:
                pieces.add((i, k, n))
    return corners, pieces


def outer_loop(view):
    """The outer loop: [(corner, arc that leads on from it or None, is it walked from its start?)]. A single whole
    circle around all is returned as that arc."""
    for c in view.arcs:
        if whole(c) and all(near(a, b, 1.0) for a, b in zip((c["centre"][0] - c["radius"], c["centre"][0] + c["radius"], c["centre"][1] - c["radius"], c["centre"][1] + c["radius"]), (view.x0, view.x1, view.y0, view.y1))):
            return c
    corners, pieces = split(view)
    ways = {}
    for i, k, n in pieces:
        for a, b, forward in ((i, k, True), (k, i, False)):
            if n is None:
                angle = math.atan2(corners[b][1] - corners[a][1], corners[b][0] - corners[a][0])
            else:
                c = view.arcs[n]
                at = c["from"] if forward else c["from"] + c["sweep"]
                angle = at + (math.pi / 2 if forward else -math.pi / 2)
            ways.setdefault(a, []).append((angle, b, n, forward))
    if not ways:
        raise NotBuilt("a view without a closed outline")
    start = min(ways, key=lambda i: (round(corners[i][0], 1), corners[i][1]))
    loop, here, came = [], start, -math.pi / 2  # as if it came from below, going up along the left side
    for _ in range(4 * len(pieces) + 4):
        back = came + math.pi
        # The next way clockwise from where it came from is the outermost one; the way back itself comes last.
        turn = lambda w: (w[0] - back - 0.02) % (2 * math.pi)
        angle, to, n, forward = min(ways[here], key=turn)
        loop.append((here, n, forward))
        came = angle if n is None else angle + view.arcs[n]["sweep"] * (1 if forward else -1)
        here = to
        if here == start:
            found = straight([(corners[i], None if n is None else view.arcs[n], f) for i, n, f in loop])
            if not as_large(found, view):
                raise NotBuilt("an outline that is not the outermost one")
            return found
    raise NotBuilt("a view without a closed outline")


def as_large(loop, view):
    """Does the loop reach as far as the view on all four sides?"""
    boxes = [(*p, *p) for p, _, _ in loop] + [(min(x), min(y), max(x), max(y)) for x, y in (zip(*arc_box(arc)) for _, arc, _ in loop if arc)]
    ends = [side(b[k] for b in boxes) for k, side in enumerate((min, min, max, max))]
    return all(near(a, b, 1.0) for a, b in zip(ends, (view.x0, view.y0, view.x1, view.y1)))


def straight(loop):
    """Leaves out the corners in the middle of a straight side, where only a line from inside ends."""
    out = []
    for i, (p, arc, forward) in enumerate(loop):
        (a, before, _), (b, _, _) = loop[i - 1], loop[(i + 1) % len(loop)]
        long = math.dist(a, b)
        if arc is None and before is None and long and abs((p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])) / long < 0.1 and math.dist(a, p) < long:
            continue
        out.append((p, arc, forward))
    return out
