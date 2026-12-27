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


make.DRAWINGS = {"brackets": brackets}
make.SCALES = {}

if __name__ == "__main__":
    make.main()
