"""How many sizes does the reader offer as fitting although they are wrong or stand at another place (#78)? On the sheets of make.py.
Usage: python3 -I tests/sure/score.py <program sizes> [--before <program sizes>] [--seeds N] [--first N] [--list] [--strict]
`<program sizes>`: target/release/examples/sizes. `--before`: the same program of an older state, to compare. `--first`: other sheets,
from this number on. `--strict`: end with an error when one size is offered and wrong.
A size is offered when it is joined, its length fits, and the reader has no doubt about it, as "Confirm all that fit" of the web page
takes it. The judge shares no code with the reader: it knows the ends of each dimension line from the pen that drew it. Original code.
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
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import make  # noqa: E402

STATES = ("right, offered", "right, asked", "wrong, asked", "WRONG, OFFERED", "not joined", "not found")
SAME = 0.12  # points: a place is written with two digits, and places closer than this are not told apart by anybody
AT_ONCE = 40  # files for one run of the program


def read(program, paths):
    out = []
    for i in range(0, len(paths), AT_ONCE):
        run = subprocess.run([str(program), *map(str, paths[i:i + AT_ONCE])], capture_output=True, text=True, check=True)
        out += [json.loads(line) for line in run.stdout.splitlines()]
    return out


def is_there(label, one):
    """Does it stand at its own place?"""
    points = one["points"]
    if circle := label["circle"]:
        x, y, r = circle
        return all(abs(math.dist(p, (x, y)) - r) < 3 * SAME for p in points)
    if len(points) != 2:
        return False
    a, b = label["points"]
    ends = lambda p, q: max(math.dist(p, a), math.dist(q, b)) < SAME
    return ends(*points) or ends(*reversed(points))


def is_offered(one):
    return bool(one["points"]) and one["fits"] is True and one["sure"] is True and not one["doubts"] and not one["others"]


def pairs(labels, sizes):
    """Each label with the number that was read where it was written: first one that says the same, then any other one."""
    left, found = list(sizes), {}
    for near, same in ((14, True), (6, False)):
        for i, label in enumerate(labels):
            fits = [s for s in left if math.dist(s["at"], label["at"]) < near and (not same or s["value"] == label["value"])]
            if i not in found and fits:
                found[i] = min(fits, key=lambda s: math.dist(s["at"], label["at"]))
                left.remove(found[i])
    # Behind them what nobody wrote.
    return [(label, found.get(i)) for i, label in enumerate(labels)] + [(None, one) for one in left]


def state(label, one, labels):
    if one is None:
        return "not found"
    # Two equal numbers may change places: nothing of the part is another one then.
    same = [o for o in labels if label and abs(o["value"] - label["value"]) < 1e-6]
    right = one["value"] is not None and any(abs(one["value"] - o["value"]) < 1e-6 and is_there(o, one) for o in same)
    if not one["points"]:
        return "not joined"
    if is_offered(one):
        return "right, offered" if right else "WRONG, OFFERED"
    return "right, asked" if right else "wrong, asked"


def judge(truth, pages):
    """(sheet, label, what was found, its state) for each size."""
    return [(name, label, one, state(label, one, labels)) for (name, labels), page in zip(truth.items(), pages, strict=True)
            for label, one in pairs(labels, page.get("sizes", []))]


def cause(label, one):
    """Why it was wrong, as the judge sees it: by what was written there."""
    if label is None or one["value"] != label["value"]:
        return "the number is another one, as with the digits of its neighbour"
    if label["circle"]:
        return "at a round that is nearly as large"
    a, b = label["points"]
    mine, its = math.dist(*one["points"]), math.dist(a, b)
    return "at a place that is as long" if abs(mine - its) < 0.6 else "at a place of another length: the scale is wrong"


def causes(rows):
    count = collections.Counter(cause(label, one) for _, label, one, what in rows if what == "WRONG, OFFERED")
    print("\n".join(f"- {n} {why}" for why, n in count.most_common()))


def table(title, rows):
    count = collections.defaultdict(collections.Counter)
    for name, _, _, what in rows:
        count[name.rsplit("-", 1)[0]][what] += 1
        count["**all**"][what] += 1
    print(f"\n| {title} | {' | '.join(STATES)} |\n|---|{'---|' * len(STATES)}")
    for name in [*make.KINDS, "**all**"]:
        print(f"| {name} | " + " | ".join(str(count[name][s]) for s in STATES) + " |")
    causes(rows)


def main():
    ask = argparse.ArgumentParser(description=__doc__)
    ask.add_argument("program", type=pathlib.Path)
    ask.add_argument("--before", type=pathlib.Path)
    ask.add_argument("--seeds", type=int, default=100)
    ask.add_argument("--first", type=int, default=0)
    ask.add_argument("--list", action="store_true", help="name each size that is offered and wrong")
    ask.add_argument("--strict", action="store_true")
    args = ask.parse_args()
    with tempfile.TemporaryDirectory(prefix="sure-") as folder:
        truth = make.write(folder, args.seeds, args.first)
        paths = [pathlib.Path(folder) / f"{name}.pdf" for name in truth]
        now = judge(truth, read(args.program, paths))
        old = judge(truth, read(args.before, paths)) if args.before else None
    print(f"{len(truth)} sheets, {sum(map(len, truth.values()))} sizes")
    if old:
        table("before", old)
    table("now", now)
    bad = [row for row in now if row[3] == "WRONG, OFFERED"]
    for name, label, one, _ in bad if args.list else ():
        print(f"{name}: {one['text']} at {one['points']}, not {label and (label['points'] or label['circle'])}")
    if args.strict and bad:
        sys.exit(f"\n{len(bad)} sizes are wrong and offered as fitting")


if __name__ == "__main__":
    main()
