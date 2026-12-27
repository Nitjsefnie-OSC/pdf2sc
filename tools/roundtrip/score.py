"""Counts what the reader read against what was set on the sheet (#8): right, right but not joined, wrong, wrongly
joined, missed, invented. The two are paired by their place on the page. Original code."""

import math
import re

NEAR = 1.5  # points
ON = 0.5  # points: this near to a circle is on it
FAR = 30  # points: a reading further from a text is not of that text


def circle(p, q, r):
    """(x, y, radius) through three points, or None."""
    d = 2 * (p[0] * (q[1] - r[1]) + q[0] * (r[1] - p[1]) + r[0] * (p[1] - q[1]))
    if abs(d) < 1e-9:
        return None
    s = [a * a + b * b for a, b in (p, q, r)]
    x = (s[0] * (q[1] - r[1]) + s[1] * (r[1] - p[1]) + s[2] * (p[1] - q[1])) / d
    y = (s[0] * (r[0] - q[0]) + s[1] * (p[0] - r[0]) + s[2] * (q[0] - p[0])) / d
    return x, y, math.dist((x, y), p)


def joined(size, got):
    """Does the reading hold the line or the circle that was measured?"""
    points = got["points"]
    if size["kind"] == "length":
        if len(points) != 2 or len(size["tips"]) != 2:
            return False
        a, b = size["tips"]
        return min(max(math.dist(points[0], a), math.dist(points[1], b)), max(math.dist(points[0], b), math.dist(points[1], a))) < NEAR
    c = circle(*points) if len(points) == 3 else None
    if not c:
        return False
    if size.get("circles"):
        # The circle through three points close together is not exact; then it counts that all of them lie on the right one.
        return any(math.dist(c[:2], o[:2]) < NEAR and abs(c[2] - o[2]) < NEAR or all(abs(math.dist(p, o[:2]) - o[2]) < ON for p in points) for o in size["circles"])
    a, b = size["tips"]
    return math.dist(c[:2], [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2]) < NEAR and abs(c[2] - math.dist(a, b) / 2) < NEAR


def fault(size, got, depth):
    """What is not right about a reading, or ""."""
    if got["value"] is None or abs(got["value"] - size["value"]) > 1e-6:
        return "value"
    if got["kind"] != size["kind"]:
        return "kind"
    if got["count"] != size["count"]:
        return "count"
    if (got["words"] or None) != size["words"] or got["tolerance"]:
        return "words"
    if depth != size["depth"]:
        return "depth"
    if not got["points"]:
        return "not joined"
    return "" if joined(size, got) else "joined wrongly"


def depth_of(note):
    m = re.search(r"\d+(?:\.\d+)?", note["text"] or "")
    return float(m[0]) if m else None


def score(sizes, read):
    """{right, not_joined, wrong, joined_wrongly, missed, invented, faults: [(what, text set, text read)],
    each: [(what, text read)] in the order of the sizes, extra: [(text, place)] of the invented ones, scale}."""
    found = [g for g in read["sizes"] if g["kind"] != "note"]
    notes = [g for g in read["sizes"] if g["kind"] == "note"]
    pairs = sorted((math.dist(s["at"], g["at"]), i, k) for i, s in enumerate(sizes) for k, g in enumerate(found) if math.dist(s["at"], g["at"]) < FAR)
    of, used = {}, set()
    for _, i, k in pairs:
        if i not in of and k not in used:
            of[i] = k
            used.add(k)
    out = {"sizes": len(sizes), "right": 0, "not_joined": 0, "wrong": 0, "joined_wrongly": 0, "missed": 0, "invented": 0, "sure_but_wrong": 0, "faults": [], "each": [], "extra": []}
    for i, s in enumerate(sizes):
        if i not in of:
            out["missed"] += 1
            out["faults"].append(("missed", s["text"], None))
            out["each"].append(("missed", None))
            continue
        g = found[of[i]]
        beside = [depth_of(n) for n in notes if n["about"] == "depth" and math.dist(n["at"], g["at"]) < 1]
        bad = fault(s, g, beside[0] if beside else None)
        g["set"] = i
        slot = {"": "right", "not joined": "not_joined", "joined wrongly": "joined_wrongly"}.get(bad, "wrong")
        out[slot] += 1
        out["each"].append((slot, g["text"]))
        if bad:
            out["faults"].append((bad, s["text"], g["text"]))
        if slot in ("wrong", "joined_wrongly") and offered(g):
            out["sure_but_wrong"] += 1
    for k, g in enumerate(found):
        if k not in used:
            out["invented"] += 1
            out["faults"].append(("invented", None, g["text"]))
            out["extra"].append((g["text"], g["at"]))
            out["sure_but_wrong"] += 1 if offered(g) else 0
    out["scale"] = read["scale"]["state"]
    return out


def offered(g):
    """Would the page offer it with "Confirm all that fit"? The rule of web/page: joined, fitting, 80 % and no look."""
    return bool(g["points"]) and g["fits"] is True and g["sure"] >= 0.8 and not g["look"]
