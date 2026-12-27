"""Draws made-up sheets that show where the reader has to ask, and where the sheet itself answers (#60, #61, #63, #64). They are
made while the test runs, in the plain look and in every style of tests/drawings/make.py, and none is kept. `asks` in the truth:
does this size have to ask for a look? No real part. Original code, no packages.
Usage: python3 -I tests/doubts/make.py <folder> [--styles]
"""

import importlib.util
import math
import pathlib

spec = importlib.util.spec_from_file_location("make", pathlib.Path(__file__).resolve().parent.parent / "drawings/make.py")
make = importlib.util.module_from_spec(spec)
spec.loader.exec_module(make)
pen, title, Sheet = make.pen, make.title, make.Sheet
MM = pen.MM
O, PM, DEG, DOWN = "\u00d8", "\u00b1", "\u00b0", "\u21a7"
ROUND = 0.333  # the room of a bracket, as wide as the letter


class Pen(pen.Sheet):
    """Draws the round brackets of a text as curves."""

    def text(self, x, y, words, size=None, turn=0):
        size = size or self.size
        co, si = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        u, piece = 0, ""
        for c in words + "\0":
            if c not in "()\0":
                piece += c
                continue
            if piece:
                super().text(x + u * co, y + u * si, piece, size, turn)
                u += self.wide(piece, size)
                piece = ""
            if c != "\0":
                self.bracket(c, lambda a, b, u=u: (x + (u + a * size) * co - b * size * si, y + (u + a * size) * si + b * size * co))
                u += ROUND * size
        self.last = (x, y, turn, self.wide(words, size))

    def bracket(self, c, on):
        """One curve, or short lines where the signs of this sheet are drawn so."""
        side = (lambda a: a) if c == "(" else (lambda a: ROUND - a)
        points = [(0.28, -0.2), (0.06, 0.05), (0.06, 0.45), (0.28, 0.73)]
        if self.signs == "text":
            p = [on(side(a), b) for a, b in points]
            self.out.append("0.5 w [] 0 d " + " ".join(f"{u:.3f} {v:.3f}{' m' if not i else ''}" for i, (u, v) in enumerate(p)) + " c S")
            return
        curve = lambda t: tuple(sum(k * p[i] for k, p in zip(((1 - t)**3, 3 * t * (1 - t)**2, 3 * t * t * (1 - t), t**3), points)) for i in (0, 1))
        p = [on(side(a), b) for a, b in (curve(i / 8) for i in range(9))]
        start = len(self.out)
        if self.signs == "drawn":
            self.out.append("0.5 w [] 0 d " + " ".join(f"{u:.3f} {v:.3f} {'l' if i else 'm'}" for i, (u, v) in enumerate(p)) + " S")
        else:
            self.out += [f"0.5 w [] 0 d {a:.3f} {b:.3f} m {c:.3f} {d:.3f} l S" for (a, b), (c, d) in zip(p, p[1:])]
        if self.signs == "twice":
            self.out += self.out[start:]


pen.Sheet = Pen


def brackets():
    """Sizes for reference: a length, an upright length, a diameter and an angle in brackets that are drawn as curves."""
    s = Sheet().view(130, 200)
    s.edge([(0, 0), (120, 0), (120, 40), (80, 80), (0, 80)], close=True)
    s.hole(30, 45, 20)
    s.hole(75, 30, 14)
    s.across((0, 0), (120, 0), -60, "(120)", 120, reference=True, asks=True)
    s.across((0, 0), (30, 0), -30, "30", 30, asks=False)
    s.across((30, 0), (120, 0), -30, "90", 90, asks=False)
    s.across((0, 0), (0, 80), 46, "(80.5)", 80.5, reference=True, fits=False, asks=True)
    s.across((0, 45), (0, 80), 22, "35", 35, asks=False)
    s.leader(30, 45, 10, 100, 30, f"({O}20)", 20, drop=130, reference=True, asks=True)
    s.leader(75, 30, 7, 20, 30, f"{O}14", 14, drop=140, asks=False)
    s.corner(80, 80, 180, 315, 34, f"(135{DEG})", 135, reference=True, asks=True)
    s.frame(title("LINK", "1:1", "MM"))
    return s


LOWER, UPPER = (1.05, 0), (0, -1.05)  # the rows of two limits: the size stands on the lower one, on the upper one


def rows():
    """Two limits above each other, and the size on the row of the lower or of the upper one, or between them."""
    s = Sheet(words="gap").view(130, 200)
    s.edge([(0, 0), (120, 0), (120, 80), (0, 80)], close=True)
    for x, y, d in ((25, 55, 20), (60, 55, 14), (95, 55, 10)):
        s.hole(x, y, d)
    s.across((0, 0), (120, 0), -90, "120", 120, stack=("+0.2", "-0.1"), rows=LOWER, tolerance=[0.2, -0.1], asks=False)
    s.across((0, 0), (70, 0), -60, "70", 70, stack=("0", "-0.15"), rows=LOWER, tolerance=[0, -0.15], asks=False)
    s.across((70, 0), (120, 0), -60, "50", 50, stack=("+0.05", "0"), rows=UPPER, tolerance=[0.05, 0], asks=False)
    s.across((0, 0), (50, 0), -30, "50", 50, stack=("+0.1", "-0.2"), tolerance=[0.1, -0.2], asks=False)
    s.across((0, 0), (0, 80), 60, "80", 80, stack=("0.00", "-0.12"), rows=LOWER, tolerance=[0, -0.12], asks=False)
    s.across((120, 0), (120, 80), -60, "80", 80, stack=("+0.3", "+0.1"), rows=UPPER, tolerance=[0.3, 0.1], asks=False)
    for (x, y, d), up, low, high, drop in (((25, 55, 20), "+0.02", "-0.01", LOWER, 110), ((60, 55, 14), "0", "-0.03", LOWER, 110), ((95, 55, 10), "+0.015", "0", UPPER, 110)):
        s.leader(x, y, d / 2, 70, 14, f"{O}{d}", d, drop=drop, asks=False, tolerance=[float(up), float(low)])
        for words, v in zip((up, low), high):
            s.aside(words, right=0.35 * s.size, up=v * s.size)
    s.frame(title("PLATE WITH LIMITS", "1:1", "MM"))
    return s


def rows_inch():
    """The same in inches, without a 0 before the point: a hole, a narrow step, and a depth before its limits."""
    s = Sheet(792, 612, pen.INCH, 1, words="gap").view(120, 210)
    s.edge([(0, 0), (4, 0), (4, 2), (0, 2)], close=True)
    s.hole(2, 1, 0.5)
    s.across((0, 0), (4, 0), -40, "4.00", 4, asks=False)
    s.across((0, 0), (0, 2), 40, "2.00", 2, stack=(".000", "-.003"), rows=LOWER, tolerance=[0, -0.003], asks=False)
    x, y = s.leader(2, 1, 0.25, 60, 20, f"{O}.500", 0.5, drop=130, tolerance=[0.002, -0.001], asks=False)
    for words, v in (("+.002", LOWER[0]), ("-.001", LOWER[1])):
        s.aside(words, right=0.35 * s.size, up=v * s.size)
    s.note(x, y - 2.6 * s.size, f"{DOWN}.250", "depth")
    for words, v in ((".000", LOWER[0]), ("-.005", LOWER[1])):
        s.text(x + s.wide(f"{DOWN}.250") + 0.35 * s.size, y - 2.6 * s.size + v * s.size, words)
    s.view(520, 210)
    s.edge([(0, 0), (0.25, 0), (0.25, 2), (0.12, 2), (0.12, 1), (0, 1)], close=True)
    s.across((0, 2), (0.12, 2), 40, ".120", 0.12, stack=(".000", "-.003"), rows=LOWER, tolerance=[0, -0.003], narrow=True, asks=False)
    s.frame(title("STEP PLATE", "1:1", "INCHES"))
    return s


def times():
    """A count before a length: at its line it is one, but not where a slot of these two sides is drawn or the text shows two sides."""
    s = Sheet().view(110, 200)
    s.edge([(0, 0), (140, 0), (140, 90), (0, 90)], close=True)
    s.across((0, 0), (140, 0), -60, "140", 140, asks=False)
    s.across((0, 0), (30, 0), -30, "2X 30", 30, count=2, asks=False)
    s.across((30, 0), (120, 0), -30, "90", 90, asks=False)
    s.across((0, 0), (0, 90), 40, "90", 90, asks=False)
    for y in (55, 75):
        s.edge([(25, y - 4), (65, y - 4)])
        s.edge([(25, y + 4), (65, y + 4)])
        for x, a in ((25, 90), (65, 270)):
            s.arc(*s.at(x, y), 4 * s.unit, a, a + 180)
    s.across((21, 90), (69, 90), 24, "8x 48", 48, count=8, asks=True)
    s.across((90, 90), (120, 90), 52, "3x 30", 30, count=3, asks=False)
    s.across((90, 90), (130, 90), 80, "6 x 40", 40, count=6, asks=True)
    # A pocket of 40 by 12 with round corners of 3.
    s.edge([(93, 20), (127, 20)])
    s.edge([(93, 32), (127, 32)])
    s.edge([(90, 23), (90, 29)])
    s.edge([(130, 23), (130, 29)])
    for x, y, a in ((93, 23, 180), (127, 23, 270), (127, 29, 0), (93, 29, 90)):
        s.arc(*s.at(x, y), 3 * s.unit, a, a + 90)
    s.across((90, 0), (130, 0), -90, "12x 40", 40, count=12, asks=True)
    s.frame(title("PLATE WITH SLOTS", "1:1", "MM"))
    return s


def times_open():
    """The same with shapes that are open at the edge of the part: a notch of 60 by 10 and a step of 40 by 8, with round corners."""
    s = Sheet().view(110, 200)
    s.edge([(43, 80), (97, 80)])
    s.edge([(100, 83), (100, 90), (140, 90), (140, 8), (102, 8)])
    s.edge([(100, 6), (100, 0), (0, 0), (0, 90), (40, 90), (40, 83)])
    for x, y, r, a in ((43, 83, 3, 180), (97, 83, 3, 270), (102, 6, 2, 90)):
        s.arc(*s.at(x, y), r * s.unit, a, a + 90)
    s.across((40, 90), (100, 90), 40, "10x 60", 60, count=10, asks=True)
    s.across((0, 0), (100, 0), -36, "4x 100", 100, count=4, asks=False)
    s.across((100, 0), (140, 0), -36, "8x 40", 40, count=8, asks=True)
    s.across((0, 0), (140, 0), -70, "2X 140", 140, count=2, asks=False)
    s.across((0, 0), (0, 90), 40, "90", 90, asks=False)
    s.frame(title("PLATE WITH A NOTCH", "1:1", "MM"))
    return s


def times_inch():
    """The same on a sheet that writes each size with a point: there a whole number is no size."""
    s = Sheet(792, 612, pen.INCH, 1, words="gap").view(120, 210)
    s.edge([(0, 0), (4, 0), (4, 2), (0, 2)], close=True)
    s.across((0, 0), (4, 0), -70, "2x 4.00", 4, count=2, asks=False)
    s.across((0, 0), (1, 0), -36, "2x 1.00", 1, count=2, asks=False)
    s.across((1, 0), (2.5, 0), -36, "3 x 1.50", 1.5, count=3, asks=False)
    s.across((0, 0), (0, 2), 40, "2x 2.00", 2, count=2, asks=True)
    s.frame(title("PLATE", "1:1", "INCHES"))
    return s


def views():
    """Letters that a title names and numbers in circles 1 to 5: no size asks because of them. A letter without a title does ask."""
    s = Sheet().view(130, 200)
    s.edge([(0, 0), (120, 0), (120, 80), (0, 80)], close=True)
    s.hole(60, 40, 20)
    balloon = lambda x, y, n: (s.arc(x, y, 7, width=0.4), s.text(x - 2.5, y - 3.2, n, 9))
    for i, (a, b, off, v) in enumerate((((0, 0), (120, 0), -70, 120), ((0, 0), (60, 0), -36, 60), ((60, 0), (120, 0), -36, 60))):
        s.across(a, b, off, str(v), v, asks=False)
        x, y = s.at((a[0] + b[0]) / 2, 0)
        balloon(x + 18, y + off + 8, str(i + 1))
    s.across((0, 0), (0, 80), 46, "80", 80, asks=False)
    s.leader(60, 40, 10, 60, 14, f"{O}20", 20, drop=110, asks=False)
    balloon(*[v + d for v, d in zip(s.at(72, 64), (110, 6))], "4")
    balloon(700, 200, "5")
    s.across((0, 80), (50, 80), 24, "50", 50, asks=False)
    s.text(*[v + d for v, d in zip(s.at(25, 80), (13, 42))], "C", 14)
    s.text(600, 480, "VIEW C", 12)
    s.across((50, 80), (120, 80), 24, "70", 70, asks=True)
    s.text(*[v + d for v, d in zip(s.at(85, 80), (13, 42))], "D", 14)
    s.frame(title("PLATE WITH VIEWS", "1:1", "MM"))
    return s


make.DRAWINGS = {"brackets": brackets, "rows": rows, "rows-inch": rows_inch, "times": times, "times-open": times_open, "times-inch": times_inch, "views": views}
make.SCALES, make.INCHES = {}, {"rows-inch", "times-inch"}

if __name__ == "__main__":
    make.main()
