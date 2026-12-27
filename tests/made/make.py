"""Draws one made-up part of known size three times (#4): as it should be, with a dimension left out, and with one that
does not add up. web/tests/worse.mjs makes the bad pictures of the first one: turned, blurred, with coffee stains.
truth.json is written beside the drawings. Original code, no packages; it draws with tests/drawings/pen.py.
Usage: python3 -I tests/made/make.py [folder]   (default: the folder of this file)
"""

import importlib.util
import json
import pathlib
import sys

sys.dont_write_bytecode = True

HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("pen", HERE.parent / "drawings/pen.py")
pen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pen)

# The part, in millimeters: a plate with two holes and a step at its right end.
LONG, WIDE, THICK, STEP, HOLE = 120, 60, 16, 30, 11
FIRST, SECOND, UP = 25, 80, 30


def draw(leave_out=None, wrong=None):
    """`leave_out`: the name of a dimension that is not drawn. `wrong`: {name: the number that is written instead}."""
    s = pen.Sheet(842, 595, pen.MM, 1.0, words="gap").view(130, 280)
    wrong = wrong or {}

    def across(name, a, b, off, value, **look):
        if name != leave_out:
            says = wrong.get(name, value)
            s.across(a, b, off, str(says), says, fits=says == value, **look)

    s.edge([(0, 0), (LONG, 0), (LONG, WIDE), (0, WIDE)], close=True)
    s.edge([(LONG - STEP, 0), (LONG - STEP, WIDE)])
    for x in (FIRST, SECOND):
        s.hole(x, UP, HOLE)
    across("whole length", (0, 0), (LONG, 0), -58, LONG)
    across("first hole", (0, 0), (FIRST, 0), -30, FIRST)
    across("between the holes", (FIRST, 0), (SECOND, 0), -30, SECOND - FIRST)
    across("last hole to the end", (SECOND, 0), (LONG, 0), -30, LONG - SECOND)
    across("width", (0, 0), (0, WIDE), 60, WIDE)
    across("height of the holes", (0, 0), (0, UP), 32, UP)
    s.leader(SECOND, UP, HOLE / 2, 60, 24, f"2X \u00d8{HOLE}", HOLE, count=2, drop=70)
    s.view(130, 120)
    s.edge([(0, 0), (LONG, 0), (LONG, THICK / 2), (LONG - STEP, THICK / 2), (LONG - STEP, THICK), (0, THICK)], close=True)
    across("thickness", (0, 0), (0, THICK), 32, THICK)
    across("height of the step", (LONG, THICK / 2), (LONG, 0), 40, THICK // 2, narrow=True)
    across("length of the step", (LONG - STEP, 0), (LONG, 0), -30, STEP)
    s.frame([("TITLE", "STEP PLATE"), ("SCALE", "1:1"), ("DIMENSIONS IN", "MILLIMETERS"), ("DRAWN", "BY A SCRIPT 2026")])
    return s


SHEETS = {
    "clean": (draw, "The part as it should be.", []),
    "missing": (lambda: draw(leave_out="between the holes"), "The same without one dimension.", ["The distance between the two holes, 55, is not on the sheet. It follows from the others: 120 - 25 - 40."]),
    "not-adding-up": (lambda: draw(wrong={"between the holes": 57}), "The same, but the row of sizes is longer than the part.", ["25 + 57 + 40 is 122, and the whole length says 120. The line under 57 is 55 long."]),
}


def main():
    folder = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    folder.mkdir(parents=True, exist_ok=True)
    truth = {}
    for name, (make, about, still_open) in SHEETS.items():
        s = make()
        (folder / f"{name}.pdf").write_bytes(s.pdf())
        truth[name] = {"file": f"{name}.pdf", "page": 1, "about": about, "unit": "mm", "open": still_open, "sizes": s.sizes}
    lines = []
    for name, t in truth.items():
        head = ", ".join(f"{json.dumps(k)}: {json.dumps(v)}" for k, v in t.items() if k != "sizes")
        lines.append(f"{json.dumps(name)}: {{{head}, \"sizes\": [\n" + ",\n".join("  " + json.dumps(x) for x in t["sizes"]) + "\n]}")
    (folder / "truth.json").write_text("{\n" + ",\n".join(lines) + "\n}\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
