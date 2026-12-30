#!/usr/bin/env python3
"""The time of one file, in short (#328): middle, slowest tenth, slowest, memory and what came out, from the lines that
measure-open (native) or in_solidcraft.py (in SolidCraft) wrote; and how the native time grows with what is on the page.
python3 tools/measure/file_times.py <name>=<file.jsonl> ...

Prints counts and times only, no name of a file. The growth is the slope of a straight line through log(time) against
log(lines + arcs + texts): 1 means twice the things, twice the time; 2 means four times. Original code."""

import collections
import json
import math
import pathlib
import statistics
import sys


def tenth(values):
    values = sorted(values)
    return values[min(len(values) - 1, math.ceil(0.9 * len(values)) - 1)] if values else float("nan")


def slope(pairs):
    pairs = [(math.log(x), math.log(y)) for x, y in pairs if x > 0 and y > 0]
    if len(pairs) < 3:
        return float("nan")
    mx, my = statistics.mean(x for x, _ in pairs), statistics.mean(y for _, y in pairs)
    return sum((x - mx) * (y - my) for x, y in pairs) / sum((x - mx) ** 2 for x, _ in pairs)


def main():
    print("| drawings | files | part, sheet alone, refused | seconds: middle | slowest tenth | slowest | most memory, MiB: middle | slowest tenth | most | growth with the things on the page |")
    print("|---|---|---|---|---|---|---|---|---|---|")
    stages, grows = collections.defaultdict(list), {}
    for arg in sys.argv[1:]:
        name, path = arg.split("=")
        rows = [json.loads(line) for line in pathlib.Path(path).read_text(encoding="utf-8").splitlines()]
        rows = [r for r in rows if "file" in r]
        native = "outcome" in rows[0]
        if native:
            came = collections.Counter(r["outcome"] for r in rows)
            came = f"{came['part']}, {came['sheet']}, {came['refused']}"
            memory = [r["peak_kib"] / 1024 for r in rows if r.get("peak_kib")]
            things = [(r["reader"].get("lines", 0) + r["reader"].get("arcs", 0) + r["reader"].get("texts", 0), r["seconds"]) for r in rows]
            count = lambda r: r["reader"].get("lines", 0) + r["reader"].get("arcs", 0) + r["reader"].get("texts", 0)
            grows[name] = {"finding the sizes (reader alone)": [(count(r), r["reader"].get("sizes", 0)) for r in rows],
                           "all but painting the picture": [(count(r), r["seconds"] - r["reader"].get("paint", 0)) for r in rows],
                           "all, for pages of 2000 things and more": [(count(r), r["seconds"]) for r in rows if count(r) >= 2000]}
            for r in rows:
                for step in ("open", "page", "paint", "sizes"):
                    stages[name].append((step, r["reader"].get(step, 0.0), r["seconds"]))
        else:
            part = sum(1 for r in rows if r["bodies"])
            refused = sum(1 for r in rows if r["refused"])
            came = f"{part}, {len(rows) - part - refused}, {refused}"
            memory = [r["program_mib"] for r in rows if r.get("program_mib")]
            things = []
        seconds = [r["seconds"] for r in rows]
        print(f"| {name} | {len(rows)} | {came} | {statistics.median(seconds):.2f} | {tenth(seconds):.2f} | {max(seconds):.2f} | "
              f"{statistics.median(memory):.0f} | {tenth(memory):.0f} | {max(memory):.0f} | {slope(things):.2f} |")
    for name, pairs in grows.items():
        print(f"\n{name}: growth of the time with the lines, arcs and texts of the page: " + ", ".join(f"{what} {slope(xy):.2f}" for what, xy in pairs.items()))
    for name, rows in stages.items():
        whole = sum(s for step, _, s in rows if step == "open")
        parts = {step: sum(t for st, t, _ in rows if st == step) for step in ("open", "page", "paint", "sizes")}
        print(f"\n{name}: of all the seconds, the reader's own steps alone take: " + ", ".join(f"{step} {100 * t / whole:.1f} %" for step, t in parts.items()))


if __name__ == "__main__":
    main()
