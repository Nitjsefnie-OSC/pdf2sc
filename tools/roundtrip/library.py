#!/usr/bin/env python3
"""The FreeCAD parts library (https://github.com/FreeCAD/FreeCAD-library, CC-BY 3.0, as its README says) for the round trip
(#8), at one commit, so that everybody sorts and runs the same files. The repository holds only sources.json: who added
each part that is used, and in which commit. The files stay outside. Original code; nothing of FreeCAD is used.
Usage: python3 tools/roundtrip/library.py fetch <folder>                 all files, with git
       python3 tools/roundtrip/library.py sources <folder> <sorted>      writes sources.json (needs gh)"""

import json
import pathlib
import subprocess
import sys

from sort import REPO as HERE
from sort import sort

LIST = pathlib.Path(__file__).with_name("sources.json")
NAME = "FreeCAD/FreeCAD-library"
URL = f"https://github.com/{NAME}"
COMMIT = "398e28462638aa1ce4d234d187b169a271d557bf"
AT_ONCE = 50  # commits in one question to GitHub


def git(folder, *words):
    done = subprocess.run(["git", "-C", str(folder), *words], capture_output=True, text=True)
    if done.returncode:
        sys.exit(f"git {words[0]}: {done.stderr[-300:]}")
    return done.stdout


def fetch(folder):
    """The files of the commit; git checks them by their sums. Its hooks and filters are not used."""
    folder = folder.resolve()
    if folder.is_relative_to(HERE) and not folder.is_relative_to(HERE / "target"):
        sys.exit("the folder must lie outside of the repository, or in its target/")
    if not (folder / ".git").exists():
        folder.mkdir(parents=True, exist_ok=True)
        if any(folder.iterdir()):
            sys.exit("the folder is not empty")
        git(folder, "init", "-q")
    git(folder, "fetch", "-q", "--depth", "1", URL, COMMIT)
    git(folder, "-c", "core.hooksPath=/dev/null", "checkout", "-q", "--detach", COMMIT)
    print(f"{NAME} at {COMMIT[:8]}")


def first_commits(folder):
    """({path: commit}, {content: commit}): where a file name and where a content came in first."""
    paths, contents, commit = {}, {}, None
    for line in git(folder, "-c", "core.quotePath=false", "log", "--reverse", "--no-renames", "--raw", "--no-abbrev", "-m", "--format=commit %H", COMMIT).splitlines():
        if line.startswith("commit "):
            commit = line.split()[1]
        elif line.startswith(":"):
            about, path = line.split("\t", 1)
            new = about.split()[3]
            if new.strip("0"):
                paths.setdefault(path, commit)
                contents.setdefault(new, commit)
    return paths, contents


def accounts(commits):
    """{commit: the GitHub account of its author, or the name in the commit when there is none}."""
    out, commits = {}, sorted(commits)
    owner, name = NAME.split("/")
    for i in range(0, len(commits), AT_ONCE):
        asked = commits[i : i + AT_ONCE]
        fields = " ".join(f'c{k}: object(oid: "{c}") {{ ... on Commit {{ author {{ name user {{ login }} }} }} }}' for k, c in enumerate(asked))
        query = f'{{ repository(owner: "{owner}", name: "{name}") {{ {fields} }} }}'
        done = subprocess.run(["gh", "api", "graphql", "-f", f"query={query}"], capture_output=True, text=True, timeout=120)
        if done.returncode:
            sys.exit(done.stderr[-300:])
        found = json.loads(done.stdout)["data"]["repository"]
        for k, c in enumerate(asked):
            author = found[f"c{k}"]["author"]
            out[c] = author["user"]["login"] if author["user"] else author["name"]
    return out


def sources(folder, sorted_folder):
    """One line for each folder, author and commit. A part that somebody else had added before, with another name or
    another content, has both: the first one is the one of the content."""
    history = sorted_folder / "history.git"
    if not history.exists():
        git(".", "clone", "-q", "--bare", "--filter=blob:none", URL, str(history.resolve()))
    paths, contents = first_commits(history)
    groups = {}
    for path, r in sort(folder, sorted_folder).items():
        if r["simple"]:
            commits = tuple(dict.fromkeys((contents[r["sha"]], paths[path])))
            where = pathlib.PurePosixPath(path)
            groups.setdefault((str(where.parent), commits), []).append(where.name)
    who = accounts({c for _, commits in groups for c in commits})
    lines = [json.dumps({"folder": where, "authors": list(dict.fromkeys(who[c] for c in commits)), "commits": [c[:12] for c in commits], "files": sorted(files)}, ensure_ascii=False) for (where, commits), files in sorted(groups.items())]
    head = {"source": URL, "licence": "CC-BY 3.0", "at": COMMIT, "note": "authors: the GitHub accounts of the commits that added the content and the file (the name in the commit when there is no account)"}
    text = json.dumps({**head, "parts": []}, indent=1, ensure_ascii=False)
    LIST.write_text(text.replace('"parts": []', '"parts": [\n  ' + ",\n  ".join(lines) + "\n ]") + "\n", encoding="utf-8")
    print(f"{sum(map(len, groups.values()))} parts, {len(groups)} lines, {len(set(who.values()))} authors")


if __name__ == "__main__":
    if len(sys.argv) < 3 or sys.argv[1] not in ("fetch", "sources"):
        sys.exit(__doc__)
    {"fetch": fetch, "sources": sources}[sys.argv[1]](*map(pathlib.Path, sys.argv[2:]))
