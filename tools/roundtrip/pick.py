#!/usr/bin/env python3
"""Sorts a private folder of STEP files for the round trip (#8) and picks simple parts by chance: one closed body, only
flat faces and cylinders, each shape once. Reads the folder and writes only into --out, which must lie outside of the
repository. It prints nothing but counts. Original code.
Usage: python3 tools/roundtrip/pick.py <folder> --out DIR [--leave-out NAME]... [--most 300] [--aside 60] [--seed 8]"""

import argparse
import json
import pathlib
import random
import sys
from collections import Counter
from concurrent.futures import ProcessPoolExecutor

from cad import CadError, run

WORKERS = 5
LARGE = 4_000_000  # bytes: a simple part is far smaller
MOST_FACES = 60
REPO = pathlib.Path(__file__).resolve().parents[2]


def look(file):
    """(file, reason or None, what makes a shape the same as another)."""
    if pathlib.Path(file).stat().st_size > LARGE:
        return file, "file too large for a simple part", None
    try:
        bodies = run([("inspect.measure", {})], start=file, seconds=40)[0]["bodies"]
    except CadError:
        return file, "SolidCraft does not open or measure it", None
    if len(bodies) != 1:
        return file, "no body" if not bodies else "more than one body", None
    b = bodies[0]
    if not b.get("closed") or not b.get("volume_mm3"):
        return file, "body not closed", None
    kinds = {k for k, n in b["face_types"].items() if n}
    if kinds - {"plane", "cylinder"}:
        return file, "faces that are neither flat nor cylinders (threads are among them)", None
    if b["faces"] > MOST_FACES:
        return file, f"more than {MOST_FACES} faces", None
    return file, None, [b["faces"], round(b["volume_mm3"], 2), round(b["area_mm2"], 2)]


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("folder", type=pathlib.Path)
    ask.add_argument("--out", type=pathlib.Path, required=True)
    ask.add_argument("--leave-out", action="append", default=[])
    ask.add_argument("--most", type=int, default=300)
    ask.add_argument("--aside", type=int, default=60)
    ask.add_argument("--seed", type=int, default=8)
    args = ask.parse_args()
    out = args.out.resolve()
    if out.is_relative_to(REPO) or out.is_relative_to(args.folder.resolve()):
        sys.exit("--out must lie outside of the repository and of the folder that is read")
    files = sorted(str(f) for f in args.folder.rglob("*") if f.suffix.lower() in (".step", ".stp") and f.is_file())
    banned = {name.lower() for name in args.leave_out}
    kept = [f for f in files if not banned & {part.lower() for part in pathlib.Path(f).relative_to(args.folder).parts[:-1]}]
    with ProcessPoolExecutor(WORKERS) as pool:
        found = list(pool.map(look, kept, chunksize=4))
    counts = Counter({"in a folder that is left out": len(files) - len(kept)})
    shapes, simple = set(), []
    for file, why, shape in found:
        if why is None and tuple(shape) in shapes:
            why = "the same shape as another file"
        if why:
            counts[why] += 1
        else:
            shapes.add(tuple(shape))
            simple.append(file)
    chosen = random.Random(args.seed).sample(simple, min(args.most, len(simple)))
    aside, work = chosen[:args.aside], chosen[args.aside:]
    out.mkdir(parents=True, exist_ok=True)
    (out / "work.json").write_text(json.dumps(work, indent=1), encoding="utf-8")
    (out / "aside.json").write_text(json.dumps(aside, indent=1), encoding="utf-8")
    (out / "counts.json").write_text(json.dumps({"files": len(files), "simple": len(simple), "left out": counts}, indent=1), encoding="utf-8")
    print(f"{len(files)} files, {len(simple)} simple, {len(work)} to work with, {len(aside)} set aside")
    for why, n in counts.most_common():
        print(f"{n:6} {why}")


if __name__ == "__main__":
    main()
