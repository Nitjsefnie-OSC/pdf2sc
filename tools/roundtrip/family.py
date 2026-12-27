"""One shape in many sizes is one family (#8), so that forty profiles are not forty successes. Two parts are of one family
when their faces meet in the same way: kinds of faces, straight or round edges, inner or outer corners. Sizes, places and
names do not count. The way: every face is told what lies around it, a few times (colour refinement, a textbook way to
compare graphs). Also the rule for the parts that are set aside, which stood here before the first run. Original code."""

import hashlib
import math
import re

ROUNDS = 6
LARGE = 25  # parts: a family with more is large


def short(text):
    return hashlib.sha256(text.encode()).hexdigest()[:16]


def sides_of(edge, called):
    """The indexes of the faces that meet in an edge. Its name holds their names, and ~1, ~2 when they meet more than once.
    The number in a face's name is often its index, but not always."""
    return [called[n] for n in (re.sub(r"~\d+$", "", part) for part in edge["name"].split("|")) if n in called]


def corner(a, b, middle):
    """How two flat faces meet: "in" (material around the corner), "out", or "" when one of them is not flat or not measured."""
    inner = b.get("centroid") or b.get("point")
    if a["surface_type"] != "plane" or b["surface_type"] != "plane" or not a.get("plane_normal") or not inner:
        return ""
    return "in" if sum(n * (p - q) for n, p, q in zip(a["plane_normal"], inner, middle)) > 1e-6 else "out"


def family(faces, edges):
    """The sign of a family for what model.faces and model.edges give of one body."""
    by = {f["index"]: f for f in faces}
    said = {i: f["surface_type"] for i, f in by.items()}
    beside = {i: [] for i in by}
    called = {f["name"]: f["index"] for f in faces}
    for e in edges:
        sides = sides_of(e, called)
        if len(sides) != 2:
            continue
        middle = [(p + q) / 2 for p, q in zip(e["start"], e["end"])]
        straight = math.dist(middle, e["mid"]) < 1e-4 * max(1.0, e["length"]) and math.dist(e["start"], e["end"]) > 1e-9
        a, b = sides
        # Seen from both sides, because the middle of a face with a step can lie on either side of the other face.
        kind = "".join(sorted((corner(by[a], by[b], e["mid"]), corner(by[b], by[a], e["mid"]))))
        beside[a].append((b, f"{'line' if straight else 'round'}{kind}"))
        beside[b].append((a, f"{'line' if straight else 'round'}{kind}"))
    for _ in range(ROUNDS):
        said = {i: short(said[i] + "|" + ",".join(sorted(f"{kind}:{said[k]}" for k, kind in beside[i]))) for i in by}
    return short(",".join(sorted(said.values())))


def one_in_five(text):
    return int(hashlib.sha256(f"pdf2sc round trip, set aside: {text}".encode()).hexdigest(), 16) % 5 == 0


def aside(records, seen=()):
    """{key: "size" or "shape"} for the parts that are set aside for the published score; records: {key: {family, sha}}.
    "size": of a large family one part in five, by the checksum of its file: a known shape in a new size. "shape": of
    the small families one in five, whole, by its sign: a shape that nobody has worked on. `seen`: parts that were
    measured before this rule stood. They are never set aside, nor is a small family that has one."""
    groups = {}
    for key, r in records.items():
        groups.setdefault(r["family"], []).append(key)
    out = {}
    for sign, keys in groups.items():
        if len(keys) > LARGE:
            out.update({k: "size" for k in keys if k not in seen and one_in_five(records[k]["sha"])})
        elif one_in_five(sign) and not any(k in seen for k in keys):
            out.update({k: "shape" for k in keys})
    return out
