"""Is a size across a view a diameter or a length (#301)? Scored on the sheets of make.py, or with --sheets on those of tests/sheets.
Usage: python3 -I tests/round-or-flat/score.py <program sizes> [--before <program sizes>] [--sheets N [--unsigned]] [--list] [--strict] [--asked N]
`--before`: the same program of an older state, to count the questions that are new at sizes that were right. `--sheets`: so many
seeds of each part and style of tests/sheets. `--strict`: end with an error when a wrong kind has no mark, or when a length is read as a diameter, also
with one. `--asked`: how many right lengths ask whether they are diameters. That is the price of the rule, and it must not grow: another
number is an error, a smaller one too, so that it is written down. The judge shares no code with what it judges. Original code, no packages.
"""

import argparse
import collections
import json
import math
import pathlib
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
STATES = ("right", "right, asked", "wrong, asked", "WRONG, NO MARK", "not found")
NEAR = 14  # points from the middle of the number
AT_ONCE = 40  # files for one run of the program


def read(program, paths):
    out = []
    for i in range(0, len(paths), AT_ONCE):
        run = subprocess.run([str(program), *map(str, paths[i:i + AT_ONCE])], capture_output=True, text=True, check=True)
        out += [json.loads(line) for line in run.stdout.splitlines()]
    return out


def small(folder):
    """The sheets of make.py: name -> its sizes."""
    sys.path.insert(0, str(HERE))
    import make

    return make.write(folder)


def untidy(folder, seeds, unsigned):
    """Those of tests/sheets, in the same form. `unsigned`: the diameters across a view from the side are written without their sign."""
    sys.path.insert(0, str(HERE.parent / "sheets"))
    import drawn
    import make

    if unsigned:
        drawn.View.words = lambda self, one: drawn.number(self.value(one), self.part.unit, self.look)

    truth = {}
    pairs = [(part, style) for part in make.PARTS for style in make.STYLES if make.fits(part, style)]
    for part, style in pairs:
        for seed in range(seeds):
            # The program reads lines, and no pictures.
            if not make.looks(style, make.Luck(make.sheet_name(part, style, seed)))["picture"]:
                path = make.write(folder, part, style, seed)
                labels = json.loads(path.with_suffix(".labels.json").read_text(encoding="utf-8"))["sizes"]
                middle = lambda b: [(b[0] + b[2]) / 2, (b[1] + b[3]) / 2]
                truth[path.stem] = [{**{k: one[k] for k in ("kind", "text", "value")}, "at": middle(one["box"])} for one in labels
                                    if one["kind"] in ("length", "diameter") and one["value"] is not None]
    return truth


def find(label, sizes):
    same = [s for s in sizes if s["value"] is not None and abs(s["value"] - label["value"]) < 1e-6]
    best = min(same, key=lambda s: math.dist(s["at"], label["at"]), default=None)
    return best if best and math.dist(best["at"], label["at"]) < NEAR + 6 * max(0, len(label["text"]) - 4) else None


def state(label, one):
    if one is None:
        return "not found"
    asked = one["doubts"] or one["others"]
    if one["kind"] == label["kind"]:
        return "right, asked" if asked else "right"
    return "wrong, asked" if asked else "WRONG, NO MARK"


def judge(truth, pages):
    """(sheet, label, what was found, its state) for each size."""
    out = []
    for (name, labels), page in zip(truth.items(), pages, strict=True):
        for label in labels:
            one = find(label, page.get("sizes", []))
            out.append((name, label, one, state(label, one)))
    return out


def group(label):
    if label["kind"] == "length":
        return "a length"
    return "a diameter with its sign" if "\u00d8" in label["text"] else "a diameter without a sign"


def needless(rows):
    """The right lengths that ask whether they are diameters."""
    asks = lambda one: any(code == "LengthOrDiameter" for code, _ in one["doubts"])
    return [(name, label["text"]) for name, label, one, _ in rows if label["kind"] == "length" and one and one["kind"] == "length" and asks(one)]


def table(title, rows):
    print(f"\n| {title} | {' | '.join(STATES)} |\n|---|{'---|' * len(STATES)}")
    count = collections.defaultdict(collections.Counter)
    for _, label, _, what in rows:
        count[group(label)][what] += 1
    for name in sorted(count):
        print(f"| {name} | " + " | ".join(str(count[name][s]) for s in STATES) + " |")


def main():
    ask = argparse.ArgumentParser(description=__doc__)
    ask.add_argument("program", type=pathlib.Path)
    ask.add_argument("--before", type=pathlib.Path)
    ask.add_argument("--sheets", type=int, default=0)
    ask.add_argument("--unsigned", action="store_true", help="with --sheets: no sign at the diameters of a side view")
    ask.add_argument("--list", action="store_true", help="name each size that is not right")
    ask.add_argument("--strict", action="store_true")
    ask.add_argument("--asked", type=int)
    args = ask.parse_args()
    with tempfile.TemporaryDirectory(prefix="round-or-flat-") as folder:
        truth = untidy(folder, args.sheets, args.unsigned) if args.sheets else small(folder)
        paths = [pathlib.Path(folder) / f"{name}.pdf" for name in truth]
        now = judge(truth, read(args.program, paths))
        old = judge(truth, read(args.before, paths)) if args.before else None
    print(f"{len(truth)} sheets, {len(now)} sizes")
    if old:
        table("before", old)
    table("now", now)
    if old:
        new = [b for a, b in zip(old, now) if a[3] == "right" and b[3] != "right"]
        print(f"\nright before and not now: {len(new)}")
        for name, label, one, what in new:
            print(f"  {name}: {label['text']} ({label['kind']}): {what}: {one and one['doubts']}")
    if args.list:
        for name, label, one, what in now:
            if what != "right":
                print(f"{name}: {label['text']} ({label['kind']}): {what}: {one and [one['kind'], *(d[1] for d in one['doubts'])]}")
    asked = needless(now)
    print(f"\nright lengths that ask whether they are diameters: {len(asked)}")
    if args.list:
        print("\n".join(f"  {name}: {text}" for name, text in asked))
    if args.strict and any(what == "WRONG, NO MARK" for *_, what in now):
        sys.exit("a size has the wrong kind, and nothing says so")
    if args.strict and any(group(label) == "a length" and what == "wrong, asked" for _, label, _, what in now):
        sys.exit("a length is read as another kind")
    if args.asked not in (None, len(asked)):
        sys.exit(f"{len(asked)} right lengths ask whether they are diameters, and it was {args.asked}")


if __name__ == "__main__":
    main()
