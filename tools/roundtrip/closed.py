"""Which lines close a shape by themselves (#78, #113): what is left when each line with a loose end is taken away, again and
again, and then each stretch that only joins two shapes, such as the dimension line between two arrows that are drawn as closed
triangles. The plugin has the same rules in meets.rs, bridges.rs and closed.rs, where the reasons stand. Plane geometry and the
usual walk through a graph that finds its bridges. Original code."""

import math

from linework import TOUCH, arc_box, end_of, near, off, whole

NEAR = 1.0  # points: how far beside a strip its lines may lie, as for two views that line up


def box_of(spots):
    xs, ys = zip(*spots)
    return min(xs), min(ys), max(xs), max(ys)


class Line:
    def __init__(self, a, b):
        self.ends, self.box = (a, b), box_of((a, b))

    def holds(self, p):
        return off(p, *self.ends) < TOUCH

    def along(self, p):
        a, b = self.ends
        way = (b[0] - a[0], b[1] - a[1])
        return min(1.0, max(0.0, ((p[0] - a[0]) * way[0] + (p[1] - a[1]) * way[1]) / (way[0] ** 2 + way[1] ** 2)))

    def part(self, low, high):
        a, b = self.ends
        return box_of([(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t) for t in (low, high)])


class Round:
    """An arc; a whole circle has no ends."""

    def __init__(self, c):
        self.c, self.box = c, box_of(arc_box(c))
        self.ends = () if whole(c) else (end_of(c, 0), end_of(c, c["sweep"]))

    def turn(self, p):
        return (math.atan2(p[1] - self.c["centre"][1], p[0] - self.c["centre"][0]) - self.c["from"]) % (2 * math.pi)

    def holds(self, p):
        on = near(math.dist(p, self.c["centre"]), self.c["radius"]) and self.turn(p) < self.c["sweep"]
        return on or any(math.dist(p, e) < TOUCH for e in self.ends)

    def along(self, p):
        return min(1.0, self.turn(p) / self.c["sweep"])

    def part(self, low, high):
        c = self.c
        return box_of(arc_box({**c, "from": c["from"] + c["sweep"] * low, "sweep": c["sweep"] * (high - low)}))


class Heaps(dict):
    """What hangs together: each thing leads to the one that its heap is named after."""

    def root(self, a):
        while self.setdefault(a, a) != a:
            a = self[a]
        return a

    def join(self, a, b):
        self[self.root(a)] = self.root(b)


def bridges(stretches):
    """The numbers of the stretches (from, to) without which their ends would hang together no more."""
    ways = {}
    for i, (a, b) in enumerate(stretches):
        ways.setdefault(a, []).append((b, i))
        ways.setdefault(b, []).append((a, i))
    order, low, out = {}, {}, set()
    for start in ways:
        if start in order:
            continue
        order[start] = low[start] = len(order)
        walk = [(start, None, iter(ways[start]))]
        while walk:
            node, came, more = walk[-1]
            to, by = next(more, (None, None))
            if by is None:
                walk.pop()
                if walk:
                    before = walk[-1][0]
                    low[before] = min(low[before], low[node])
                    if low[node] > order[before]:
                        out.add(came)
            elif by == came:
                continue
            elif to in order:
                low[node] = min(low[node], order[to])
            else:
                order[to] = low[to] = len(order)
                walk.append((to, by, iter(ways[to])))
    return out


def meetings(items):
    """(item, which end, the item that it lies on, at which ends of that) for each end that lies on another item."""
    out = []
    for i, item in enumerate(items):
        for n, p in enumerate(item.ends):
            for k, other in enumerate(items):
                b = other.box
                if k != i and b[0] - TOUCH < p[0] < b[2] + TOUCH and b[1] - TOUCH < p[1] < b[3] + TOUCH and other.holds(p):
                    out.append((i, n, k, [m for m, q in enumerate(other.ends) if math.dist(p, q) < TOUCH]))
    return out


def without_loose_ends(items, met):
    stays, grown = set(range(len(items))), True
    while grown:
        held = {(i, n) for i, n, k, _ in met if k in stays}
        loose = {i for i in stays if any((i, n) not in held for n in range(len(items[i].ends)))}
        stays, grown = stays - loose, bool(loose)
    return stays


def around(b, v):
    return b[0] < v[0] and b[1] < v[1] and v[2] < b[2] and v[3] < b[3]


def in_a_strip(pieces, k, low, high):
    """The boxes of the shapes that are closed by the pieces (from, to, box) between two places along the paper's k alone: the lines
    of a size that touch a view close a larger shape together with it, but they leave the strip that the view stands in."""
    mine = [p for p in pieces if low - NEAR < p[2][k] and p[2][k + 2] < high + NEAR]
    gone, heaps, spots = bridges([p[:2] for p in mine]), Heaps(), {}
    kept = [p for n, p in enumerate(mine) if n not in gone]
    for a, b, _ in kept:
        heaps.join(a, b)
    for a, _, b in kept:
        spots.setdefault(heaps.root(a), []).extend((b[:2], b[2:]))
    return [box_of(s) for s in spots.values()]


def closed_shapes(lines, arcs, views=()):
    """The boxes of the shapes. All that touches each other is one shape, and so is what goes on from end to end, and what is closed
    within the width or the height of one of these views (boxes) alone. What goes around a view is a frame: two of its marks can
    stand in line with the view."""
    once = {tuple(sorted((tuple(round(v, 1) for v in a), tuple(round(v, 1) for v in b)))): (a, b) for a, b in lines if math.dist(a, b) > 0.05}
    arcs = {tuple(round(v, 1) for v in (*c["centre"], c["radius"], c["from"] * c["radius"], c["sweep"] * c["radius"])): c for c in arcs}
    items = [Line(a, b) for a, b in once.values()] + [Round(c) for c in arcs.values()]
    met = meetings(items)
    stays = without_loose_ends(items, met)
    met = [m for m in met if m[0] in stays and m[2] in stays]
    # The places where lines meet: (item, which end), or (item, share of it) in between. A whole circle is one place.
    places, stops = Heaps(), {i: [(0.0, (i, 0)), (1.0, (i, 1))] for i in stays if items[i].ends}
    for i, n, k, at in met:
        if not items[k].ends:
            places.join((i, n), (k, 0))
        for m in at:
            places.join((i, n), (k, m))
        if items[k].ends and not at:
            along = items[k].along(items[i].ends[n])
            stops[k].append((along, (k, "at", along)))
            places.join((i, n), (k, "at", along))
    all_ = []  # (item, from, to, its places)
    for i, mine in stops.items():
        mine.sort(key=lambda s: s[0])
        all_ += [(i, low, high, (a, b)) for (low, a), (high, b) in zip(mine, mine[1:])]
    pieces = [(places.root(a), places.root(b), items[i].part(low, high)) for i, low, high, (a, b) in all_]
    pieces += [(places.root((i, 0)), places.root((i, 0)), items[i].box) for i in stays if not items[i].ends]
    gone = bridges([p[:2] for p in pieces[: len(all_)]])
    kept = [s for n, s in enumerate(all_) if n not in gone]
    boxes = [items[i].part(low, high) for i, low, high, _ in kept] + [items[i].box for i in stays if not items[i].ends]
    for *_, (a, b) in kept:
        places.join(a, b)
    whole_ = [places.root(s[3][0]) for s in kept] + [places.root((i, 0)) for i in stays if not items[i].ends]
    # From end to end: the stretches of one line, and those of two lines whose ends meet.
    ends, last = Heaps(), {}
    for n, (i, low, high, (a, b)) in enumerate(kept):
        last.update({(i, 0): n} if a == (i, 0) else {})
        last.update({(i, 1): n} if b == (i, 1) else {})
        if n and kept[n - 1][0] == i and kept[n - 1][3][1] == a:
            ends.join(n - 1, n)
    for i, n, k, at in met:
        for m in at:
            if (i, n) in last and (k, m) in last:
                ends.join(last[i, n], last[k, m])
    parts = [ends.root(n) for n in range(len(boxes))]
    out = []
    for names in (whole_, parts):
        spots = {}
        for name, b in zip(names, boxes):
            spots.setdefault(name, []).extend((b[:2], b[2:]))
        out += [box_of(s) for s in spots.values()]
    shapes = {}
    for name, b in zip(whole_, boxes):
        shapes.setdefault(name, []).extend((b[:2], b[2:]))
    frames = {name for name, spots in shapes.items() if any(around(box_of(spots), v) for v in views)}
    pieces = [p for n, p in enumerate(pieces) if n not in gone and places.root(p[0]) not in frames]
    out += [b for v in views for k in (0, 1) for b in in_a_strip(pieces, k, v[k], v[k + 2])]
    return [b for b in out if b[2] - b[0] > TOUCH and b[3] - b[1] > TOUCH]
