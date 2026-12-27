#!/usr/bin/env python3
"""Made-up blocks by chance whose features all lie on one coarse grid (#8): posts, steps, windows, pockets from every side
and holes on their corners. So a line of one feature often lies where another one has its line, and a builder that takes
the wrong one as its reason makes another part. A part depends only on its number. No real part stands behind them.
Original code.
Usage: python3 tools/roundtrip/aligned_parts.py <empty folder> <how many> [<first number>]"""

import pathlib
import sys
from concurrent.futures import ProcessPoolExecutor

from own_parts import NAME, box, hole
from random_parts import WAYS, WORKERS, Dice, save

UNIT = 10.0  # mm: one step of the grid


def span(d, count):
    """Two places of the grid that lie inside of the block or at its ends."""
    a = d.randrange(count)
    return a, d.randrange(a + 1, count + 1)


def inner(d, count):
    a = d.randrange(1, count - 1)
    return a, d.randrange(a + 1, count)


def feature(d, size):
    """One box that is cut out of the block: (low, high) for each axis."""
    kind, axis = d.choice(("window", "window", "pocket", "pocket", "pocket", "step", "step")), d.randrange(3)
    if kind == "step":
        out = [span(d, n) for n in size]
        out[axis] = (0, size[axis])
        return out
    out = [inner(d, n) for n in size]
    deep = d.randrange(1, size[axis])
    out[axis] = (0, size[axis]) if kind == "window" else d.choice(((0, deep), (deep, size[axis])))
    return out


def part(number):
    """The commands for the part with this number."""
    d = Dice(f"aligned {number}")
    size = [d.randrange(3, 7) for _ in range(3)]
    out = [box(0, 0, 0, *(n * UNIT for n in size))]
    for _ in range(d.choice((0, 0, 1, 2, 3))):  # posts of one height or two
        (a, b), (c, e) = span(d, size[0]), span(d, size[1])
        out.append(box(a * UNIT, c * UNIT, size[2] * UNIT, (b - a) * UNIT, (e - c) * UNIT, d.choice((1, 1, 2)) * UNIT, "join"))
    boxes = [feature(d, size) for _ in range(d.choice((1, 2, 2, 3, 4)))]
    for b in boxes:
        if all(p == 0 and q == n for (p, q), n in zip(b, size)):
            continue
        out.append(box(*(p * UNIT for p, _ in b), *((q - p) * UNIT for p, q in b), "cut"))
    corners = [(b[0][i], b[1][k]) for b in boxes for i in (0, 1) for k in (0, 1) if 0 < b[0][i] < size[0] and 0 < b[1][k] < size[1]]
    wide = d.choice((3.0, 4.0, 5.0))
    if corners and d.yes(0.4):  # blind holes from above, on the corners of what may be hidden below
        for x, y in sorted(set(corners))[:4]:
            out.append(hole(x * UNIT, y * UNIT, size[2] * UNIT - 6, wide, 40))
    if d.yes(0.3):
        axis = d.choice("XY")
        at = [0.0, 0.0, (d.randrange(size[2]) + d.choice((0.5, 0.5, 1))) * UNIT]
        at["YX".index(axis)] = (d.randrange(size["YX".index(axis)]) + 0.5) * UNIT
        out.append(hole(*at, wide, size["XY".index(axis)] * UNIT, axis))
    way = d.choice(WAYS)
    return [*out, ("solid.move", {"bodies": [NAME], "matrix": [[*map(float, row), 0.0] for row in way]})]


def write(job):
    folder, number = job
    return save(pathlib.Path(folder) / f"{number:05}-aligned.step", part(number))


if __name__ == "__main__":
    target = pathlib.Path(sys.argv[1]).resolve()
    target.mkdir(parents=True, exist_ok=True)
    first = int(sys.argv[3]) if len(sys.argv) > 3 else 0
    with ProcessPoolExecutor(WORKERS) as crew:
        print(f"{sum(bool(f) for f in crew.map(write, [(str(target), n) for n in range(first, first + int(sys.argv[2]))]))} files")
