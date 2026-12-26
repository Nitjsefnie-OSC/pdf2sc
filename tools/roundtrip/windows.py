"""Windows inside of a view (#8): closed loops of lines and rounds that do not touch its outline, such as a slot or the hollow
of a square tube. Here they are only found; that one goes through has to be shown by another view. Original code."""

import math

from linework import TOUCH, NotBuilt, View, end_of, outer_loop, split, whole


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
