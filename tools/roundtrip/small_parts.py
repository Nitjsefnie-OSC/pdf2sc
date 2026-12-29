#!/usr/bin/env python3
"""Bars whose end view is small on the sheet, down to 1 mm on the part and 7 points on the paper, as STEP files for the round
trip (#78). Only the end view shows what they are. No real part stands behind them. Original code.
Usage: python3 tools/roundtrip/small_parts.py <empty folder>"""

import pathlib
import sys
from concurrent.futures import ThreadPoolExecutor

from cad import run
from own_parts import NAME

SHAPES = ("triangle", "trapezoid", "L", "round", "hexagon")
# (width of the bar, its length) in mm. The sheet of a long bar is at a small scale, so that its end is small as well.
SIZES = [(w, 80) for w in (1, 2, 3, 4, 6, 12)] + [(6, 300), (12, 600)]


def corners(shape, w):
    high = round(w * 3 ** 0.5 / 2, 3)
    return {
        "triangle": [(0, 0), (w, 0), (0, w)],
        "trapezoid": [(0, 0), (w, 0), (0.75 * w, w), (0.25 * w, w)],
        "L": [(0, 0), (w, 0), (w, 0.4 * w), (0.4 * w, 0.4 * w), (0.4 * w, w), (0, w)],
        "hexagon": [(0.25 * w, 0), (0.75 * w, 0), (w, high / 2), (0.75 * w, high), (0.25 * w, high), (0, high / 2)],
        "square": [(0, 0), (w, 0), (w, w), (0, w)],
    }[shape]


def bar(shape, w, long):
    """The commands for a bar along x."""
    if shape == "round":
        curves = [("sketch.circle.center", {"center": [w / 2, w / 2], "radius": w / 2})]
    else:
        spots = [[round(v, 4) for v in p] for p in corners(shape, w)]
        curves = [("sketch.line", {"points": [a, b], "infer": False}) for a, b in zip(spots, spots[1:] + spots[:1])]
    return [("sketch.create", {"plane": "YZ", "name": "End"}), *curves, ("sketch.finish", {}),
            ("solid.extrude", {"sketch": "End", "profiles": "all", "distance": long, "operation": "new", "body_name": NAME})]


def make(folder):
    """Writes each bar as <shape>-<width>-<length>.step, and returns the files."""
    folder = pathlib.Path(folder).resolve()
    folder.mkdir(parents=True, exist_ok=True)

    def one(job):
        shape, (w, long) = job
        file = folder / f"{shape}-{w}-{long}.step"
        run([*bar(shape, w, long), ("file.export_step", {"path": str(file)})])
        return file

    with ThreadPoolExecutor(4) as pool:
        return list(pool.map(one, [(shape, size) for shape in SHAPES for size in SIZES]))


if __name__ == "__main__":
    print(f"{len(make(sys.argv[1]))} files")
