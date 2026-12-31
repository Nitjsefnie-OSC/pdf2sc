"""Made-up parts with ONE slanted edge (#362): a block with any of its 12 edges cut, and parts by chance of which one edge of the whole is cut.
Two views can show the same lines for a step, so none of these may come out as another part without a mark.

A slanted piece is a cell of the part whose outline across the edge is cut by one line. The sheets are made by levels.py. School geometry,
and no code of the builder. Original code, no packages.
"""

import math
from dataclasses import dataclass

from areas import around, clipped, inside, others
from heights import by_luck
from parts import Part, Rod
from styles import Luck

VIEWS = {"front-above": ("front", "above"), "front-side": ("front", "side"), "three": ("front", "above", "side")}
# (the way that the edge runs, whether it is the high one in the other two ways)
EDGES = [(along, (u, v)) for along in (0, 1, 2) for u in (0, 1) for v in (0, 1)]


@dataclass(frozen=True)
class Piece:
    """An outline without a dent, against the clock, in the two ways across `along`, and from where to where it goes."""
    along: int
    ends: tuple
    a: float
    b: float

    def _sums(self):
        area = u = v = 0
        for (p, q), (s, t) in zip(self.ends, self.ends[1:] + self.ends[:1]):
            two = p * t - q * s
            area, u, v = area + two / 2, u + (p + s) * two / 6, v + (q + t) * two / 6
        return area, u, v

    def _lift(self, p, n):
        return tuple([*p[:self.along], n, *p[self.along:]])

    def volume(self):
        return self._sums()[0] * (self.b - self.a)

    def middle(self):
        area, u, v = self._sums()
        return self._lift((u / area, v / area), (self.a + self.b) / 2)

    def box(self):
        us, vs = zip(*self.ends)
        return list(self._lift((min(us), min(vs)), self.a)), list(self._lift((max(us), max(vs)), self.b))

    def ray(self, p, way):
        i, j = others(self.along)
        k, a, b = self.along, -math.inf, math.inf
        if abs(way[k]) < 1e-12:
            if not self.a < p[k] < self.b:
                return None
        else:
            a, b = sorted(((self.a - p[k]) / way[k], (self.b - p[k]) / way[k]))
        found = clipped(list(self.ends), p[i], p[j], way[i], way[j])
        if not found or min(b, found[1]) <= max(a, found[0]):
            return None
        return max(a, found[0]), min(b, found[1])

    def holds(self, p):
        i, j = others(self.along)
        sides = zip(self.ends, self.ends[1:] + self.ends[:1])
        return self.a < p[self.along] < self.b and all((s - a) * (p[j] - b) > (t - b) * (p[i] - a) for (a, b), (s, t) in sides)

    def curves(self):
        lines = [(self._lift(p, self.a), self._lift(p, self.b)) for p in self.ends]
        for p, q in zip(self.ends, self.ends[1:] + self.ends[:1]):
            lines += [(self._lift(p, n), self._lift(q, n)) for n in (self.a, self.b)]
        return lines, [], []


def cut(block, along, line):
    """What is left of a block beside a line (u, v, w): the places with u * p + v * q <= w. None: nothing."""
    i, j = others(along)
    (a, b), (c, d) = (block.low[i], block.low[j]), (block.high[i], block.high[j])
    ends, off, out = [(a, b), (c, b), (c, d), (a, d)], lambda p: line[0] * p[0] + line[1] * p[1] - line[2], []
    for p, q in zip(ends, ends[1:] + ends[:1]):
        s, t = off(p), off(q)
        if s <= 1e-9:
            out.append(p)
        if min(s, t) < -1e-9 and max(s, t) > 1e-9:
            out.append(tuple(round(m + s / (s - t) * (n - m), 9) for m, n in zip(p, q)))
    piece = Piece(along, tuple(out), block.low[along], block.high[along]) if len(out) > 2 else None
    return piece if piece and piece.volume() > 1e-6 else None


def with_cut(part, edge, legs, title, views):
    """The part without what lies beyond a line across one edge of its box. `legs`: how far the cut goes in the two ways."""
    along, high = edge
    i, j = others(along)
    size = part.box()[1]
    # 1 = p / legs[0] + q / legs[1], counted from the edge into the part.
    signs = [1 if up else -1 for up in high]
    line = [s / leg for s, leg in zip(signs, legs)]
    line.append(sum(n * size[k] for n, k, up in zip(line, (i, j), high) if up) - 1)
    adds = [piece for block in part.adds if (piece := cut(block, along, line))]
    return Part(title, part.unit, part.material, views, tuple(adds), part.cuts)


def one_block(edge, way, holes):
    """A block of 80 x 50 x 30 with one edge cut. `holes`: one through it from the front and, when there is a view from above, one from there that ends inside."""
    from areas import Block
    i, j = others(edge[0])
    legs = [(14, 13, 9)[k] for k in (i, j)]
    rods = (Rod(1, (60, 15), 10, 0, 50),) + ((Rod(2, (40, 25), 8, 20, 30),) if "above" in VIEWS[way] else ())
    block = Part("", "mm", "STEEL", VIEWS[way], (Block((0, 0, 0), (80, 50, 30)),), rods if holes else ())
    return with_cut(block, edge, legs, "ONE EDGE", VIEWS[way])


def is_whole(part):
    """One body, which nowhere hangs on an edge or a corner only."""
    near, found = max(part.box()[1]) * 1e-5, set()
    for body in part.adds:
        for a, b in body.curves()[0]:
            way = tuple((q - p) / math.dist(a, b) for p, q in zip(a, b))
            for share in (0.07, 0.31, 0.5, 0.69, 0.93):
                there = [inside(part, q) for q in around(tuple(p + share * (q - p) for p, q in zip(a, b)), way, near, 80)]
                if sum(x != y for x, y in zip(there, there[1:] + there[:1])) > 2:
                    return False
    now = [part.adds[0]]
    while now:
        body = now.pop()
        if body not in found:
            found.add(body)
            now += [other for other in part.adds if other not in found and touches(body, other)]
    return len(found) == len(part.adds)


def touches(one, other):
    """Do two pieces share a face, not only an edge?"""
    k = one.along
    if one.b == other.a or one.a == other.b:
        return one.ends == other.ends  # the cells of one place, one behind the other
    if (one.a, one.b) != (other.a, other.b):
        return False
    for m in (0, 1):
        for p, q in ((one, other), (other, one)):
            at = max(e[m] for e in p.ends)
            if at == min(e[m] for e in q.ends):
                runs = [[e[1 - m] for e in piece.ends if e[m] == at] for piece in (p, q)]
                if min(map(max, runs)) - max(map(min, runs)) > 1e-6:
                    return True
    return False


def by_luck_slanted(seed, voxels=False, way="front-above"):
    """A part by chance of heights.py, of which one edge of its box is cut. The cut can go over steps and pockets, and as far as the other side."""
    for more in range(200):
        luck = Luck(f"slants/{seed}/{voxels}/{way}/{more}")
        part = by_luck(f"slants/{seed}/{more}", voxels)
        edge = luck.pick(EDGES)
        size = part.box()[1]
        legs = []
        for k in others(edge[0]):
            there = sorted({n for block in part.adds for n in (block.low[k], block.high[k])} - {0})
            legs.append(luck.pick([luck.pick(there), max(2, 2 * int(luck.between(0.1, 0.5) * size[k]))]))
        if not 0.2 < legs[0] / legs[1] < 5:
            continue  # so flat that the rays of areas.py could miss an edge of it
        made = with_cut(part, edge, legs, "BY LUCK", VIEWS[way])
        volume = sum(a.volume() for a in part.adds)
        if made.adds and made.box() == part.box() and volume - sum(a.volume() for a in made.adds) > 0.004 * volume and is_whole(made):
            return made
    raise ValueError(f"no part with a slanted edge for {seed}")
