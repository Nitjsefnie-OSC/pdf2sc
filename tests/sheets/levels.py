"""Sheets of parts whose places have different heights (#362): steps, pads, rims, pockets.

python3 -I tests/sheets/levels.py <part> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/levels.py --list                              the parts, and what has to come out
python3 -I tests/sheets/levels.py --luck 7 [--voxels]                 a part by chance; with --voxels it can be hollow below

Each place of a line gets its size, in a row or from one edge. The parts are in heights.py, how they look from a side is in areas.py,
and the looks and the pen are those of make.py. Original code, no packages.
"""

import argparse
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import areas  # noqa: E402
from causes import PAPER  # noqa: E402
from drawn import View, number  # noqa: E402
from heights import BARE, PARTS, by_luck  # noqa: E402
from make import FORMAT, SCALES, moved, placed, save  # noqa: E402
from paper import CAP, Paper, apart, around, pen  # noqa: E402
from parts import Long, Rod, Round  # noqa: E402
from slants import EDGES, by_luck_slanted, one_block  # noqa: E402
from slants import VIEWS as WAYS  # noqa: E402
from styles import Luck, looks  # noqa: E402
from title import MARGIN, Title, fields, frame  # noqa: E402

FACING = {0: "side", 1: "front", 2: "above"}  # the view that looks along each axis


class Seen(View):
    """A view of a part of heights.py. `rounds`: (middle, radius, which corner, how many) of the round corners that have their size here.
    `bare`: without dashed lines."""

    def __init__(self, s, part, name, asked, k, rounds=(), bare=False):
        self.s, self.part, self.name, self.asked, self.k, self.look, self.corners = s, part, name, asked, k, s.look, rounds
        self.lines, self.rounds = ([one for one in some if one[2] or not bare] for some in areas.view(part, name))
        ends = [p for a, b, _ in self.lines for p in (a, b)]
        self.low = min(p[0] for p in ends), min(p[1] for p in ends)
        self.size = tuple(max(p[i] for p in ends) - self.low[i] for i in (0, 1))
        self.x = self.y = 0.0

    def draw(self):
        super().draw()
        s, look = self.s, self.look
        for nth, (middle, r, (u, v), count) in enumerate(self.corners):
            x, y = self.flat(middle)
            u = -u if self.name == "left" else u
            tip = x + u * r * self.k * math.sqrt(0.5), y + v * r * self.k * math.sqrt(0.5)
            bend = tip[0] - u * (16 + 14 * nth), tip[1] - v * (16 + 14 * nth)
            words = f"{count}X " * (count > 1) + "R" + number(r, self.part.unit, look)
            s.line(*tip, *bend, look["thin"])
            s.tip(*tip, math.degrees(math.atan2(v, u)))
            long = s.wide(words)
            put = s.put(bend[0] - (long + 2 if u > 0 else -2), bend[1] - CAP / 2 * look["size"] - v * 0.4 * look["size"], words)
            s.is_size(words, r, "radius", put, {"circle": [*s.shown(x, y), round(r * self.k, 2)]}, count=count)


def places(part, views, axis, bare=False):
    """Where a size along an axis has to lead: each level or upright line of a view, and the middle of each round; not where only a round ends.
    `bare`: what only dashed lines would show has no size."""
    found, not_these = {}, set()
    for body in part.adds + part.cuts:
        lines, arcs, _ = areas.curves(body)
        for middle, along, r, _, _ in arcs:
            if along != axis and isinstance(body, Rod):
                found[round(middle[axis], 6)] = middle
                not_these |= {round(middle[axis] + s * r, 6) for s in (1, -1)}
    for name in views:
        eye, right, up = areas.VIEWS[name]
        for way, k in ((right, 0), (up, 1)):
            if abs(way[axis]) < 0.5:
                continue
            for a, b, seen in areas.view(part, name)[0]:
                for p in (a, b) if seen or not bare else ():
                    # The end of a line that only runs into a round has no size of its own.
                    if abs(a[k] - b[k]) < 1e-6 or abs(a[1 - k] - b[1 - k]) > 1e-6:
                        at = round(p[k] * way[axis], 6)
                        if at not in not_these:
                            found.setdefault(at, None)
    return sorted(found)


def sizes(part, names, luck, bare=False):
    """The sizes of a sheet: a row from edge to edge and the whole, or all from one edge, for each of the three ways."""
    out, (_, high) = [], part.box()
    has_side = "side" in part.views and not bare
    along = "above" if bare else "front"  # the one view that shows all places without dashed lines
    for axis, view, side, rest in ((0, along, "below", (0, 0)), (1, "side" if has_side else "above", "below" if has_side else "left", (0, 0)), (2, "front", "left", (0, 0))):
        at = places(part, names, axis, bare)
        point = lambda n: tuple([*rest[:axis], n, *rest[axis:]])
        first = int(axis == 2)  # the first number below the view can stand out to the left
        assert at[0] == 0 and at[-1] == high[axis], (part.title, axis, at)
        narrow = min(b - a for a, b in zip(at, at[1:])) < 0.12 * max(high)  # no room for its number in a row
        if len(at) > 2 and luck.pick([True, False]) and not narrow:
            out += [Long(view, point(a), point(b), side, first) for a, b in zip(at, at[1:-1])] + [Long(view, point(0), point(at[-1]), side, first + 1)]
        else:
            out += [Long(view, point(0), point(b), side, first + i) for i, b in enumerate(at[1:])]
    ways = {}
    for rod in [c for c in part.cuts + part.adds if isinstance(c, Rod)]:
        view = FACING[rod.axis]
        ways[view] = ways.get(view, 0) + 1
        is_cut = rod in part.cuts
        through = is_cut and rod.a == 0 and all(not areas.inside(part, rod.point(n)) for n in (0.01 * high[rod.axis], 0.99 * high[rod.axis]))
        out.append(Round(view, rod, "right" if ways[view] % 2 else "left", through=through, deep=is_cut and not through))
    return tuple(out)


def corners(part):
    """{view: (middle, radius, which corner, how many)}, one for each radius of the round corners."""
    out = {}
    for body in part.adds + part.cuts:
        if getattr(body, "r", 0):
            for middle, start, _ in body.rounds():
                p = list(middle)
                p.insert(body.along, body.high[body.along])
                out.setdefault((FACING[body.along], body.r), []).append((tuple(p), {180: (-1, -1), 270: (1, -1), 0: (1, 1), 90: (-1, 1)}[start]))
    views = {}
    for (view, r), some in out.items():
        middle, corner = max(some, key=lambda one: one[1])
        views.setdefault(view, []).append((middle, r, corner, len({p[:2] for p, _ in some})))
    return views


def views_of(s, part, k, asked, rounds, bare):
    names = named(part, s.look)
    return {n: Seen(s, part, n, [one for one in asked if one.view == v], k, rounds.get(v, ()), bare) for n, v in names.items()}


def named(part, look):
    return {{"side": "right" if look["angle"] == "third" else "left"}.get(v, v): v for v in part.views}


def sheet(words, part, comes, seed=0, lost=None):
    """(the sheet, the truth of its part). `lost`: the number of a size that is not on the sheet."""
    for more in range(20):  # another look when two numbers lie on each other
        s, truth = one_sheet(words, part, comes, seed, lost, Luck(f"levels/{words}/{seed}/{more}"))
        put = [one["box"] for one in s.labels["sizes"]]
        if all(apart(a, b, 1) for i, a in enumerate(put) for b in put[i + 1:]):
            return s, truth
    raise ValueError(f"{words}: two sizes lie on each other in each look")


def one_sheet(words, part, comes, seed, lost, luck):
    bare = words in BARE
    look = {**looks("tidy", luck), "angle": luck.pick(["third", "third", "first"])}
    asked = list(sizes(part, list(named(part, look)), luck, bare))
    if lost is not None:
        del asked[lost % len(asked)]
    for times, scale in SCALES[part.unit]:
        k = times * {"mm": pen.MM, "inch": pen.INCH}[part.unit]
        s, scratch = Paper(*PAPER, look), Paper(*PAPER, look)
        reach = {}
        for name, one in views_of(scratch, part, k, asked, corners(part), bare).items():
            scratch.measure()
            one.draw()
            reach[name] = scratch.reach
        at = placed(list(reach), reach, look["space"], look["angle"])
        whole = around(*(moved(reach[n], *at[n]) for n in reach))
        title = Title(look, fields(part, look, scale, Luck(f"{words}/{seed}/title")), s.width)
        low = MARGIN + title.high + 14
        room = s.width - 2 * MARGIN - 30 - (whole[2] - whole[0]), s.height - MARGIN - 8 - low - (whole[3] - whole[1])
        if min(room) >= 0:
            break
    else:
        raise ValueError(f"{words}: no scale has room for it")
    x, y = MARGIN + 15 + room[0] * luck.between(0.1, 0.9) - whole[0], low + room[1] * luck.between(0.3, 0.7) - whole[1]
    frame(s, look)
    title.draw(s, s.width - MARGIN, MARGIN)
    for name, one in views_of(s, part, k, asked, corners(part), bare).items():
        one.x, one.y = at[name][0] + x, at[name][1] + y
        one.draw()
    s.labels = {"format": FORMAT, "made": {"levels": words, "seed": seed, "comes": comes},
                "page": {"width": s.width, "height": s.height, "unit": "point", "from": "top left"},
                "unit": part.unit, "projection": look["angle"], "points_per_unit": round(k, 6), **s.labels}
    truth = {"title": part.title, "unit": part.unit} if comes == "none" else part.truth()
    must = {"two": "two solids give these views", "none": "this kind of shape is left out"}.get(comes)
    return s, {**truth, **({"must_ask": must} if must else {})}


def write(out, name, seed=0, lost=None):
    """The three files; gives the path of the PDF."""
    made = sheet(name, PARTS[name][1](), PARTS[name][2], seed, lost)
    return save(out, f"{name}-{seed}" + (f"-lost-{lost}" if lost is not None else ""), *made)


def with_room(name, make, seed):
    """The sheet of a part by chance. When its sizes have no room in any look, that of another part."""
    for more in range(9):
        try:
            return sheet(name, make(f"{seed}/{more}" if more else seed), "part", seed)
        except ValueError:
            pass
    raise ValueError(f"{name} {seed}: no part whose sizes have room")


def write_luck(out, seed, voxels=False, two=False):
    """`two`: without the view from the side."""
    def make(luck):
        part = by_luck(luck, voxels)
        return areas.Part(part.title, part.unit, part.material, part.views[:2], part.adds, part.cuts) if two else part

    name = f"luck{'-voxels' * voxels}{'-two' * two}"
    return save(out, f"{name}-{seed}", *with_room(name, make, seed))


def write_slanted(out, edge, way, holes):
    """A block with one slanted edge: `edge` is the number of it in slants.EDGES, `way` the views that it has."""
    name = f"edge-{edge}-{way}{'-holes' * holes}"
    return save(out, name, *sheet(name, one_block(EDGES[edge], way, holes), "part", edge))


def write_luck_slanted(out, seed, voxels=False, way="front-above"):
    name = f"luck-slanted{'-voxels' * voxels}-{way}"
    return save(out, f"{name}-{seed}", *with_room(name, lambda luck: by_luck_slanted(luck, voxels, way), seed))


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet of a part whose places have different heights.")
    ask.add_argument("part", nargs="?", choices=PARTS)
    ask.add_argument("--seed", type=int, default=0, help="another number, another look of the same part")
    ask.add_argument("--lost", type=int, help="the size with this number is not on the sheet")
    ask.add_argument("--luck", type=int, help="in place of a part: one by chance, with this number")
    ask.add_argument("--voxels", action="store_true", help="with --luck: the part can be hollow below")
    ask.add_argument("--two", action="store_true", help="with --luck: only two views")
    ask.add_argument("--slanted", choices=WAYS, help="with --luck: one edge of the part is cut slanted, and it has these views")
    ask.add_argument("--edge", type=int, help="a block with this one of its 12 edges cut slanted, in the views of --slanted")
    ask.add_argument("--holes", action="store_true", help="with --edge: with holes")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the parts")
    said = ask.parse_args()
    if said.list:
        print(*(f"{n:16} {about}: {comes}" for n, (about, _, comes) in PARTS.items()), sep="\n")
    elif said.edge is not None:
        print(write_slanted(said.out, said.edge, said.slanted or "front-above", said.holes))
    elif said.luck is not None and said.slanted:
        print(write_luck_slanted(said.out, said.luck, said.voxels, said.slanted))
    elif said.luck is not None:
        print(write_luck(said.out, said.luck, said.voxels, said.two))
    elif said.part:
        print(write(said.out, said.part, said.seed, said.lost))
    else:
        ask.error("name a part, or --luck, or --edge, or --list")


if __name__ == "__main__":
    main()
