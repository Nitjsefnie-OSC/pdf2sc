#!/usr/bin/env python3
"""How the time of each slice grows with the lines on a page (#328): a profile for each file alone.
python3 tools/measure/growth.py <measure-open, built with --features profile> <out.json> <folder with PDFs>...

Each PDF is opened three times under the profile (solidcraft-cli on the PATH answers). For each slice: the slope of a
straight line through log(seconds in the slice) against log(lines + arcs of the page), over the files where the slice
took 5 ms or more. 1 means twice the lines, twice the time; 2 means four times. And the three functions that took the
most time in the slowest file of each slice. No name of a file is printed. Original code."""

import collections
import json
import math
import pathlib
import statistics
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from cover_report import ORDER, slice_of, slices  # noqa: E402
from profile_report import OURS, plain, stacks  # noqa: E402

RATE, TIMES = 997, 3


def slope(pairs):
    pairs = [(math.log(x), math.log(y)) for x, y in pairs if x > 0 and y > 0]
    if len(pairs) < 5:
        return None
    mx, my = statistics.mean(x for x, _ in pairs), statistics.mean(y for _, y in pairs)
    spread = sum((x - mx) ** 2 for x, _ in pairs)
    return sum((x - mx) * (y - my) for x, y in pairs) / spread if spread else None


def main():
    program, out, folders = sys.argv[1], sys.argv[2], sys.argv[3:]
    files = sorted(str(f) for folder in folders for f in pathlib.Path(folder).rglob("*.pdf"))
    of, rows = slices(), []
    with tempfile.TemporaryDirectory() as scratch:
        folded = pathlib.Path(scratch) / "one.folded"
        for file in files:
            folded.unlink(missing_ok=True)
            done = subprocess.run([program, "--host", "cli", "--repeat", str(TIMES), "--profile", str(folded), file], capture_output=True, text=True)
            line = json.loads(done.stdout) if done.stdout.startswith("{") else {}
            if not folded.exists() or "lines" not in line.get("reader", {}):
                continue
            by_slice, by_function = collections.Counter(), collections.Counter()
            for frames, count in stacks([folded]):
                ours = [(plain(name), m[1]) for name, path in frames if (m := OURS.search(path))]
                if ours:
                    by_slice[slice_of(ours[-1][1], of)] += count / RATE / TIMES
                    by_function[(slice_of(ours[-1][1], of), ours[-1][0])] += count / RATE / TIMES
            rows.append({"things": line["reader"]["lines"] + line["reader"]["arcs"], "seconds": line["seconds"], "slices": by_slice,
                         "functions": {f"{s} {name}": t for (s, name), t in by_function.most_common(40)}})
    pathlib.Path(out).write_text(json.dumps(rows), encoding="utf-8")
    print(f"{len(rows)} files, {min(r['things'] for r in rows)} to {max(r['things'] for r in rows)} lines and arcs on a page\n")
    print("| slice | files where it took 5 ms or more | growth | most seconds in one file | what took them |\n|---|---|---|---|---|")
    for where in ORDER:
        took = [(r["things"], r["slices"].get(where, 0)) for r in rows if r["slices"].get(where, 0) >= 0.005]
        if not took:
            continue
        worst = max(rows, key=lambda r: r["slices"].get(where, 0))
        names = [f"`{k.split(' ', 1)[1]}` {t:.2f}" for k, t in worst["functions"].items() if k.split(" ", 1)[0] == where][:3]
        grows = slope(took)
        print(f"| {where} | {len(took)} | {'-' if grows is None else f'{grows:.1f}'} | {worst['slices'][where]:.2f} (a page of {worst['things']} lines) | {', '.join(names)} |")


if __name__ == "__main__":
    main()
