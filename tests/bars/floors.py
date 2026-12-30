"""Made-up blocks with a cut corner that is hardly seen on the paper, a hole without a depth, and hidden lines that the file has as single
strokes (#78, #201). On a blind one the floor of the hole is hidden too: it may never come out as a hole that goes through.

python3 -I tests/bars/floors.py <folder> [name ...]        the first 40, or these; each with its .truth.json

A name says all: blind-17 is a block by chance with the seed 17, whose hole has a floor; through-17 is the same block with a hole that goes
through. Each third block has a round corner that is drawn in strokes as well. All parts are made up; none is a real part. Original code;
draws with tests/drawings/pen.py.
"""

import json
import math
import pathlib
import random
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "drawings")]
import pen  # noqa: E402

KINDS = ("blind", "through")
SCALES = (("1:2", 0.5), ("1:1", 1.0), ("2:1", 2.0))
HIDDEN = 0.6  # points: the width of the pen that draws the hidden lines and nothing else (the title block has 0.5)


def names(many):
    return [f"{kind}-{seed}" for seed in range(many) for kind in KINDS]


def strokes(s, a, b, dash, gap):
    """A hidden line from place to place, each dash a line of its own. It begins and ends with a dash."""
    (x1, y1), (x2, y2) = s.at(*a), s.at(*b)
    long = math.hypot(x2 - x1, y2 - y1)
    n = max(3, round((long + gap) / (dash + gap)))
    each = (long - (n - 1) * gap) / n
    for i in range(n):
        low, high = [(i * (each + gap) + more) / long for more in (0, each)]
        s.line(x1 + (x2 - x1) * low, y1 + (y2 - y1) * low, x1 + (x2 - x1) * high, y1 + (y2 - y1) * high, HIDDEN)


def outline(long, high, r):
    """The front view: a box, or one whose lower right corner is a round in strokes of 6 degrees."""
    if not r:
        return [(0, 0), (long, 0), (long, high), (0, high)]
    turn = [math.radians(6 * i - 90) for i in range(16)]
    return [(0, 0), *((long - r + r * math.cos(t), r + r * math.sin(t)) for t in turn), (long, high), (0, high)]


def block(name):
    """(the sheet, its truth)"""
    kind, seed = name.split("-")
    by = random.Random(int(seed))
    said, times = by.choice(SCALES)
    s = pen.Sheet(scale=times, size=9)
    k = s.unit
    whole = lambda low, high: round(by.uniform(low, high) / k)  # between so many points of the paper
    long, deep, high = whole(170, 230), whole(80, 110), whole(80, 110)
    # The corner is cut off along the whole block. Between 0.05 and 0.5 points: less than the builder takes as one place.
    cut = max(0.05, round(by.uniform(0.05, 0.5) / k, 2))
    wide = whole(14, 26)
    x, y = whole(40, 100), whole(35, 45)
    floor = round(high * by.uniform(0.3, 0.7))
    r = whole(24, 40) if int(seed) % 3 == 0 else 0
    dash, gap = by.uniform(3.5, 6), by.uniform(1.5, 3)
    s.frame([("TITLE", "BLOCK"), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", said), ("PROJECTION", "THIRD ANGLE")],
            notes=("MADE UP. NO REAL PART.",))
    front, above, right = (130, 230), (130, 230 + high * k + 70), (130 + long * k + 110, 230)

    def hole(at, ends):
        """Its walls and its floor where they are hidden, `at` its middle."""
        for side in (-wide / 2, wide / 2):
            strokes(s, (at + side, ends[1]), (at + side, ends[0]), dash, gap)
        if kind == "blind":
            strokes(s, (at - wide / 2, ends[0]), (at + wide / 2, ends[0]), dash, gap)

    ends = (floor if kind == "blind" else 0, high)
    s.view(*front)
    s.edge(outline(long, high, r), close=True)
    s.edge([(0, high - cut), (long, high - cut)])
    hole(x, ends)
    s.across((0, 0), (long, 0), -46, str(long), long)
    s.across((0, 0), (0, high), 40, str(high), high)
    if r:
        s.leader(long - r, r, r, -30, 24, f"R{r}", r)
    s.view(*above)
    s.edge([(0, 0), (long, 0), (long, deep), (0, deep)], close=True)
    s.edge([(0, cut), (long, cut)])
    s.hole(x, y, wide)
    s.leader(x, y, wide / 2, 45, 30, f"\u00d8{wide}", wide)
    s.across((0, deep), (x, deep), 26, str(x), x)
    s.across((0, 0), (0, y), 40, str(y), y)
    s.view(*right)
    s.edge([(0, 0), (deep, 0), (deep, high), (cut, high), (0, high - cut)], close=True)
    hole(y, ends)
    s.across((0, 0), (deep, 0), -46, str(deep), deep)
    face = long * high - (1 - math.pi / 4) * r * r
    volume = face * deep - cut * cut / 2 * long - math.pi * wide**2 / 4 * (ends[1] - ends[0])
    truth = {"about": f"a block at {said}, its hole {kind}, a corner of {cut} mm", "volume_mm3": volume, "box_mm": [long, deep, high],
             "slant": round(cut * k, 3), "wide": round(high * k, 3)}
    return s, truth


def written(folder, name):
    s, truth = block(name)
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / f"{name}.pdf"
    path.write_bytes(s.pdf())
    path.with_suffix(".truth.json").write_text(json.dumps(truth, indent=1) + "\n", encoding="utf-8")
    return path, truth


if __name__ == "__main__":
    for each in sys.argv[2:] or names(20):
        written(pathlib.Path(sys.argv[1]), each)
    print(f"{len(sys.argv[2:] or names(20))} blocks")
