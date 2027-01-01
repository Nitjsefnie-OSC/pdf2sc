"""Sheets of round parts with equal round bites around the rim, whose note says how many there are (#475): `8X` stands at one bite, and each
bite is an arc and no whole circle.

python3 -I tests/sheets/rims.py <shape>-<unit>-<count>[-<how>] [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/rims.py --list                                                      the sheets, and what has to come out

Even seeds are drawn in third angle, odd ones in first. The parts are made up, with sizes of our own. Original code, no packages.
"""

import math
import pathlib
import sys
from dataclasses import dataclass

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import laid  # noqa: E402
from drawn import View, number  # noqa: E402
from paper import CAP, DIA  # noqa: E402
from parts import INCH, Long, Part, Rod, Round  # noqa: E402
from solid import VIEWS, seen  # noqa: E402
from styles import Luck, looks  # noqa: E402

COUNTS = 3, 4, 6, 8
# The rim and how thick it is; the hub and how long all is; the circle on which the bites stand, and a bite.
SIZES = {"mm": (60, 14, 24, 40, 64, 12), "inch": (2.5, 0.5, 1, 1.75, 2.75, 0.5)}
SHAPES = {"knob": "a turned part with a hub", "disc": "a round plate"}
# What is wrong with the sheet, or how it says it, and what has to come out.
HOWS = {
    "fits": ("as it is drawn", "part"),
    "rows": ("the note has three rows, and its leader ends at the middle of a bite, beside the part", "part"),
    "behind": ("one bite is not drawn in the view of the end, as where a number stands over it", "question"),
    "larger": ("one bite is a little larger", "question"),
    "off": ("one bite stands a little off the circle", "question"),
    "aside": ("one bite stands a little aside, so that they are not even", "question"),
    "more": ("the note says one more than there are", "question"),
    "ring": ("as many holes as wide stand on a second circle, and no size says which are meant", "question"),
}


def names():
    for shape in SHAPES:
        for unit in SIZES:
            for n in COUNTS:
                for how in HOWS:
                    if how in ("fits", "rows") or n in (4, 6):
                        yield f"{shape}-{unit}-{n}" + ("" if how == "fits" else f"-{how}"), (shape, unit, n, how)


SHEETS = dict(names())


def about(name):
    shape, _, n, how = SHEETS[name]
    return f"{SHAPES[shape]}, {n} bites: {HOWS[how][0]}: a {HOWS[how][1]}"


def bitten(rim, circle, bite):
    """The area that one bite takes from a disc: what two circles share, as two segments."""
    a, b, off = rim / 2, bite / 2, circle / 2
    at = (off**2 + a**2 - b**2) / (2 * off)  # from the middle of the disc to the chord that both circles have
    segment = lambda r, h: r * r * math.acos(h / r) - h * math.sqrt(r * r - h * h)
    return segment(a, at) + segment(b, off - at)


@dataclass(frozen=True)
class Bites(Round):
    """The note of the bites: `said`, how many it says, and `circle`, the one on which they stand."""
    said: int = 0
    circle: float = 0
    rows: bool = False


class Rim(Part):
    """Its bites lie half beside it, so its volume and its box are not those of bodies that lie within each other."""

    def outline(self):
        """The corners of the rim: (the angle, the middle of its bite), two for each bite."""
        rim, out = self.adds[0], []
        for bite in self.bites():
            y, z = (n - rim.d / 2 for n in bite.at)
            far, at = math.hypot(y, z), math.atan2(z, y)
            half = math.acos((far**2 + rim.d**2 / 4 - bite.d**2 / 4) / (far * rim.d))
            out += [(at - half, bite), (at + half, bite)]
        return out

    def bites(self):
        return [c for c in self.cuts if c.d < self.adds[0].d and c.b > self.adds[0].b]

    def reach(self):
        """The least and the greatest place of the bitten rim: to the right, and up."""
        r, ends = self.adds[0].d / 2, [angle for angle, _ in self.outline()]
        gone = list(zip(ends[::2], ends[1::2]))
        inside = lambda a: any((a - low) % math.tau < high - low for low, high in gone)
        ends += [a for a in (0, math.pi / 2, math.pi, 1.5 * math.pi) if not inside(a)]
        both = [[r + r * way(a) for a in ends] for way in (math.cos, math.sin)]
        return [min(one) for one in both], [max(one) for one in both]

    def truth(self):
        rim, *hubs = self.adds
        mm = INCH if self.unit == "inch" else 1.0
        gone = sum(bitten(rim.d, 2 * math.dist(b.at, rim.at), b.d) for b in self.bites())
        holes = [c for c in self.cuts if c not in self.bites()]
        bodies = [(rim.volume() - gone * rim.b, rim.b / 2), *((h.volume(), (h.a + h.b) / 2) for h in hubs)]
        bodies += [(-h.volume(), (h.a + h.b) / 2) for h in holes]
        volume = sum(v for v, _ in bodies)
        low, high = self.reach()
        long = max(a.b for a in self.adds)
        exact = lambda some: [round(n * mm, 9) for n in some]
        return {"title": self.title, "unit": self.unit, "volume_mm3": round(volume * mm**3, 6),
                "box_mm": exact((long, *(b - a for a, b in zip(low, high)))),
                "center_of_mass_mm": exact((sum(v * x for v, x in bodies) / volume, *(rim.d / 2 - n for n in low))),
                "holes_mm": [{"diameter": round(h.d * mm, 9), "from": exact(h.point(h.a)), "to": exact(h.point(h.b))} for h in holes]}


def rim(shape, unit, n, how):
    wide, thick, hub, long, circle, bite = SIZES[unit]
    r = wide / 2
    on = lambda far, degrees: (r + far * math.cos(math.radians(degrees)), r + far * math.sin(math.radians(degrees)))
    cut = lambda i, far=circle / 2, d=bite, aside=0.0: Rod(0, on(far, 90 + 360 / n * i + aside), d, -thick, 2 * thick)
    bites = [cut(i) for i in range(n)]
    if how == "larger":
        bites[1] = cut(1, d=bite * 1.1)
    if how == "off":
        bites[1] = cut(1, far=circle / 2 - bite / 12)
    if how == "aside":
        bites[1] = cut(1, aside=4.0)
    holes = []
    if how == "ring":  # the bites are smaller here, so that there is room for both
        circle = {"mm": 62, "inch": 2.625}[unit]
        bites = [cut(i, far=circle / 2, d=bite * 0.6) for i in range(n)]
        holes = [Rod(0, on(r * 0.62, 90 + 360 / n * i), bite * 0.6, 0, thick) for i in range(n)]
    body, adds = Rod(0, (r, r), wide, 0, thick), []
    sizes = [Long("front", (0, 0, 0), (thick, 0, 0), "below"), Round("side", body, "right")]
    if shape == "knob":
        adds = [Rod(0, (r, r), hub if how != "ring" else hub / 2, thick, long)]
        at = r - adds[0].d / 2
        sizes += [Long("front", (0, 0, 0), (long, 0, at), "below", 1), Long("front", (long, 0, at), (long, 0, wide - at), "right", round=True)]
    sizes.append(Bites("side", bites[0], "left", said=n + (how == "more"), circle=circle, rows=how == "rows"))
    return Rim("KNOB" if shape == "knob" else "DISC", unit, "STEEL", ("front", "side"), (body, *adds), (*bites, *holes), tuple(sizes),
               SHAPES[shape], circles=(Rod(0, (r, r), circle, 0, thick),))


class Rimmed(View):
    """A view of such a part. What hides what comes from the rays of solid.py, as for each other part."""

    def __init__(self, s, part, name, asked, k, gone=None):
        self.s, self.part, self.name, self.asked, self.k, self.look = s, part, name, asked, k, s.look
        self.gone = gone  # the bite that a number stands over
        self.lines, self.rounds = self.from_the_end() if name != "front" else self.from_the_side()
        self.x = self.y = 0.0
        low, high = part.reach()
        if name == "left":  # from there the right is the left
            low, high = [-high[0], low[1]], [-low[0], high[1]]
        if name == "front":
            low, high = [0, low[1]], [max(a.b for a in part.adds), high[1]]
        self.low, self.size = tuple(low), tuple(b - a for a, b in zip(low, high))

    def has(self, rod):
        """The axis of a bite lies beside the part: the view from the side does not show it."""
        return self.name != "front" or rod not in self.part.bites()

    def from_the_end(self):
        part, sign = self.part, 1 if self.name == "right" else -1
        flat = lambda at: (sign * at[0], at[1])
        body, rounds = part.adds[0], []
        turned = lambda a, b: (a, b) if sign > 0 else (180 - b, 180 - a)
        corners = [(math.degrees(a), bite) for a, bite in part.outline()]
        for i in range(0, len(corners), 2):
            (_, bite), (end, _) = corners[i], corners[i + 1]
            start = corners[(i + 2) % len(corners)][0]
            rounds.append((flat(body.at), body.d / 2, True, *turned(end, end + (start - end) % 360)))
            # The bite runs from one corner over its deepest place to the other one.
            ways = [math.degrees(math.atan2(body.at[1] + body.d / 2 * math.sin(math.radians(a)) - bite.at[1],
                                            body.at[0] + body.d / 2 * math.cos(math.radians(a)) - bite.at[0])) for a, _ in corners[i:i + 2]]
            if bite != self.gone:
                rounds.append((flat(bite.at), bite.d / 2, True, *turned(ways[1], ways[1] + (ways[0] - ways[1]) % 360)))
        rounds += [(flat(one.at), one.d / 2, one.b > body.b and sign > 0 or one.b == body.b) for one in (*part.adds[1:], *(c for c in part.cuts if c not in part.bites()))]
        return [], rounds

    def from_the_side(self):
        part, body = self.part, self.part.adds[0]
        r, eye = body.d / 2, VIEWS["front"][0]
        at = {}  # height: is its line seen
        def edge(y, z, a, b):
            key = round(z, 6), a, b
            at[key] = at.get(key, False) or seen(part, ((a + b) / 2, y, z), (1, 0, 0), eye, r * 2e-5)
        ends = [(a, bite) for a, bite in part.outline()]
        for a, _ in ends:
            edge(r + r * math.cos(a), r + r * math.sin(a), 0, body.b)
        for bite in part.bites():  # where a bite turns away from the eye
            for way in (1, -1):
                y, z = bite.at[0], bite.at[1] + way * bite.d / 2
                if math.dist((y, z), body.at) < r - 1e-9:
                    edge(y, z, 0, body.b)
        low, high = part.reach()
        for z in (low[1], high[1]):
            if abs(abs(z - r) - r) < 1e-9:
                at[round(z, 6), 0, body.b] = True
        for hole in (c for c in part.cuts if c not in part.bites()):
            for way in (1, -1):
                edge(hole.at[0], hole.at[1] + way * hole.d / 2, 0, body.b)
        lines = [((a, z), (b, z), there) for (z, a, b), there in at.items()]
        lines += [((x, low[1]), (x, high[1]), True) for x in (0, body.b)]
        for hub in part.adds[1:]:
            lines += [((hub.a, r + way * hub.d / 2), (hub.b, r + way * hub.d / 2), True) for way in (1, -1)]
            lines.append(((hub.b, r - hub.d / 2), (hub.b, r + hub.d / 2), True))
        return lines, []

    def round(self, one, rows, nth):
        if not isinstance(one, Bites):
            return super().round(one, rows, nth)
        s, look, unit = self.s, self.look, self.part.unit
        size, circle = f"{DIA}{number(one.rod.d, unit, look)}", f"{DIA}{number(one.circle, unit, look)}"
        words = [f"{size} THRU", f"EQ SP ON {circle} B.C.", f"{one.said} PLCS"] if one.rows else [f"{one.said}X {size} THRU EQ SP ON {circle} B.C."]
        where = self.flat(one.rod.point(one.rod.a))
        if one.rows:
            x, y = self.to_the_middle(one, where, rows)
        else:
            x, y = self.leader(one, rows, nth, True, 1)
        left = x - 3 - max(map(s.wide, words))
        puts = [s.put(left, y - CAP / 2 * look["size"] - i * 1.5 * look["size"], row) for i, row in enumerate(words)]
        s.is_size(" ".join(words), one.rod.d, "diameter", puts[0], {"circle": [*s.shown(*where), round(one.rod.d / 2 * self.k, 2)]}, count=one.said)

    def to_the_middle(self, one, where, rows):
        """A leader whose arrow ends at the middle of the bite, which lies beside the part."""
        s, look = self.s, self.look
        up = self.box()[3] + (look["first"] + (rows - 1) * look["step"] if rows else 0) + look["lift"] + 3 * look["size"]
        bend = where[0] - 0.8 * (up - where[1]), up
        s.line(*where, *bend, look["thin"])
        s.line(*bend, bend[0] - look["shoulder"], up, look["thin"])
        s.tip(*where, math.degrees(math.atan2(where[1] - up, where[0] - bend[0])))
        return bend[0] - look["shoulder"], up


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    shape, unit, n, how = SHEETS[name]
    luck = Luck(f"rims/{name}/{seed}")
    look = looks("tidy", luck)
    look["angle"] = ("third", "first")[seed % 2]
    part = rim(shape, unit, n, how)
    s = laid.sheet(part, look, luck, {"rims": name, "seed": seed, "comes": HOWS[how][1]}, lambda on, which, asked, k: Rimmed(on, part, which, asked, k, part.cuts[1] if how == "behind" else None))
    truth = part.truth()
    if HOWS[how][1] == "question":
        truth["must_ask"] = HOWS[how][0]
    return s, truth


def write(out, name, seed=0):
    return laid.save(out, f"rims-{name}-{seed}", *sheet(name, seed))


if __name__ == "__main__":
    laid.main("Makes one made-up test sheet of a round part with bites at its rim.", {n: about(n) for n in SHEETS}, write)
