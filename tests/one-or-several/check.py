"""Do the sheets of this folder show parts that can exist (#360)? Each true part (parts.py) is projected into its views and
compared with the lines that the stored PDF draws; the places of the views, the number of parts and a parts list too.
What contradicts must stand in truth.json under "meant" with its reason, and what stands there must be found.
Provenance: original code, no packages.
Usage: python3 -I tests/one-or-several/check.py [name of a sheet ...]
"""

import json
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from parts import PICTURES, SHEETS  # noqa: E402
from project import MM, away, dots, drawn, edges, pieces_of  # noqa: E402

FULL, NONE = "a full line where no edge is seen", "strokes where there is no edge"
SEEN, HIDDEN = "a seen edge is not drawn", "a hidden edge is not drawn"
FEW = 3  # places; less is the corner of two lines


def seen_from(one, parts):
    """The edges of a view in its own mm: seen, hidden."""
    if one["part"] is None:  # parts put together: their outside, each hole filled by the part in it
        part = [s for p in parts for s in p if s[0] == "+"]
    else:
        part = list(parts[one["part"]])
    if "cut" in one:
        part.append(("-", one["cut"]))
    found = edges(part, one["side"])
    if "window" in one:
        u0, v0, u1, v1 = one["window"]
        found = [[(u - u0, v - v0) for u, v in some if u0 < u < u1 and v0 - 0.1 < v < v1] for some in found]
    if "gap" in one:
        a, b, out = one["gap"]
        found = [[(u if u < a else u - out, v) for u, v in some if u < a or u > b + out] for some in found]
    return found


def lines_of(one, strokes, seen):
    """Takes the lines that stand in this view out of `strokes`: full and in strokes, as places in mm of the view."""
    (x, y), scale = one["at"], one.get("scale", 1) * MM
    us, vs = zip(*seen)
    low, high = (min(us) - 1, min(vs) - 1), (max(us) + 1, max(vs) + 1)
    lines = [], []
    for stroke in list(strokes):
        dashed, points = stroke
        own = [((a - x) / scale, (b - y) / scale) for a, b in points]
        if not all(low[0] <= u <= high[0] and low[1] <= v <= high[1] for u, v in own):
            continue
        strokes.remove(stroke)
        if "gap" in one and any(all(abs(u - end) < 2.5 for u, _ in own) for end in one["gap"][:2]):
            continue  # the zigzag of a broken view
        lines[dashed].extend(dots(own))
    return lines


def places(views, words):
    """Which views do not stand where first or third angle wants them, beside the front view of their part."""
    angle = next((w.split()[0] for *_, w in words if w.endswith(" ANGLE")), None)
    out = []
    for n, one in enumerate(views, 1):
        front = next((v for v in views if v["part"] == one["part"] and v["side"] == "front"), one)
        if one["side"] == "front" or front is one:
            continue
        (x, y), (x0, y0) = one["at"], front["at"]
        across, along = (x - x0, y - y0) if one["side"] == "top" else (y - y0, x - x0)
        third = along < 0 if one["side"] == "left" else along > 0
        if abs(across) > 0.5:
            out.append((n, "out of line with the front view"))
        if angle and third != (angle == "THIRD"):
            out.append((n, "at the wrong side of the front view"))
    return out


def listed(words):
    """How many pieces a parts list asks for, or None."""
    head = next((w for w in words if w[2] == "QTY"), None)
    return head and sum(int(w) for x, y, w in words if abs(x - head[0]) < 1 and y < head[1] and w.isdigit())


def faults(parts, views, path, picture=None):
    """All contradictions between the parts and the sheet, as (number of the view or 0 for the sheet, what)."""
    strokes, words = drawn(path)
    out = [(0, "a part falls into pieces") for p in parts if pieces_of(p) != 1]
    if (count := listed(words)) not in (None, len(parts)):
        out.append((0, f"the parts list asks for {count} pieces and {len(parts)} are drawn"))
    out += places(views, words)
    if picture:
        strokes = [s for s in strokes if not all(x > picture[0] and y > picture[1] for x, y in s[1])]
    for n, one in enumerate(views, 1):
        seen, hidden = seen_from(one, parts)
        full, dashed = lines_of(one, strokes, seen)
        compared = [(FULL, away(full, seen)), (NONE, away(dashed, seen + hidden)), (SEEN, away(seen, full))]
        if "cut" not in one:  # a section leaves hidden edges out
            compared.append((HIDDEN, away(hidden, full + dashed)))
        out += [(n, what) for what, left in compared if len(left) >= FEW]
    if strokes:
        out.append((0, f"{len(strokes)} lines belong to no view"))
    return out


def check(name, true):
    """What is wrong with a sheet: contradictions that truth.json does not name, or names in vain; and how many are meant."""
    readings = SHEETS[name] if isinstance(SHEETS[name], dict) else {None: SHEETS[name]}
    found, wrong = set(), []
    for reading, (parts, views) in readings.items():
        found |= {(reading, *f) for f in faults(parts, views, HERE / f"{name}.pdf", PICTURES.get(name))}
        if len(views) != true["views"]:
            wrong.append(f"{len(views)} views, truth.json says {true['views']}")
        own = [[n for n, v in enumerate(views, 1) if v["part"] in (i, None)] for i in range(len(parts))]
        if reading is None and (len(parts), own) != (true["parts"], true["part_views"]):
            wrong.append(f"the views of the parts are {own}, truth.json says {true['part_views']}")
    meant = {(m.get("reading"), m["view"], m["what"]) for m in true.get("meant", []) if m["why"]}
    wrong += [f"not meant: {f}" for f in sorted(found - meant, key=str)]
    wrong += [f"meant, but not there: {f}" for f in sorted(meant - found, key=str)]
    return wrong, len(found & meant)


def main():
    truth = json.loads((HERE / "truth.json").read_text(encoding="utf-8"))
    if set(truth) != set(SHEETS):
        raise SystemExit(f"truth.json and parts.py differ: {set(truth) ^ set(SHEETS)}")
    names = sys.argv[1:] or sorted(truth)
    bad = meant = 0
    for name in names:
        wrong, known = check(name, truth[name])
        meant += known
        bad += bool(wrong)
        for w in wrong:
            print(f"{name}: {w}")
    print(f"{len(names)} sheets, {bad} with a contradiction that is not meant; {meant} contradictions are meant")
    sys.exit(bool(bad))


if __name__ == "__main__":
    main()
