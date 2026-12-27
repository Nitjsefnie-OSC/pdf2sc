#!/usr/bin/env python3
"""The round trip of #8: STEP file -> drawing (PDF) -> reader -> part -> compared with the STEP file. The reader and the
builder see only the PDF. Original code; what each step does and from what stands in its own module.
Usage: python3 tools/roundtrip/roundtrip.py <STEP files, folders or lists of pick.py>... --out DIR --reader <web/page> --pdfjs <pdf.min.mjs>
Writes DIR/results.json (one record for each part) and prints the tables."""

import argparse
import copy
import json
import math
import pathlib
import subprocess
import sys
from concurrent.futures import ProcessPoolExecutor

from bodies import compare, plain
from cad import CadError
from fixed import check
from linework import NotBuilt
from looks import look_again
from needs import Needs
from plan import Plan
from rebuild import build
from score import score
from shape import LeftOut, load
from sheet import draw
from tables import tables

WORKERS = 5  # each runs one program at a time


def read(pdf, tools):
    done = subprocess.run(["nice", "node", str(pathlib.Path(__file__).with_name("read.mjs")), tools["reader"], tools["pdfjs"], str(pdf)], capture_output=True, text=True, timeout=120)
    if done.returncode:
        raise RuntimeError(done.stderr[-300:])
    return json.loads(done.stdout)


def ideal(got, sheet):
    """The same page as a reader without a fault would give it. What fails with this is not the reader's doing."""
    sizes = []
    for s in sheet["sizes"]:
        if s["kind"] == "length":
            points = s["tips"]
        else:
            if s.get("circles"):
                x, y, r = s["circles"][0]
            else:
                a, b = s["tips"]
                x, y, r = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2, math.dist(a, b) / 2
            points = [[x + r * math.cos(t), y + r * math.sin(t)] for t in (0.3, 2.4, 4.5)]
        sizes.append({"kind": s["kind"], "about": None, "text": s["text"], "value": s["value"], "count": s["count"], "words": s["words"], "tolerance": None, "points": points, "at": s["at"]})
        if s["depth"]:
            sizes.append({"kind": "note", "about": "depth", "text": f"x {s['depth']} DEEP", "value": None, "points": [s["at"]], "at": s["at"]})
    return {**got, "read": {**got["read"], "state": "read", "sizes": sizes}}


def built(got, step, frame, mirrored=False):
    """What becomes of the part when it is built from this reading."""
    try:
        kind, commands, body = build(copy.deepcopy(got))
        if kind != "turned part":
            look_again(copy.deepcopy(got), commands)
    except NotBuilt as why:
        return {"state": "not built", "why": str(why)}
    except CadError as why:
        return {"state": "failed", "why": plain(str(why))}
    try:
        out = compare(step, frame, commands, body, mirrored)
    except (CadError, StopIteration) as why:
        return {"state": "failed", "kind": kind, "why": plain(str(why))}
    return {"state": {True: "same", False: "differs", None: "not compared"}[out["same"]], "kind": kind, **out}


def one(step, out, tools, number):
    """The whole way of one part. The name in the record is a number, so that a table never names a part."""
    record = {"number": number}
    try:
        shape, spin = load(step)
        needs = Needs(shape)
        plan = Plan(needs, spin)
        record["faces"] = len(shape.faces)
        pdf = out / f"{number}.pdf"
        sheet = draw(plan, f"Part {number}", out / f"{number}.sc", pdf)
        check(needs, sheet)
    except LeftOut as why:
        return {**record, "state": "left out", "why": str(why)}
    except CadError as why:
        return {**record, "state": "left out", "why": f"SolidCraft: {plain(str(why))}"}
    record.update(state="drawn", sheet=sheet, frame=shape.frame, hidden=sum(s["hidden"] for s in sheet["sizes"]))
    got = read(pdf, tools)
    if got.get("error"):
        return {**record, "read": None, "why": got["error"]}
    record["read"] = score(sheet["sizes"], got["read"])
    record["built"] = built(got, step, shape.frame)
    if record["built"]["state"] != "same":
        record["ideal"] = built(ideal(got, sheet), step, shape.frame)
    return record


def job(args):
    try:
        return one(*args)
    except Exception as error:  # a fault of ours: counted as one, never hidden
        return {"number": args[3], "state": "our fault", "why": f"{type(error).__name__}: {plain(str(error))}"}


def round_trip(files, out, tools, workers=WORKERS):
    out.mkdir(parents=True, exist_ok=True)
    with ProcessPoolExecutor(workers) as pool:
        records = list(pool.map(job, [(f, out, tools, i + 1) for i, f in enumerate(files)]))
    (out / "results.json").write_text(json.dumps(records, indent=1), encoding="utf-8")
    return records


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("parts", nargs="+", type=pathlib.Path)
    ask.add_argument("--out", type=pathlib.Path, required=True)
    ask.add_argument("--reader", required=True)
    ask.add_argument("--pdfjs", required=True)
    args = ask.parse_args()
    files = []
    for p in args.parts:
        if p.suffix == ".json":  # a list of pick.py
            files += [pathlib.Path(f) for f in json.loads(p.read_text(encoding="utf-8"))]
        else:
            files += [p.resolve()] if p.is_file() else sorted(f.resolve() for f in p.iterdir() if f.suffix.lower() in (".step", ".stp"))
    records = round_trip(files, args.out.resolve(), {"reader": args.reader, "pdfjs": args.pdfjs})
    print(tables(records))
    return 0


if __name__ == "__main__":
    sys.exit(main())
