#!/usr/bin/env python3
"""Made-up parts by chance for the round trip (#8), as many as wanted: bars, angles, beams, hollow sections, rings, shafts,
plates with holes, stepped blocks, and blocks with cuts and ribs. They look for "another part without a word", so many of their sizes are equal or
nearly equal, many shapes are symmetric or just not, and walls are thin. A part depends only on its number. No real part
stands behind them. Original code.
Usage: python3 tools/roundtrip/random_parts.py <empty folder> <how many> [<first number>]"""

import pathlib
import random
import sys
from concurrent.futures import ProcessPoolExecutor

from cad import CadError, run
from own_parts import NAME, bevels, box, hole, plate, rod, rounds

WORKERS = 5
OFF = (0.05, 0.1, 0.2, 0.3, 0.5, 1.0, 2.0)  # mm: so little is nearly the same


class Dice(random.Random):
    inch = False

    def size(self, low, high):
        """A size: mostly round, some with decimals, some at the very ends. In an inch part a multiple of 1/32 inch."""
        if self.inch:
            return min(high, max(low, round(max(1, round(self.uniform(low, high) / 25.4 * 32)) * 25.4 / 32, 5)))
        value = self.choice((low, high)) if self.random() < 0.15 else self.uniform(low, high)
        return float(min(high, max(low, round(value, self.choice((0, 0, 0, 1, 1, 2))))))

    def like(self, value, low, high):
        """The same size again, or nearly the same, or another one."""
        pick = self.random()
        if pick < 0.35 and low <= value <= high:
            return value
        if pick < 0.75 and low <= value <= high:
            return round(min(high, max(low, value + self.choice((-1, 1)) * self.choice(OFF))), 2)
        return self.size(low, high)

    def yes(self, share):
        return self.random() < share


def bar(d):
    a = d.size(4, 120)
    b = d.like(a, 4, 120)
    return [box(0, 0, 0, a, b, d.like(b, 4, 400))]


def round_bar(d):
    wide = d.size(3, 90)
    long = d.like(wide, 3, 400)
    ends = [bevels([[x, wide / 2, 0]], round(wide / d.choice((8, 12)), 1)) for x in (0, long) if d.yes(0.2)]
    return [rod(0, 0, 0, wide, long, "new", "X"), *ends]


def ring(d):
    wide = d.size(8, 160)
    wall = d.choice((0.5, 1, 2, wide / 8, wide / 4))
    high = d.choice((d.size(1, 12), d.like(wide, 3, 300)))
    return [rod(0, 0, 0, wide, high), hole(0, 0, 0, round(wide - 2 * wall, 2), high)]


def hollow(d):
    a = d.size(12, 120)
    b, long = d.like(a, 12, 120), d.size(20, 400)
    s = d.size(1, min(a, b) / 5)
    t = d.like(s, 1, min(a, b) / 5) if d.yes(0.3) else s
    out = [box(0, 0, 0, a, b, long)]
    round_ = d.choice((0, s, 1.5 * s, 2 * s))
    if round_:
        out.append(rounds([[x, y, long / 2] for x in (0, a) for y in (0, b)], round(round_, 2)))
    out.append(box(s, t, 0, round(a - 2 * s, 5), round(b - 2 * t, 5), long, "cut"))
    inner = d.choice((0, round_ - s, round_, s / 2))
    if inner > 0.2 and 2 * inner < min(a - 2 * s, b - 2 * t) - 0.5:
        out.append(rounds([[x, y, long / 2] for x in (s, a - s) for y in (t, b - t)], round(inner, 2)))
    return out


def angle(d):
    a = d.size(15, 120)
    b, long = d.like(a, 15, 120), d.size(10, 300)
    s = d.size(2, min(a, b) / 4)
    t = d.like(s, 2, min(a, b) / 4)
    out = [box(0, 0, 0, a, long, s), box(0, 0, s, t, long, b - s, "join")]
    if d.yes(0.5):
        out.append(rounds([[t, long / 2, s]], d.choice((s, t, round(s / 2, 2), round(1.2 * s, 1)))))
    if d.yes(0.4):
        r = round(min(s, t) * d.choice((0.3, 0.5, 0.75)), 2)
        out += [rounds([[a, long / 2, s]], r), rounds([[t, long / 2, b]], d.choice((r, round(r * 0.8, 2))))]
    return out


def beam(d):
    """I and H, also with flanges that differ a little and a web that is a little off the middle."""
    b, h, long = d.size(20, 150), d.size(20, 150), d.size(10, 300)
    if d.yes(0.4):
        h = max(20, d.like(b, 20, 150))
    s, web = d.size(2, h / 6), d.size(2, b / 5)
    same = d.yes(0.5)
    top, t = (b, s) if same else (d.like(b, b * 0.6, b), d.like(s, 2, h / 6))
    at = (b - web) / 2 + (0 if d.yes(0.6) else d.choice(OFF))
    left = 0 if d.yes(0.7) else b - top
    out = [box(0, 0, 0, b, long, s), box(round(at, 5), 0, s, web, long, h - s, "join"), box(left if left else round((b - top) / 2, 5), 0, round(h - t, 5), top, long, t, "join")]
    if d.yes(0.4):
        r = round(min(s, web) * d.choice((0.5, 1, 1.4)), 1)
        out.append(rounds([[x, long / 2, z] for x in (round(at, 5), round(at + web, 5)) for z in (s, round(h - t, 5))], r))
    return out


def channel(d):
    b, h, long = d.size(20, 120), d.size(15, 120), d.size(10, 300)
    s, floor = d.size(2, b / 5), d.size(2, h / 4)
    t = d.like(s, 2, b / 5)
    out = [box(0, 0, 0, b, long, h), box(s, 0, floor, round(b - s - t, 5), long, h - floor, "cut")]
    if d.yes(0.3):
        out.append(box(0, 0, round(h - d.choice(OFF), 2), s, long, 5, "cut"))  # one leg a little shorter
    return out


def tee(d):
    b, h, long = d.size(20, 120), d.size(20, 120), d.size(10, 300)
    s, web = d.size(2, h / 4), d.size(2, b / 4)
    at = (b - web) / 2 + (0 if d.yes(0.6) else d.choice(OFF))
    return [box(0, 0, 0, b, long, s), box(round(at, 5), 0, s, web, long, h - s, "join")]


def stairs(d):
    """A block with steps, of heights and widths that are often alike."""
    deep = d.size(8, 100)
    x, z, out = 0.0, 0.0, []
    wide, step = d.size(30, 160), d.size(3, 40)
    for k in range(d.choice((2, 2, 3, 4))):
        out.append(box(round(x, 5), 0, round(z, 5), round(wide, 5), deep, step, "join" if k else "new"))
        z += step
        cut = d.like(step, 3, max(3.5, wide / 3))
        x += cut if d.yes(0.4) else 0
        wide -= cut * 2 if d.yes(0.3) and wide > 3 * cut else cut
        if wide < 5:
            break
        step = d.like(step, 3, 40)
    return out


def holes(d, a, b, h):
    """Holes in a plate: a pattern that is symmetric, or symmetric but for one hole."""
    m, n = d.size(6, a / 3), d.size(6, b / 3)
    n = d.like(m, 6, b / 3)
    wide = d.size(2, 0.8 * min(m, n))
    spots = d.choice(([(m, n)], [(m, n), (a - m, b - n)], [(m, n), (a - m, n)], [(m, n), (a - m, n), (m, b - n), (a - m, b - n)], [(a / 2, b / 2)], [(m, b / 2), (a - m, b / 2)], [(m, n), (a / 2, b / 2)]))
    out = []
    deep = round(h * d.choice((0.3, 0.5, 0.75)), 1)
    odd = d.randrange(len(spots)) if d.yes(0.5) else None
    kind = d.choice(("through", "through", "blind", "below", "stepped"))
    for k, (x, y) in enumerate(spots):
        size, how = wide, kind
        if k == odd:
            change = d.randrange(4)
            x, y = (x + d.choice(OFF), y) if change == 0 else (x, y + d.choice(OFF)) if change == 1 else (x, y)
            size = d.like(wide, 2, 0.8 * min(m, n)) if change == 2 else wide
            how = d.choice(("through", "blind", "below", "stepped")) if change == 3 else kind
        x, y = round(x, 5), round(y, 5)
        if how in ("through", "stepped"):
            out.append(hole(x, y, 0, size, h))
        if how == "blind":
            out.append(hole(x, y, round(h - deep, 5), size, deep))
        if how == "below":
            out.append(hole(x, y, 0, size, deep))
        if how == "stepped":
            out.append(hole(x, y, round(h - deep, 5), round(1.2 * size, 1), deep))
    return out


def drilled(d):
    a = d.size(30, 200)
    b, h = d.like(a, 30, 200), d.size(4, 40)
    out = plate(a, b, h)
    if d.yes(0.25):
        out.append(rounds([[x, y, h / 2] for x in (0, a) for y in (0, b)], d.size(2, 6)))
    return out + holes(d, a, b, h)


def sided(d):
    """A block with holes from two sides, of the same or nearly the same size. The second can end inside of the first."""
    a = d.size(30, 120)
    b, h = d.like(a, 30, 120), d.like(a, 30, 120)
    wide = d.size(3, 9)
    x, y, z = d.size(8, a / 2), d.size(8, b / 2), d.size(8, h / 2)
    deep = round(b * d.choice((0.2, 0.3)), 1)
    second = hole(d.like(x, 8, a - 8), 0, z, d.like(wide, 3, 9), d.choice((b, deep, y)), "Y")
    first = d.choice((hole(x, y, 0, wide, h), hole(x, y, round(h * 0.7, 2), wide, round(h * 0.3, 2))))
    return [*plate(a, b, h), first, second]


def shaft(d):
    wide = d.size(10, 80)
    out, x = [], 0.0
    long = d.size(4, 60)
    for k in range(d.choice((2, 2, 3, 4))):
        out.append(rod(round(x, 5), 0, 0, wide, long, "join" if k else "new", "X"))
        x += long
        wide, long = d.like(wide, 8, 80), d.like(long, 4, 60)
    least = min(p["diameter"] for _, p in out)
    if d.yes(0.4):
        size = round(least * d.choice((0.3, 0.5, 0.7)), 1)
        deep = x if d.yes(0.5) else round(x * d.choice((0.3, 0.6)), 1)
        out.append(hole(0, 0, 0, size, deep, "X"))
        if d.yes(0.3):
            out.append(hole(0, 0, 0, d.like(size, 2, least * 0.8), round(deep / 2, 1), "X"))
    return out


def planes(d, count):
    """Places along one axis from 0, the steps between them often alike."""
    step, out = d.size(4, 40), [0.0]
    for _ in range(count):
        out.append(round(out[-1] + step, 5))
        step = d.like(step, 4, 40)
    return out


def cuts(d):
    """A block with boxes cut out of it whose sides lie on a few common planes: lines of one view then meet the corners
    of another by chance, although they belong to something else."""
    grid = [planes(d, d.choice((2, 3, 5))) for _ in range(3)]
    out = [box(0, 0, 0, *(g[-1] for g in grid))]
    for _ in range(d.choice((1, 2, 2, 5))):
        low, high = [], []
        for g in grid:
            i = d.randrange(len(g) - 1)
            k = len(g) - 1 if d.yes(0.3) else i + 1
            low.append(g[0] if d.yes(0.25) else g[i])
            high.append(g[k])
        if all(b == g[-1] and a == 0 for a, b, g in zip(low, high, grid)):
            continue
        out.append(box(*low, *(round(b - a, 5) for a, b in zip(low, high)), "cut"))
    return out


def cuts_and_holes(d):
    """The same with one or two holes whose middle or side lies on one of the planes."""
    out = cuts(d)
    a, b, h = (out[0][1][k] for k in ("length", "width", "height"))
    spots = sorted({v for _, p in out[1:] for v in (p["corner"][0], p["corner"][0] + p["length"]) if 4 <= v <= a - 4}) or [a / 2]
    for _ in range(d.choice((1, 1, 2))):
        wide, x = d.size(3, min(a, b, h) / 2), d.choice(spots)
        along, deep = d.choice(("Z", "Y")), d.yes(0.4)
        if along == "Z":
            high = d.like(h / 2, 2, h) if deep else h
            out.append(hole(x, b / 2, 0 if d.yes(0.5) else round(h - high, 5), wide, high))
        else:
            out.append(hole(x, 0, h / 2, wide, d.like(b / 2, 2, b) if deep else b, "Y"))
    return out


def bosses(d):
    """A plate with bosses, some with a hole, of the same or nearly the same size."""
    a, b, h = d.size(40, 160), d.size(30, 120), d.size(4, 20)
    wide, high = d.size(8, b / 3), d.size(3, 30)
    out, spots = plate(a, b, h), [(a / 4, b / 2), (3 * a / 4, b / 2)]
    for x, y in spots[:d.choice((1, 2, 2))]:
        x, up = round(x, 5), d.yes(0.8)
        tall = d.like(high, 3, 30)
        out.append(rod(x, y, h if up else -tall, wide, tall, "join"))
        if d.yes(0.6):
            size = round(wide * d.choice((0.4, 0.6)), 1)
            out.append(d.choice((hole(x, y, -40, size, 100), hole(x, y, h if up else -tall, size, tall))))
        wide = d.like(wide, 6, b / 3)
    return out


def ribbed(d):
    """An angle with a rib or a plate across it, as thick as the angle or nearly so."""
    a, b, long = d.size(25, 100), d.size(25, 100), d.size(20, 120)
    s = d.size(3, 8)
    t = d.like(s, 3, 8)
    out = [box(0, 0, 0, a, long, s), box(0, 0, s, t, long, b - s, "join")]
    rib, wide, high = d.like(s, 3, 8), d.like(a / 2, 8, a - t), d.like(b / 2, 8, b - s)
    spots = d.choice(([0], [long / 2 - rib / 2], [long - rib], [0, long - rib]))
    return out + [box(t, round(y, 5), s, round(wide, 5), rib, round(high, 5), "join") for y in spots] + ([hole(a * 0.8, long / 2, 0, s, s)] if d.yes(0.4) else [])


def keyed(d):
    """A round bar with a flat, a slot or a hole across it."""
    wide, long = d.size(10, 60), d.size(20, 120)
    out = [rod(0, 0, 0, wide, long, "new", "X")]
    at, piece = d.size(0, long / 2), d.like(wide, 4, long / 2)
    way = d.randrange(4)
    if way == 0:
        out.append(box(at, -wide, round(wide * 0.3, 5), piece, 2 * wide, wide, "cut"))
    if way == 1:
        out += [box(at, -wide, z, piece, 2 * wide, wide, "cut") for z in (round(wide * 0.3, 5), round(-wide * 1.3, 5))]
    if way == 2:
        out.append(hole(long / 2, -wide, 0, d.size(2, wide / 2), 2 * wide, "Y"))
    if way == 3:
        s = round(wide / 4, 1)
        out.append(box(at, round(-s / 2, 5), round(wide / 4, 5), piece, s, wide, "cut"))
    return out


KINDS = [cuts, cuts_and_holes, bosses, ribbed, keyed, bar, round_bar, ring, hollow, angle, beam, channel, tee, stairs, drilled, sided, shaft]
# How a part lies in its file: the three axes of the part along x, y and z, each a turn and no mirror image.
WAYS = [((1, 0, 0), (0, 1, 0), (0, 0, 1)), ((0, 1, 0), (0, 0, 1), (1, 0, 0)), ((0, 0, 1), (1, 0, 0), (0, 1, 0)), ((-1, 0, 0), (0, 0, 1), (0, 1, 0)), ((0, 1, 0), (1, 0, 0), (0, 0, -1)), ((0, 0, -1), (0, 1, 0), (1, 0, 0))]


def part(number):
    """(kind, commands) of the part with this number."""
    dice = Dice(number)
    kind = KINDS[number % len(KINDS)]
    dice.inch = dice.yes(0.2)
    way = dice.choice(WAYS)
    return kind.__name__, [*kind(dice), ("solid.move", {"bodies": [NAME], "matrix": [[*map(float, row), 0.0] for row in way]})]


def write(job):
    folder, number = job
    kind, commands = part(number)
    return save(pathlib.Path(folder) / f"{number:05}-{kind}.step", commands)


def save(file, commands):
    """The STEP file of one part, or None when its sizes do not make a body."""
    try:
        run([*commands, ("file.export_step", {"path": str(file)})])
    except CadError:
        return None
    return file


def make(folder, count, first=0, workers=WORKERS):
    folder = pathlib.Path(folder).resolve()
    folder.mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor(workers) as pool:
        return [f for f in pool.map(write, [(str(folder), n) for n in range(first, first + count)]) if f]


if __name__ == "__main__":
    print(f"{len(make(sys.argv[1], int(sys.argv[2]), int(sys.argv[3]) if len(sys.argv) > 3 else 0))} files")
