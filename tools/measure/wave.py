#!/usr/bin/env python3
"""What to take first in the wave of refactoring (#328): for each file of the slices its length, its longest function,
how much of it the tests reach, the faults in it that nobody noticed, its share of the time, and how often it changed.
python3 tools/measure/wave.py --cover cover.json --stage tests [--faults chosen.json results.jsonl] [--time profile.json]...
                              [--since "2 weeks ago"] [--top 10] [--functions 100]

`--cover`: the --json of cover_report.py; `--time`: the --json of profile_report.py, more than one is averaged.
The order is a sum of ranks: long functions, lines that no test reaches, unnoticed faults, time and changes each count
the same. `--functions N` lists the functions of more than N lines instead. A function's length is counted from its
`fn` to the closing brace at the same depth, tests left out. Original code."""

import argparse
import collections
import json
import pathlib
import re
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
from cover_report import functions, slice_of, slices, tests  # noqa: E402

def changes(since):
    done = subprocess.run(["git", "log", f"--since={since}", "--no-merges", "--name-only", "--format="], cwd=ROOT, capture_output=True, text=True, check=True)
    return collections.Counter(done.stdout.split("\n"))


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("--cover", required=True)
    ask.add_argument("--stage", default="tests")
    ask.add_argument("--faults", nargs=2)
    ask.add_argument("--time", action="append", default=[])
    ask.add_argument("--since", default="2 weeks ago")
    ask.add_argument("--top", type=int, default=10)
    ask.add_argument("--functions", type=int)
    said = ask.parse_args()
    of, (_, begins) = slices(), tests()
    cover = json.loads(pathlib.Path(said.cover).read_text(encoding="utf-8"))
    changed = changes(said.since)
    unnoticed, tried = collections.Counter(), collections.Counter()
    if said.faults:
        state = {}
        for line in pathlib.Path(said.faults[1]).read_text(encoding="utf-8").splitlines():
            row = json.loads(line)
            state[(row["file"], row["name"])] = row["state"]
        for fault in json.loads(pathlib.Path(said.faults[0]).read_text(encoding="utf-8")):
            now = state.get((fault["file"], fault["name"]))
            tried[fault["file"]] += now in ("noticed", "unnoticed", "too slow")
            unnoticed[fault["file"]] += now == "unnoticed"
    time = collections.Counter()
    for path in said.time:
        for file, part in json.loads(pathlib.Path(path).read_text(encoding="utf-8"))["files"].items():
            time[file] += part / len(said.time)
    rows = []
    for path, row in cover.items():
        if row["slice"] == "outside":
            continue
        text = (ROOT / path).read_text(encoding="utf-8")
        last = begins.get(path, 10 ** 9)
        found = functions(text, last)
        longest = max(found, key=lambda f: f[2], default=("-", 0, 0))
        hit, lines = row[said.stage][:2]
        rows.append({"file": path, "slice": row["slice"], "lines": min(text.count("\n"), last), "longest": longest, "functions": found,
                     "unreached": lines - hit, "cover": 100 * hit / lines if lines else 100.0, "unnoticed": unnoticed[path], "tried": tried[path],
                     "time": 100 * time[path], "changes": changed[path]})
    if said.functions:
        long = sorted(((f[2], r["file"], f[0], f[1], r) for r in rows for f in r["functions"] if f[2] > said.functions), reverse=True)
        print(f"{len(long)} functions of more than {said.functions} lines\n")
        print("| lines | function | file | slice | file reached by tests, % | share of the time of the file, % | changes of the file |\n|---|---|---|---|---|---|---|")
        for n, file, name, at, r in long:
            print(f"| {n} | `{name}` | {file}:{at} | {r['slice']} | {r['cover']:.0f} | {r['time']:.1f} | {r['changes']} |")
        return
    score = collections.Counter()
    for key in (lambda r: r["longest"][2], lambda r: r["unreached"], lambda r: r["unnoticed"], lambda r: r["time"], lambda r: r["changes"]):
        for rank, r in enumerate(sorted(rows, key=key, reverse=True)):
            score[r["file"]] += rank if key(r) else len(rows)
    rows.sort(key=lambda r: score[r["file"]])
    print("| file | slice | lines | longest function | reached by tests, % | lines not reached | unnoticed faults, of those tried | share of the time, % | changes |")
    print("|---|---|---|---|---|---|---|---|---|")
    for r in rows[:said.top]:
        print(f"| {r['file']} | {r['slice']} | {r['lines']} | `{r['longest'][0]}` {r['longest'][2]} | {r['cover']:.0f} | {r['unreached']} | "
              f"{r['unnoticed']} of {r['tried']} | {r['time']:.1f} | {r['changes']} |")


if __name__ == "__main__":
    main()
