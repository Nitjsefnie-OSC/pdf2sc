"""Which dimension goes into which view (#8): every place and radius of needs.py gets one number, or follows from the
others, or the part is left out. Rules of our own: outer sizes first, holes from an edge, a size where its shape is
seen best, never the same size twice. Original code."""

import math

from fixed import key, speakers
from shape import EPS, SAME_VIEW, VIEWS

HIDDEN = 10  # a size at a hidden line only when no view shows it otherwise
COST = {"front": 0, "above": 1, "right": 2, "left": 4, "below": 5}


def digits(value):
    """The fewest decimals, at most 3, that say this value."""
    return next((d for d in range(4) if abs(round(value, d) - value) < 2e-5), 3)


def outward(arc):
    """How far to the right an arc lies and looks: the callouts stand there."""
    middle = arc["start"] + arc["sweep"] / 2
    return arc["centre"][0] + (0 if abs(arc["sweep"]) > 6.2 else arc["radius"] * math.cos(middle))


def hollow_cone(needs):
    """Does a cone of a turned part lie inside of another round face?"""
    spans = [(r.low, r.high, r.radius, r.radius) for r in needs.rounds]
    cones = {}
    for rim, _ in needs.rims:
        cones.setdefault(rim.faces[0], []).append((rim.low, rim.radius))
    for face, ends in cones.items():
        f = needs.shape.faces[face]
        ends = sorted(ends if len(ends) == 2 else [*ends, (f["origin"][needs.rims[0][0].axis], 0.0)])
        cones[face] = (ends[0][0], ends[1][0], ends[0][1], ends[1][1])
    spans += cones.values()
    wide = lambda s, x: s[2] + (s[3] - s[2]) * (x - s[0]) / (s[1] - s[0])
    for s in cones.values():
        for t in spans:
            low, high = max(s[0], t[0]), min(s[1], t[1])
            if high - low > EPS and wide(t, (low + high) / 2) > wide(s, (low + high) / 2) + EPS:
                return True
    return False


class Plan:
    def __init__(self, needs, spin):
        self.needs, self.shape, self.spin = needs, needs.shape, spin
        self.lengths, self.rounds, self.miss, self._held = [], [], needs.shape.gaps.miss, {}
        self.cut = spin and (any(r.hollow for r in needs.rounds) or hollow_cone(needs))
        self.known = [set(), set(), set()]
        self.root = [self._root(a) for a in range(3)]
        self._sizes()
        for axis in range(3):
            self._places(axis)
        self.views = [v for v in VIEWS if any(d["view"] == v for d in self.lengths + self.rounds)]
        if "front" not in self.views:
            self.views.insert(0, "front")
        if self.cut and "left" not in self.views:
            self.views.append("left")
        if not spin and not {"above", "right"} & set(self.views):
            self.views.append("above")
        for axis in () if spin else needs.slants:  # without this view a wedge looks like a block
            if all(VIEWS[v][2][0] != axis for v in self.views):
                self.views.append(min((v for v in VIEWS if VIEWS[v][2][0] == axis), key=COST.get))

    # --- radii and diameters

    def _sizes(self):
        groups = {}
        for r in speakers(self.needs.rounds):
            groups.setdefault(key(r), []).append(r)
        for (axis, *_), group in groups.items():
            if self.spin:
                self.rounds.append({"view": "front", "kind": "diameter", "side": True, "face": group[0].faces[0], "value": 2 * group[0].radius, "count": 1, "words": None, "depth": None, "round": group[0]})
                continue
            self._callouts(axis, group)
        rims = []
        for rim, _ in self.needs.rims:
            same = any(r.axis == rim.axis and abs(r.radius - rim.radius) < 2e-3 and set(r.edges) & set(rim.edges) for r in self.needs.rounds)
            if not same:
                rims.append(rim)
        for rim in rims:
            self._callouts(rim.axis, [rim])

    def _callouts(self, axis, group):
        first = group[0]
        left = list(group)
        for seen, view in [(seen, v) for seen in (True, False) for v in sorted(VIEWS, key=COST.get)]:  # hidden ones last
            if VIEWS[view][2][0] != axis or not left:
                continue
            mine = []
            for r in left:
                arcs = [x for x in self.shape.views[view] if "centre" in x and x["seen"] >= seen and x["edge"] is not None and (x["edge"] in r.edges or self._on(view, x, r))]
                if arcs:
                    arc = max(arcs, key=outward)
                    mine.append((r, arc if arc["edge"] in r.edges else {**arc, "edge": r.edges[0]}))
            if not mine:
                continue
            left = [r for r in left if all(r is not m for m, _ in mine)]
            turn = 6.2 < first.sweep or first.sweep > 3.2
            value = first.radius * (2 if turn else 1)
            best = max((m[1] for m in mine), key=outward)
            self.rounds.append({"view": view, "kind": "diameter" if turn else "radius", "side": False, "edge": best["edge"], "spot": best, "spots": [m[1] for m in mine], "value": value,
                                "count": len(mine), "words": "THRU" if first.through else None, "depth": first.depth, "round": first, "hidden": not seen,
                                "others": [e for r, _ in mine for e in r.edges if e != best["edge"]]})
        if left:
            self.miss("a round that no view shows from its open side")

    @staticmethod
    def _on(view, line, r):
        """Is this line of a view the circle of r, drawn for another edge that lies in front of or behind it?"""
        spot = [r.centre[a] * sign for a, sign in VIEWS[view][:2]]
        return abs(line["radius"] - r.radius) < SAME_VIEW and math.dist(spot, line["centre"]) < SAME_VIEW

    # --- places

    def _root(self, axis):
        places = self.needs.places[axis].at
        for r in self.needs.rounds:
            if r.full and not r.hollow and axis in r.nodes:
                return r.nodes[axis]
        return min(range(len(places)), key=places.__getitem__, default=None)

    def _follow(self, axis):
        """Adds what follows from the known places: a round that touches a face, the floor of a hole with its depth."""
        known = self.known[axis]
        grown = True
        while grown:
            grown = False
            pairs = [(m, p) for a, m, p, _, _ in self.needs.ties if a == axis]
            for r in self.needs.rounds:
                if r.axis == axis and r.depth is not None and not self.spin:
                    pairs.append((self.needs.places[axis].add(r.low), self.needs.places[axis].add(r.high)))
            for a, b in pairs:
                if (a in known) != (b in known):
                    known |= {a, b}
                    grown = True

    def _places(self, axis):
        at = self.needs.places[axis].at
        known = self.known[axis]
        if not at:
            return
        known.add(self.root[axis])
        self._follow(axis)
        tied = {p for a, _, p, r, _ in self.needs.ties if a == axis and r.sweep > 3.1}
        flat = {k for a, k in self.needs.planes if a == axis}
        ends = [k for k in (max(range(len(at)), key=at.__getitem__), min(range(len(at)), key=at.__getitem__)) if k in flat]
        order = ends + sorted(flat - tied, key=at.__getitem__) + sorted(set(range(len(at))) - flat, key=at.__getitem__) + sorted(tied, key=at.__getitem__)
        for k in order:
            if k in known:
                continue
            length = self._length(axis, k)
            if not length:
                self.miss("a step or an offset too small to be seen" if self._too_close(axis, k) else "a size that no view can carry")
                continue
            self.lengths.append(length)
            known.add(k)
            self._follow(axis)

    def _too_close(self, axis, k):
        """needs.py counts two places that each view draws as one line, and that line goes to the first of them. The one without a
        line can be k, or the one that k is measured from. A pair that has nothing to do with k is no reason."""
        at = self.needs.places[axis].at
        for view, (right, up, _) in VIEWS.items():
            if axis not in (right[0], up[0]) or (self.spin and view != "front"):
                continue
            picks = self.picks(view, axis)
            lacks = [j for j in (self.known[axis] if k in picks else (k,)) if j not in picks]
            if any(i != j and abs(v - at[j]) < SAME_VIEW for j in lacks for i, v in enumerate(at)):
                return True
        return False

    def _length(self, axis, k):
        at = self.needs.places[axis].at
        best = None
        for view, (right, up, _) in VIEWS.items():
            if axis not in (right[0], up[0]) or (self.spin and view != "front"):
                continue
            picks = self.picks(view, axis)
            for base in self.known[axis]:
                if k not in picks or base not in picks:
                    continue
                far = 0 if base == self.root[axis] else 0.5 + 1e-3 * abs(at[k] - at[base])
                held = self._pair(picks[base], picks[k])
                if held and (best is None or COST[view] + far + HIDDEN * held[0] < best[0]):
                    best = (COST[view] + far + HIDDEN * held[0], view, base, held)
        if not best:
            return None
        _, view, base, (hidden, picks) = best
        across = VIEWS[view][0][0] == axis
        return {"view": view, "kind": "length", "across": across, "axis": axis, "from": base, "to": k, "picks": picks,
                "value": abs(at[k] - at[base]), "hidden": hidden > 0, "count": 1, "words": None, "depth": None}

    def _pair(self, one, two):
        """(hidden ones, picks of both ends) that go together: a dimension holds two faces, or two points or middles."""
        best = None
        for faces in ((True, False) if self.spin else (False, True)):
            both = [[p for p in ends if (p["kind"] == "face") == faces] for ends in (one, two)]
            if all(both):
                hidden = both[0][0]["hidden"] + both[1][0]["hidden"]
                if best is None or hidden < best[0]:
                    best = (hidden, both)
        return best

    def picks(self, view, axis):
        """{place: [pick, ...]} of a view: what a dimension can take hold of, seen before hidden."""
        held = self._held.get((view, axis))
        if held and held[0] == len(self.needs.places[axis].at):
            return held[1]
        found = {}
        (ra, rs), (ua, us), (eye, _) = VIEWS[view]
        own = 0 if ra == axis else 1
        sign = rs if ra == axis else us
        at = self.needs.places[axis].at

        def add(place, pick):
            found.setdefault(place, []).append(pick)

        near = lambda value: next((k for k, v in enumerate(at) if abs(v - value) < SAME_VIEW), None)
        for line in self.shape.views[view]:
            hidden = not line["seen"] and not self.spin
            if line["edge"] is None:
                continue
            edge = self.shape.edges[line["edge"]]
            if "centre" in line:
                k = near(line["centre"][own] * sign)
                level = [p[eye] for p in (*edge["ends"], edge["mid"])]  # the slanted end of a round only looks like a circle
                if k is not None and not self.spin and max(level) - min(level) < EPS:
                    add(k, {"kind": "centre", "edge": line["edge"], "other": line["centre"][1 - own], "hidden": hidden})
                continue
            (p, q) = line["line"]
            if abs(p[own] - q[own]) < SAME_VIEW:
                k = near(p[own] * sign)
                sides = [i for i in edge["sides"] if self.shape.faces[i]["kind"] == "plane" and k is not None and i in self.needs.planes.get((axis, k), [])]
                if sides:
                    add(k, {"kind": "face", "face": sides[0], "other": max(p[1 - own], q[1 - own]), "hidden": hidden})
                if k is not None and self.spin:
                    add(k, {"kind": "centre", "edge": line["edge"], "other": 0.0, "hidden": hidden})
            if line["edge"] in self.shape.circles or self.spin:
                continue
            for end in edge["ends"]:
                spot = (end[ra] * rs, end[ua] * us)
                if min(abs(spot[0] - e[0]) + abs(spot[1] - e[1]) for e in (p, q)) > SAME_VIEW:
                    continue
                k = near(end[axis])
                if k is not None:
                    add(k, {"kind": "corner", "point": end, "other": spot[1 - own], "hidden": hidden})
        for list_ in found.values():
            list_.sort(key=lambda p: p["hidden"])
        self._held[(view, axis)] = (len(at), found)
        return found

    def without(self, sizes):
        """The plan without these sizes. What they would have said is a gap from now on."""
        self.lengths = [s for s in self.lengths if all(s is not x for x in sizes)]
        self.rounds = [s for s in self.rounds if all(s is not x for x in sizes)]
