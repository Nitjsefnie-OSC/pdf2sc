"""The true input of slice 11 for a made-up sheet (#319): the part as bodies whose numbers are formulas of the sizes, the views, the
sizes at their places and each stroke of the pen. It is what the slices before the check should hand to it, taken from the
objects that make the sheet (tests/sheets) and not from a reader. One file of plain lines for each sheet; README.md beside
the crate says what each line is.

python3 -I slices/11-check/tools/truth.py --out target/check-cases [--sheets tests/sheets] [--seeds 3] [--only block/tidy]

Original code, no packages. It shares no code with the check, which is written in Rust.
"""

import argparse
import math
import pathlib
import re
import sys

sys.dont_write_bytecode = True
HEAD = "pdf2sc check case 1"


def num(n):
    return f"{n:.6f}".rstrip("0").rstrip(".") or "0"


class Form:
    """A number as a sum: `rest` and so many times each size."""

    def __init__(self, rest=0.0, by=None):
        self.rest, self.by = rest, dict(by or {})

    def plus(self, other, k=1.0):
        by = dict(self.by)
        for i, n in other.by.items():
            by[i] = by.get(i, 0.0) + k * n
        return Form(self.rest + k * other.rest, {i: n for i, n in by.items() if abs(n) > 1e-12})

    def times(self, k):
        return Form().plus(self, k)

    def said(self):
        return "|".join([num(self.rest), *(f"{i}:{num(n)}" for i, n in sorted(self.by.items()))])


def size_of(i):
    return Form(0.0, {i: 1.0})


def key(n):
    return round(n, 7) + 0.0


class Known:
    """What the sizes say about the places along each axis, found by going from the corner 0, 0, 0 along the sizes."""

    def __init__(self):
        self.at = [{0.0: Form()}, {0.0: Form()}, {0.0: Form()}]
        self.edges = [[], [], []]  # (from, to, the number of the size), from below to
        self.wide = {}  # a round body, by id -> the form of its diameter

    def edge(self, axis, a, b, i):
        if abs(a - b) > 1e-9:
            self.edges[axis].append((key(min(a, b)), key(max(a, b)), i))

    def put(self, axis, n, form):
        if key(n) not in self.at[axis]:
            self.at[axis][key(n)] = form
            return True
        return False

    def get(self, axis, n):
        return self.at[axis].get(key(n))

    def settle(self, rounds):
        """`rounds`: (body, axis, middle across it (two numbers), diameter)."""
        again = True
        while again:
            again = False
            for axis in range(3):
                for a, b, i in self.edges[axis]:
                    fa, fb, middle = self.get(axis, a), self.get(axis, b), self.get(axis, (a + b) / 2)
                    if fa and not fb:
                        again |= self.put(axis, b, fa.plus(size_of(i)))
                    elif fb and not fa:
                        again |= self.put(axis, a, fb.plus(size_of(i), -1))
                    elif not fa and not fb and middle:  # as far to each side of a known middle
                        again |= self.put(axis, a, middle.plus(size_of(i), -0.5)) | self.put(axis, b, middle.plus(size_of(i), 0.5))
            for body, axis, at, d in rounds:
                for ax, c in zip([k for k in range(3) if k != axis], at):
                    low, mid, high, wide = self.get(ax, c - d / 2), self.get(ax, c), self.get(ax, c + d / 2), self.wide.get(id(body))
                    if low and high and not wide:
                        self.wide[id(body)] = wide = high.plus(low, -1)
                        again = True
                    if low and high and not mid:
                        again |= self.put(ax, c, low.plus(high).times(0.5))
                    if wide:
                        for have, n, k in ((low, c - d / 2, 0.5), (mid, c, 0.0), (high, c + d / 2, -0.5)):
                            if have:  # the two others follow from one of the three and the diameter
                                base = have.plus(wide, k)
                                again |= self.put(ax, c - d / 2, base.plus(wide, -0.5)) | self.put(ax, c, base) | self.put(ax, c + d / 2, base.plus(wide, 0.5))
                                break

    def form(self, axis, n):
        return (self.get(axis, n) or Form(n)).said()


def measured_axis(one):
    """Along which axis of the part a size between two points measures, as unfit.length has it."""
    if one.side in ("below", "above"):
        return 1 if one.view == "side" else 0
    return 1 if one.view == "above" else 2


def plan(part, tied, labels, Rod, Bar):
    """The bodies of the part as lines of the file. `tied`: (the size of the part, the numbers of its labels)."""
    known = Known()
    is_round = lambda body: hasattr(body, "axis") and hasattr(body, "d")
    rounds = [(b, b.axis, b.at, b.d) for b in (*part.adds, *part.cuts) if is_round(b)]
    spread = []  # (a round on a circle that is only drawn, that circle, the number of its size)
    for one, numbers in tied:
        usable = lambda i: labels[i].get("value") is not None and "drawn" not in labels[i] and "letter" not in labels[i]
        if hasattr(one, "a"):  # between two points
            if usable(numbers[0]):
                axis = measured_axis(one)
                known.edge(axis, one.a[axis], one.b[axis], numbers[0])
            continue
        rod, kinds = one.rod, [labels[i]["kind"] for i in numbers]
        first = numbers[0]
        if usable(first):
            form = size_of(first).times(2.0 if kinds[0] == "radius" else 1.0)
            if rod in getattr(part, "circles", ()):
                spread.append((rod, form))
            for body, *_ in rounds:
                if body is rod or (one.count > 1 and abs(body.d - rod.d) < 1e-9 and body in part.cuts and rod in part.cuts):
                    known.wide[id(body)] = form
        rest = numbers[1:]
        if getattr(one, "deep", False) and rest and usable(rest[0]):
            known.edge(rod.axis, rod.a, rod.b, rest.pop(0))
        if one.wide and len(rest) == 2:
            if usable(rest[0]):
                known.wide[id(one.wide)] = size_of(rest[0])
            if usable(rest[1]):
                known.edge(one.wide.axis, one.wide.a, one.wide.b, rest[1])
    known.settle(rounds)
    for circle, form in spread:  # holes on a circle: as far from its middle as its diameter says
        axes = [k for k in range(3) if k != circle.axis]
        for body, axis, at, _ in rounds:
            off = [at[0] - circle.at[0], at[1] - circle.at[1]]
            if axis == circle.axis and body is not circle and abs(math.hypot(*off) - circle.d / 2) < 1e-9:
                for ax, c, o, m in zip(axes, at, off, circle.at):
                    if known.get(ax, m) and abs(o) > 1e-9:
                        known.put(ax, c, known.get(ax, m).plus(form, o / circle.d))
        known.settle(rounds)
    out = []
    for cut, bodies in ((False, part.adds), (True, part.cuts)):
        for body in bodies:
            head = f"body {'cut' if cut else 'add'}"
            if is_round(body):
                i, j = [k for k in range(3) if k != body.axis]
                wide = (known.wide.get(id(body)) or Form(body.d)).said()
                out.append(f"{head} round {body.axis} {known.form(i, body.at[0])} {known.form(j, body.at[1])} {wide} {wide} {known.form(body.axis, body.a)} {known.form(body.axis, body.b)}")
            elif isinstance(body, Bar):
                corners = " ".join(f"{known.form(0, x)} {known.form(2, z)} 0" for x, z in body.corners)
                out.append(f"{head} pushed 1 {known.form(1, 0)} {known.form(1, body.deep)} {len(body.corners)} {corners}")
            elif hasattr(body, "long"):  # a slot with round ends: a box whose corners are half as round as it is wide
                (x, z), half, r = body.at, body.long / 2, body.d / 2
                low, high = known.get(2, z - r), known.get(2, z + r)
                round_ = high.plus(low, -1).times(0.5).said() if low and high else num(r)
                corners = " ".join(f"{known.form(0, x + u * half)} {known.form(2, z + v * r)} {round_}" for u, v in ((-1, -1), (1, -1), (1, 1), (-1, 1)))
                out.append(f"{head} pushed 1 {known.form(1, 0)} {known.form(1, body.deep)} 4 {corners}")
            else:
                raise ValueError(f"a body that this tool does not know: {body}")
    return out


def step(text, value):
    """One of the last digit of a number as it is written: 0.001 for 0.375, 1 for 12, an eighth for 1 3/8."""
    for word in re.findall(r"\d*\.\d+|\d+", text):
        if value is not None and abs(float(word) - value) < 1e-9:
            return 10.0 ** -len(word.partition(".")[2])
    fraction = re.search(r"\d/([1-9]\d*)", text)
    return 1.0 / int(fraction[1]) if fraction else 1.0


def strokes(s):
    """What the pen drew, from the top left corner, y down."""
    down = lambda x, y: f"{num(round(x, 3))} {num(round(s.height - y, 3))}"
    out = []
    for what, *rest in getattr(s, "ink_log", []):
        if what == "line":
            x1, y1, x2, y2, width, dash = rest
            out.append(f"stroke line {down(x1, y1)} {down(x2, y2)} {num(width)} {dash.replace(' ', ',') or '-'}")
        elif what == "arc":
            x, y, r, start, end, width, dash = rest
            out.append(f"stroke arc {down(x, y)} {num(round(r, 3))} {num(-start)} {num(start - end)} {num(width)} {dash.replace(' ', ',') or '-'}")
        else:
            points, width, dash = rest
            for (x1, y1), (x2, y2) in zip(points, points[1:]):
                out.append(f"stroke line {down(x1, y1)} {down(x2, y2)} {num(width)} {dash.replace(' ', ',') or '-'}")
    return out


def watch(make, drawn, paper):
    """Makes the pen, the views and the sizes of tests/sheets write down what they do. Nothing of the sheet changes."""
    base = paper.pen.Sheet
    line, arc, path, long, round_ = base.line, base.arc, paper.Paper.path, drawn.View.long, drawn.View.round
    by_ruler, by_compass = paper.Paper.line, getattr(paper.Paper, "ring", None)

    def log(s, *what):
        s.__dict__.setdefault("ink_log", []).append(what)

    def new_line(self, x1, y1, x2, y2, width=0.35, dash=""):
        log(self, "line", x1, y1, x2, y2, width, dash)
        return line(self, x1, y1, x2, y2, width, dash)

    def new_arc(self, x, y, r, start=0, end=360, width=1.0, dash="", force=None):
        log(self, "arc", x, y, r, start, end, width, dash)
        return arc(self, x, y, r, start, end, width, dash, force)

    def new_path(self, points, width, close=False, fill=False, dash=""):
        if not fill:
            log(self, "path", list(points) + ([points[0]] if close else []), width, dash)
        return path(self, points, width, close, fill, dash)

    # A line that a person ruled is many short pieces, each with its own width: here it is the one line that was meant.
    def new_ruled(self, x1, y1, x2, y2, width=0.35, dash=""):
        if self.look.get("ruled"):
            log(self, "line", x1, y1, x2, y2, width, dash)
        return by_ruler(self, x1, y1, x2, y2, width, dash)

    def new_ring(self, x, y, r, width, dash="", start=0, end=360):
        if self.look.get("ruled"):
            log(self, "arc", x, y, r, start, end, width, dash)
        return by_compass(self, x, y, r, width, dash, start, end)

    def tie(old):
        def new(self, one, *more):
            before = len(self.s.labels["sizes"])
            out = old(self, one, *more)
            self.s.__dict__.setdefault("tied", []).append((one, list(range(before, len(self.s.labels["sizes"])))))
            return out
        return new

    base.line, base.arc, paper.Paper.path = new_line, new_arc, new_path
    paper.Paper.line = new_ruled
    if by_compass:
        paper.Paper.ring = new_ring
    drawn.View.long, drawn.View.round = tie(long), tie(round_)


def case(make, solid, parts, part_name, style, seed):
    """The lines of the file for one sheet, or none when the sheet is not for this slice: it has no one part."""
    if getattr(make.PARTS[part_name](), "items", ()):
        return None
    seen, views = {}, {}
    old, old_view = make.attempt, getattr(make, "one_view", None)

    def attempt(part, look, words, paper, scale, name):
        s = old(part, look, words, paper, scale, name)
        if s:
            seen["part"] = part
        return s

    def one_view(s, part, look, name, *more):
        views[name] = old_view(s, part, look, name, *more)
        return views[name]

    make.attempt = attempt
    if old_view:
        make.one_view = one_view
    try:
        s, truth = make.sheet(part_name, style, seed)
    finally:
        make.attempt = old
        if old_view:
            make.one_view = old_view
    labels, shown = s.labels, seen["part"]
    if s.look.get("lost"):  # aged.py takes one number away when it paints the sheet; nothing is painted here, so one is taken by the seed
        one = [n for n in labels["sizes"] if n["kind"] != "depth"][seed % sum(n["kind"] != "depth" for n in labels["sizes"])]
        one["value"], one["text"] = None, "?"
    out = [HEAD, f"name {part_name}/{style}/{seed}", f"unit {labels['unit']}"]
    if truth.get("must_ask"):
        out.append(f"must_ask {truth['must_ask']}")
    for label in labels["views"]:
        name = label.get("of", label["name"])
        view = views[label["name"]] if label["name"] in views else None
        _, right, up = solid.VIEWS[name]
        kind, more = "plain", "-"
        if label["name"] == "detail":
            kind = "detail"
        elif getattr(view, "at", None) is not None and type(view).__name__ == "Cut":
            kind, more = "section", num(view.at)
        elif getattr(view, "gone", None):
            kind, more = "broken", f"{num(view.gone[0])},{num(view.gone[1])},{num(view.ROOM)}"
        k = labels["points_per_unit"] * label.get("times", 1)
        out.append(f"view {name} {kind} {num(k)} {' '.join(num(n) for n in label['box'])} {' '.join(num(n) for n in (*right, *up))} {more}")
    for label in labels["sizes"]:
        text = label["text"]
        flags = [name for name in ("broken", "letter", "drawn") if name in label] or ["-"]
        value = "-" if label["value"] is None else num(label["value"])
        if "circle" in label["measures"]:
            place = "circle " + " ".join(num(n) for n in label["measures"]["circle"])
        else:
            (a, b), line = label["measures"]["points"], label["line"] or label["measures"]["points"]
            place = "points " + " ".join(num(n) for p in (a, b, *line) for n in p)
        out.append(f"size {label['kind']} {value} {num(step(text, label["value"]))} {label['count']} {label['view']} {','.join(flags)} {place} | {text}")
    out += plan(shown, getattr(s, "tied", []), labels["sizes"], parts.Rod, parts.Bar)
    out += strokes(s)
    return out


def main():
    ask = argparse.ArgumentParser(description="Writes the true input of slice 11 for the made-up sheets.")
    ask.add_argument("--sheets", default="tests/sheets", help="the folder with make.py of the made-up sheets")
    ask.add_argument("--out", default="target/check-cases")
    ask.add_argument("--seeds", type=int, default=3)
    ask.add_argument("--only", default="", help="part/style, for one sheet")
    said = ask.parse_args()
    sys.path.insert(0, str(pathlib.Path(said.sheets).resolve()))
    import drawn, make, paper, parts, solid  # noqa: E401
    watch(make, drawn, paper)
    out = pathlib.Path(said.out)
    out.mkdir(parents=True, exist_ok=True)
    count = skipped = failed = 0
    for part in make.PARTS:
        for style in make.STYLES:
            if said.only and said.only != f"{part}/{style}":
                continue
            if hasattr(make, "fits") and not make.fits(part, style):
                continue
            for seed in range(said.seeds):
                try:
                    lines = case(make, solid, parts, part, style, seed)
                except ValueError as why:  # a sheet that is not measured proves nothing
                    print(f"{part}/{style}/{seed}: {why}", file=sys.stderr)
                    failed += 1
                    continue
                if lines is None:
                    skipped += 1
                    continue
                (out / f"{part}-{style}-{seed}.case").write_text("\n".join(lines) + "\n", encoding="utf-8")
                count += 1
    print(f"{count} sheets in {out}; {skipped} show several parts and are not for this slice; {failed} could not be made")
    return 1 if failed or not count else 0


if __name__ == "__main__":
    sys.exit(main())
