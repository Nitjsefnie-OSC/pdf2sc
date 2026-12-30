"""Reads each sign of the list, one picture or one group of strokes at a time, and holds the answers against known.json (#301).
Usage: python3 tests/signs/run.py <built page> <example program "sizes" of reader/> [--large] [--write] [--only <sign>] [--jobs 2]
--write: writes the file of what is known anew, and the tables into target/signs. Original code, no packages.
"""

import argparse
import collections
import json
import multiprocessing
import pathlib
import struct
import subprocess
import sys
import tempfile
import time

import answers
import by_shape
import cases
import signs
import tables

HERE = pathlib.Path(__file__).resolve().parent
CHUNK = 1500


def by_page(folder, chunk):
    """Asks the page's reader (by_page.mjs) about pictures and strokes."""
    asked, bytes_of, at = [], [], 0
    for c in chunk:
        if c["door"] == "strokes":
            asked.append({"ask": "strokes", "strokes": [points for _, points in cases.strokes(c)]})
            continue
        p = cases.picture(c)
        asked.append({"ask": "symbol" if c["door"] == "symbol" else "letters", "w": p["w"], "h": p["h"], "cap": p["cap"], "at": at, "framed": c["sign"].startswith("circled-")})
        bytes_of.append(p["grey"])
        at += len(p["grey"])
    head = json.dumps(asked).encode()
    with tempfile.TemporaryDirectory() as place:
        pack = pathlib.Path(place) / "pack"
        pack.write_bytes(b"".join([struct.pack("<I", len(head)), head, *bytes_of]))
        done = subprocess.run(["node", HERE / "by_page.mjs", folder, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr)
    return [json.loads(line) for line in done.stdout.splitlines()]


def work(job):
    """One chunk of cases: [(case, grade, taken for)]."""
    folder, program, chunk = job
    if chunk[0]["door"] in ("beside", "filled"):
        said = by_shape.read(program, [cases.page(c) for c in chunk])
    else:
        said = by_page(folder, chunk)
    if len(said) != len(chunk):
        raise RuntimeError(f"{len(chunk)} cases, {len(said)} answers")
    return [(c, *answers.JUDGES[c["door"]](c, s)) for c, s in zip(chunk, said)]


def jobs_of(all_cases, folder, program, size):
    """Chunks of one kind each; like doors together."""
    kinds = collections.defaultdict(list)
    for c in all_cases:
        kinds[c["door"] in ("beside", "filled")].append(c)
    # Every n-th one, so that the chunks take equally long.
    for some in kinds.values():
        n = -(-len(some) // size)
        yield from ((folder, program, some[i::n]) for i in range(n))


def counted(results):
    """{door/sign: [right, unsure, none, wrong]}"""
    out = {}
    for c, grade, _ in results:
        out.setdefault(f"{c['door']}/{c['sign']}", [0] * 4)[answers.GRADES.index(grade)] += 1
    return dict(sorted(out.items()))


def compared(now, known):
    """What differs from the list of what is known: a sign that is not in it has to be right each time."""
    out = []
    for key, n in now.items():
        want = known.get(key, {"is": [sum(n), 0, 0, 0]})["is"]
        if n != want:
            says = "worse" if n[3] > want[3] or n[0] < want[0] else "better"
            out.append(f"{key}: {says} than known: right, unsure, none, wrong are {n}, known are {want}")
    return out + [f"{key}: known, but not tested" for key in known if key not in now]


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("page")
    ask.add_argument("sizes")
    ask.add_argument("--large", action="store_true")
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--only")
    ask.add_argument("--jobs", type=int, default=2)
    given = ask.parse_args()
    start = time.monotonic()
    chosen = [c for c in (cases.large() if given.large else cases.small()) if given.only in (None, c["sign"])]
    size = CHUNK if given.large else -(-len(chosen) // (2 * given.jobs))
    jobs = list(jobs_of(chosen, given.page, given.sizes, max(1, size)))
    results = []
    with multiprocessing.Pool(given.jobs) as pool:
        for i, some in enumerate(pool.imap_unordered(work, jobs), 1):
            results += some
            if given.large:
                print(f"{i} of {len(jobs)} parts, {time.monotonic() - start:.0f} s", file=sys.stderr, flush=True)
    order = {cases.title(c): i for i, c in enumerate(chosen)}
    results.sort(key=lambda r: order[cases.title(r[0])])
    now, file = counted(results), HERE / ("known-large.json" if given.large else "known.json")
    print(tables.short(results))
    print(f"{len(results)} cases in {time.monotonic() - start:.0f} s")
    if given.write and given.only:
        sys.exit("--write needs all signs")
    if given.write:
        if given.large:
            signs.write_read(tables.read_today(results))
        file.write_text(tables.known(now), encoding="utf-8")
        out = HERE.parents[1] / "target/signs"
        out.mkdir(parents=True, exist_ok=True)
        (out / ("large.md" if given.large else "small.md")).write_text(tables.long(results), encoding="utf-8")
        rows = [[cases.title(c), c, grade, taken] for c, grade, taken in results]
        (out / ("large.json" if given.large else "small.json")).write_text(json.dumps(rows, ensure_ascii=False), encoding="utf-8")
        return
    if given.only:
        print("\n".join(f"{grade}: {cases.title(c)}: {taken}" for c, grade, taken in results))
        return
    faults = compared(now, json.loads(file.read_text(encoding="utf-8"))["known"])
    for fault in faults:
        print(fault)
        key = fault.split(":")[0]
        print("\n".join(f"    {grade}: {cases.title(c)}: {taken}" for c, grade, taken in results if f"{c['door']}/{c['sign']}" == key and grade != "right"))
    sys.exit(1 if faults else 0)


if __name__ == "__main__":
    main()
