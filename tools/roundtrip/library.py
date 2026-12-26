#!/usr/bin/env python3
"""Simple parts of the FreeCAD parts library (https://github.com/FreeCAD/FreeCAD-library, CC-BY 3.0, as its README says)
for the round trip (#8). The repository holds only library.json: the path of each part, who added it and in which
commit, and its checksum. The files stay outside. Original code; nothing of FreeCAD is used.
Usage: python3 tools/roundtrip/library.py fetch <folder>       the parts of library.json
       python3 tools/roundtrip/library.py choose <folder>      a new list (needs gh; takes minutes)"""

import hashlib
import json
import pathlib
import random
import re
import subprocess
import sys
import urllib.parse
import urllib.request
from concurrent.futures import ProcessPoolExecutor

from pick import look

LIST = pathlib.Path(__file__).with_name("library.json")
REPO = "FreeCAD/FreeCAD-library"
COMMIT = "398e28462638aa1ce4d234d187b169a271d557bf"
LARGEST = 200_000  # bytes
TRIED, WANTED, EACH = 700, 100, 6  # files that are tried, parts that are taken, parts of one folder at most
FINE = re.compile(r"screw|bolt|nut|thread|gear|spring|bearing|electr|fastener|sprocket|pulley|chain", re.I)
OTHER_LICENCE = re.compile(rb"licen[cs]e|copyright|\(c\)|all rights", re.I)


def blob(data):
    """The checksum that git gives a file."""
    return hashlib.sha1(b"blob %d\0" % len(data) + data).hexdigest()


def get(path, folder, expected):
    """Downloads one part once and checks that it is the file of the list."""
    file = folder / f"{expected[:12]}.step"
    if not file.exists():
        url = f"https://raw.githubusercontent.com/{REPO}/{COMMIT}/{urllib.parse.quote(path)}"
        with urllib.request.urlopen(url, timeout=60) as answer:
            data = answer.read(LARGEST + 1)
        if blob(data) != expected:
            raise ValueError(f"{path}: not the file of the list")
        file.write_bytes(data)
    if blob(file.read_bytes()) != expected:
        raise ValueError(f"{file.name}: changed; delete it")
    return file


def fetch(folder):
    folder.mkdir(parents=True, exist_ok=True)
    parts = json.loads(LIST.read_text(encoding="utf-8"))["parts"]
    for part in parts:
        get(part["path"], folder, part["blob"])
    print(f"{len(parts)} files")


def gh(path, query):
    done = subprocess.run(["gh", "api", path, "--jq", query], capture_output=True, text=True, timeout=120)
    if done.returncode:
        raise RuntimeError(done.stderr[-200:])
    return done.stdout


def write(found):
    """One line for each part, so that a change is easy to review."""
    head = json.dumps({**found, "parts": []}, indent=1, ensure_ascii=False)
    lines = ",\n".join("  " + json.dumps(p, ensure_ascii=False) for p in found["parts"])
    LIST.write_text(head.replace('"parts": []', f'"parts": [\n{lines}\n ]') + "\n", encoding="utf-8")


def choose(folder):
    folder.mkdir(parents=True, exist_ok=True)
    tree = json.loads(gh(f"repos/{REPO}/git/trees/{COMMIT}?recursive=1", "[.tree[] | select(.type == \"blob\") | {path, sha, size}]"))
    files = [f for f in tree if re.search(r"\.ste?p$", f["path"], re.I) and f["size"] <= LARGEST and not FINE.search(f["path"])]
    random.Random(8).shuffle(files)
    counts, here = {}, []
    for f in files[:TRIED]:
        file = get(f["path"], folder, f["sha"])
        if OTHER_LICENCE.search(file.read_bytes()):
            counts["the file itself speaks of a licence"] = counts.get("the file itself speaks of a licence", 0) + 1
        else:
            here.append((f, str(file)))
    with ProcessPoolExecutor(5) as pool:
        found = list(pool.map(look, [file for _, file in here], chunksize=4))
    parts, shapes, folders = [], set(), {}
    for (f, _), (_, why, shape) in zip(here, found):
        group = str(pathlib.PurePosixPath(f["path"]).parent)
        if why is None and tuple(shape) in shapes:
            why = "the same shape as another file"
        if why is None and folders.get(group, 0) >= EACH:
            why = f"more than {EACH} of one folder"
        if why is None and len(parts) < WANTED:
            shapes.add(tuple(shape))
            added = json.loads(gh(f"repos/{REPO}/commits?sha={COMMIT}&path={urllib.parse.quote(f['path'])}&per_page=100", "[.[] | {sha, author: .author.login}] | last"))
            if added and added["author"]:
                folders[group] = folders.get(group, 0) + 1
                parts.append({"path": f["path"], "author": added["author"], "commit": added["sha"], "blob": f["sha"]})
                continue
            why = "its author has no GitHub account that could be named"
        if why:
            counts[why] = counts.get(why, 0) + 1
    write({"source": f"https://github.com/{REPO}", "licence": "CC-BY 3.0", "at": COMMIT, "note": "author: the GitHub account of the commit that added the file", "parts": sorted(parts, key=lambda p: p["path"])})
    print(f"{len(files)} files are small and by their name no fine detail; {min(TRIED, len(files))} tried; {len(parts)} taken")
    for why, n in sorted(counts.items(), key=lambda c: -c[1]):
        print(f"{n:6} {why}")


if __name__ == "__main__":
    {"fetch": fetch, "choose": choose}[sys.argv[1]](pathlib.Path(sys.argv[2]))
