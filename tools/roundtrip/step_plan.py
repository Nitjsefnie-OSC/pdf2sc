"""Which sizes a sheet of a STEP part gets (#415), in the order in which a shop thinks: the outside, the holes with their notes, the places, the
slopes, and one note for the roundings that no view shows. A size is taken only when it says something new, and it ends when nothing of the
part is free any more. Rules of our own. Original code."""

import math

import numpy as np
from step_part import ROUND, SAME, LeftOut, plus
from step_rounds import DRILL, on_a_circle, rounds_of, words_of
from step_views import EYE, NEAR, RIGHT, UP, VIEWS, View, axis_in

COST = {"front": 0, "above": 1, "right": 1, "left": 1.5, "below": 1.5, "back": 6}
HIDDEN = 5  # at a hidden line only when no view shows the same open
ANOTHER = 3  # one more view for one size
MOST = 60  # sizes and notes: a shop gives a part with more of them a model, or several sheets
BEVEL = 0.12  # of the longest side: a shorter slope of 45 degrees is a chamfer
SCALE = 10.0  # mm: a slope and a place are of one size with it


class Space:
    """What some rows say together: is one more row new, or does it follow?"""

    def __init__(self, names):
        self.at = {name: i for i, name in enumerate(names)}
        self.basis = np.zeros((0, len(names)))
        self.scale = np.array([1 / SCALE if name[0].startswith(("slope", "axis tilt")) else 1.0 for name in names])

    def line(self, row):
        out = np.zeros(len(self.at))
        for name, n in row.items():
            out[self.at[name]] += n
        return out * self.scale

    def fill(self, rows):
        if rows:
            _, s, v = np.linalg.svd(np.array([self.line(r) for r in rows]), full_matrices=False)
            self.basis = v[s > 1e-5 * max(1.0, s[0])]

    def rest(self, row):
        line = self.line(row)
        long = np.linalg.norm(line)
        for _ in (0, 1):  # twice, for the rounding
            line = line - self.basis.T @ (self.basis @ line)
        return line, long

    def says(self, row):
        """Does it follow from what is known?"""
        line, long = self.rest(row)
        return np.linalg.norm(line) < 1e-4 * max(long, 1e-9)

    def add(self, row):
        line, long = self.rest(row)
        n = np.linalg.norm(line)
        if n < 1e-4 * max(long, 1e-9):
            return False
        self.basis = np.vstack([self.basis, line / n])
        return True

    def is_full(self):
        return len(self.basis) == len(self.at)


class Plan:
    """`lengths`, `notes`, `angles`, `general`: what the sheet says. `views`: the ones that it needs."""

    def __init__(self, part, turned, from_middle=False):
        self.part, self.turned = part, turned
        self.seen = {}
        self.lengths, self.notes, self.angles, self.general, self.bevels, self.rings = [], [], [], [], [], []
        self.rounds = rounds_of(part)
        self.ties = part.ties() + part.in_line() + [{r.tip.own["tan"]: 1.0} for r in self.rounds if r.tip is not None and abs(abs(r.tip.tan) - DRILL) < 1e-3]
        self.mirrors = [a for a in range(3) if from_middle and not (turned and a == 0) and part.is_mirrored(a)]
        self.ties += [row for a in self.mirrors for row in self._mirrored(a)]
        names = sorted({n for f in part.faces for n in f.own.values()}, key=str)
        if any(f.kind == "free" and f.index not in part.smooth_only and f.area > 0.004 * sum(g.area for g in part.faces) for f in part.faces):
            raise LeftOut("free forms")
        self.space = Space(names)
        # Where the part begins is free: its lower left front corner is the zero.
        self.zero = [self.station(a, 0.0) for a in range(3)]
        if None in self.zero:
            raise LeftOut("an end that is no flat face, round or corner")
        self.space.fill(self.ties + self.zero)
        self.views = self._first_views()
        self._outside()
        self._round_notes()
        self._places()
        self._slopes()
        self._roundings()
        self._places(last=True)
        if not self.space.is_full():
            raise LeftOut(self._why())
        if len(self.lengths) + len(self.notes) + len(self.angles) > MOST:
            raise LeftOut("more sizes than one sheet can carry")
        self._views_that_show_all()

    def view(self, name):
        if name not in self.seen:
            self.seen[name] = View(self.part.solid, name)
        return self.seen[name]

    # --- places

    def station(self, axis, value):
        """How the place `value` on an axis moves: a flat face, a middle, a corner, or the side of a round. None when nothing is there."""
        part = self.part
        near = [i for i, v in enumerate(part.places[axis]) if abs(v - value) < SAME]
        if near:
            return {("place", axis, near[0]): 1.0}
        for p in part.corners:
            if abs(p[axis] - value) < SAME and (row := part.corner(p, axis)):
                return row
        for f in part.faces:
            if f.kind in ("cylinder", "ring", "sphere") and f"c{axis}" in f.own:
                far = f.r + (f.R if f.kind == "ring" else 0)
                for way in (-1, 1):
                    if abs(f.at[axis] + way * far - value) < SAME:
                        return plus((1, {f.own[f"c{axis}"]: 1.0}), (way, {f.own["r"]: 1.0}), *([(way, {f.own["R"]: 1.0})] if f.kind == "ring" else []))
        return None

    def _mirrored(self, axis):
        """The line of symmetry says: what lies on one side of it lies on the other side too."""
        at, long = self.part.places[axis], self.part.box[axis]
        ends = plus((1, self.station(axis, 0.0) or {}), (1, self.station(axis, long) or {}))
        rows = []
        for i, v in enumerate(at):
            j = next((j for j, w in enumerate(at) if abs(v + w - long) < SAME), None)
            if j is not None and j >= i and ends:
                rows.append(plus((1, {("place", axis, i): 1.0}), (1, {("place", axis, j): 1.0}), (-1, ends)))
        return [row for row in rows if any(abs(n) > 1e-9 for n in row.values())]

    def _first_views(self):
        if self.turned:
            return ["front"]
        flat = {f.axis for f in self.part.faces if f.kind == "plane" and f.axis is not None}
        more = lambda a, b: a if sum(seen for *_, seen, _ in self.view(a).lines) >= sum(seen for *_, seen, _ in self.view(b).lines) else b
        side, over = more("right", "left"), more("above", "below")
        thin = self.part.box[1] < 0.3 * min(self.part.box[0], self.part.box[2])
        if thin and flat:
            return ["front", side if self.part.box[2] > 0.55 * self.part.box[0] else over]
        return ["front", over, side]

    def _length(self, axis, a, b, view=None, round_=False):
        """The best view for a size from the place a to the place b: {what the sheet needs}, or None."""
        best = None
        for name in [view] if view else VIEWS:
            across = axis_in(name, RIGHT)[0] == axis
            if axis_in(name, EYE)[0] == axis:
                continue
            sign = axis_in(name, RIGHT if across else UP)[1]
            cost = COST[name] + ANOTHER * (name not in self.views)
            if best and cost >= best[0]:
                continue
            ends = [self.view(name).takes(across, sign * v) for v in (a, b)]
            if not all(ends):
                continue
            cost += sum(HIDDEN * (not any(t[2] for t in takes)) for takes in ends)
            if best is None or cost < best[0]:
                best = cost, {"view": name, "across": across, "axis": axis, "ends": [sign * a, sign * b], "takes": ends, "value": abs(b - a), "round": round_}
        return best

    def _take(self, one, row):
        """The size goes on the sheet when it says something new."""
        if one is None or not self.space.add(row):
            return False
        one["row"] = row
        if one["view"] not in self.views:
            self.views.append(one["view"])
        self.lengths.append(one)
        return True

    def _outside(self):
        for axis in range(3):
            long = float(self.part.box[axis])
            end = self.station(axis, long)
            if end is None:
                raise LeftOut("an end that is no flat face, round or corner")
            if self.turned and axis:
                continue
            found = self._length(axis, 0.0, long)
            if found:
                self._take(found[1], plus((1, end), (-1, self.zero[axis])))

    def _places(self, last=False):
        """Every place that is still free gets its distance: from an edge, or from the nearest place that is known. `last`: corners too."""
        for axis in range(3):
            at = self.part.places[axis]
            flat = {i for f in self.part.faces if f.kind == "plane" and f.axis == axis for i in [f.own["off"][2]]}
            full = {self.node_of(r, axis) for r in self.rounds if r.full or r.turn > 2.5}
            order = sorted(range(len(at)), key=lambda i: (i not in flat, i not in full, at[i]))
            for i in order:
                node = {("place", axis, i): 1.0}
                if i not in flat and i not in full and not last:
                    continue  # the middle of a rounding: it mostly follows from the faces that it touches
                self._place(axis, at[i], node)
        if last:
            for axis in range(3):
                for p in self.part.corners:
                    row = self.part.corner(p, axis)
                    if row and not self.space.is_full():
                        self._place(axis, p[axis], row)

    @staticmethod
    def node_of(r, axis):
        return next((r.faces[0].own[f"c{a}"][2] for a in (axis,) if f"c{a}" in r.faces[0].own), None)

    def _place(self, axis, value, row):
        if self.space.says(plus((1, row), (-1, self.zero[axis]))):
            return
        long = float(self.part.box[axis])
        bases = [(0.0, self.zero[axis], 0.0), (long, self.station(axis, long), 0.1)]
        bases += [(v, {("place", axis, j): 1.0}, 0.6 + 0.3 * abs(v - value) / long) for j, v in enumerate(self.part.places[axis])]
        if axis in self.mirrors and abs(value - long / 2) > SAME:
            bases.append((long - value, self.station(axis, long - value), -1.0))
        best = None
        for base, its, more in bases:
            if its is None or abs(base - value) < NEAR or best and more >= best[0]:
                continue
            whole = plus((1, row), (-1, its))
            if more >= 0 and not self.space.says(plus((1, its), (-1, self.zero[axis]))) or self.space.says(whole):
                continue
            found = self._length(axis, base, value)
            if found and (best is None or found[0] + more < best[0]):
                best = found[0] + more, found[1], whole
        if best:
            self._take(*best[1:])

    # --- notes

    def _round_notes(self):
        """One note for all rounds that are alike and seen in one view."""
        groups, within = {}, {id(r.wide) for r in self.rounds if r.wide is not None}
        for r in self.rounds:
            if self.turned and r.axis == 0 and r.full and math.dist(r.middle, [self.part.box[1] / 2, self.part.box[2] / 2]) < SAME:
                self._diameter(r)
                continue
            words = words_of(self.part, r, self.station)
            if id(r) in within:
                continue
            view = self._open_side(r)
            if view is None:
                continue
            # A piece of a round is alike to a longer or shorter piece of the same radius.
            key = ((view[1], r.full, r.hole, r.through, *(w.form for w in words)), [w.value for w in words]) if r.full else ((view[1], False, r.hole, False, "piece"), [r.r])
            key = next((k for k in groups if k[0] == key[0] and all(abs(a - b) < SAME for a, b in zip(k[1], key[1]))), (key[0], tuple(key[1])))
            groups.setdefault(key, []).append((r, words))
        for some in groups.values():
            some.sort(key=lambda one: one[1][0].form != "radius")
        for ((view, *_), _), some in sorted(groups.items(), key=lambda g: (not g[0][0][1], -g[1][0][0].r)):
            if not some[0][0].full and all(self.space.says(words[0].row) for _, words in some):
                continue
            circle = on_a_circle([r for r, _ in some], self.rounds) if some[0][0].full else None
            fresh = False
            for r, words in some:
                for w in words:
                    fresh |= self.space.add(w.row)
            if not fresh and not some[0][0].full:
                continue
            if circle:
                hub, far = circle
                b, c = [a for a in range(3) if a != hub.axis]
                self.space.at.setdefault(("bolt circle", len(self.notes)), len(self.space.at))
                self.space.scale = np.append(self.space.scale, 1.0)
                self.space.basis = np.hstack([self.space.basis, np.zeros((len(self.space.basis), 1))])
                name = ("bolt circle", len(self.notes))
                self.space.add({name: 1.0})
                for row in circle_rows(hub, [r for r, _ in some], far, name, b, c):
                    self.space.add(row)
                    self.ties.append(row)
                circle = {"hub": hub, "far": far, "name": name}
            if view not in self.views:
                self.views.append(view)
            self.notes.append({"view": view, "rounds": [r for r, _ in some], "words": [words for _, words in some], "circle": circle})

    def _open_side(self, r):
        """(cost, view) of the view that shows this round best, or None."""
        best = None
        for name in VIEWS:
            if axis_in(name, EYE)[0] != r.axis:
                continue
            spot = self.spot(name, r.at)
            seen = [arc[4] for arc in self.view(name).arcs if math.dist(arc[0], spot) < NEAR and abs(arc[1] - r.r) < NEAR]
            if seen:
                cost = COST[name] + ANOTHER * (name not in self.views) + HIDDEN * (not any(seen))
                best = min(best or (99, ""), (cost, name))
        return best

    @staticmethod
    def spot(view, p):
        return tuple(sign * p[a] for a, sign in (axis_in(view, RIGHT), axis_in(view, UP)))

    def _diameter(self, r):
        """A diameter of a turned part stands on its side view, across the axis."""
        middle = self.part.box[2] / 2
        found = self._length(2, middle - r.r, middle + r.r, "front", True)
        if not found:
            raise LeftOut("a diameter that no line of the side view shows")
        if self._take(found[1], {r.name: 2.0}):
            found[1]["faces"] = [r]
            found[1]["span"] = (r.low, r.high)

    # --- slopes and roundings

    def _slopes(self):
        """A slope with a plain angle gets the angle, once for each; its place and all other slopes follow from corners."""
        self._chamfers()
        for f in self.part.faces:
            if f.kind != "plane" or f.axis is not None or len(f.flat) != 1 or self.space.says({f.own["rot0"]: 1.0}):
                continue
            eye = f.flat[0]
            turn = math.degrees(math.acos(min(1.0, abs(f.along[[a for a in range(3) if a != eye][0]]))))
            if abs(turn * 2 - round(turn * 2)) > 0.002 or not self._slope_line(f):
                continue
            b = [a for a in range(3) if a != eye][0]
            sine = math.sqrt(1 - f.along[b] ** 2)
            sign = math.copysign(1, f.along[b])
            row = {f.own["rot0"]: math.degrees(sign * f.ways[0][b] / sine)}
            view, line = self._slope_line(f)
            if self.space.add(row):
                self.angles.append({"view": view, "line": line, "value": round(turn * 2) / 2, "row": row, "axis": b, "face": f})
        for f in sorted(self.part.faces, key=lambda f: -f.area):
            if f.own and (f.kind == "cone" or f.kind == "plane" and f.axis is None):
                for p in [p for p, faces in self.part.corners.items() if f in faces]:
                    for axis in range(3):
                        if self.space.says({f.own["off" if f.kind == "plane" else "high"]: 1.0}) and self.space.says({f.own["rot0" if f.kind == "plane" else "tan"]: 1.0}):
                            break
                        row = self.part.corner(p, axis)
                        if row:
                            self._place(axis, p[axis], row)

    def _chamfers(self):
        """Short slopes of 45 degrees: one note such as "4X .05 X 45" for all of one length in one view."""
        groups = {}
        for f in self.part.faces:
            if f.kind != "plane" or f.axis is not None or len(f.flat) != 1 or abs(abs(f.along).max() - math.sqrt(0.5)) > 1e-5:
                continue
            found = self._slope_line(f)
            if not found or abs(found[1][0][0] - found[1][1][0]) > BEVEL * max(self.part.box):
                continue
            view, (a, b) = found
            axis = axis_in(view, RIGHT)[0]
            rows = [self.part.corner(p, axis) for spot in (a, b) for p in [next((p for p, faces in self.part.corners.items() if f in faces and math.dist(self.spot(view, p), spot) < NEAR), None)] if p]
            if len(rows) == 2 and None not in rows:
                sign = math.copysign(1, (b[0] - a[0]) * axis_in(view, RIGHT)[1])
                leg = abs(a[0] - b[0])
                key = next((k for k in groups if k[0] == view and abs(k[1] - leg) < SAME), (view, leg))
                groups.setdefault(key, []).append((f, (a, b), plus((sign, rows[1]), (-sign, rows[0]))))
        for (view, leg), some in groups.items():
            fresh = False
            for f, _, row in some:
                fresh |= self.space.add({f.own["rot0"]: 1.0})
                fresh |= self.space.add(row)
            if fresh:
                self.bevels.append({"view": view, "value": leg, "lines": [line for _, line, _ in some]})

    def _slope_line(self, f):
        """The view that shows a slope as a line, and the line."""
        for name in sorted(VIEWS, key=lambda n: (n not in self.views, COST[n])):
            if axis_in(name, EYE)[0] != f.flat[0]:
                continue
            n = np.array(self.spot(name, f.along))
            off = float(np.dot(n, self.spot(name, f.at)))
            for a, b, seen, _ in self.view(name).lines:
                if seen and abs(np.dot(n, a) - off) < NEAR and abs(np.dot(n, b) - off) < NEAR and math.dist(a, b) > 0.5:
                    return name, (a, b)
        return None

    def _roundings(self):
        """The roundings that no view shows as an arc get one note, when they have one size."""
        for out, words in ((-1, "ALL FILLETS"), (1, "ALL ROUNDS")):
            left = [f for f in self.part.faces if f.kind in ("ring", "cylinder", "sphere") and f.out == out and not self.space.says({f.own["r"]: 1.0})]
            left = [f for f in left if f.kind != "cylinder" or f.turn < 3.3]
            joined = {f.index for a, b, _ in self.part.joints for f in (a, b)}
            if any(f.kind == "cylinder" and f.axis is None and (f.index not in joined or sum(g.turn for g in left if g.own["r"] == f.own["r"]) > ROUND) for f in left):
                raise LeftOut("a hole or a round cut that runs aslant")
            if len({round(f.r, 2) for f in left}) > 1:
                self._ring_notes(left)
                left = [f for f in left if not self.space.says({f.own["r"]: 1.0})]
            sizes = {round(f.r, 2) for f in left}
            if not left:
                continue
            if len(sizes) > 1:
                raise LeftOut("roundings of several sizes that no view shows as an arc")
            for f in left:
                self.space.add({f.own["r"]: 1.0})
            self.general.append({"words": words, "value": left[0].r, "out": out, "names": sorted({f.own["r"] for f in left}, key=str)})

    def _ring_notes(self, faces):
        """A fillet round a boss is an arc in a view from the side: there its radius stands."""
        for r in sorted({round(f.r, 2) for f in faces if f.kind == "ring" and f.axis is not None}):
            mine = [f for f in faces if f.kind == "ring" and f.axis is not None and abs(f.r - r) < 0.01]
            best = None
            for f in mine:
                for name in self.views:
                    found = self.ring_arc(name, f)
                    if found and (best is None or COST[name] < best[0]):
                        best = COST[name], name, found
            if best:
                for f in mine:
                    self.space.add({f.own["r"]: 1.0})
                self.rings.append({"view": best[1], "arc": best[2], "value": mine[0].r, "count": len({f.own["r"] for f in mine})})

    def ring_arc(self, name, f):
        """The open arc that a ring shows in a view from its side, or None."""
        if axis_in(name, EYE)[0] == f.axis:
            return None
        spot, i = self.spot(name, f.at), 0 if axis_in(name, UP)[0] == f.axis else 1
        for arc in self.view(name).arcs:
            if arc[4] and abs(arc[1] - f.r) < 0.01 and abs(arc[0][1 - i] - spot[1 - i]) < 0.01 and abs(abs(arc[0][i] - spot[i]) - f.R) < 0.01:
                return arc
        return None

    def _why(self):
        """What is still free, in words."""
        kinds = {}
        for f in self.part.faces:
            if any(not self.space.says({name: 1.0}) for name in f.own.values()):
                what = f.kind if f.kind != "plane" or f.axis is not None else "slope"
                what += " aslant" if f.kind in ("cylinder", "cone", "ring") and f.axis is None else ""
                kinds[what] = kinds.get(what, 0) + 1
        words = {"plane": "a step that no view shows clearly", "slope": "a slanted face", "cylinder": "a round whose place no view shows", "cylinder aslant": "a hole or rounding that runs aslant",
                 "cone": "a cone cut by others", "ring": "a ring face", "sphere": "a ball face", "cone aslant": "a cone that lies aslant", "ring aslant": "a ring that lies aslant"}
        return "no size fits: " + words[max(kinds, key=kinds.get)] if kinds else "no size fits"

    def _views_that_show_all(self):
        """A slope or a rounding is known as such only where it is seen from its end."""
        for f in self.part.faces:
            axis = f.flat[0] if f.kind == "plane" and f.axis is None and f.flat else f.axis if f.kind == "cylinder" and f.axis is not None and f.turn < 3.3 else None
            if axis is not None and f.area > 1.0 and all(axis_in(v, EYE)[0] != axis for v in self.views):
                self.views.append(min((v for v in VIEWS if axis_in(v, EYE)[0] == axis), key=COST.get))
        used = {one["view"] for one in (*self.lengths, *self.notes, *self.angles, *self.bevels, *self.rings)}
        needed = lambda v: v in used or v == "front" or all(axis_in(v, EYE)[0] != axis_in(w, EYE)[0] for w in self.views if w != v) and len(self.views) <= 3
        self.views = [v for v in self.views if needed(v)]
        if len(self.views) == 1:
            holes = [r for r in self.rounds if r.axis == 0]
            self.views.append("right" if self.turned and (holes or True) else "above")


def circle_rows(hub, some, far, name, b, c):
    """Rounds that stand evenly on a circle: each keeps its angle, and has the distance of the circle from the hub."""
    rows = []
    for r in some:
        way = [(r.at[a] - hub.at[a]) / far for a in (b, c)]
        for a, w in zip((b, c), way):
            row = plus((1, {r.faces[0].own[f"c{a}"]: 1.0}), (-1, {hub.faces[0].own[f"c{a}"]: 1.0}), (-w, {name: 1.0}))
            rows.append(row)
    return rows


__all__ = ["Plan", "Space", "circle_rows"]
