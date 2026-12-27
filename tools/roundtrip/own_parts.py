#!/usr/bin/env python3
"""Twenty-one made-up parts, each in two sizes, as STEP files for the round trip (#8). No real part stands behind them.
Built with solidcraft-cli from boxes and cylinders. Original code.
Usage: python3 tools/roundtrip/own_parts.py <empty folder>"""

import math
import pathlib
import sys

from cad import run

NAME = "Part"


def box(x, y, z, a, b, c, how="new"):
    return ("solid.box", {"corner": [x, y, z], "length": a, "width": b, "height": c, "operation": how, **({"body_name": NAME} if how == "new" else {})})


def rod(x, y, z, d, h, how="new", axis="Z"):
    return ("solid.cylinder", {"base": [x, y, z], "diameter": d, "height": h, "axis": axis, "operation": how, **({"body_name": NAME} if how == "new" else {})})


def hole(x, y, z, d, h, axis="Z"):
    return rod(x, y, z, d, h, "cut", axis)


def slot(x1, x2, y, w, h):
    """A slot along x, with its two round ends at x1 and x2, through a plate that is h thick."""
    return [box(x1, y - w / 2, 0, x2 - x1, w, h, "cut"), hole(x1, y, 0, w, h), hole(x2, y, 0, w, h)]


def rounds(points, r):
    return ("solid.fillet", {"edges": points, "radius": r, "body": NAME})


def bevels(points, d):
    return ("solid.chamfer", {"edges": points, "distance": d, "body": NAME})


def corners(a, b, h):
    return [[x, y, h / 2] for x in (0, a) for y in (0, b)]


def plate(a, b, h):
    return [box(0, 0, 0, a, b, h)]


def four(a, b, h, m, d):
    return [hole(x, y, 0, d, h) for x in (m, a - m) for y in (m, b - m)]


def ring(d, h, on, count, size):
    """Holes on a circle; their places are rounded, as a drawing would give them."""
    return [hole(round(on / 2 * math.cos(2 * math.pi * k / count), 2), round(on / 2 * math.sin(2 * math.pi * k / count), 2), 0, size, h) for k in range(count)]


def shaft(*steps):
    """A shaft along x from (diameter, length) steps."""
    out, x = [], 0
    for k, (d, long) in enumerate(steps):
        out.append(rod(x, 0, 0, d, long, "join" if k else "new", "X"))
        x += long
    return out


# name: the recipe for a pair of sizes. Each is a list of commands.
PARTS = {
    "plate-plain": lambda k: plate(*[(62, 38, 6), (240, 135, 12)][k]),
    "plate-four-holes": lambda k: [lambda: plate(80, 50, 8) + four(80, 50, 8, 9, 6.6), lambda: plate(260, 180, 15) + four(260, 180, 15, 22, 13.5)][k](),
    "plate-round-corners": lambda k: [lambda: plate(70, 44, 5) + [rounds(corners(70, 44, 5), 6)] + four(70, 44, 5, 8, 4.5), lambda: plate(210, 150, 10) + [rounds(corners(210, 150, 10), 18)] + four(210, 150, 10, 25, 11)][k](),
    "plate-slot": lambda k: [lambda: plate(75, 40, 6) + slot(22, 48, 20, 9, 6), lambda: plate(190, 90, 10) + slot(45, 130, 40, 16, 10)][k](),
    "plate-slots-and-bore": lambda k: [lambda: plate(96, 60, 8) + slot(14, 26, 14, 7, 8) + slot(70, 82, 14, 7, 8) + [hole(48, 36, 0, 25, 8)], lambda: plate(280, 160, 12) + slot(35, 75, 30, 14, 12) + slot(205, 245, 30, 14, 12) + [hole(140, 95, 0, 72, 12)]][k](),
    "plate-blind-bore": lambda k: [lambda: plate(64, 48, 14) + [hole(25, 24, 5, 22, 9), hole(54, 12, 0, 5.5, 14)], lambda: plate(180, 140, 30) + [hole(75, 70, 12, 60, 18), hole(155, 30, 0, 14, 30)]][k](),
    "plate-counterbores": lambda k: [lambda: plate(90, 40, 12) + [c for x in (15, 75) for c in (hole(x, 20, 0, 6.6, 12), hole(x, 20, 5.6, 11, 6.4))], lambda: plate(220, 110, 25) + [c for x in (35, 185) for c in (hole(x, 55, 0, 13.5, 25), hole(x, 55, 12.2, 20, 12.8))]][k](),
    "plate-cut-corners": lambda k: [lambda: plate(66, 42, 6) + [bevels(corners(66, 42, 6), 7), hole(33, 21, 0, 16, 6)], lambda: plate(200, 120, 12) + [bevels(corners(200, 120, 12), 20), hole(80, 60, 0, 50, 12)]][k](),
    "disc-bolt-circle": lambda k: [lambda: [rod(0, 0, 0, 70, 8), hole(0, 0, 0, 22, 8)] + ring(70, 8, 50, 4, 6.6), lambda: [rod(0, 0, 0, 200, 16), hole(0, 0, 0, 80, 16)] + ring(200, 16, 150, 6, 14)][k](),
    "washer": lambda k: [lambda: [rod(0, 0, 0, 30, 4), hole(0, 0, 0, 13, 4)], lambda: [rod(0, 0, 0, 125, 9), hole(0, 0, 0, 64, 9)]][k](),
    "shaft-steps": lambda k: shaft(*[[(12, 18), (20, 40), (15, 22)], [(40, 60), (65, 130), (50, 45), (30, 35)]][k]),
    "shaft-bevels": lambda k: [lambda: shaft((16, 30), (24, 35)) + [bevels([[0, 8, 0]], 1.5), bevels([[65, 12, 0]], 2)], lambda: shaft((45, 90), (70, 140)) + [bevels([[0, 22.5, 0]], 3), bevels([[230, 35, 0]], 5)]][k](),
    "bushing-flange": lambda k: [lambda: shaft((40, 6), (24, 24)) + [hole(0, 0, 0, 16, 30, "X")], lambda: shaft((130, 18), (84, 72)) + [hole(0, 0, 0, 60, 90, "X")]][k](),
    "cap-blind": lambda k: [lambda: shaft((32, 28)) + [hole(8, 0, 0, 22, 20, "X")], lambda: shaft((110, 80)) + [hole(20, 0, 0, 78, 60, "X"), hole(0, 0, 0, 30, 20, "X")]][k](),
    "shaft-grooves": lambda k: shaft(*[[(30, 20), (25, 3), (30, 32), (18, 4), (22, 16)], [(90, 70), (78, 8), (90, 95), (52, 10), (64, 60)]][k]),
    "block-step": lambda k: [lambda: [box(0, 0, 0, 60, 30, 14), box(0, 0, 14, 26, 30, 16, "join")], lambda: [box(0, 0, 0, 180, 80, 45), box(0, 0, 45, 70, 80, 50, "join")]][k](),
    "block-stairs": lambda k: [lambda: [box(0, 0, 0, 72, 36, 10), box(0, 0, 10, 48, 36, 12, "join"), box(0, 0, 22, 20, 36, 9, "join")], lambda: [box(0, 0, 0, 210, 100, 30), box(0, 0, 30, 140, 100, 35, "join"), box(0, 0, 65, 60, 100, 25, "join")]][k](),
    "bracket-angle": lambda k: [lambda: [box(0, 0, 0, 60, 40, 6), box(0, 0, 6, 6, 40, 39, "join"), hole(40, 20, 0, 9, 6), hole(0, 20, 30, 7, 6, "X")], lambda: [box(0, 0, 0, 170, 110, 14), box(0, 0, 14, 14, 110, 116, "join"), hole(110, 55, 0, 26, 14), hole(0, 55, 90, 18, 14, "X")]][k](),
    "channel": lambda k: [lambda: [box(0, 0, 0, 50, 70, 30), box(8, 0, 8, 34, 70, 22, "cut")], lambda: [box(0, 0, 0, 150, 190, 85), box(20, 0, 25, 110, 190, 60, "cut")]][k](),
    "block-groove-bore": lambda k: [lambda: [box(0, 0, 0, 64, 40, 32), box(24, 0, 24, 16, 40, 8, "cut"), hole(12, 0, 14, 8, 40, "Y")], lambda: [box(0, 0, 0, 190, 100, 90), box(75, 0, 65, 40, 100, 25, "cut"), hole(35, 0, 40, 24, 100, "Y")]][k](),
    "link-round-ends": lambda k: [lambda: [box(0, -11, 0, 50, 22, 7), rod(0, 0, 0, 22, 7, "join"), rod(50, 0, 0, 22, 7, "join"), hole(0, 0, 0, 10, 7), hole(50, 0, 0, 10, 7)], lambda: [box(0, -35, 0, 160, 70, 18), rod(0, 0, 0, 70, 18, "join"), rod(160, 0, 0, 70, 18, "join"), hole(0, 0, 0, 36, 18), hole(160, 0, 0, 36, 18)]][k](),
}


def make(folder):
    """Writes each part as <name>-1.step and <name>-2.step, and returns the files."""
    folder = pathlib.Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    files = []
    for name, recipe in PARTS.items():
        for k in (0, 1):
            file = folder / f"{name}-{k + 1}.step"
            run([*recipe(k), ("file.export_step", {"path": str(file.resolve())})])
            files.append(file)
    return files


if __name__ == "__main__":
    print(f"{len(make(sys.argv[1]))} files")
