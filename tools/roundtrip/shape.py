"""A STEP file as plain geometry in the frame of its sheet, and the reasons why a part is left out (#8). Faces, edges
and the lines of each view come from solidcraft-cli's own commands; nothing here reads the STEP text. Original code."""

import math

from cad import run
from family import sides_of

EPS = 1e-5  # mm
SAME_VIEW = 2e-3  # mm of the part: two lines of a view nearer than this are at one place
MOST_FACES = 80
# How each view sees the sheet's frame (x to the right, y up, z to the eye in the front view): for the paper's
# x and y the axis and its sign, and the axis that points to the eye. Third-angle projection.
VIEWS = {
    "front": ((0, 1), (1, 1), (2, 1)),
    "above": ((0, 1), (2, -1), (1, 1)),
    "right": ((2, -1), (1, 1), (0, 1)),
    "left": ((2, 1), (1, 1), (0, -1)),
    "below": ((0, 1), (2, 1), (1, -1)),
}


class LeftOut(Exception):
    """A part that gets no drawing. The text is the reason that is counted; it never names the part."""


def cross(a, b):
    return [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]


def dot(a, b):
    return sum(p * q for p, q in zip(a, b))


def turned(frame, p):
    """A point or a direction of the file in the frame of the sheet."""
    return [dot(row, p) for row in frame]


def axis_of(d):
    """(axis, sign) of a direction along x, y or z, or None."""
    for i in range(3):
        if abs(abs(d[i]) - 1) < 1e-7:
            return i, 1 if d[i] > 0 else -1
    return None


class Gaps:
    """What a part has that its sheet will not say. Strict: the first gap leaves the part out. Else the gaps are
    collected, the sheet gets the sizes that can be given, and nobody may say that it fixes the part."""

    def __init__(self, strict=True):
        self.strict, self.found = strict, []

    def miss(self, why):
        if self.strict:
            raise LeftOut(why)
        if why not in self.found:
            self.found.append(why)


def survey(path, gaps):
    """What a part is made of, or LeftOut. The first look: one body, only planes, cylinders and cones, not too much."""
    measure = run([("inspect.measure", {})], start=path)[0]
    bodies = measure["bodies"]
    if len(bodies) != 1:
        raise LeftOut("no solid body" if not bodies else "more than one body")
    body = bodies[0]
    if not body.get("closed") or not body.get("volume_mm3"):
        raise LeftOut("the body is not closed")
    kinds = body["face_types"]
    odd = sorted(k for k, n in kinds.items() if n and k not in ("plane", "cylinder", "cone"))
    if odd:
        gaps.miss("free, ball or ring faces")
    if body["faces"] > MOST_FACES:
        gaps.miss(f"more than {MOST_FACES} faces")
    return body


class Shape:
    """One body: `faces`, `edges` and `views` in the frame of the sheet, and `box`, volume and name."""

    def __init__(self, path, body, frame, gaps):
        self.path, self.body, self.frame, self.gaps = path, body["name"], frame, gaps
        self.volume = body["volume_mm3"]
        steps = [("model.faces", {"body": self.body}), ("model.edges", {"body": self.body})]
        for right, up, eye in VIEWS.values():
            steps.append(("drawing.view.snapshot", {
                "view": {"direction": [-eye[1] * c for c in frame[eye[0]]], "up": [up[1] * c for c in frame[up[0]]]},
                "scale": "1:1", "visual_style": "visible_hidden", "tangent_edges": "show"}))
        faces, edges, *shots = run(steps, start=path)
        self.faces = {f["index"]: self._face(f) for f in faces["faces"]}
        self.edges = {}
        called = {f["name"]: f["index"] for f in faces["faces"]}
        for e in edges["edges"]:
            sides = sides_of(e, called)
            self.edges[e["index"]] = {"ends": [turned(frame, e["start"]), turned(frame, e["end"])], "mid": turned(frame, e["mid"]), "sides": sides, "long": e["length"]}
        self.views = {name: self._view(shot) for name, shot in zip(VIEWS, shots)}
        points = [p for e in self.edges.values() for p in e["ends"]]
        lows, highs = [min(p[i] for p in points) for i in range(3)], [max(p[i] for p in points) for i in range(3)]
        for name, (right, up, _) in VIEWS.items():
            for (axis, _), values in ((right, 0), (up, 1)):
                spans = [q[values] * VIEWS[name][values][1] for line in self.views[name] for q in line["reach"]]
                lows[axis], highs[axis] = min([lows[axis], *spans]), max([highs[axis], *spans])
        self.box = (lows, highs)
        self.circles = self._circles()

    def _face(self, f):
        if not f.get("point"):
            self.gaps.miss("a face without a place")
            return {"kind": "unknown", "area": f["area"], "point": [0.0, 0.0, 0.0]}
        out = {"kind": f["surface_type"], "area": f["area"], "point": turned(self.frame, f["point"])}
        if f.get("plane_normal"):
            out["normal"] = turned(self.frame, f["plane_normal"])
        elif out["kind"] == "plane":
            out["kind"] = "unknown"
            self.gaps.miss("a flat face without a direction")
        round_part = f.get("cylinder") or f.get("cone")
        if round_part:
            out["axis"] = turned(self.frame, round_part["axis"])
            out["origin"] = turned(self.frame, round_part.get("origin") or round_part.get("apex"))
            out["radius"] = round_part.get("radius")
        return out

    def _view(self, shot):
        """The lines of a view in the view's own millimetres of the part, each with its edge and what is seen of it."""
        (ox, oy), (lx, ly) = shot["boundary_mm"]["min"], shot["extents"]["min"]
        place = lambda p: (p[0] - ox + lx, p[1] - oy + ly)
        out = []
        for line in shot["lines"]:
            source = line["source"]
            for piece in line["pieces"]:
                for step in piece["path"]:
                    item = {"edge": source.get("edge"), "face": source.get("face"), "seen": piece["visibility"] == "visible", "tangent": bool(source.get("tangent"))}
                    if step["type"] == "line":
                        item["reach"] = item["line"] = (place(step["a"]), place(step["b"]))
                    else:
                        (cx, cy), r = place(step["center"]), step["radius"]
                        ends = [(cx + r * math.cos(t), cy + r * math.sin(t)) for t in arc_steps(step["start"], step["sweep"])]
                        item.update(centre=(cx, cy), radius=r, start=step["start"], sweep=step["sweep"], reach=ends)
                    out.append(item)
        return out

    def _circles(self):
        """Each round edge that a view sees as a circle or an arc: {edge: (axis, centre, radius, sweep)}."""
        out = {}
        for name, lines in self.views.items():
            (ra, rs), (ua, us), (axis, _) = VIEWS[name]
            for line in lines:
                if "centre" not in line or line["edge"] is None:
                    continue
                centre = [0.0, 0.0, 0.0]
                centre[ra], centre[ua] = line["centre"][0] * rs, line["centre"][1] * us
                centre[axis] = self.edges[line["edge"]]["ends"][0][axis]
                sweeps = out.setdefault(line["edge"], (axis, centre, line["radius"], {}))[3]
                sweeps[name] = sweeps.get(name, 0) + abs(line["sweep"])
        return {e: (a, c, r, max(s.values())) for e, (a, c, r, s) in out.items()}


def arc_steps(start, sweep):
    """The ends of an arc and its outermost points between them."""
    low, high = sorted((start, start + sweep))
    quarter = math.pi / 2
    inner = [k * quarter for k in range(math.ceil(low / quarter), math.floor(high / quarter) + 1)]
    return [low, *inner, high]


def frame_of(path, body):
    """The three directions of the sheet: the front view shows the most, and the longer side lies across."""
    name = body["name"]
    faces = run([("model.faces", {"body": name})], start=path)[0]["faces"]
    if any(f["surface_type"] == "plane" and not f.get("plane_normal") for f in faces):
        raise LeftOut("a flat face whose direction SolidCraft does not give")
    spin = turning_axis(faces)
    size = [b - a for a, b in zip(body["bbox"]["min"], body["bbox"]["max"])]
    unit = lambda i, s=1: [float(s) if k == i else 0.0 for k in range(3)]
    if spin is not None:
        right = unit(spin)
        up = unit((spin + 1) % 3)
        return [right, up, cross(right, up)], True
    looks = [(i, s) for i in range(3) for s in (1, -1)]
    shots = run([("drawing.view.snapshot", {"view": {"direction": unit(i, -s), "up": unit((i + 1) % 3)}, "scale": "1:1", "visual_style": "visible_hidden"}) for i, s in looks], start=path)
    best = None
    for (i, s), shot in zip(looks, shots):
        round_ones = sum(1 for x in shot["lines"] for p in x["pieces"] if p["visibility"] == "visible" and p["path"][0]["type"] != "line")
        hidden = sum(1 for x in shot["lines"] for p in x["pieces"] if p["visibility"] != "visible")
        j, k = (i + 1) % 3, (i + 2) % 3
        rank = (round_ones - 0.5 * hidden, size[j] * size[k], s)
        if best is None or rank > best[0]:
            best = (rank, i, s)
    _, i, s = best
    j, k = (i + 1) % 3, (i + 2) % 3
    across, other = (j, k) if size[j] >= size[k] else (k, j)
    right, eye = unit(across), unit(i, s)
    return [right, cross(eye, right), eye], False


def turning_axis(faces):
    """The axis of a turned part: every round face goes about one line and every flat one is square to it."""
    round_ones = [f.get("cylinder") or f.get("cone") for f in faces if f["surface_type"] != "plane"]
    if not round_ones or any(r is None for r in round_ones):
        return None
    found = axis_of(round_ones[0]["axis"])
    if not found:
        return None
    axis = found[0]
    first = round_ones[0].get("origin") or round_ones[0]["apex"]
    for r in round_ones:
        o = r.get("origin") or r["apex"]
        if not axis_of(r["axis"]) or axis_of(r["axis"])[0] != axis or any(abs(o[i] - first[i]) > EPS for i in range(3) if i != axis):
            return None
    for f in faces:
        if f["surface_type"] == "plane" and (axis_of(f["plane_normal"]) or (None,))[0] != axis:
            return None
    return axis


def load(path, strict=True):
    """(Shape, turned) of a STEP file, or LeftOut."""
    gaps = Gaps(strict)
    body = survey(path, gaps)
    frame, spin = frame_of(path, body)
    return Shape(path, body, frame, gaps), spin
