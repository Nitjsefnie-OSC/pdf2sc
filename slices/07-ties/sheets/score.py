"""The score of slices 6 to 8 alone (#314): their input is the true answer of the slices before them, from the labels of made-up sheets.

    cargo build --release --example ties --manifest-path slices/07-ties/Cargo.toml
    python3 -I slices/07-ties/sheets/score.py [--seeds 3] [--only block,tidy]
    python3 -I slices/07-ties/sheets/score.py --damage wrong|missing|view     the same sheets with one thing damaged on purpose
    python3 -I slices/07-ties/sheets/score.py --charts tests/charts           the charts of dimensions instead of the sheets

For each size: right / right, marked / asked / wrong, marked / WRONG (wrong without a mark) / not judged (the labels do not say where
it is). It ends with 1 when one size is WRONG, when one is missing from the table, or when fewer were counted than --at-least.
The sheets are made new each time by tests/sheets and kept in target/ties.
Original code, no packages.
"""

import argparse
import collections
import concurrent.futures
import json
import pathlib
import subprocess
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path.insert(0, str(HERE))
import damage  # noqa: E402
import judge  # noqa: E402
import true_input  # noqa: E402

PICTURES = ("screenshot", "scan")  # a picture has no lines: the page reads it, not this slice
WORKERS = 4


def made(maker, out, seeds, only):
    """Makes the sheets and writes for each its labels and the text for the tool. Gives their names."""
    sys.path.insert(0, str(maker))
    import make  # noqa: PLC0415
    import paper  # noqa: PLC0415
    end, names = true_input.listen(paper), []
    try:
        for style in make.STYLES:
            for part in make.PARTS:
                for seed in range(seeds):
                    if style in PICTURES or (only and not {part, style} & only) or not make.fits(part, style):
                        continue
                    try:
                        s, _ = make.sheet(part, style, seed)
                    except ValueError as why:
                        if "no paper has room" not in str(why):
                            raise
                        continue
                    if s.look.get("picture"):
                        continue
                    name = f"{part}-{style}-{seed}"
                    labels = {**s.labels, "made": {"part": part, "style": style, "seed": seed}}
                    (out / f"{name}.labels.json").write_text(json.dumps(labels), encoding="utf-8")
                    (out / f"{name}.ties.txt").write_text(true_input.text_of(labels, s.heard), encoding="utf-8")
                    names.append(name)
    finally:
        end()
    return names


def made_charts(charts, maker, out):
    """The charts of dimensions: each family as its large sheets."""
    sys.path[:0] = [str(maker), str(charts)]
    import paper  # noqa: PLC0415
    import ink  # noqa: PLC0415
    end, names = true_input.listen(paper, (ink.Ink,)), []
    try:
        import single  # noqa: PLC0415
        families = {name: some for name, some in single.table().items() if some[0].how[0] not in ("row", "tolerance")}
        for family, some in families.items():
            for i, group in enumerate(single.sheets(some), 1):
                sheet = single.together(group, family, str(i))
                labels = {**sheet.labels, "made": {"part": "chart", "style": family, "seed": 0}, "chart": True}
                file = f"{family}-{i}".replace(", ", "-").replace(" ", "-")
                (out / f"{file}.labels.json").write_text(json.dumps(labels), encoding="utf-8")
                (out / f"{file}.ties.txt").write_text(true_input.text_of(labels, sheet.heard, charts=True), encoding="utf-8")
                names.append(file)
    finally:
        end()
    return names


def asked(tool, path):
    start = time.monotonic()
    done = subprocess.run([str(tool), str(path)], capture_output=True, text=True, check=False)
    return done.returncode, done.stdout, done.stderr.strip(), time.monotonic() - start


def scored(tool, out, names, how):
    """For each sheet the state of each of its sizes and of the scale of each view. `how`: the damage, or None."""
    jobs, sheets = [], []
    for name in names:
        labels = json.loads((out / f"{name}.labels.json").read_text(encoding="utf-8"))
        text = (out / f"{name}.ties.txt").read_text(encoding="utf-8")
        hurt = damage.DAMAGES[how](labels, text, name) if how else {"text": text}
        if hurt is None:  # it has no size that could be damaged
            sheets.append({"name": name, "style": labels["made"]["style"], "took": 0, "sizes": [], "scales": [], "refused": "", "of": 0, "left_out": True})
            continue
        path = out / (f"{name}.{how}.txt" if how else f"{name}.ties.txt")
        if how:
            path.write_text(hurt["text"], encoding="utf-8")
        jobs.append((name, labels, hurt, path))
    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        answers = list(pool.map(lambda job: asked(tool, job[3]), jobs))
    for (name, labels, hurt, _), (code, printed, said, took) in zip(jobs, answers):
        one = {"name": name, "style": labels["made"]["style"], "took": took, "sizes": [], "scales": [], "refused": said if code else ""}
        # So many sizes the labels have: each one has to be in the table. One that was taken away is judged by its place.
        one["of"] = len(true_input.numbers_of(labels)) - (how == "missing")
        if not code:
            got = judge.read(printed)
            kept = hurt["kept"] if "kept" in hurt else true_input.numbers_of(labels)  # the number in the labels of each number that went in
            for n, i in enumerate(kept):
                true, tie = labels["sizes"][i], got["ties"][n]
                now = damage.state(how, hurt, true, tie, got, i) if how else judge.state(true, tie, got["places"])
                one["sizes"].append({"size": i, "text": true["text"], "kind": true["kind"], "state": now, "doubts": tie["doubts"]})
            one["lost"] = damage.lost_state(hurt, labels, got) if how == "missing" else None
            if "points_per_unit" in labels and not labels.get("chart"):
                for v, view in enumerate(labels["views"]):
                    if v in got["scales"]:
                        true_points = labels["points_per_unit"] * view.get("times", 1)
                        one["scales"].append(judge.scale_state(true_points, got["scales"][v]))
        sheets.append(one)
    return sheets


def counted(sheets, pick=lambda size: True):
    count = collections.Counter(s["state"] for sheet in sheets for s in sheet["sizes"] if pick(s))
    return [count[state] for state in judge.STATES]


def printed(sheets, how):
    rows = [("style", *judge.STATES, "of")]
    for style in dict.fromkeys(s["style"] for s in sheets):
        counts = counted([s for s in sheets if s["style"] == style])
        rows.append((style, *counts, sum(counts)))
    counts = counted(sheets)
    rows.append(("all", *counts, sum(counts)))
    counts = counted(sheets, lambda size: size["kind"] != "depth")
    rows.append(("without depths", *counts, sum(counts)))
    print(judge.table(rows))
    left_out = sum(1 for s in sheets if s.get("left_out"))
    print(f"\nsizes in the labels: {sum(s['of'] for s in sheets)}" + (f"; {left_out} sheets have no size to damage and are left out" if left_out else ""))
    scales = collections.Counter(s for sheet in sheets for s in sheet["scales"])
    if scales:
        print("\nscale of each view:", ", ".join(f"{state} {scales[state]}" for state in judge.STATES))
    if how == "missing":
        lost = collections.Counter(s["lost"] for s in sheets if s.get("lost"))
        print("the size that was taken away:", ", ".join(f"{k} {v}" for k, v in sorted(lost.items())))
    refused = [s for s in sheets if s["refused"]]
    if refused:
        print(f"refused: {len(refused)} sheets, the first: {refused[0]['name']}: {refused[0]['refused']}")
    slowest = max(sheets, key=lambda s: s["took"], default=None)
    if slowest:
        print(f"\n{len(sheets)} sheets; the slowest took {slowest['took']:.2f} s ({slowest['name']})")


def faults(sheets, at_least=1):
    """Why the score is no pass, one sentence for each reason."""
    out = []
    silent = counted(sheets)[judge.STATES.index("WRONG")] + sum(s.get("lost") == "WRONG" for s in sheets)
    if silent:
        out.append(f"{silent} sizes are WRONG: wrong without a mark.")
    refused = sum(1 for s in sheets if s["refused"])
    if refused:
        out.append(f"{refused} sheets were refused.")
    in_table, in_labels = sum(counted(sheets)), sum(s["of"] for s in sheets)
    if in_table != in_labels:
        out.append(f"The table has {in_table} sizes and the labels have {in_labels}: each size has to be counted.")
    if in_table < at_least:
        out.append(f"Only {in_table} sizes were counted, and {at_least} is the least.")
    return out


def main():
    ask = argparse.ArgumentParser(description="The score of slices 6 to 8 alone, with the true answer of the slices before them.")
    ask.add_argument("--maker", default=str(ROOT / "tests/sheets"), help="the folder that has make.py")
    ask.add_argument("--charts", help="the folder tests/charts: score the charts of dimensions instead")
    ask.add_argument("--seeds", type=int, default=3)
    ask.add_argument("--only", help="parts or styles, with commas")
    ask.add_argument("--damage", choices=tuple(damage.DAMAGES))
    ask.add_argument("--tool", default=str(HERE.parent / "target/release/examples/ties"))
    ask.add_argument("--out", default=str(ROOT / "target/ties"))
    ask.add_argument("--at-least", type=int, default=1, help="so many sizes have to be counted")
    ask.add_argument("--show", help="print each size with one of these states, with ; between them")
    said = ask.parse_args()
    out = pathlib.Path(said.out).resolve() / ("charts" if said.charts else "sheets")
    out.mkdir(parents=True, exist_ok=True)
    only = set(said.only.split(",")) if said.only else None
    maker = pathlib.Path(said.maker).resolve()
    names = made_charts(pathlib.Path(said.charts).resolve(), maker, out) if said.charts else made(maker, out, said.seeds, only)
    sheets = scored(said.tool, out, names, said.damage)
    printed(sheets, said.damage)
    for sheet in sheets:
        for s in sheet["sizes"]:
            if said.show and s["state"] in said.show.split(";") or s["state"] == "WRONG":
                print(f"{s['state']}: {sheet['name']} size {s['size']} \"{s['text']}\" {','.join(s['doubts']) or '-'}")
    name = f"{'charts' if said.charts else 'sheets'}{'-' + said.damage if said.damage else ''}.json"
    (out.parent / name).write_text(json.dumps(sheets), encoding="utf-8")
    why = faults(sheets, said.at_least)
    print(*why, sep="\n", end="\n" if why else "")
    sys.exit(1 if why else 0)


if __name__ == "__main__":
    main()
