"""Bodies whose places have different heights, and how a part made of them looks from a side (#362): blocks with round or cut corners, and the
rounds of parts.py. An edge is where the part does not go on straight around a point, and a round wall makes a line where it turns away
from the eye; rays say what hides it. School geometry, and no code of the builder. Original code, no packages.
"""

import functools
import math
from dataclasses import dataclass, field

from parts import Part, Rod
from solid import VIEWS, dot, go, meets, pieces, span

QUARTER = math.pi / 4
HALF = math.sqrt(0.5)


def others(axis):
    return [k for k in (0, 1, 2) if k != axis]


@dataclass(frozen=True)
class Block:
    """From corner to corner. Its edges along `along` are round (`r`) or cut at 45 degrees (`cut`); `at`: which of them, as (0 or 1, 0 or 1) in
    the other two ways, by default all."""
    low: tuple
    high: tuple
    r: float = 0.0
    cut: float = 0.0
    along: int = 2
    at: tuple = field(default=((0, 0), (1, 0), (1, 1), (0, 1)))

    def corners(self):
        """((x, y), the ways into the block there, is it one that is not square) in the order of a walk around it."""
        i, j = others(self.along)
        for u, v in ((0, 0), (1, 0), (1, 1), (0, 1)):
            yield ((self.high if u else self.low)[i], (self.high if v else self.low)[j]), (1 - 2 * u, 1 - 2 * v), (u, v) in self.at and bool(self.r or self.cut)

    def outline(self):
        """The corners of the block without its rounds: at a round one there are the two places where it begins and ends."""
        out, by = [], self.r or self.cut
        for n, ((x, y), (u, v), off) in enumerate(self.corners()):
            two = [(x, y + by * v), (x + by * u, y)] if off else [(x, y)]
            out += two if n % 2 == 0 else two[::-1]
        return out

    def rounds(self):
        """(middle, from, to) of each round corner, in degrees."""
        for ((x, y), (u, v), off), start in zip(self.corners(), (180, 270, 0, 90)):
            if off and self.r:
                yield (x + self.r * u, y + self.r * v), start, start + 90

    def lost(self):
        """How much one corner takes away, and how far from the corner the middle of that is, both ways."""
        if self.r:
            return self.r**2 * (1 - QUARTER), self.r * (10 - 3 * math.pi) / (12 - 3 * math.pi)
        return self.cut**2 / 2, self.cut / 3

    def _sums(self):
        i, j = others(self.along)
        area = (self.high[i] - self.low[i]) * (self.high[j] - self.low[j])
        u, v = area * (self.high[i] + self.low[i]) / 2, area * (self.high[j] + self.low[j]) / 2
        gone, far = self.lost()
        for (x, y), (a, b), off in self.corners():
            if off:
                area, u, v = area - gone, u - gone * (x + a * far), v - gone * (y + b * far)
        return area, u, v

    def volume(self):
        return self._sums()[0] * (self.high[self.along] - self.low[self.along])

    def middle(self):
        area, u, v = self._sums()
        out = [u / area, v / area]
        out.insert(self.along, (self.high[self.along] + self.low[self.along]) / 2)
        return tuple(out)

    def box(self):
        return list(self.low), list(self.high)

    def ray(self, p, way):
        """From where to where a ray is inside: it is convex, so that is one piece."""
        i, j = others(self.along)
        a, b = -math.inf, math.inf
        for k in (self.along, i, j):
            if abs(way[k]) < 1e-12:
                if not self.low[k] < p[k] < self.high[k]:
                    return None
                continue
            s, t = sorted(((self.low[k] - p[k]) / way[k], (self.high[k] - p[k]) / way[k]))
            a, b = max(a, s), min(b, t)
        if b <= a:
            return None
        ends = self.outline()
        inside, flat = [], (p[i], p[j], way[i], way[j])
        found = clipped(ends, *flat)
        inside += [found] if found else []
        for (x, y), _, _ in self.rounds():
            found = in_ring(x, y, self.r, *flat)
            inside += [found] if found else []
        if not inside:
            return None
        a, b = max(a, min(s for s, _ in inside)), min(b, max(t for _, t in inside))
        return (a, b) if b > a else None

    def curves(self):
        """Its edges: (from, to), and (middle, axis, radius, from, to) in degrees; and its round walls the same way, from one end to the other."""
        lift = lambda p, n: tuple([*p[:self.along], n, *p[self.along:]])
        a, b, ends = self.low[self.along], self.high[self.along], self.outline()
        lines = [(lift(p, a), lift(p, b)) for p in ends]
        for p, q in zip(ends, ends[1:] + ends[:1]):
            chord = self.r and any(math.isclose(math.dist(p, q), self.r / HALF) and math.isclose(math.dist(p, m), self.r) and math.isclose(math.dist(q, m), self.r) for m, _, _ in self.rounds())
            if math.dist(p, q) > 1e-9 and not chord:
                lines += [(lift(p, n), lift(q, n)) for n in (a, b)]
        arcs = [(lift(m, n), self.along, self.r, s, t) for m, s, t in self.rounds() for n in (a, b)]
        return lines, arcs, [(m, self.along, self.r, s, t, a, b) for m, s, t in self.rounds()]


def clipped(ends, x, y, u, v):
    """The piece of a level ray inside of a convex outline that runs against the clock."""
    a, b = -math.inf, math.inf
    for (p, q), (s, t) in zip(ends, ends[1:] + ends[:1]):
        inward = q - t, s - p
        off, along = (x - p) * inward[0] + (y - q) * inward[1], u * inward[0] + v * inward[1]
        if abs(along) < 1e-12:
            if off < 0:
                return None
        elif along > 0:
            a = max(a, -off / along)
        else:
            b = min(b, -off / along)
    return (a, b) if b > a else None


def in_ring(cx, cy, r, x, y, u, v):
    a, b, c = u * u + v * v, (x - cx) * u + (y - cy) * v, (x - cx)**2 + (y - cy)**2 - r * r
    if a < 1e-12:
        return (-math.inf, math.inf) if c < 0 else None
    root = b * b - a * c
    return ((-b - math.sqrt(root)) / a, (-b + math.sqrt(root)) / a) if root > 0 else None


def curves(body):
    if hasattr(body, "curves"):
        return body.curves()
    rings = [(body.point(n), body.axis, body.d / 2, 0, 360) for n in (body.a, body.b)]
    return [], rings, [(body.at, body.axis, body.d / 2, 0, 360, body.a, body.b)]


def has(body, p):
    """Is this place in the body?"""
    if hasattr(body, "holds"):  # a slanted piece of slants.py
        return body.holds(p)
    i, j = others(body.axis if isinstance(body, Rod) else body.along)
    if isinstance(body, Rod):
        return body.a < p[body.axis] < body.b and (p[i] - body.at[0])**2 + (p[j] - body.at[1])**2 < body.d**2 / 4
    if not all(a < n < b for a, n, b in zip(body.low, p, body.high)):
        return False
    for (x, y), (u, v), off in body.corners():
        s, t = (p[i] - x) * u, (p[j] - y) * v  # into the block from this corner
        if off and body.cut and s + t <= body.cut or off and body.r and max(s, t) < body.r and (body.r - s)**2 + (body.r - t)**2 >= body.r**2:
            return False
    return True


def inside(part, p):
    """Is this place in the part?"""
    return any(has(body, p) for body in part.adds) and not any(has(body, p) for body in part.cuts)


def around(p, way, far, many=16):
    """Sixteen places close around a point, across this way. A slanted face can lie close to a level one, so it needs more of them."""
    helper = (1.0, 0.0, 0.0) if abs(way[0]) < 0.6 else (0.0, 1.0, 0.0)
    cross = lambda a, b: (a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0])
    one = cross(way, helper)
    one = tuple(n / math.hypot(*one) for n in one)
    two = cross(way, one)
    for i in range(many):
        a = 0.17 + i * math.tau / many
        yield tuple(m + far * (math.cos(a) * u + math.sin(a) * v) for m, u, v in zip(p, one, two))


def looks(part, p, way, eye, near, is_round):
    """None where the part has no edge, else whether the eye sees it. `is_round`: a round wall turns away from the eye here."""
    many = 80 if any(hasattr(body, "holds") for body in part.adds) else 16
    there = [inside(part, q) for q in around(p, way, near, many)]
    if len(set(there)) == 1 or not is_round and all(a != b for a, b in zip(there, there[many // 2:])):
        return None
    return any((t := meets(part, q, eye, 3 * near)) is None for q in around(p, eye, near))


def crossed(a, b, all_arcs, marks, slopes=()):
    """The shares of a straight edge at which something of the part can begin or end. `slopes`: the slanted edges, which it can cross anywhere."""
    out = {0.0, 1.0}
    for k in (0, 1, 2):
        long = b[k] - a[k]
        if abs(long) < 1e-9:
            continue
        out |= {(m - a[k]) / long for m in marks[k]}
        for middle, axis, r, _, _ in all_arcs:
            if axis == k:
                continue
            (m,) = [n for n in others(axis) if n != k]
            off = r * r - (a[m] - middle[m])**2
            if off > 0:
                out |= {(middle[k] + s * math.sqrt(off) - a[k]) / long for s in (1, -1)}
        for p, q in slopes:
            for m in others(k):
                if abs(q[k] - p[k]) > 1e-9 < abs(q[m] - p[m]) and abs(b[m] - a[m]) < 1e-9:
                    out.add((p[k] + (a[m] - p[m]) / (q[m] - p[m]) * (q[k] - p[k]) - a[k]) / long)
    out = sorted(t for t in out if -1e-9 < t < 1 + 1e-9)
    return [(s, t) for s, t in zip(out, out[1:]) if t - s > 1e-7]


@functools.lru_cache(maxsize=64)
def view(part, name):
    """As solid.view: ((x, y), (x, y), seen) and ((x, y), radius, seen, from, to)."""
    eye, right, up = VIEWS[name]
    (k,) = [n for n in (0, 1, 2) if abs(eye[n]) > 0.5]
    flat = lambda p: (round(dot(p, right), 6) + 0.0, round(dot(p, up), 6) + 0.0)
    near = span(part) * 1e-5
    found = [curves(body) for body in part.adds + part.cuts]
    lines, arcs, walls = ([one for some in found for one in some[i]] for i in range(3))
    marks = [set(), set(), set()]
    for a, b in lines:
        for n in (0, 1, 2):
            marks[n] |= {a[n], b[n]}
    for middle, axis, r, _, _ in arcs:
        for n in others(axis):
            marks[n] |= {middle[n], middle[n] - r, middle[n] + r}
        marks[axis].add(middle[axis])
    straight = [(a, b, False) for a, b in lines]
    for m, axis, r, start, end, low, high in walls:  # where it turns away
        if axis != k:
            i, j = others(axis)
            for turn in (0, 90, 180, 270):
                u, v = round(math.cos(math.radians(turn))), round(math.sin(math.radians(turn)))
                if abs(u * eye[i] + v * eye[j]) < 0.5 and any(start <= turn + t <= end for t in (0, 360)):
                    ends = [[m[0] + r * u, m[1] + r * v] for _ in (0, 1)]
                    [e.insert(axis, n) for e, n in zip(ends, (low, high))]
                    straight.append((*map(tuple, ends), True))
    slopes = {(a, b) for a, b in lines if sum(abs(p - q) > 1e-9 for p, q in zip(a, b)) > 1}
    drawn, rounds = {}, {}
    for a, b, is_round in straight:
        if math.dist(flat(a), flat(b)) < 1e-6:
            continue
        way = tuple((q - p) / math.dist(a, b) for p, q in zip(a, b))
        for s, t in crossed(a, b, arcs, marks, slopes):
            at = lambda n: go(a, tuple(q - p for p, q in zip(a, b)), n)
            if (seen := looks(part, at(s + 0.47 * (t - s)), way, eye, near, is_round)) is not None:
                key = tuple(sorted((flat(at(s)), flat(at(t)))))
                drawn[key] = drawn.get(key, False) or seen
    for middle, axis, r, start, end in arcs:
        i, j = others(axis)
        turns = {start, end, *(n for n in range(0, 451, 90) if start < n < end)}
        for m, n, swap in ((i, middle[i], 0), (j, middle[j], 1)):
            for mark in marks[m]:
                if abs(mark - n) < r - 1e-9:
                    turn = math.degrees(math.asin((mark - n) / r) if swap else math.acos((mark - n) / r))
                    turns |= {t % 360 + more for t in ((turn, 180 - turn) if swap else (turn, -turn)) for more in (0, 360) if start < t % 360 + more < end}
        turns = sorted(turns)
        for s, t in zip(turns, turns[1:]):
            if t - s < 1e-6:
                continue
            on = lambda a: tuple(middle[n] + (r * math.cos(math.radians(a)) if n == i else r * math.sin(math.radians(a)) if n == j else 0) for n in (0, 1, 2))
            a = math.radians(s + 0.47 * (t - s))
            way = tuple(-math.sin(a) if n == i else math.cos(a) if n == j else 0.0 for n in (0, 1, 2))
            seen = looks(part, on(s + 0.47 * (t - s)), way, eye, near, False)
            if seen is None:
                continue
            if axis == k:
                key = (*flat(middle), round(r, 6))
                put = (180 - t, 180 - s) if right[i] < 0 else (s, t)
                if put[0] < 0:
                    put = put[0] + 360, put[1] + 360
                rounds.setdefault(key, {})
                rounds[key][put] = rounds[key].get(put, False) or seen
            else:
                key = tuple(sorted((flat(on(s)), flat(on(t)))))
                if math.dist(*key) > 1e-6:
                    drawn[key] = drawn.get(key, False) or seen
    return in_one(drawn), [((x, y), r, seen, *turn) for (x, y, r), some in rounds.items() for *turn, seen in whole(some)]


def in_one(drawn):
    """Pieces upon each other are one, seen when one of them is; and pieces that go on straight in the same look are one line."""
    out, runs, lines = [], [], {}
    for (a, b), seen in drawn.items():
        k = next((k for k in (0, 1) if abs(a[k] - b[k]) < 1e-6), None)
        if k is None:
            out.append((a, b, seen))
        else:
            lines.setdefault((k, round(a[k], 5)), []).append((min(a[1 - k], b[1 - k]), max(a[1 - k], b[1 - k]), seen))
    for (k, at), some in sorted(lines.items()):
        ends = sorted({n for a, b, _ in some for n in (a, b)})
        run = None
        for s, t in zip(ends, ends[1:]):
            if t - s < 1e-5:
                continue
            here = [seen for a, b, seen in some if a < (s + t) / 2 < b]
            if here and run and run[2] == any(here) and abs(run[1] - s) < 2e-5:
                run[1] = t
            elif here:
                run = [s, t, any(here)]
                runs.append((k, at, run))
            else:
                run = None
    place = lambda k, at, n: (at, n) if k == 0 else (n, at)
    return out + [(place(k, at, a), place(k, at, b), seen) for k, at, (a, b, seen) in runs]


def whole(some):
    """The pieces of one ring joined: (from, to, seen)."""
    out = []
    for (s, t), seen in sorted(some.items()):
        if out and abs(out[-1][1] - s) < 1e-6 and out[-1][2] == seen:
            out[-1][1] = t
        else:
            out.append([s, t, seen])
    if len(out) > 1 and abs(out[-1][1] - 360 - out[0][0]) < 1e-6 and out[0][2] == out[-1][2]:
        out[0][0] = out.pop()[0] - 360
    return [(0, 360, seen) if t - s > 359.99 else (s, t, seen) for s, t, seen in out]


def by_rays(part, steps=70):
    """The volume from rays through the part from above, and how much of them is in two bodies of one kind or in a cut outside of the part."""
    from solid import union
    long = lambda found: sum(b - a for a, b in found)
    wide, deep, _ = part.box()[1]
    volume = twice = 0.0
    for i in range(steps):
        for j in range(steps):
            p = (i + 0.5) / steps * wide, (j + 0.5) / steps * deep, -1.0
            adds, cuts = ([q for body in some for q in pieces(body, p, (0, 0, 1))] for some in (part.adds, part.cuts))
            volume += long(union(adds)) - long(union(cuts))
            twice += long(adds) - long(union(adds)) + long(cuts) - long(union(cuts)) + long(union(adds + cuts)) - long(union(adds))
    return volume * wide * deep / steps**2, twice


__all__ = ["Block", "Part", "Rod", "by_rays", "inside", "view"]
