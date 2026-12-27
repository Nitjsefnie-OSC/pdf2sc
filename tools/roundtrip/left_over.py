"""What stands beside the views, and a side of the part that no view shows (#78): nothing that may change the part is left out
without a word. The plugin has the same rules in heaps.rs, closed.rs, beyond.rs and ends.rs, where the reasons stand. Plane
geometry of our own. Original code."""

import math

from linework import TOUCH, NotBuilt, arc_box, end_of, line_up, near, off, outlines, whole
from places import RUNS, place_on
from shape import VIEWS
from windows import covered, crossings

SAME, BESIDE, PIECE, INSIDE = 0.5, 0.25, 1.0, 2.0  # points


def box_of(spots):
    xs, ys = zip(*spots)
    return min(xs), min(ys), max(xs), max(ys)


def on_arc(p, c):
    """Does a point lie on an arc, or at one of its ends?"""
    turn = (math.atan2(p[1] - c["centre"][1], p[0] - c["centre"][0]) - c["from"]) % (2 * math.pi)
    ends = [end_of(c, 0), end_of(c, c["sweep"])]
    return near(math.dist(p, c["centre"]), c["radius"]) and turn < c["sweep"] or not whole(c) and any(math.dist(p, e) < TOUCH for e in ends)


def closed_shapes(lines, arcs):
    """The boxes of the shapes that close by themselves: what is left when each line with a loose end is taken away, again and
    again. All that touches each other is one shape, and so is what goes on from end to end. The same as closed.rs."""
    once = {tuple(sorted((tuple(round(v, 1) for v in a), tuple(round(v, 1) for v in b)))): (a, b) for a, b in lines if math.dist(a, b) > 0.05}
    items = [((a, b), box_of((a, b)), lambda p, a=a, b=b: off(p, a, b) < TOUCH) for a, b in once.values()]
    arcs = {tuple(round(v, 1) for v in (*c["centre"], c["radius"], c["from"] * c["radius"], c["sweep"] * c["radius"])): c for c in arcs}.values()
    items += [(() if whole(c) else (end_of(c, 0), end_of(c, c["sweep"])), box_of(arc_box(c)), lambda p, c=c: on_arc(p, c)) for c in arcs]
    met = []  # (item, which end, the item that it lies on, at an end of that too)
    for i, (ends, *_) in enumerate(items):
        for n, p in enumerate(ends):
            for k, (others, b, holds, *_) in enumerate(items):
                if k != i and b[0] - TOUCH < p[0] < b[2] + TOUCH and b[1] - TOUCH < p[1] < b[3] + TOUCH and holds(p):
                    met.append((i, n, k, any(math.dist(p, q) < TOUCH for q in others)))
    stays, grown = set(range(len(items))), True
    while grown:
        held = {(i, n) for i, n, k, _ in met if k in stays}
        loose = {i for i in stays if any((i, n) not in held for n in range(len(items[i][0])))}
        stays, grown = stays - loose, bool(loose)
    out = []
    for all_ in (True, False):
        group = list(range(len(items)))

        def root(i):
            while group[i] != i:
                i = group[i]
            return i

        for i, _, k, both in met:
            if i in stays and k in stays and (all_ or both):
                group[root(i)] = root(k)
        spots = {}
        for i in stays:
            spots.setdefault(root(i), []).extend((items[i][1][:2], items[i][1][2:]))
        out += [box_of(s) for s in spots.values()]
    return [b for b in out if b[2] - b[0] > TOUCH and b[3] - b[1] > TOUCH]


def no_other_view(got, views):
    """A view that is drawn in other kinds of line than the others is none for the builder: that is a question."""
    width = outlines(got)[0]
    holds = lambda v, b: v.x0 - 1 < b[0] and b[2] < v.x1 + 1 and v.y0 - 1 < b[1] and b[3] < v.y1 + 1
    for chain, dash in ((False, False), (False, True), (True, True)):
        groups = [g for g in got["drawn"] if bool(g.get("chain")) == chain and (dash or g["width"] != width)]
        shapes = closed_shapes([(a, b) for g in groups for a, b, d in g["lines"] if d == dash], [c for g in groups for c in g["arcs"] if c["dash"] == dash])
        if any(line_up((v.x0, v.y0, v.x1, v.y1), b) for b in shapes if not any(holds(v, b) for v in views) for v in views):
            raise NotBuilt("a view in another kind of line")


def inside(a, b, v):
    """How much of a line lies inside of a view."""
    low, high = 0.0, 1.0
    for k, first, last in ((0, v.x0, v.x1), (1, v.y0, v.y1)):
        way = b[k] - a[k]
        if abs(way) < 1e-9:
            if not first < a[k] < last:
                return 0.0
            continue
        s, t = sorted(((first - a[k]) / way, (last - a[k]) / way))
        low, high = max(low, s), min(high, t)
    return max(0.0, high - low) * math.dist(a, b)


def has_round(a, b, v, views):
    """Does a middle line belong to a round that a view shows, or to the middle of its own view?"""
    long = math.dist(a, b)
    off = lambda c: abs((c[0] - a[0]) * (b[1] - a[1]) - (c[1] - a[1]) * (b[0] - a[0])) / long
    if any(off(c["centre"]) < TOUCH for c in v.arcs):
        return True
    k = 0 if near(a[0], b[0], 0.05) else 1 if near(a[1], b[1], 0.05) else None
    if k is None:
        return False
    if near(a[k], ((v.x0 + v.x1) / 2, (v.y0 + v.y1) / 2)[k], 1):
        return True
    axis, at = place_on(v, k, a[k])
    there = [place_on(w, j, c["centre"][j]) for w in views for c in w.arcs for j in (0, 1)]
    return any(b == axis and near(m, at) for b, m in there)


def no_line_beyond(got, views, cut):
    """The look afterwards compares the dashed and middle lines inside of a view. One that goes on beyond it has to have a
    reason. `cut`: a view is a section, and the line where it is cut runs across another one."""
    edges = max((g["width"] for g in got["drawn"] if any(not d for _, _, d in g["lines"])), default=0)
    for v in views:
        holds = lambda p: v.x0 - 1 < p[0] < v.x1 + 1 and v.y0 - 1 < p[1] < v.y1 + 1
        for group in got["drawn"]:
            for a, b, dash in group["lines"]:
                if not dash or holds(a) and holds(b) or inside(a, b, v) < INSIDE:
                    continue
                if not group.get("chain") and group["width"] < edges:
                    raise NotBuilt("a dashed line that goes on beyond its view")
                if group.get("chain") and not (cut and not holds(a) and not holds(b)) and not has_round(a, b, v, views):
                    raise NotBuilt("a middle line where no round is")


# --- a side that no view shows


class Seen:
    """One view, with the paper's way that the open direction runs along."""

    def __init__(self, view, loop, k, sign):
        self.view, self.loop, self.k, self.sign = view, loop, k, sign
        low, high = ((view.x0, view.x1), (view.y0, view.y1))[k]
        self.zero = low if sign > 0 else high
        self.lines = view.lines + view.dashed

    def along(self, p):
        return (p[self.k] - self.zero) * self.sign

    def at(self, along):
        return self.zero + self.sign * along

    def spans(self, along):
        return crossings(self.loop, self.k, self.at(along))

    def straight(self, low, high):
        """The two straight sides of the view between two places, or None when it has more than these."""
        found = self.spans((low + high) / 2)
        return found if len(found) == 2 and same(found, self.spans(low + BESIDE)) and same(found, self.spans(high - BESIDE)) else None

    def parted(self, along):
        """Do lines part what lies on one side of this place from all that it touches on the other side?"""
        before, after = self.spans(along - BESIDE), self.spans(along + BESIDE)
        shared = [(max(a, c), min(b, d)) for a, b in zip(before[::2], before[1::2]) for c, d in zip(after[::2], after[1::2])]
        return all(low > high or covered(self.lines, self.k, self.at(along), low, high) for low, high in shared)

    def walls(self, sides):
        """The places where a hole or a window between the two sides has a wall."""
        k, between = self.k, lambda p: sides[0] + PIECE < p[1 - self.k] < sides[1] - PIECE
        out = [a for a, b in self.view.lines if near(a[k], b[k], 0.05) and between(a) and between(b)]
        out += [p for c in self.view.arcs for p in arc_box(c) if near(abs(p[k] - c["centre"][k]), c["radius"], 0.05) and between(p)]
        return [self.along(p) for p in out]

    def reached(self, along, sides):
        """Does a line at this place end at each of the two sides?"""
        k, at = self.k, self.at(along)
        ends = [p[1 - k] for a, b in self.lines if near(a[k], at, SAME) and near(b[k], at, SAME) for p in (a, b)]
        return [any(near(e, side, SAME) for e in ends) for side in sides]


def same(a, b):
    return len(a) == len(b) and all(near(x, y, SAME) for x, y in zip(a, b))


def walled(seen, low, high, sides):
    """Do walls in one of the views show that the part goes from side to side between these two places?"""
    for i, one in enumerate(seen):
        shown = [False, False]
        for other, across in zip(seen, sides):
            if VIEWS[other.view.role][2][0] != VIEWS[one.view.role][2][0]:
                for wall in other.walls(across):
                    if low - SAME < wall < high + SAME:
                        shown = [a or b for a, b in zip(shown, one.reached(wall, sides[i]))]
        if all(shown):
            return True
    return False


def no_open_side(views, loops):
    """The question, when the views leave open what the part looks like from a side that none of them shows."""
    ways = {VIEWS[v.role][2][0] for v in views}
    hidden = [axis for axis in range(3) if axis not in ways]
    if not hidden:
        return
    seen = [Seen(v, loops[id(v)], k, sign) for v in views for k, (axis, sign) in enumerate(RUNS[v.role]) if axis == hidden[0]]
    places = []
    for p in sorted(s.along(p) for s in seen for p in [e for line in s.lines for e in line] + [e for c in s.view.arcs for e in arc_box(c)]):
        if not places or p - places[-1] >= 2 * BESIDE:
            places.append(p)
    start = 0
    for end in range(1, len(places)):
        if end < len(places) - 1 and not all(s.parted(places[end]) for s in seen):
            continue  # one face goes on until each view shows a line across the whole part
        sides = [[s.straight(a, b) for s in seen] for a, b in zip(places[start:end], places[start + 1:end + 1])]
        plain = all(all(row) for row in sides) and all(same(a, b) for row in sides for a, b in zip(row, sides[0]))
        if plain and not walled(seen, places[start], places[end], sides[0]):
            raise NotBuilt("a side that no view shows")
        start = end
