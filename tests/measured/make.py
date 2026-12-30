"""Makes the cases of the trial "sizes from the lines" (#143), all from one seed: each made-up part x a factor x a sheet x a
title block. A case is what slices 5 and 6 would hand on: the places of the edges on the paper, with the error of its sheet.
No PDF is made and none is read: the trial begins where the lines are known.

    python3 -I tests/measured/make.py --seed 143 target/measured

Provenance: original. The papers are the published A and ANSI sizes; margins, errors and damage are made up and named below."""
import argparse
import json
import math
import random
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import parts as made  # noqa: E402

INCH = 25.4
PAPERS = {"A4": (297.0, 210.0), "A3": (420.0, 297.0), "Letter": (279.4, 215.9), "Tabloid": (431.8, 279.4)}
# What a frame leaves free: left, top, right, bottom. The finder knows these and no others.
USUAL = {"mm": [(10, 10, 10, 10), (20, 10, 10, 10)], "inch": [(12.7,) * 4, (6.35,) * 4]}
SCALES = [0.2, 0.5, 1.0, 2.0, 5.0]
SAID_WRONG = [0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0]
STEPS = [("A2 on A4", 0.5), ("A3 on A4", 210 / 297), ("A4 on A3", 297 / 210), ("Tabloid on Letter", 279.4 / 431.8),
         ("Tabloid across Letter", 215.9 / 279.4), ("A4 on A2", 2.0), ("A4 on Letter", 279.4 / 297), ("Letter on A4", 210 / 215.9)]
FACTORS = ["one", "fit", "step", "random", "random2", "apart"]
# The sheet: one standard deviation of the place of an edge in mm of the paper, what the finder is told, and how many of
# 100 texts are damaged. A scan is told one dot, which is less than some of its errors.
SHEETS = {"vector": ((0.002, 0.004), 0.01, 0), "scan300": ((0.05, 0.12), 25.4 / 300, 4),
          "scan200": ((0.08, 0.20), 25.4 / 200, 8), "scan100": ((0.15, 0.30), 25.4 / 100, 18)}
TITLES = ["scale and unit", "scale only", "unit only", "none", "wrong scale"]
SLIPS = ["38", "56", "17", "08", "49", "68", "14"]


def scale_for(part):
    one = INCH if part["unit"] == "inch" else 1.0
    largest = max(max(v["xs"] + v["ys"] + v["lone"] + [0]) for v in part["views"]) * one
    return max((s for s in SCALES if largest * s <= 120), default=SCALES[0])


def factor(kind, r):
    """The print across, how much longer the page is up than across, and a name for a step."""
    if kind == "one":
        return 1.0, 1.0, None
    if kind == "fit":
        return r.uniform(0.90, 1.10), 1.0, None
    if kind == "step":
        name, step = r.choice(STEPS)
        return step, 1.0, name
    if kind == "apart":
        print_ = r.choice([1.0, r.uniform(0.90, 1.10)])
        return print_, 1 + r.choice([-1, 1]) * r.uniform(0.008, 0.03), None
    return math.exp(r.uniform(math.log(0.5), math.log(2.0))), 1.0, None


def damage(text, r):
    """One slip of a reader: a digit taken for another, a lost point, a sign taken for a letter, a blot, a lost digit."""
    kind = r.choice(["digit", "digit", "digit", "point", "point", "sign", "blot", "blot", "lost"])
    digits = [i for i, c in enumerate(text) if c.isdigit()]
    if kind == "digit":
        able = [(i, pair) for i in digits for pair in SLIPS if text[i] in pair]
        if able:
            i, pair = r.choice(able)
            return text[:i] + pair[1 - pair.index(text[i])] + text[i + 1:], "a digit taken for another"
        kind = "blot"
    if kind == "point":
        if "." in text and not text.replace("Ø", "").startswith("."):
            return text.replace(".", ""), "a lost point"
        kind = "sign"
    if kind == "sign":
        if text.startswith("Ø"):
            return r.choice("VOD") + text[1:], "a sign taken for a letter"
        kind = "lost"
    if kind == "lost" and len(digits) > 1:
        i = r.choice(digits)
        return text[:i] + text[i + 1:], "a lost digit"
    return "#", "a blot"


def case(part, factor_kind, sheet, title, seed):
    r = random.Random(f"{seed}/{part['name']}/{factor_kind}/{sheet}/{title}")
    unit, one = part["unit"], (INCH if part["unit"] == "inch" else 1.0)
    scale = scale_for(part)
    print_, stretch, step = factor(factor_kind, r)
    (low, high), told, damaged = SHEETS[sheet]
    sigma = r.uniform(low, high)
    # A scan is turned a little; the turn is taken out before measuring, and what is left of it moves each edge by its
    # place along the other way.
    left = math.radians(r.gauss(0, 0.05)) if sheet != "vector" else 0.0
    paper_name = r.choice(["A4", "A3"] if unit == "mm" else ["Letter", "Tabloid"])
    wide, high_ = PAPERS[paper_name]
    frame_kind = r.choices(["usual", "odd", "none"], [60, 15, 25])[0]
    margins = r.choice(USUAL[unit]) if frame_kind == "usual" else tuple(r.uniform(6, 18) for _ in range(4))
    noise = lambda: r.gauss(0, sigma)  # noqa: E731
    k, up = scale * print_, scale * print_ * stretch

    lines, groups, dims, rounds, lone = [], [], [], [], []
    at_x = 30.0
    for view in part["views"]:
        at_y = 60.0 + r.uniform(0, 40)
        for way, places, origin, factor_ in (("across", view["xs"], at_x, k), ("up", view["ys"], at_y, up)):
            if len(places) < 2:
                continue
            other = [r.uniform(0, 60) for _ in places]
            seen = [origin * print_ + float(p) * one * factor_ - o * math.sin(left) + noise() for p, o in zip(places, other)]
            lines.append(f"edges {way} " + " ".join(f"{s:.4f}" for s in seen))
            for j in range(1, len(places)):
                dims.append(dict(ref=f"e {len(groups)} 0 {j}", way=way, value=float(places[j]),
                                 text=made.words(places[j], part["written"]), long=abs(seen[j] - seen[0])))
            groups.append([float(p) for p in places])
        for _, _, d in view["circles"]:
            seen = (float(d) * one * k + noise() - noise(), float(d) * one * up + noise() - noise())
            lines.append(f"round {seen[0]:.4f} {seen[1]:.4f}")
            if float(d) not in rounds:
                dims.append(dict(ref=f"r {len(rounds)}", way="across", value=float(d),
                                 text=made.words(d, part["written"], "Ø"), long=seen[0]))
            rounds.append(float(d))
        for d in view["lone"]:
            seen = float(d) * one * up + noise() - noise()
            lines.append(f"lone up {seen:.4f}")
            dims.append(dict(ref=f"l {len(lone)}", way="up", value=float(d), text=made.words(d, part["written"], "Ø"), long=seen))
            lone.append(float(d))
        at_x += 90.0

    said = scale
    if title == "wrong scale":
        said = r.choice([s for s in SAID_WRONG if s != scale])
    head = [f"case {part['name']}.{factor_kind}.{sheet}.{title.replace(' ', '-')}", f"error {told:.4f}"]
    if title in ("scale and unit", "unit only", "wrong scale"):
        head.append(f"unit {unit}")
    if title in ("scale and unit", "scale only", "wrong scale"):
        head.append(f"scale {said}")
    # A print that fits the page is on its own paper, smaller; one from one paper to another is on a paper of that size.
    grown = print_ if step else max(print_, 1.0)
    page = (wide * grown, high_ * grown * stretch)
    head.append(f"paper {page[0]:.2f} {page[1]:.2f}")
    if frame_kind != "none":
        frame = ((wide - margins[0] - margins[2]) * print_ + noise() - noise(),
                 (high_ - margins[1] - margins[3]) * print_ * stretch + noise() - noise())
        head.append(f"frame {frame[0]:.3f} {frame[1]:.3f}")
    texts = []
    for dim in dims:
        dim["read"], dim["slip"] = dim["text"], None
        if r.uniform(0, 100) < damaged:
            dim["read"], dim["slip"] = damage(dim["text"], r)
        # A vector sheet is a PDF that gives its texts itself; the texts of a scan are read from a picture.
        source = "exact" if sheet == "vector" else "picture"
        texts.append(f"text {dim['way']} {dim['long']:.4f} {told * math.sqrt(2):.4f} {source} {dim['read']}")
    truth = dict(part=part["name"], kind=part["kind"], unit=unit, written=part["written"], hard=part["hard"] or "none",
                 lengths=made.lengths(part), factor=factor_kind, sheet=sheet, title=title, frame=frame_kind, k=k,
                 stretch=stretch, scale=scale, said=said if "scale" in title else None, print=print_, step=step,
                 sigma=sigma, told=told, groups=groups, rounds=rounds, lone=lone, dims=dims)
    return head, lines, texts, truth


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("out", type=Path)
    ap.add_argument("--seed", type=int, default=143)
    ap.add_argument("--parts", help="only the parts whose names begin so")
    args = ap.parse_args()
    args.out.mkdir(parents=True, exist_ok=True)
    plain, with_text, truths = [], [], {}
    for part in made.parts():
        if args.parts and not part["name"].startswith(args.parts):
            continue
        for factor_kind in FACTORS:
            for sheet in SHEETS:
                for title in TITLES:
                    head, lines, texts, truth = case(part, factor_kind, sheet, title, args.seed)
                    plain += head + lines + ["end"]
                    with_text += head + lines + texts + ["end"]
                    truths[head[0][5:]] = truth
    (args.out / "cases.txt").write_text("\n".join(plain) + "\n")
    (args.out / "texts.txt").write_text("\n".join(with_text) + "\n")
    (args.out / "truth.json").write_text(json.dumps(truths, indent=0, sort_keys=True) + "\n")
    print(f"{len(truths)} cases from seed {args.seed} in {args.out}")


if __name__ == "__main__":
    main()
