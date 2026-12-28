"""What has to be dimensioned on a part (#8): the places of its flat faces, middles and slanted ends along x, y and z,
and the sizes of its round faces; and what follows without a number, because a round touches a flat face. Coordinate
geometry of our own. Original code."""

import math

from cad import run
from shape import EPS, SAME_VIEW, axis_of

SAME = 5e-4  # mm: two places nearer than this have one number on the sheet, which has three decimals (plan.py, digits)
PROBE = 0.02  # mm: how far beside a face it is asked where the material is


class Places:
    """The places along one axis that need a number, each once."""

    def __init__(self):
        self.at = []

    def add(self, value):
        for i, have in enumerate(self.at):
            if abs(have - value) < SAME:
                return i
        self.at.append(value)
        return len(self.at) - 1


class Round:
    """Round faces about one line with one radius: a hole, a boss or the rounding of an edge."""

    def __init__(self, axis, centre, radius):
        self.axis, self.centre, self.radius = axis, centre, radius
        self.faces, self.edges, self.sweep = [], [], 0.0
        self.low = self.high = None
        self.hollow = None
        self.floors = []  # the ends where material closes a hole: "low", "high"
        self.stops = False  # an open end lies inside of another hollow, and behind that stands material again
        self.nodes = {}  # axis: number of the place

    @property
    def full(self):
        return self.sweep > 2 * math.pi - 0.01

    @property
    def depth(self):
        return self.high - self.low if self.hollow and self.full and len(self.floors) == 1 else None

    @property
    def through(self):
        return self.hollow and self.full and not self.floors and not self.stops


class Needs:
    def __init__(self, shape):
        self.shape, self.miss = shape, shape.gaps.miss
        self.places = [Places(), Places(), Places()]
        self.planes = {}  # (axis, number): faces
        self.rounds = []
        self.rims = []  # circles of cones: (Round-like, place on the axis)
        self.slants = set()  # the axes along which a slanted face is seen as a line
        self.ties = []  # (axis, place, place of the flat face, round, sign): place = face + sign * radius
        self._flat()
        self._round()
        self._cones()
        self._sides()
        self._ties()
        self._outer()

    def _outer(self):
        """A body without any place along an axis, all of free faces: the sheet can still say how far its edges reach."""
        for axis, places in enumerate(self.places):
            ends = [p[axis] for e in self.shape.edges.values() for p in e["ends"]]
            if not places.at and ends:
                self.miss("a direction with free faces only")
                places.add(min(ends))
                places.add(max(ends))

    def _flat(self):
        for i, f in self.shape.faces.items():
            if f["kind"] != "plane":
                continue
            straight = axis_of(f["normal"])
            if straight:
                axis = straight[0]
                self.planes.setdefault((axis, self.places[axis].add(f["point"][axis])), []).append(i)
                continue
            along = [a for a in range(3) if abs(f["normal"][a]) < 1e-7]
            if len(along) != 1:
                self.miss("a face slanted in two directions")
                continue
            self._slanted(i, f, along[0])

    def _slanted(self, i, f, along):
        """A slanted face is fixed by its two ends, seen along the axis that it runs with."""
        self.slants.add(along)
        b, c = [a for a in range(3) if a != along]
        way = (-f["normal"][c], f["normal"][b])
        ends, smooth = [], []
        for e in self.shape.edges.values():
            if i not in e["sides"]:
                continue
            here = [(p[b] * way[0] + p[c] * way[1], p) for p in e["ends"]]
            ends += here
            for other in e["sides"]:
                g = self.shape.faces[other]
                if g["kind"] == "cylinder" and (axis_of(g["axis"]) or (None,))[0] == along:
                    off = abs(sum((g["origin"][a] - f["point"][a]) * f["normal"][a] for a in (b, c)))
                    smooth += [t for t, _ in here] if abs(off - g["radius"]) < SAME_VIEW else []
        if not ends:
            return self.miss("a slanted face without straight ends")
        for t, p in (min(ends), max(ends)):
            if any(abs(t - s) < SAME_VIEW for s in smooth):
                continue  # it runs smoothly into a round there: the round and the other end say where it lies
            self.places[b].add(p[b])
            self.places[c].add(p[c])

    def _round(self):
        for i, f in self.shape.faces.items():
            if f["kind"] != "cylinder":
                continue
            straight = axis_of(f["axis"])
            if not straight:
                self.miss("a round face that is not square to the views")
                continue
            axis = straight[0]
            centre = [None if a == axis else f["origin"][a] for a in range(3)]
            own = next((r for r in self.rounds if r.axis == axis and abs(r.radius - f["radius"]) < SAME and all(a == axis or abs(r.centre[a] - centre[a]) < SAME for a in range(3)) and self._touch(r, i)), None)
            if not own:
                own = Round(axis, centre, f["radius"])
                self.rounds.append(own)
            own.faces.append(i)
        for r in list(self.rounds):
            levels = {}
            ends = []
            for n, e in self.shape.edges.items():
                if not set(e["sides"]) & set(r.faces):
                    continue
                ends += [p[r.axis] for p in e["ends"]]
                heights = [p[r.axis] for p in (*e["ends"], e["mid"])]
                if max(heights) - min(heights) < EPS:  # square to the axis: a piece of a circle
                    r.edges.append(n)
                    level = round(heights[0], 3)
                    levels[level] = levels.get(level, 0) + e["long"] / r.radius
            if not levels:
                self.miss("a rounding that ends aslant at both ends")
                self.rounds = [o for o in self.rounds if o is not r]
                continue
            r.sweep, r.low, r.high = min(2 * math.pi, max(levels.values())), min(ends), max(ends)
            r.nodes = {a: self.places[a].add(r.centre[a]) for a in range(3) if a != r.axis}

    def _touch(self, r, i):
        """Are the face and the round's faces one piece? A hole in each of two walls is two holes."""
        mine = [n for n, e in self.shape.edges.items() if i in e["sides"]]
        return any(set(self.shape.edges[n]["sides"]) & set(r.faces) for n in mine)

    def _cones(self):
        for i, f in self.shape.faces.items():
            if f["kind"] == "cone" and not self._cone(i, f):
                self.miss("a cone that is not whole, or not square to the views")

    def _cone(self, i, f):
        """The two rims of a cone, or its one rim and its point. False when it is neither."""
        straight = axis_of(f["axis"])
        if not straight:
            return False
        axis = straight[0]
        rims = []
        for n, e in self.shape.edges.items():
            if i not in e["sides"] or len(set(e["sides"])) < 2:
                continue
            level = e["ends"][0][axis]
            off = [a for a in range(3) if a != axis]
            radius = math.dist([e["ends"][0][a] for a in off], [f["origin"][a] for a in off])
            if abs(e["ends"][1][axis] - level) > EPS or abs(e["long"] - 2 * math.pi * radius) > 1e-3 * radius:
                return False
            rim = Round(axis, [None if a == axis else f["origin"][a] for a in range(3)], radius)
            rim.edges, rim.sweep, rim.low, rim.high, rim.faces = [n], 2 * math.pi, level, level, [i]
            rims.append((rim, level))
        if len(rims) not in (1, 2):
            return False
        for rim, level in rims:
            rim.nodes = {a: self.places[a].add(rim.centre[a]) for a in range(3) if a != axis}
            self.rims.append((rim, self.places[axis].add(level)))
        if len(rims) == 1:  # a point: its place on the axis
            self.places[axis].add(f["origin"][axis])
        return True

    def _sides(self):
        """Asks where the material is: is a round hollow, and which of its ends are closed?"""
        asked = []
        for r in self.rounds:
            face = self.shape.faces[r.faces[0]]
            b, c = [a for a in range(3) if a != r.axis]
            out = [0.0, 0.0, 0.0]
            for a in (b, c):
                out[a] = (face["point"][a] - r.centre[a]) / r.radius
            p = list(face["point"])
            asked.append((r, "wall", [p[a] - PROBE * out[a] for a in range(3)]))
            if r.full:
                for end, z in (("low", r.low - PROBE), ("high", r.high + PROBE)):
                    for t in (0.3, 1.9, 3.4, 5.1):
                        q = [0.0, 0.0, 0.0]
                        q[r.axis] = z
                        q[b], q[c] = r.centre[b] + (r.radius - PROBE) * math.cos(t), r.centre[c] + (r.radius - PROBE) * math.sin(t)
                        asked.append((r, end, q))
        back = lambda p: [sum(self.shape.frame[k][i] * p[k] for k in range(3)) for i in range(3)]
        answers = []
        for k in range(0, len(asked), 250):
            answers += run([("inspect.classify_points", {"body": self.shape.body, "points": [back(q) for _, _, q in asked[k:k + 250]]})], start=self.shape.path)[0]["results"]
        inside = {}
        for (r, what, _), a in zip(asked, answers):
            inside.setdefault((id(r), what), []).append(a["class"] == "inside")
        for r in self.rounds:
            r.hollow = not inside[(id(r), "wall")][0]
            if r.hollow and r.full:
                r.floors = [end for end in ("low", "high") if all(inside[(id(r), end)])]
                if len(r.floors) == 2:
                    self.miss("a hollow that is closed on all sides")
                if any(any(inside[(id(r), end)]) and end not in r.floors for end in ("low", "high")):
                    self.miss("a hole that ends partly in material")
        self._stops(back)

    def _stops(self, back):
        """A hole that ends inside of another one does not go through the part, and the sheet must not say so. Asks for
        material behind its open ends, in the middle between all places where something can begin or end."""
        lows, highs = self.shape.box
        asked = []
        for r in self.rounds:
            if not r.hollow or not r.full or r.floors:
                continue
            b, c = [a for a in range(3) if a != r.axis]
            ends = {p[r.axis] for e in self.shape.edges.values() for p in (*e["ends"], e["mid"])}
            ends |= {o.centre[r.axis] + s * o.radius for o in self.rounds if o.axis != r.axis for s in (-1, 1)}
            levels = sorted({lows[r.axis], highs[r.axis], r.low, r.high} | ends)
            for low, high in zip(levels, levels[1:]):
                z = (low + high) / 2
                if high - low < 2 * EPS or r.low < z < r.high:
                    continue
                for share, t in ((0, 0), *((0.9, k * math.pi / 4 + 0.1) for k in range(8))):
                    q = [0.0, 0.0, 0.0]
                    q[r.axis], q[b], q[c] = z, r.centre[b] + share * r.radius * math.cos(t), r.centre[c] + share * r.radius * math.sin(t)
                    asked.append((r, back(q)))
        for k in range(0, len(asked), 250):
            some = asked[k:k + 250]
            answers = run([("inspect.classify_points", {"body": self.shape.body, "points": [q for _, q in some]})], start=self.shape.path)[0]["results"]
            for (r, _), a in zip(some, answers):
                r.stops = r.stops or a["class"] == "inside"

    def _ties(self):
        """Where a round runs smoothly into a flat face, its middle lies one radius beside that face."""
        for r in self.rounds:
            if r.full:
                continue
            for e in self.shape.edges.values():
                mine, others = set(e["sides"]) & set(r.faces), set(e["sides"]) - set(r.faces)
                if not mine or len(others) != 1:
                    continue
                f = self.shape.faces[others.pop()]
                straight = axis_of(f["normal"]) if f["kind"] == "plane" else None
                if not straight or straight[0] == r.axis:
                    continue
                axis = straight[0]
                gap = r.centre[axis] - f["point"][axis]
                if abs(abs(gap) - r.radius) < SAME:
                    tie = (axis, r.nodes[axis], self.places[axis].add(f["point"][axis]), r, 1 if gap > 0 else -1)
                    if tie not in self.ties:
                        self.ties.append(tie)
