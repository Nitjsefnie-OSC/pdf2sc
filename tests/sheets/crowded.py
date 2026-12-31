"""Sheets of a simple part with far more lines than the part has (#367): one kind of crowd each, all of them, or none.

python3 -I tests/sheets/crowded.py <crowd> <part> [--seed 0] [--hole small] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/crowded.py --list                                      the crowds, and what has to come out

Each crowd alone is more than 1500 lines as wide as the edges; the hatching is thin, and fewer. `--hole` adds a hole to the cover that has
no size and is drawn 0.7 times as wide as the edges (docs/decisions/201-drawn-holes.md): it is the same question on each of these sheets.
The pen and the looks are those of make.py. Original code, no packages.
"""

import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from asides import eye_of  # noqa: E402
from causes import PAPER, free, views_of  # noqa: E402
from cuts import Cut, plane, trace  # noqa: E402
from make import FORMAT, in_lines, moved, placed  # noqa: E402
from paper import Paper, around, pen  # noqa: E402
from parts import Bar, Long, Part, Rod, Round  # noqa: E402
from solid import slanted, span  # noqa: E402
from styles import Luck, looks  # noqa: E402
from title import MARGIN, Title, fields, frame  # noqa: E402

ALONE, TOGETHER = 1700, 900  # about so many lines a crowd has alone, and with all the others: a file holds 8000


def sleeve():
    collar, tube, bore = Rod(0, (20, 20), 40, 0, 12), Rod(0, (20, 20), 24, 12, 52), Rod(0, (20, 20), 12, 0, 52)
    return Part("SLEEVE", "mm", "STEEL", ("front", "side"), (collar, tube), (bore,), (
        Long("front", (0, 0, 0), (12, 0, 0), "below"), Long("front", (0, 0, 0), (52, 0, 8), "below", 1),
        Long("front", (0, 0, 0), (0, 0, 40), "left", round=True), Long("front", (52, 0, 8), (52, 0, 32), "right", round=True),
        Round("side", bore, "right", through=True)), "a turned part", ("front", 20))


def cover():
    small = [Rod(1, (x, z), 7, 0, 14) for z in (11, 49) for x in (12, 78)]
    large = Rod(1, (45, 30), 26, 0, 14)
    return Part("COVER", "mm", "STEEL", ("front", "side"), (Bar(((0, 0), (90, 0), (90, 60), (0, 60)), 14),), (*small, large), (
        Long("front", (0, 0, 0), (12, 0, 11), "below"), Long("front", (12, 0, 11), (78, 0, 11), "below"),
        Long("front", (0, 0, 0), (45, 0, 30), "below", 1), Long("front", (0, 0, 0), (90, 0, 0), "below", 2),
        Long("front", (90, 0, 0), (78, 0, 11), "right"), Long("front", (78, 0, 11), (78, 0, 49), "right"),
        Long("front", (0, 0, 0), (45, 0, 30), "left"), Long("front", (0, 0, 0), (0, 0, 60), "left", 1),
        Long("side", (0, 0, 0), (0, 14, 0), "below"),
        Round("front", small[3], "right", count=4, through=True), Round("front", large, "left", through=True)), "a plate", ("side", 45))


PARTS = {"sleeve": sleeve, "cover": cover}


class Steps(Paper):
    """Each edge is a round that is seen from its side, written as the steps of that round: short at its ends, long in its middle."""

    def line(self, x1, y1, x2, y2, width=0.35, dash=""):
        if dash or width != self.look["thick"]:
            return super().line(x1, y1, x2, y2, width, dash)
        n = self.many // 8  # a part has eight edges and more
        at = [(1 - math.cos(math.pi * i / n)) / 2 for i in range(n + 1)]
        for t, u in zip(at, at[1:]):
            super().line(x1 + (x2 - x1) * t, y1 + (y2 - y1) * t, x1 + (x2 - x1) * u, y1 + (y2 - y1) * u, width)


def curve(s, points):
    """A curve in pieces of its own, as wide as an edge."""
    for p, q in zip(points, points[1:]):
        Paper.line(s, *p, *q, s.look["thick"])


def turns(view):
    """The turns of a thread one by one, crest and root: on the tube, and where the view is cut, on the far wall of the bore."""
    part, level = view.part, view.name == "front"
    cut = isinstance(view, Cut)
    rod = part.cuts[-1] if cut else part.adds[-1]
    pitch, count = 2, int((rod.b - rod.a) / 2) - 1
    steps = view.s.many // (2 * count)
    for i in range(count):
        for off, r in ((0.0, rod.d / 2), (0.5, 0.93 * rod.d / 2)):
            points = []
            for n in range(steps + 1):
                turn = math.pi * n / steps
                along, over = rod.a + (i + off + 0.25 + turn / math.tau) * pitch, r * math.cos(turn)
                points.append(view.flat((along, rod.at[0], rod.at[1] + over) if level else (rod.at[0], along, rod.at[1] + over)))
            curve(view.s, points)


class Picture:
    """The part from a corner, without a size, its curves in fine steps."""

    def __init__(self, s, part, luck):
        self.s, self.x, self.y, k = s, 0.0, 0.0, luck.between(130, 170) / span(part)
        self.runs = [[(u * k, v * k) for u, v in run] for run in slanted(part, eye_of(luck))[0]]

    def draw(self):
        # Its straight edges are one line each again, however many pieces they have: alone it is over the limit by its curves.
        many = 3 * ALONE if self.s.many == ALONE else self.s.many
        fine = sum(math.dist(p, q) for run in self.runs for p, q in zip(run, run[1:])) / many
        for run in self.runs:
            for p, q in zip(run, run[1:]):
                n = max(1, math.ceil(math.dist(p, q) / fine))
                curve(self.s, [(self.x + p[0] + (q[0] - p[0]) * i / n, self.y + p[1] + (q[1] - p[1]) * i / n) for i in range(n + 1)])
        self.s.is_other("line picture", self.s.reach)


def logo(s, right, low):
    """A mark of a company that does not exist, in a box upon the title block: rounds around each other, as many short strokes."""
    wide, high = 110, 56
    s.path([(right - wide, low), (right - wide, low + high), (right, low + high)], s.look["thick"])
    x, y = right - wide / 2, low + high / 2
    for i in range(10):
        r = 20 - 1.7 * i
        n = s.many // 10
        curve(s, [(x + 1.3 * r * math.cos(math.tau * k / n), y + r * math.sin(math.tau * k / n)) for k in range(n + 1)])
    box = right - wide, low, right, low + high
    s.is_other("logo", box)
    return box


def ruled(s):
    """A rule along the frame, with many marks, and a table of the changes in its upper corner."""
    w, h, m, thick = s.width, s.height, MARGIN, s.look["thick"]
    step = 4 * (w + h - 4 * m) / 2 / s.many
    for long, on in ((w, lambda u, v: (u, v)), (h, lambda u, v: (v, u))):
        for i in range(1, int((long - 2 * m) / step)):
            far = 6 if i % 10 == 0 else 3
            for a, b in ((m, m + far), ((h if long == w else w) - m, (h if long == w else w) - m - far)):
                Paper.line(s, *on(m + step * i, a), *on(m + step * i, b), thick)
    columns, rows, high = (60, 200, 40), 8, 12
    x, y = w - m - sum(columns), h - m - rows * high
    for i in range(rows):
        Paper.line(s, x, y + i * high, w - m, y + i * high, thick)
    for i in range(3):
        Paper.line(s, x + sum(columns[:i]), y, x + sum(columns[:i]), h - m, thick)
    for i, words in enumerate(("REV", "CHANGE", "BY")):
        s.put(x + sum(columns[:i]) + 5, h - m - high + 2.5, words, 7)
    s.is_other("table", (x, y, w - m, h - m))
    return x, y, w - m, h - m


ROOMS = {"COVER": (20, 70, ((2, 13), (47, 58))), "SLEEVE": (15, 49, ((8.8, 13.2), (26.8, 31.2)))}  # mm: along, and up, where no edge is


def words(view):
    """A long note inside of the view, its letters in strokes as wide as the edges: no word, but the form of one."""
    a, b, bands = ROOMS[view.part.title]
    high, wide, step = 4.4, 4.0, 6.0  # points
    spots = []
    for low, top in bands:
        (x0, y0), (x1, y1) = view.flat((a, 0, low)), view.flat((b, 0, top))
        rows, columns = int((y1 - y0 + 2) // (high + 2)), int((x1 - x0) // step)
        spots += [(x0 + step * i, y0 + (high + 2) * k) for k in range(rows) for i in range(columns)]
    n = math.ceil(view.s.many / len(spots))
    for x, y in spots:
        curve(view.s, [(x + wide * i / n, y + high * (i % 2)) for i in range(n + 1)])


NOTES = {"SLEEVE": "M24 X 2 - 6g", "COVER": "M26 X 2 - 6g"}  # as wide as the thread that `turns` draws


def scribble(view, luck):
    """So many strokes all over the view that nobody could say what it shows."""
    a, b, c, d = view.box()
    for _ in range(4000):
        x, y, turn = luck.between(a + 4, c - 4), luck.between(b + 4, d - 4), luck.between(0, math.pi)
        Paper.line(view.s, x, y, x + 3 * math.cos(turn), y + 3 * math.sin(turn), view.look["thick"])


def arcs(view, luck):
    """The same with short rounds: a file can have thousands, and each two of them can be compared."""
    a, b, c, d = view.box()
    for _ in range(3800):
        start = luck.pick(list(range(0, 360, 30)))
        view.s.ring(luck.between(a + 8, c - 8), luck.between(b + 8, d - 8), luck.between(2, 6), view.look["thick"], start=start, end=start + 150)


def circles(view, luck):
    """Whole circles in rows, 0.7 times as wide as the edges: each of them could be a hole without a size (lost_hole)."""
    a, b, c, d = view.box()
    step = 4.8
    for i in range(int((c - a - 4) / step)):
        for k in range(int((d - b - 4) / step)):
            view.s.ring(a + 4 + step * i, b + 4 + step * k, 1.6, 0.7 * view.look["thick"])


HOLES = {"large": 8, "small": 1.6}  # mm: a round of less than 6 points is in no list of what the builder passes over


def lost_hole(view, wide):
    """A hole without a size, in another width of line than the edges."""
    view.s.ring(*view.flat((24, 0, 22)), HOLES[wide] / 2 * view.k, 0.7 * view.look["thick"])


# For each crowd: what it is, what of it is on the sheet, and what has to come out.
ALL = "hatch", "turns", "picture", "logo", "frame", "steps"
CROWDS = {
    "plain": ("nothing but the views and their sizes", (), "part"),
    "hatch": ("one view is cut, with close hatching", ("hatch",), "part"),
    "turns": ("the turns of a thread are drawn one by one", ("turns",), "part"),
    "noted": ("the same turns, and a note that names the thread", ("turns", "note"), "part"),
    "words": ("a long note inside of a view, its letters in strokes", ("words",), "part"),
    "picture": ("a picture of the part at an angle, its curves in fine steps", ("picture",), "part"),
    "logo": ("a logo of many short strokes in a box of the title block", ("logo",), "part"),
    "frame": ("a frame with a rule along it, marks of its zones, and a table", ("frame",), "part"),
    "steps": ("each edge is written as many short pieces", ("steps",), "part"),
    "all": ("all of these on one sheet", ALL, "part"),
    "too-full": ("a view full of strokes: nobody knows what it shows", ("scribble",), "question"),
    "arcs": ("a view full of short rounds, thousands of them", ("arcs",), "question"),
    "circles": ("thousands of small circles in another width of line", ("circles",), "question"),
}


def comes(crowd, part):
    """What has to come out. No size of the sleeve stands at its long edges alone, so the builder does not take the strokes for letters."""
    return "question" if (crowd, part) == ("words", "sleeve") else CROWDS[crowd][2]


def sheet(crowd, part, seed=0, hole=None):
    """(the sheet, the truth of its part). `hole`: which one of HOLES the front view of the cover shows too."""
    name_of, has = f"{crowd}/{part}/{seed}", CROWDS[crowd][1]
    luck, has_to = Luck(name_of), "question" if hole else comes(crowd, part)
    look, part = looks("tidy", luck), PARTS[part]()
    look |= {"clear": 24, "first": 50, "lift": 40, "over": 4, "arrows": "fill", "hatch": 2.2 if "hatch" in has else look["hatch"], "zones": "frame" in has or look["zones"]}
    k = pen.MM
    kind = Steps if "steps" in has else Paper
    scratch, s = kind(*PAPER, look), kind(*PAPER, look)
    scratch.many = s.many = TOGETHER if has == ALL else ALONE

    def drawn(on):
        views = views_of(on, part, k)
        # The turns on the far wall of a bore are seen only when the part is cut.
        cuts = "hatch" in has or "turns" in has and part.title == "COVER"
        for name, one in views.items():
            if cuts and (at := plane(part, name)) is not None:
                views[name] = Cut(on, part, name, one.asked, k, at, "A")
        return views, {"picture": Picture(on, part, Luck(name_of + "/picture"))} if "picture" in has else {}

    def draw(views, name):
        one = views[name]
        one.draw()
        cut = next((v for v in views.values() if isinstance(v, Cut)), None)
        if cut and one is not cut:
            trace(one, cut, "A")
        if "turns" in has and (one is cut or not cut and name == "front"):
            turns(one)
        for crowd_of, fill in (("scribble", scribble), ("arcs", arcs), ("circles", circles)):
            if crowd_of in has and name == "front":
                fill(one, Luck(f"{name_of}/{crowd_of}"))
        if "words" in has and name == "front":
            words(one)
        if hole and name == "front":
            lost_hole(one, hole)

    views, more = drawn(scratch)
    reach = {}
    for name in views:
        draw(views, name)
        reach[name] = scratch.reach
    for name, one in more.items():
        scratch.measure()
        one.draw()
        reach[name] = scratch.reach
    at = placed(list(views), reach, look["space"], look["angle"])
    whole = around(*(moved(reach[n], *at[n]) for n in views))
    title = Title(look, fields(part, look, "1:1", luck), s.width)
    low = MARGIN + title.high + 14
    x = MARGIN + 20 + luck.between(0, 30) - whole[0]
    y = low + (s.height - MARGIN - 8 - low - (whole[3] - whole[1])) * luck.between(0.3, 0.7) - whole[1]
    at = {n: (a + x, b + y) for n, (a, b) in at.items()}
    frame(s, look)
    title.draw(s, s.width - MARGIN, MARGIN)
    taken = [moved(reach[n], *at[n]) for n in views]
    taken.append(title.box if title.form != "strip" else (MARGIN, MARGIN, s.width - MARGIN, low))
    if "logo" in has:
        taken.append(logo(s, s.width - MARGIN, MARGIN + title.high))
    if "frame" in has:
        taken.append(ruled(s))
    if "note" in has:
        note = NOTES[part.title]
        reach_of = 0, -2, s.wide(note, 9), 9
        x, y = free(reach_of, taken, s, luck)
        s.is_other("note", s.put(x, y, note, 9), note)
        taken.append(moved(reach_of, x, y))
    views, more = drawn(s)
    for name, one in more.items():
        at[name] = free(reach[name], taken, s, luck)
        taken.append(moved(reach[name], *at[name]))
    for name, one in (views | more).items():
        one.x, one.y = at[name]
        s.measure()
        draw(views, name) if name in views else one.draw()
    s.labels = {"format": FORMAT, "made": {"crowd": crowd, "seed": seed, "comes": has_to, **({"hole": hole} if hole else {})},
                "page": {"width": s.width, "height": s.height, "unit": "point", "from": "top left"},
                "unit": part.unit, "projection": look["angle"], "points_per_unit": round(k, 6), **s.labels}
    return s, part.truth() | ({"must_ask": "a hole without a size"} if hole else {})


def write(out, crowd, part, seed=0, hole=None):
    """The three files; gives the path of the PDF."""
    s, truth = sheet(crowd, part, seed, hole)
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    path = out / f"crowd-{crowd}-{part}-{seed}{f'-{hole}' if hole else ''}.pdf"
    path.write_bytes(s.pdf())
    for what, said in (("truth", truth), ("labels", s.labels)):
        path.with_suffix(f".{what}.json").write_text(in_lines(said) + "\n", encoding="utf-8")
    return path


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet with far more lines than its part has.")
    ask.add_argument("crowd", nargs="?", choices=CROWDS)
    ask.add_argument("part", nargs="?", choices=PARTS)
    ask.add_argument("--seed", type=int, default=0, help="another number, another sheet with the same crowd")
    ask.add_argument("--hole", choices=HOLES, help="with a hole without a size, in another width of line; only on the cover")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the crowds")
    said = ask.parse_args()
    if said.list:
        print(*(f"{n:9} {about}: a {out}" for n, (about, _, out) in CROWDS.items()), sep="\n")
    elif said.crowd and said.part and (said.part == "cover" or not said.hole):
        print(write(said.out, said.crowd, said.part, said.seed, said.hole))
    else:
        ask.error("name a crowd and a part, or --list; --hole goes with the cover")


if __name__ == "__main__":
    main()
