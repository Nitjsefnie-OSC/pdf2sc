"""Windows inside of a view (#8): closed loops of lines and rounds that do not touch its outline, such as a slot or the hollow
of a square tube. That one goes through has to be shown by another view. Original code."""

import math

from linework import TOUCH, NotBuilt, View, end_of, near, outer_loop, split, whole
from places import RUNS
from shape import VIEWS


class Window:
    def __init__(self, lines, arcs):
        self.lines, self.arcs = lines, arcs
        view = View(lines, arcs)
        self.box = (view.x0, view.y0, view.x1, view.y1)
        view.arcs = arcs  # the same objects as in the view, which know their sizes
        self.loop = outer_loop(view)


def windows_of(view, outline):
    """The windows of a view. `outline`: its outer loop. What hangs on the outline is not looked at here."""
    corners, pieces = split(view)
    group = list(range(len(corners)))

    def root(i):
        while group[i] != i:
            i = group[i]
        return i

    for i, k, _ in pieces:
        group[root(i)] = root(k)
    near_corner = lambda p: next((i for i, c in enumerate(corners) if math.dist(c, p) < TOUCH), None)
    outer = set() if isinstance(outline, dict) else {root(near_corner(p)) for p, _, _ in outline if near_corner(p) is not None}
    found = {}
    for i, k, n in pieces:
        if root(i) not in outer:
            found.setdefault(root(i), []).append((i, k, n))
    out = []
    for name, mine in sorted(found.items()):
        ends = [e for i, k, _ in mine for e in (i, k)]
        if any(ends.count(e) != 2 for e in ends):
            raise NotBuilt("lines inside a view that form no closed window")
        lines = [(a, b) for a, b in view.lines if math.dist(a, b) >= 0.05 and root(near_corner(a)) == name]
        out.append(Window(lines, [view.arcs[n] for _, _, n in mine if n is not None]))
    circles = [(c["centre"][0] - c["radius"], c["centre"][1] - c["radius"], c["centre"][0] + c["radius"], c["centre"][1] + c["radius"]) for c in view.arcs if whole(c) and c is not outline]
    for w in out:
        for box in [o.box for o in out if o is not w] + circles:
            if w.box[0] < box[2] and box[0] < w.box[2] and w.box[1] < box[3] and box[1] < w.box[3]:
                raise NotBuilt("something inside of a window")
    return out


def sides(window):
    """The outermost points of a window: left, right, above and below."""
    spots = [tuple(p) for line in window.lines for p in line]
    for c in window.arcs:
        spots += [end_of(c, 0), end_of(c, c["sweep"])]
        for k in range(4):
            if (k * math.pi / 2 - c["from"]) % (2 * math.pi) < c["sweep"]:
                spots.append((c["centre"][0] + c["radius"] * math.cos(k * math.pi / 2), c["centre"][1] + c["radius"] * math.sin(k * math.pi / 2)))
    return [min(spots), max(spots), min(spots, key=lambda p: p[1]), max(spots, key=lambda p: p[1])]


def crossings(loop, k, value):
    """Where a line across a view, at `value` along the paper's k, meets its outer loop: the other coordinates, sorted."""
    if isinstance(loop, dict):
        off = value - loop["centre"][k]
        half = math.sqrt(max(0, loop["radius"] ** 2 - off * off))
        return [loop["centre"][1 - k] - half, loop["centre"][1 - k] + half]
    out = []
    for i, (p, arc, forward) in enumerate(loop):
        q = loop[(i + 1) % len(loop)][0]
        steps = [p, q]
        if arc:
            first = arc["from"] if forward else arc["from"] + arc["sweep"]
            steps = [(arc["centre"][0] + arc["radius"] * math.cos(first + s), arc["centre"][1] + arc["radius"] * math.sin(first + s)) for s in ((1 if forward else -1) * arc["sweep"] * n / 24 for n in range(25))]
        for a, b in zip(steps, steps[1:]):
            if (a[k] < value) != (b[k] < value):
                out.append(a[1 - k] + (b[1 - k] - a[1 - k]) * (value - a[k]) / (b[k] - a[k]))
    return sorted(out)


def goes_through(solver, views, loops, view, window, windows):
    """A window counts as open on both sides only when each of its sides that another view can show is a line from end to
    end there. Such a line can belong to something else at the same place, and then a pocket looks like a window. So one
    view more has to show that there is no floor, or one side has to be at a place where nothing else is."""
    doubt, shown = [], 0
    for w, k, at, spots in depths(solver, views, loops, view, window):
        if len(at) != 2:
            continue
        lines = w.dashed + w.lines
        for s in spots:
            if not covered(lines, 1 - k, s, *at):
                raise NotBuilt("a window that is not shown to go through")
        shown += 1
        floors = {line[0][k] for line in lines if near(line[0][k], line[1][k], 0.05) and at[0] + 0.5 < line[0][k] < at[1] - 0.5}
        if any(covered(lines, k, f, *sorted(spots)) for f in floors):
            axis = RUNS[w.role][1 - k][0]
            others = places_along(solver, views, loops, axis, [(view, x) for x in windows if x is not window])
            mine = [solver.on(w, 1 - k, s)[1] for s in spots]
            doubt.append(all(any(near(m, o) for o in others) for m in mine))
        else:
            doubt.append(False)
    if not shown:
        raise NotBuilt("a window that is not shown to go through")
    if all(doubt):
        raise NotBuilt("a window that could be a pocket: its lines are also those of something else")


def depths(solver, views, loops, view, window):
    """For each other view that shows how deep the window is: (view, the paper's way of the depth, where the part begins and ends there, the places of the window's two sides)."""
    left, right, up, down = sides(window)
    deep = VIEWS[view.role][2][0]
    for w in views:
        for k in (0, 1):
            if w is view or RUNS[w.role][k][0] != deep:
                continue
            axis, sign = RUNS[w.role][1 - k]
            j = next(j for j in (0, 1) if RUNS[view.role][j][0] == axis)
            low = (w.x0 if sign > 0 else w.x1) if k == 1 else (w.y0 if sign > 0 else w.y1)
            spots = [low + sign * solver.on(view, j, p[j])[1] for p in ((left, right), (up, down))[j]]
            middle = sum(spots) / 2
            yield w, k, crossings(loops[id(w)], 1 - k, middle), spots


def covered(lines, k, value, low, high):
    """Do lines at `value` along the paper's k run from `low` to `high` together, without a gap?"""
    pieces = sorted(sorted((a[1 - k], b[1 - k])) for a, b in lines if near(a[k], value, 0.5) and near(b[k], value, 0.5))
    for a, b in pieces:
        if a > low + 0.8:
            break
        low = max(low, b)
    return low > high - 0.8


def places_along(solver, views, loops, axis, windows):
    """The places along an axis where something else has a side: corners of outlines, rounds and other windows. Not the
    outer ends of the part."""
    out = []
    for w in views:
        for j in (0, 1):
            if RUNS[w.role][j][0] != axis:
                continue
            here = [c["centre"][j] + s * c["radius"] for c in w.arcs if whole(c) for s in (-1, 1)]
            here += [] if isinstance(loops[id(w)], dict) else [p[j] for p, _, _ in loops[id(w)]]
            here += [p[j] for v, x in windows if v is w for p in sides(x)]
            out += [solver.on(w, j, p)[1] for p in here]
    return out
