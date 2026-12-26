"""Which dimension goes into which view (#8): every place and radius of needs.py gets one number, or follows from the
others, or the part is left out. Rules of our own: outer sizes first, holes from an edge, a size where its shape is
seen best, never the same size twice. Original code."""

import math

from shape import LeftOut, SAME_VIEW, VIEWS

HIDDEN = 10  # a size at a hidden line only when no view shows it otherwise
COST = {"front": 0, "above": 1, "right": 2, "left": 4, "below": 5}


def digits(value):
    """The fewest decimals, at most 3, that say this value."""
    return next((d for d in range(4) if abs(round(value, d) - value) < 2e-5), 3)


def outward(arc):
    """How far to the right an arc lies and looks: the callouts stand there."""
    middle = arc["start"] + arc["sweep"] / 2
    return arc["centre"][0] + (0 if abs(arc["sweep"]) > 6.2 else arc["radius"] * math.cos(middle))


class Plan:
    def __init__(self, needs, spin):
        self.needs, self.shape, self.spin = needs, needs.shape, spin
        self.lengths, self.rounds = [], []
        self.cut = spin and any(r.hollow for r in needs.rounds)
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

    # --- radii and diameters

    def _sizes(self):
        groups = {}
        for r in self.needs.rounds:
            groups.setdefault((r.axis, round(r.radius, 3), r.hollow, r.full, round(r.depth or 0, 3), bool(r.through)), []).append(r)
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
        for view in sorted(VIEWS, key=COST.get):
            if VIEWS[view][2][0] != axis or not left:
                continue
            mine = []
            for r in left:
                arcs = [x for x in self.shape.views[view] if "centre" in x and x["seen"] and x["edge"] in r.edges]
                if arcs:
                    mine.append((r, max(arcs, key=outward)))
            if not mine:
                continue
            left = [r for r in left if all(r is not m for m, _ in mine)]
            turn = 6.2 < first.sweep or first.sweep > 3.2
            value = first.radius * (2 if turn else 1)
            best = max((m[1] for m in mine), key=outward)
            self.rounds.append({"view": view, "kind": "diameter" if turn else "radius", "side": False, "edge": best["edge"], "spot": best, "spots": [m[1] for m in mine], "value": value,
                                "count": len(mine), "words": "THRU" if first.through else None, "depth": first.depth, "round": first})
        if left:
            raise LeftOut("a round that no view shows from its open side")

    # --- places

    def _root(self, axis):
        places = self.needs.places[axis].at
        for r in self.needs.rounds:
            if r.full and not r.hollow and axis in r.nodes:
                return r.nodes[axis]
        return min(range(len(places)), key=places.__getitem__)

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
        known.add(self.root[axis])
        self._follow(axis)
        tied = {p for a, _, p, r, _ in self.needs.ties if a == axis and r.sweep > 3.1}
        flat = {k for a, k in self.needs.planes if a == axis}
        ends = [k for k in (max(range(len(at)), key=at.__getitem__), min(range(len(at)), key=at.__getitem__)) if k in flat]
        order = ends + sorted(flat - tied, key=at.__getitem__) + sorted(set(range(len(at))) - flat, key=at.__getitem__) + sorted(tied, key=at.__getitem__)
        for k in order:
            if k in known:
                continue
            self.lengths.append(self._length(axis, k))
            known.add(k)
            self._follow(axis)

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
                cost = COST[view] + far + HIDDEN * (picks[k][0]["hidden"] + picks[base][0]["hidden"])
                if best is None or cost < best[0]:
                    best = (cost, view, base, picks)
        if not best:
            raise LeftOut("a size that no view can carry")
        cost, view, base, picks = best
        across = VIEWS[view][0][0] == axis
        return {"view": view, "kind": "length", "across": across, "axis": axis, "from": base, "to": k, "picks": (picks[base], picks[k]),
                "value": abs(at[k] - at[base]), "hidden": bool(picks[k][0]["hidden"] or picks[base][0]["hidden"]), "count": 1, "words": None, "depth": None}

    def picks(self, view, axis):
        """{place: [pick, ...]} of a view: what a dimension can take hold of, seen before hidden."""
        found = {}
        (ra, rs), (ua, us), _ = VIEWS[view]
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
                if k is not None and not self.spin:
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
        return found
