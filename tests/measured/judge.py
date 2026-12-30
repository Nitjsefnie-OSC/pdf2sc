"""Judges the finder of "sizes from the lines" (#143) on the cases of make.py and writes the tables.

    python3 -I tests/measured/judge.py target/measured            # the tables, to target/measured/tables.md

A factor is right when it is within 1 % of the true one, and the stretch too. It is WRONG AND SURE when the finder asked
nothing and it is not right. This file shares no code with the finder.
Provenance: original."""
import argparse
import json
import sys
from collections import Counter, defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import run  # noqa: E402
import judge_text  # noqa: E402

NEAR = 0.01
INCH = 25.4


def near(a, b):
    return abs(a / b - 1) <= NEAR


def verdict(answer, truth):
    """right, asked or wrong: wrong is wrong and sure."""
    if "refused" in answer or not answer.get("sure"):
        return "asked"
    return "right" if near(answer["k"], truth["k"]) and near(answer["stretch"], truth["stretch"]) else "wrong"


def bucket(count):
    return "2 or 3" if count <= 3 else "4 to 6" if count <= 6 else "7 to 10" if count <= 10 else "11 or more"


def table(title, rows, heads):
    """rows: name -> Counter. One line each: the counts under heads, and the share that is right."""
    out = [f"**{title}**", "", "| | cases | " + " | ".join(heads) + " |", "|---|--:|" + "--:|" * len(heads)]
    for name, counts in rows.items():
        total = sum(counts.values())
        cells = [f"{counts[h]} ({100 * counts[h] / total:.0f} %)" if h != "wrong" else str(counts[h]) for h in heads]
        out.append(f"| {name} | {total} | " + " | ".join(cells) + " |")
    return "\n".join(out) + "\n"


def by(truths, verdicts, key, order=None):
    rows = defaultdict(Counter)
    for name, v in verdicts.items():
        rows[key(truths[name])][v] += 1
    names = order or sorted(rows)
    return {n: rows[n] for n in names if n in rows}


def true_size(of, truth):
    kind, *at = of.split(" ")
    at = [int(a) for a in at]
    if kind == "e":
        places = truth["groups"][at[0]]
        return abs(places[at[2]] - places[at[1]])
    return truth["rounds"][at[0]] if kind == "r" else truth["lone"][at[0]]


def sizes(answers, truths, verdicts):
    """For the sheets whose factor is right: each size as right, wrong, or without a neat number; and how far the lines are
    off, in mm of the part."""
    rows, off = defaultdict(Counter), defaultdict(list)
    for name, answer in answers.items():
        truth = truths[name]
        if verdicts[name] != "right":
            continue
        one = INCH if truth["unit"] == "inch" else 1.0
        for size in answer["sizes"]:
            real = true_size(size["of"], truth) * one
            to_mm = INCH if size["unit"] == "inch" else 1.0
            what = "no neat number" if size["neat"] is None else "right" if abs(size["neat"] * to_mm - real) < 1e-4 * max(real, 1) else "wrong"
            for key in ("all", "sheet: " + truth["sheet"], "part: " + truth["kind"], "hard: " + truth["hard"],
                        "lengths: " + bucket(truth["lengths"])):
                rows[key][what] += 1
                off[key].append(abs(size["measured"] * to_mm - real))
    out = ["**Each length, on the sheets whose factor was found.** Right: the neat number is the true size. "
           "Off: what the lines measure against the true size, in mm of the part.", "",
           "| | lengths | right | wrong | no neat number | off, median | off, 95 of 100 | off, most |", "|---|--:|--:|--:|--:|--:|--:|--:|"]
    for key, counts in rows.items():
        total, far = sum(counts.values()), sorted(off[key])
        share = lambda what: f"{counts[what]} ({100 * counts[what] / total:.1f} %)"  # noqa: E731
        out.append(f"| {key} | {total} | {share('right')} | {share('wrong')} | {share('no neat number')} | "
                   f"{far[len(far) // 2]:.3f} | {far[int(len(far) * 0.95)]:.3f} | {far[-1]:.3f} |")
    return "\n".join(out) + "\n", rows["all"]


def typed(cases, asked, truths, way):
    """The asked sheets once more, each with its longest size that runs this way: a table, and the answers."""
    more = {}
    for name in asked:
        dims = [d for d in truths[name]["dims"] if d["way"] == way]
        if dims:
            dim = max(dims, key=lambda d: d["value"])
            more[name] = [f"known {dim['long']:.4f} {dim['value']} {truths[name]['unit']} {way}"]
    again = run.ask([c for c in cases if c[0] in more], more)
    rows = {f"the longest one {way}": Counter(), f"the longest one {way}, on a stretched page": Counter()}
    for name, answer in again.items():
        for n, count in enumerate(rows.values()):
            if n == 0 or truths[name]["factor"] == "apart":
                count[verdict(answer, truths[name])] += 1
    return rows, again


def told(again, truths):
    """How often the typed size, which is true here, gets the row that the title block and the frame say another one."""
    rows = {}
    for lie in (False, True):
        for frame in ("usual", "odd"):
            some = [n for n in again if truths[n]["said"] and truths[n]["frame"] == frame and (truths[n]["title"] == "wrong scale") == lie]
            count = sum(again[n].get("stated", "-") != "-" for n in some)
            rows[f"the stated scale is {'wrong' if lie else 'true'}, the frame is {frame}"] = Counter({"with the row": count, "without": len(some) - count})
    return table("The row \"by the title block and the frame, the size that you typed would be ...\", after a true size across",
                 rows, ["with the row", "without"])


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("out", type=Path)
    args = ap.parse_args()
    truths = json.loads((args.out / "truth.json").read_text())
    cases = run.split((args.out / "cases.txt").read_text())
    answers = run.ask(cases)
    verdicts = {name: verdict(answers[name], truths[name]) for name, _ in cases}
    heads = ["right", "asked", "wrong"]
    total = Counter(verdicts.values())
    lying = lambda t: t["title"] == "wrong scale"  # noqa: E731
    honest = Counter(v for n, v in verdicts.items() if not lying(truths[n]))
    out = [f"# Sizes from the lines: the numbers\n\n{len(cases)} cases. `wrong` is WRONG AND SURE: the finder asked nothing "
           "and the factor is not the true one.\n",
           table("The factor", {"all cases": total, "the title block is true or silent": honest,
                                "the title block has a wrong scale": total - honest}, heads)]
    cuts = [("By what the title block says", lambda t: t["title"], None),
            ("By the frame", lambda t: t["frame"], ["usual", "odd", "none"]),
            ("By the factor", lambda t: t["factor"], None),
            ("By the sheet", lambda t: t["sheet"], ["vector", "scan300", "scan200", "scan100"]),
            ("By the kind of part", lambda t: t["kind"], None),
            ("By how the numbers are written", lambda t: t["written"], None),
            ("By what is hard about the part", lambda t: t["hard"], None),
            ("By the number of lengths", lambda t: bucket(t["lengths"]), ["2 or 3", "4 to 6", "7 to 10", "11 or more"])]
    for title, key, order in cuts:
        out.append(table(title, by(truths, verdicts, key, order), heads))
    best = {n: v for n, v in verdicts.items() if truths[n]["title"] == "scale and unit" and truths[n]["frame"] == "usual"}
    out.append(table("With a true scale, a unit and a usual frame, by the factor", by(truths, best, lambda t: t["factor"]), heads))

    # A wrong scale in the title block: what was it wrong by, and was it noticed?
    rows = defaultdict(Counter)
    for name, v in verdicts.items():
        t = truths[name]
        if lying(t):
            ratio = t["said"] / t["scale"]
            rows["the title block says a smaller part" if ratio > 1 else "the title block says a larger part"][v] += 1
    out.append(table("A wrong scale in the title block. Wrong: it was followed", rows, heads))

    # What an asked sheet still gives.
    asked = [n for n, v in verdicts.items() if v == "asked" and "refused" not in answers[n]]
    first = sum(near(answers[n]["k"], truths[n]["k"]) for n in asked)
    named = sum(any(near(k, truths[n]["k"]) for k in [answers[n]["k"]] + answers[n]["others"]) for n in asked)
    mm = lambda unit: INCH if unit == "inch" else 1.0  # noqa: E731
    given = [near(s["measured"] * mm(s["unit"]), true_size(s["of"], truths[n]) * mm(truths[n]["unit"]))
             for n in asked for s in answers[n]["sizes"]]
    rows, again = typed(cases, asked, truths, "across")
    after = rows["the longest one across"]
    up_rows, up = typed(cases, asked, truths, "up")
    out.append(f"**The {len(asked)} sheets with a question.** The first guess was the true factor on {first} "
               f"({100 * first / len(asked):.0f} %), and the true factor was among the up to 7 that were named on {named} "
               f"({100 * named / len(asked):.0f} %). After one typed size (the longest one across): right {after['right']} "
               f"({100 * after['right'] / len(asked):.1f} %), still asked {after['asked']}, wrong and sure {after['wrong']}.\n")
    out.append(f"**Their sizes by the first guess.** These sheets get their sizes too, each with the mark \"measured, check this\". Of "
               f"{len(given)} lengths {sum(given)} ({100 * sum(given) / len(given):.0f} %) are within 1 in 100 of the true one. "
               "The others are wrong and marked.\n")
    out.append(table("After one typed size", rows | up_rows, heads))
    out.append(told(again, truths))
    for name in asked:
        if name in again and verdict(again[name], truths[name]) == "right":
            answers[name], verdicts[name] = again[name], "right"
    text, all_sizes = sizes(answers, truths, verdicts)
    out.append("After the typed size across, all sheets together:\n\n" + text)

    # The unit, where the sheet names none.
    units = defaultdict(Counter)
    for name, _ in cases:
        t, a = truths[name], answers[name]
        if t["title"] in ("scale only", "none") and "unit" in a and verdicts[name] == "right":
            what = "asked" if a["unit_sure"] == "no" else "right" if a["unit"] == t["unit"] else "wrong"
            units[t["hard"] if t["hard"] == "converted" else t["written"]][what] += 1
    out.append(table("The unit, where the sheet names none and the factor is right. A converted part is round in the other unit, "
                     "so `wrong` there is the unit of its numbers", units, heads))

    # The stretch.
    apart = Counter()
    for name, _ in cases:
        t, a = truths[name], answers[name]
        if "stretch" in a:
            found = abs(a["stretch"] - 1) > 1e-9
            key = ("stretched: " if t["factor"] == "apart" else "not stretched: ")
            apart[key + ("right" if near(a["stretch"], t["stretch"]) else "a stretch found" if found else "none found")] += 1
    out.append("**A page that is longer one way.** " + ", ".join(f"{k} {v}" for k, v in sorted(apart.items())) + ".\n")

    # Not decided so, and off: a stated scale and a print of 0.90 to 1.10 are sure also without a frame.
    loose = run.ask(cases, {name: ["trust_fit"] for name, _ in cases})
    loose_verdicts = Counter(verdict(loose[n], truths[n]) for n, _ in cases if not lying(truths[n]))
    out.append(table("If a stated scale with a print of 0.90 to 1.10 were sure also without a frame (title block true or silent)",
                     {"as decided": honest, "with that": loose_verdicts}, heads))

    text_part, text_shares = judge_text.tables(args.out, truths)
    out.append(text_part)
    (args.out / "tables.md").write_text("\n".join(out))
    share = lambda n: f"{100 * n / len(cases):.1f}"  # noqa: E731
    print(f"cases={len(cases)} right={share(total['right'])}% asked={share(total['asked'])}% wrong_and_sure={total['wrong']} "
          f"(title block true or silent: {honest['wrong']}) text/lines/both={text_shares}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
