"""Asks both readers about the surface sign, its text and its look-alikes, one tiny sheet at a time (#311), and holds the answers against
known-finish.json. Usage: python3 tests/signs/finish.py <built page> <example program "sizes" of reader/> [--write] [--show <words of a name>]
--write: writes what is known anew, by its cause. Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import struct
import subprocess
import sys
import tempfile
import time

import by_shape
import finish_cases
import finish_judge
import finish_page
from finish_known import WHY, why

HERE = pathlib.Path(__file__).resolve().parent
KNOWN = HERE / "known-finish.json"


def by_page(folder, some):
    """What the letter reader of the page says to pictures (by_page.mjs)."""
    asked, grey = [], b""
    for c in some:
        p = finish_page.picture(c)
        asked.append({"ask": "letters", "w": p["w"], "h": p["h"], "cap": p["cap"], "at": len(grey), "framed": False})
        grey += p["grey"]
    head = json.dumps(asked).encode()
    with tempfile.TemporaryDirectory() as place:
        pack = pathlib.Path(place) / "pack"
        pack.write_bytes(struct.pack("<I", len(head)) + head + grey)
        done = subprocess.run(["node", HERE / "by_page.mjs", folder, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr)
    return [json.loads(line) for line in done.stdout.splitlines()]


def asked(folder, program):
    """[(case, grade, what was read, letters that nobody wrote)]"""
    every = finish_cases.every()
    pdfs, pictures = ([c for c in every if c["door"] == door] for door in ("pdf", "picture"))
    said = {c["name"]: s for some, answers in ((pdfs, by_shape.read(program, [finish_page.pdf(c) for c in pdfs])), (pictures, by_page(folder, pictures)))
            for c, s in zip(some, answers, strict=True)}
    return [(c, *finish_judge.JUDGES[c["door"]](c, said[c["name"]])) for c in every]


def table(results):
    rows = collections.defaultdict(collections.Counter)
    for c, grade, _, extra in results:
        what = "no sign" if not c["sign"] else "surface sign with a text" if c["part"] == "text" else finish_cases.SIGNS[c["sign"]] + (" beside 40" if c["near"] else " alone")
        key = f"{c['door']}: {what}"
        rows[key][grade] += 1
        rows[key]["sign"] += finish_judge.is_misread(c, extra)
    out = ["| sheets | tests | right | marked | not read | WRONG | sign read as a letter or digit |", "|---|---|---|---|---|---|---|"]
    for key, n in sorted(rows.items()):
        out.append(f"| {key} | {sum(n[g] for g in finish_judge.GRADES)} | " + " | ".join(str(n[g]) for g in (*finish_judge.GRADES, "sign")) + " |")
    return "\n".join(out)


def causes(c, grade, shown, extra):
    try:
        return why(c, grade, shown, extra)
    except ValueError as fault:
        print(fault, file=sys.stderr)
        return ["no cause yet"]


def known_of(results):
    """The faults of today by their cause: {cause: {"says", "tests": {name: [grade, what was read]}}}"""
    out = {}
    for c, grade, shown, extra in results:
        if grade != "right":
            for cause in causes(c, grade, shown, extra):
                out.setdefault(cause, {})[c["name"]] = [grade, shown]
    return {cause: {"says": WHY.get(cause, "Look at it, and name a cause in finish_known.py."), "tests": out[cause]} for cause in (*WHY, "no cause yet") if cause in out}


def written(now):
    """The list as JSON, one test on each line."""
    def say(x):
        return json.dumps(x, ensure_ascii=False)
    groups = []
    for cause, group in now.items():
        tests = ",\n".join("  " + say(name) + ": " + say(is_now) for name, is_now in group["tests"].items())
        groups.append(say(cause) + ": {\n \"says\": " + say(group["says"]) + ",\n \"tests\": {\n" + tests + "}}")
    return "{\n" + ",\n".join(groups) + "\n}\n"


def by_name(known):
    """{name: (what it is now, its causes)}"""
    out = {}
    for cause, group in known.items():
        for name, is_now in group["tests"].items():
            out.setdefault(name, (is_now, []))[1].append(cause)
    return out


def compared(now, known):
    """What differs from the list, also when it got better."""
    now, known = by_name(now), by_name(known)
    out = [f"{'CHANGED' if name in known else 'NEW FAULT'}: {name}: {' '.join(is_now[1])}: {is_now[0][0]}, read {is_now[0][1]}" for name, is_now in now.items() if known.get(name) != is_now]
    return out + [f"RIGHT NOW, or no test any more: {name}: run with --write" for name in known if name not in now]


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("page")
    ask.add_argument("sizes")
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--show")
    given = ask.parse_args()
    start = time.monotonic()
    results = asked(given.page, given.sizes)
    if given.show is not None:
        print("\n".join(f"{grade}: {c['name']}: {shown}{f' [added {extra}]' if extra else ''}" for c, grade, shown, extra in results if given.show in c["name"]))
        return
    print(table(results))
    misread = [r for r in results if finish_judge.is_misread(r[0], r[3])]
    right = sum(r[1] == "right" for r in results)
    digits = [r for r in misread if any(ch.isdigit() for ch in r[3])]
    silent = [r for r in misread if r[1] == "wrong"]
    print(f"\na sign read as a letter or a digit: {len(misread)}, of them {len(silent)} without a mark, {len(digits)} with a digit:")
    print("\n".join(f"  {c['name']}: {shown}" for c, _, shown, _ in digits))
    print(f"tests={len(results)} right={right} sign_read_as_character={len(misread)}, in {time.monotonic() - start:.1f} s")
    now = known_of(results)
    if given.write:
        KNOWN.write_text(written(now), encoding="utf-8")
        return
    print("known, by cause: " + ", ".join(f"{cause} {len(group['tests'])}" for cause, group in now.items()))
    faults = compared(now, json.loads(KNOWN.read_text(encoding="utf-8")))
    print("\n".join(faults))
    sys.exit(1 if faults else 0)


if __name__ == "__main__":
    main()
