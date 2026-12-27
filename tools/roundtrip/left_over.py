"""What stands beside the views, and a side of the part that no view shows (#78): nothing that may change the part is left out
without a word. The plugin has the same rules in heaps.rs, beyond.rs and ends.rs, where the reasons stand. Plane geometry of
our own. Original code."""

import math

from linework import TOUCH, NotBuilt, arc_box, end_of, line_up, near, outlines, whole
from places import RUNS, place_on
from shape import VIEWS
from windows import covered, crossings

SAME, BESIDE, PIECE, INSIDE = 0.5, 0.25, 1.0, 2.0  # points


def box_of(spots):
    xs, ys = zip(*spots)
    return min(xs), min(ys), max(xs), max(ys)


def closed_shapes(lines, arcs):
    """The boxes of the shapes that close by themselves, from end to end, and of whole circles."""
    items = [((a, b), [a, b]) for a, b in lines if math.dist(a, b) > 0.05]
    items += [((end_of(c, 0), end_of(c, c["sweep"])), arc_box(c)) for c in arcs if not whole(c)]
    ends = sorted((tuple(p), i) for i, (both, _) in enumerate(items) for p in both)
    group, met = list(range(len(items))), set()

    def root(i):
        while group[i] != i:
            i = group[i]
        return i

    for n, (p, i) in enumerate(ends):
        for m in range(n + 1, len(ends)):
            q, k = ends[m]
            if q[0] - p[0] > TOUCH:
                break
            if i != k and math.dist(p, q) < TOUCH:
                met |= {n, m}
                group[root(i)] = root(k)
    loose = {root(i) for n, (_, i) in enumerate(ends) if n not in met}
    spots = {}
    for i, (_, all_) in enumerate(items):
        spots.setdefault(root(i), []).extend(all_)
    boxes = [box_of(s) for i, s in spots.items() if i not in loose] + [box_of(arc_box(c)) for c in arcs if whole(c)]
    return [b for b in boxes if b[2] - b[0] > TOUCH and b[3] - b[1] > TOUCH]


def no_other_view(got, views):
    """A view that is drawn in another kind of line than the others is none for the builder: that is a question."""
    width = outlines(got)[0]
    holds = lambda v, b: v.x0 - 1 < b[0] and b[2] < v.x1 + 1 and v.y0 - 1 < b[1] and b[3] < v.y1 + 1
    for group in got["drawn"]:
        for dash in (False, True):
            if group["width"] == width and not dash:
                continue
            shapes = closed_shapes([(a, b) for a, b, d in group["lines"] if d == dash], [c for c in group["arcs"] if c["dash"] == dash])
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
