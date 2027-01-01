"""Compares what was read and built with what DraftForge says of the sheet (#115). Shares no code with the reader and asks for no data:
test_judge.py has its tests. Original code, no packages.

READING. An annotation with a value is a size; labels, heads and the cells of a table are none. What was read belongs to the
annotation in whose box its middle lies. The size is right when its value, its kind (Ø, R, °, M, chamfer or length) and its count are.
"Marked" is what says something about this one number: a doubt, or that it does not fit its line. That all numbers of a picture
come from a picture is told once for the sheet, and is no mark here.

PART. Right is one body whose volume is within 0.1 % and whose box is within 0.01 mm, wide, deep and high as the sheet has it. Volume and
box do not see a hole in a wrong place, or a part that is the mirror image."""

import math
import re

READ = ("right", "right, marked", "wrong, marked", "wrong", "not found")
BUILT = ("right", "right, marked", "wrong, marked", "wrong", "sketch", "refused")
MARK = "?? check this: "  # plugin/importer/ci/units.py
NO_SIZE = {"table_cell", "table_head", "table", "both_ends", "symmetry_note"}
NUMBER = r"\d+(?:\.\d+)?|\.\d+"
COUNTS = (r"^(\d+)\s?[xX×](?=\s|[A-ZØ])", r"\b(\d+) (?:HOLES|SLOTS|PLACES|PLCS|OFF)\b", r"[\s,](\d+)[xX×]$", r"\S \((\d+)\)")


def is_size(a):
    return bool(a["value"]) and a["kind"] not in ("label", "projection") and a.get("role") not in NO_SIZE


def numbers(text):
    return [float(n) for n in re.findall(NUMBER, text)]


def same(a, b):
    return a is not None and math.isclose(a, b, abs_tol=1e-6)


def kind_of(text, value):
    """What the sign at the number says it is. The first 8 of 8X Ø8 has none, so the next one is looked at too."""
    kinds = []
    for found in re.finditer(NUMBER, text):
        if not same(float(found[0]), value):
            continue
        before, after = text[:found.start()].rstrip().upper(), text[found.end():].lstrip()
        if before.endswith("Ø") or re.search(r"\b[PB]CD$", before):
            return "diameter"
        for sign, kind in (("M", "thread"), ("C", "chamfer"), ("S?R", "radius")):
            if re.search(rf"(?:^|[^A-Z]){sign}$", before):
                return kind
        beveled = re.match(r"[xX×]\s*\d+(?:\.\d+)?\s*°", after)
        kinds.append("chamfer" if beveled else "angle" if after.startswith("°") else "length")
    return kinds[-1] if kinds else None


def count_of(text, value):
    """How often the size is there, as the callout says it: 4X Ø5, Ø5 (4), 4 HOLES Ø5, 1.3 WIDE, 2X. In 2 x 45° the 2 is the size."""
    if kind_of(text, value) == "chamfer" and re.match(r"[\d.]+\s*[xX×]\s*[\d.]+\s*°", text):
        return 1
    return next((int(found[1]) for rule in COUNTS if (found := re.search(rule, text))), 1)


def owners(annotations, readings, wide, high):
    """{number of a reading: number of the annotation in whose box it stands}. Half a line around the box is its own too. A callout that
    the set writes in two lines has a box for the first one only, so what stands below it is its own when it shares a number."""
    out = {}
    for i, r in enumerate(readings):
        if not r["corners"]:
            continue
        x, y = (sum(p[k] for p in r["corners"]) / len(r["corners"]) * long for k, long in ((0, wide), (1, high)))
        near = []
        for j, a in enumerate(annotations):
            left, top, right, low = a["text_box"]
            line = min(right - left, low - top) / (a["text"].count("\n") + 1)
            below = 2 * line if set(numbers(r["text"])) & set(numbers(a["text"])) else line / 2
            if left - line / 2 <= x <= right + line / 2 and top - line / 2 <= y <= low + below:
                near.append((math.hypot(x - (left + right) / 2, y - (top + low) / 2), j))
        if near:
            out[i] = min(near)[1]
    return out


def is_marked(r):
    return bool(r["doubts"]) or r.get("fits") is False


def is_right(a, r):
    """One reading against one annotation."""
    text, value = a["text"], a["value"]
    kind, count = kind_of(text, value), count_of(text, value)
    if "value" not in r:  # a note: a thread, a depth, a chamfer, and 6X 40°, whose count stays in its text
        return kind_of(r["text"], value) == kind and count in (r["count"], count_of(r["text"], value))
    if r["count"] != count and not any(count_of("x " + w, value) == count for w in r["words"]):
        return False
    if same(r["value"], value):
        # M8 on a dimension of a thread is its diameter, and a chamfer is a length with an angle beside it.
        return kind in (None, r["kind"]) or (kind, r["kind"]) in (("thread", "diameter"), ("chamfer", "length"))
    return any(value in numbers(w) for w in r["words"])


def more_of(a, its):
    """The other numbers of a callout (a depth, a counterbore, a pitch) that no reading at its place has."""
    left = [n for n in numbers(a["text"]) if not same(n, a["value"])]
    for r in its:
        for n in [r.get("value"), float(r["count"]), *(m for w in (r["text"], *r.get("words", ())) for m in numbers(w))]:
            if n in left:
                left.remove(n)
    return [n for n in left if n != count_of(a["text"], a["value"])]


def numbers_of(r):
    """The numbers that one reading says. A word that only repeats its text is not counted twice."""
    said = [n for w in (r["text"], *(w for w in r.get("words", ()) if w != r["text"])) for n in numbers(w)]
    value = r.get("value")
    return said if value is None or any(same(n, value) for n in said) else [value, *said]


def lost_of(a, its):
    """[[a number that no reading has, is that marked]]. The mark is that of the reading that should have it: the one with the number
    before it in the callout, else with the one after it. A mark at the Ø says nothing of the depth beside it."""
    written = numbers(a["text"])

    def marked(at):
        for n in written[:at][::-1] + written[at + 1:]:
            if having := [r for r in its if n in numbers_of(r)]:
                return all(map(is_marked, having))
        return all(map(is_marked, its))

    return [[n, all(marked(at) for at, m in enumerate(written) if m == n)] for n in more_of(a, its)]


def too_many(a, its):
    """[[text, its numbers that the callout does not have or has less often, is this reading marked]], also beside a right reading."""
    left, count, out = numbers(a["text"]), count_of(a["text"], a["value"]), []
    for r in sorted(its, key=lambda r: not is_right(a, r)):  # the right one takes its numbers first
        more = []
        for n in numbers_of(r):
            if n in left:
                left.remove(n)
            else:
                more.append(n)
        if r["count"] not in (1, count):
            more.append(float(r["count"]))
        if more:
            out.append([r["text"], more, is_marked(r)])
    return out


def reading(meta, read):
    """(the verdict for each size of the sheet, with what was read there; what was read where the sheet has no size)"""
    wide, high, annotations = meta["drawing"]["image"]["width"], meta["drawing"]["image"]["height"], meta["annotations"]
    readings = read.get("sizes", []) + read.get("notes", [])
    owner = owners(annotations, readings, wide, high)
    unused = [re.sub(r"\s", "", text) for text, _ in read.get("left", [])]
    verdicts = []
    for j, a in enumerate(annotations):
        if not is_size(a):
            continue
        its = [r for i, r in enumerate(readings) if owner.get(i) == j]
        right = [r for r in its if is_right(a, r)]
        now = "not found"
        if its:
            now = ("right" if right else "wrong") + (", marked" if all(map(is_marked, right or its)) else "")
        verdicts.append({
            "kind": kind_of(a["text"], a["value"]) or a["kind"], "text": a["text"], "now": now,
            "said": any(re.sub(r"\s", "", line) in unused for line in a["text"].split("\n")),
            "lost": lost_of(a, its) if right else [], "more": too_many(a, its),
            "read": [[r["text"], r.get("value"), r["count"], r.get("words", []), r["doubts"]] for r in its],
        })
    invented = [{"text": r["text"], "marked": is_marked(r), "other": i in owner} for i, r in enumerate(readings)
                if numbers(r["text"]) and not (i in owner and is_size(annotations[owner[i]]))]
    return verdicts, invented


def differs(meta, part):
    """What is not as it should be, in words; nothing when the part is right."""
    if len(part["bodies"]) != 1:
        return f"{len(part['bodies'])} bodies"
    (body,), check = part["bodies"], meta["check"]
    box = [b - a for a, b in zip(body["low"], body["high"])]
    right = [check["bbox_mm"][i + 3] - check["bbox_mm"][i] for i in range(3)]
    volume = body["volume"] / check["volume_mm3"] - 1
    out = []
    if any(abs(a - b) > 0.01 for a, b in zip(box, right)):
        turned = all(abs(a - b) <= 0.01 for a, b in zip(sorted(box), sorted(right)))
        out.append("turned" if turned else "box " + " x ".join(f"{v:.2f}" for v in box) + ", not " + " x ".join(f"{v:.2f}" for v in right))
    if abs(volume) > 0.001:
        out.append(f"volume {100 * volume:+.2f} %")
    return ", ".join(out)
