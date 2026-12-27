"""Does the built part look like its drawing (#8)? The part is drawn once more, in the views of the sheet, and every line
of the one has to lie on a line of the other: seen on seen, hidden on hidden or seen. So a part that is another one ends
with NotBuilt and never comes out without a word. It gets only what read.mjs found and what was built from it, never
the STEP file. The page's points are used to compare, never for a size. Plane geometry of our own. Original code."""

import math

from cad import run
from linework import NotBuilt, near, views_of, whole
from places import RUNS, roles
from rebuild import without_marks
from shape import VIEWS

NEAR = 0.7  # points: two lines at one place
STEP = 1.5  # points from one place that is looked at to the next
ENDS = 1.2  # points at both ends of a line that are not looked at
UNLIKE = "the built part does not look like the drawing"


class Lines:
    """Straight and round lines of one view, in points of the page."""

    def __init__(self, lines=(), arcs=()):
        self.lines, self.arcs = [(a, b) for a, b in lines if math.dist(a, b) > 0.05], list(arcs)

    def has(self, p):
        return any(beside(p, a, b) < NEAR for a, b in self.lines) or any(abs(math.dist(p, c["centre"]) - c["radius"]) < NEAR and on_arc(p, c) for c in self.arcs)

    def places(self):
        """Places on all lines, one every STEP, but none near an end."""
        for a, b in self.lines:
            for t in steps(math.dist(a, b)):
                yield (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t)
        for c in self.arcs:
            for t in steps(c["radius"] * c["sweep"]):
                at = c["from"] + c["sweep"] * t
                yield (c["centre"][0] + c["radius"] * math.cos(at), c["centre"][1] + c["radius"] * math.sin(at))


def steps(long):
    """Shares of a line of this length: its middle, or places between its ends."""
    if long <= 2 * ENDS + STEP:
        return [0.5] if long > ENDS else []
    n = math.ceil((long - 2 * ENDS) / STEP)
    return [(ENDS + (long - 2 * ENDS) * i / n) / long for i in range(n + 1)]


def beside(p, a, b):
    """How far a point is from a straight line with two ends."""
    long = math.dist(a, b)
    t = min(1, max(0, ((p[0] - a[0]) * (b[0] - a[0]) + (p[1] - a[1]) * (b[1] - a[1])) / long ** 2))
    return math.dist(p, (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))


def on_arc(p, c):
    if whole(c):
        return True
    slack = NEAR / c["radius"]
    return (math.atan2(p[1] - c["centre"][1], p[0] - c["centre"][0]) - c["from"] + slack) % (2 * math.pi) < c["sweep"] + 2 * slack


def drawn(got, view):
    """(seen, hidden) of a view of the sheet. The hidden ones have the middle lines among them."""
    inside = lambda p: view.x0 - 1 < p[0] < view.x1 + 1 and view.y0 - 1 < p[1] < view.y1 + 1
    hidden = Lines()
    for group in got["drawn"]:
        hidden.lines += [(a, b) for a, b, dash in group["lines"] if dash and inside(a) and inside(b) and math.dist(a, b) > 0.05]
        hidden.arcs += [c for c in group["arcs"] if c["dash"] and inside(c["centre"]) and not pitch(c, view)]
    return Lines(view.lines, view.arcs), hidden


def pitch(c, view):
    """Is this the middle line that runs through the middles of three holes or more?"""
    return sum(near(math.dist(c["centre"], o["centre"]), c["radius"]) for o in view.arcs if whole(o)) >= 3


def shown(shot, place):
    """(seen, smooth, hidden) of a snapshot. Smooth: where a round runs into a side without a bend, which a sheet may leave out."""
    seen, smooth, hidden = Lines(), Lines(), Lines()
    for line in shot["lines"]:
        for piece in line["pieces"]:
            into = smooth if line["source"].get("tangent") else seen if piece["visibility"] == "visible" else hidden
            for step in piece["path"]:
                if step["type"] == "line":
                    a, b = place(step["a"]), place(step["b"])
                    into.lines += [(a, b)] if math.dist(a, b) > 0.05 else []
                else:  # the page's y goes down, so the way round changes
                    (x, y), low = place(step["center"]), min(step["start"], step["start"] + step["sweep"])
                    into.arcs.append({"centre": (x, y), "radius": step["radius"] * place.scale, "from": -low - abs(step["sweep"]), "sweep": abs(step["sweep"])})
    return seen, smooth, hidden


class Place:
    """From the millimetres of a snapshot to the points of the page: both have their middle at one place."""

    def __init__(self, shot, view, scale):
        (x0, y0), (x1, y1) = shot["boundary_mm"]["min"], shot["boundary_mm"]["max"]
        self.middle, self.at, self.scale = ((x0 + x1) / 2, (y0 + y1) / 2), ((view.x0 + view.x1) / 2, (view.y0 + view.y1) / 2), scale
        self.size = (x1 - x0, y1 - y0)

    def __call__(self, p):
        return (self.at[0] + (p[0] - self.middle[0]) * self.scale, self.at[1] - (p[1] - self.middle[1]) * self.scale)


def look_again(got, commands):
    """NotBuilt when the part that these commands build does not look like the views of the sheet."""
    views = [without_marks(v) for v in views_of(got)]
    roles(views)
    sheet = [drawn(got, v) for v in views]
    middles = [place_on(v, k, c["centre"][k]) for v, (seen, hidden) in zip(views, sheet) for c in seen.arcs + hidden.arcs for k in (0, 1)]
    asked = []
    for v in views:
        _, up, eye = VIEWS[v.role]
        unit = lambda axis, sign: [float(sign) if k == axis else 0.0 for k in range(3)]
        asked.append(("drawing.view.snapshot", {"view": {"direction": unit(eye[0], -eye[1]), "up": unit(*up)}, "scale": "1:1", "visual_style": "visible_hidden", "tangent_edges": "show"}))
    shots = run([*commands, *asked])[-len(asked):]
    sizes = [(p, m) for v, shot in zip(views, shots) for p, m in zip(v.size, Place(shot, v, 1).size)]
    scale = max(p for p, _ in sizes) / max(m for _, m in sizes)
    if any(not near(p, m * scale, 1.5) for p, m in sizes):
        raise NotBuilt(UNLIKE)
    for v, shot, (seen, hidden) in zip(views, shots, sheet):
        mine, smooth, covered = shown(shot, Place(shot, v, scale))
        if not (all(seen.has(p) for p in mine.places()) and all(mine.has(p) or smooth.has(p) for p in seen.places())
                and all(hidden.has(p) or seen.has(p) for p in covered.places())
                and all(covered.has(p) or mine.has(p) or smooth.has(p) or on_middle(p, v, middles) for p in hidden.places())):
            raise NotBuilt(UNLIKE)


def place_on(view, k, value):
    """(axis, how far from the lowest end of the part) of a place on the page along the paper's x (k = 0) or y (k = 1)."""
    axis, sign = RUNS[view.role][k]
    low = (view.x0 if sign > 0 else view.x1) if k == 0 else (view.y0 if sign > 0 else view.y1)
    return axis, (value - low) * sign


def on_middle(p, view, middles):
    """Does the point lie on the middle line of a round that one of the views shows from its open side?"""
    mine = [place_on(view, k, p[k]) for k in (0, 1)]
    return any(axis == other and near(at, place) for axis, at in mine for other, place in middles)
