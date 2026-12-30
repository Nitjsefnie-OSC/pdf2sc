"""Made-up sheets with sizes across a view whose number has no diameter sign (#301): round parts, where it is a diameter all the same
(turned.py), and flat ones, where it is a length (flat.py). Each sheet is drawn in several looks. All parts are made up; the truth
is what the sheet was drawn from. Original code, no packages; it draws with tests/drawings/pen.py.
Usage: python3 -I tests/round-or-flat/make.py [folder]    default: target/round-or-flat
"""

import importlib.util
import json
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
spec = importlib.util.spec_from_file_location("pen", HERE.parent / "drawings/pen.py")
pen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pen)

DIA = "\u00d8"
CHAIN = "10 3 2 3"
# How a sheet can look. `over`: extension lines begin at the edge and run a little into it. `chain`: how a centre line is drawn.
LOOKS = {
    "plain": {},
    "gap": {"words": "gap", "arrows": "open"},
    "over": {"over": True, "arrows": "slash"},
    "pieces": {"chain": "pieces"},
    "thin": {"chain": "thin", "words": "gap"},
}


class Page(pen.Sheet):
    """A sheet with views of parts whose axis runs level or up. Places on a view: along the axis, and across it from the axis."""

    def __init__(self, words="above", arrows="fill", over=False, chain="dash", up=False, centre=True, scale=1.0):
        super().__init__(842, 595, pen.MM, scale, arrows=arrows, words=words)
        self.over, self.chain, self.up, self.centre = over, chain, up, centre

    def p(self, along, across):
        return (across, along) if self.up else (along, across)

    def shape(self, points, dash="", close=True, width=1.0):
        self.edge([self.p(*q) for q in points], close, width, dash)

    def middle_line(self, a, b, across=0, along=None):
        """A centre line along the axis from a to b, or across it at `along`, in the way of this look."""
        if not self.centre:
            return
        ends = [self.p(a, across), self.p(b, across)] if along is None else [self.p(along, a), self.p(along, b)]
        (x1, y1), (x2, y2) = (self.at(*e) for e in ends)
        if self.chain != "pieces":
            self.line(x1, y1, x2, y2, 0.25, CHAIN if self.chain == "dash" else "")
            return
        long = max(abs(x2 - x1), abs(y2 - y1))
        u, v, at, big = (x2 - x1) / long, (y2 - y1) / long, 0, True
        while at < long:
            end = min(at + (10 if big else 2), long)
            self.line(x1 + u * at, y1 + v * at, x1 + u * end, y1 + v * end, 0.25)
            at, big = end + 3, not big

    def dim(self, a, b, off, value, sign=False, kind=None, words=None, **more):
        """A dimension between two places of the view. Across the axis its line stands `off` points before (-) or behind (+) them, along
        it below (-) or above. `kind`: what it is in truth."""
        crosses = a[0] == b[0]
        kind = kind or ("diameter" if sign else "length")
        a, b = sorted((a, b))
        flip = -1 if crosses != self.up else 1
        said = words or (DIA if sign else "") + f"{value:g}"
        self.across(self.p(*a), self.p(*b), off * flip, said, value, kind=kind, **more)
        self.sizes[-1]["text"] = said
        if self.over:
            way = -1 if off < 0 else 1
            u, v = self.p(way, 0) if crosses else self.p(0, way)
            for q in (a, b):
                x, y = self.at(*self.p(*q))
                self.line(x + 3 * u, y + 3 * v, x - 5 * u, y - 5 * v, 0.25)

    def d(self, along, d, off, sign=False, words=None, **more):
        """A diameter across the side view at this place along the axis."""
        self.dim((along, -d / 2), (along, d / 2), off, d, sign, "diameter", words, **more)

    def on_part(self, along, d, sign):
        """A diameter whose line stands on the part itself, from edge to edge, without extension lines."""
        a, b = self.at(*self.p(along, -d / 2)), self.at(*self.p(along, d / 2))
        self.line(*a, *b, 0.25)
        angle = 0 if self.up else 90
        self.arrow(*a, angle + 180)
        self.arrow(*b, angle)
        words = (DIA if sign else "") + f"{d:g}"
        x, y = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
        half = self.wide(words) / 2
        x, y = (x - half - 16, y + 3) if self.up else (x - 3, y + 16 - half)
        self.text(x, y, words, turn=0 if self.up else 90)
        place = (x + half, y + 3.5) if self.up else (x - 3.5, y + half)
        self.know("diameter", d, *place, [a, b])
        self.sizes[-1]["text"] = words

    def side(self, steps, bore=0, cut=0, section=False, lines=True):
        """A turned part from its side. `steps`: (diameter, length) from its first end on; `cut`: a chamfer at both ends."""
        x, top = 0, []
        last = len(steps) - 1
        for i, (d, long) in enumerate(steps):
            r = d / 2
            top += [(x, r - cut), (x + cut, r)] if i == 0 and cut else [(x, r)]
            x += long
            top += [(x - cut, r), (x, r - cut)] if i == last and cut else [(x, r)]
        self.shape(top + [(u, -v) for u, v in reversed(top)])
        at = 0
        for (d, long), (e, _) in zip(steps, steps[1:]):
            at += long
            if lines:
                self.shape([(at, -min(d, e) / 2), (at, min(d, e) / 2)], close=False)
        if cut:
            for u, d in ((cut, steps[0][0]), (x - cut, steps[-1][0])):
                self.shape([(u, -d / 2), (u, d / 2)], close=False)
        if bore:
            for v in (-bore / 2, bore / 2):
                self.shape([(0, v), (x, v)], "" if section else "4 2", False, 1.0 if section else 0.35)
        if section:
            self.hatch(x, bore / 2, steps[0][0] / 2)
        self.middle_line(-4, x + 4)
        return x

    def hatch(self, long, low, high):
        """Slanted lines in the wall of a tube on both sides of its bore."""
        wall, step = high - low, 3
        for side in (1, -1):
            for i in range(int((long + wall) / step) + 1):
                a = i * step - wall
                u, v = max(a, 0), min(a + wall, long)
                if v - u > 0.5:
                    self.shape([(u, side * (low + u - a)), (v, side * (low + v - a))], close=False, width=0.25)

    def rounds(self, along, *all_):
        """The view of a round part along its axis."""
        for d in all_:
            self.arc(*self.at(*self.p(along, 0)), d / 2 * self.unit)
        r = max(all_) / 2 + 3
        self.middle_line(along - r, along + r)
        self.middle_line(-r, r, along=along)

    def box(self, along, long, across):
        """A rectangle even about the axis."""
        self.shape([(along, -across / 2), (along + long, -across / 2), (along + long, across / 2), (along, across / 2)])

    def end(self, name, notes=(), more=(("MATERIAL", "STEEL"),)):
        self.frame([("TITLE", name), ("SCALE", "1:1" if self.unit == pen.MM else "7:10"), ("DIMENSIONS IN", "MM"), *more, ("SHEET 1 OF 1", "REV 1")], notes=notes)
        return self


def sheets():
    """(name, the sheet) for each case in each look."""
    import flat
    import turned

    for draw in [*turned.CASES, *flat.CASES]:
        for look, says in LOOKS.items():
            name = draw.__name__.replace("_", "-")
            yield f"{name}-{look}", draw(lambda says=says, **own: Page(**{**says, **own}))


def write(out):
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    truth = {}
    for name, s in sheets():
        (out / f"{name}.pdf").write_bytes(s.pdf())
        truth[name] = [{k: one[k] for k in ("kind", "text", "value", "at")} for one in s.sizes if one["kind"] != "note"]
    rows = ",\n".join(f" {json.dumps(k)}: {json.dumps(v, ensure_ascii=False)}" for k, v in truth.items())
    (out / "truth.json").write_text("{\n" + rows + "\n}\n", encoding="utf-8")
    return truth


if __name__ == "__main__":
    folder = sys.argv[1] if len(sys.argv) > 1 else HERE.parents[1] / "target/round-or-flat"
    print(f"{len(write(folder))} sheets in {folder}")
