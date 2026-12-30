#!/usr/bin/env python3
"""The faults that no Rust test noticed (mutants.py), shown to drawings (#328): does a fault change what comes out?
python3 tools/measure/mutants_sheets.py <chosen.json> <results.jsonl> <out.jsonl> <work folder> [--workers 4] <folder with PDFs>...

Each worker has the tree of mutants.py in the work folder. It builds tools/measure/open there, opens each PDF once without a
fault, and then once with each unnoticed fault. A line for each fault: on how many sheets the design or the report differs
by one letter or more, and on how many of those a part is built and nothing more is marked (the name has no new `CHECK:` and
no more sizes say "check this"). That is where to look for a wrong part without a mark, and no proof of one: the part can be
the same and only a mark or a text be gone, so compare the designs. A fault that changes no sheet is either no fault at all (the code does the same) or in a rule that none of these
sheets reaches. Needs solidcraft-cli on the PATH. Original code."""

import argparse
import concurrent.futures
import json
import pathlib
import queue
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from mutants import TOOLCHAIN, changed, results  # noqa: E402


def opened(tree, files):
    """{file: its line}, or None when it does not build."""
    built = subprocess.run(["cargo", TOOLCHAIN, "build", "--locked", "--config", "profile.dev.debug=0", "--manifest-path", "tools/measure/open/Cargo.toml"], cwd=tree, capture_output=True, text=True)
    if built.returncode:
        return None
    try:
        done = subprocess.run([str(tree / "tools/measure/open/target/debug/measure-open"), "--host", "cli", *files], capture_output=True, text=True, timeout=3600)
    except subprocess.TimeoutExpired:
        return {}
    rows = [json.loads(line) for line in done.stdout.splitlines() if line.startswith("{")]
    return {r["file"]: r for r in rows}


def worker(n, work, files, todo, out):
    tree = work / f"tree-{n}"
    before = opened(tree, files)
    assert before, "the measuring program does not build or opens nothing"
    while True:
        try:
            fault = todo.get_nowait()
        except queue.Empty:
            return
        path = tree / fault["file"]
        whole = path.read_text(encoding="utf-8")
        path.write_text(changed(whole, fault["span"], fault["replacement"]), encoding="utf-8")
        try:
            after = opened(tree, files)
        finally:
            path.write_text(whole, encoding="utf-8")
        differ = [f for f in files if after is not None and before[f].get("same") != after.get(f, {}).get("same")]
        silent = [f for f in differ if f in after and after[f]["outcome"] == "part" and before[f]["outcome"] == "part"
                  and after[f].get("marks", 0) <= before[f].get("marks", 0) and (before[f].get("check_name") or not after[f].get("check_name"))]
        lost = [f for f in differ if before[f]["outcome"] == "part" and after.get(f, {}).get("outcome") != "part"]
        with open(out, "a", encoding="utf-8") as f:
            f.write(json.dumps({"name": fault["name"], "file": fault["file"], "sheets": len(files), "differ": len(differ),
                                "part_no_new_mark": len(silent), "part_lost": len(lost), "died": after == {} or len(after or {}) < len(files)}) + "\n")


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("chosen")
    ask.add_argument("results")
    ask.add_argument("out")
    ask.add_argument("work", type=pathlib.Path)
    ask.add_argument("folders", nargs="+", type=pathlib.Path)
    ask.add_argument("--workers", type=int, default=4)
    said = ask.parse_args()
    files = sorted(str(f.resolve()) for folder in said.folders for f in folder.rglob("*.pdf"))
    state, done, todo = results(said.results), results(said.out), queue.Queue()
    for fault in json.loads(pathlib.Path(said.chosen).read_text(encoding="utf-8")):
        key = (fault["file"], fault["name"])
        if state.get(key, {}).get("state") == "unnoticed" and key not in done:
            todo.put(fault)
    with concurrent.futures.ThreadPoolExecutor(said.workers) as pool:
        for f in [pool.submit(worker, n, said.work.resolve(), files, todo, said.out) for n in range(said.workers)]:
            f.result()


if __name__ == "__main__":
    main()
