"""Scanner fuzz for whole dimension texts (#309, #310, #311): a text of texts.txt in a font, at the size and place that it has on a sheet, goes
through the kinds of damage of fuzz.py, all from one seed number. The judge (text_judge.py) looks at the letters and at the size that comes out.
Usage: python3 tests/signs/text_fuzz.py <built page> [--write]      the fixed seeds against known-text.json, for each pull request
       ... --all [--write]             each text in each font once, against known-text-all.json, for the daily run; also writes target/signs/text-all.json
       ... --new 2000 [--start N]      new seeds, for the daily run: each find is printed with its seed and its smallest damage
       ... --case "48213" or "48213[fold 0.25]"      one case again, exactly; its picture goes to target/signs/text-case.png
       ... --jobs 2                    how many processes
Original code, no packages.
"""

import argparse
import collections
import functools
import json
import multiprocessing
import pathlib
import random
import re
import struct
import subprocess
import sys
import tempfile
import time

import damage
import fuzz
import paint
import signs
import text_judge
import text_page
import text_rows
from text_judge import GRADES, WRONG

TEXTS, FACES = text_rows.every(), text_page.FACES
PER_KIND = 2


def fixed():
    """Two texts of each kind, in other fonts and damages: always the same seeds."""
    out = []
    for kind in text_rows.kinds():
        some = [i + 1 for i, row in enumerate(TEXTS) if row["kind"] == kind]
        out += [some[0], some[len(some) // 2] + len(TEXTS)][:PER_KIND]
    return tuple(sorted(out))


FIXED = fixed()
ALL = range(1, len(TEXTS) * len(FACES) + 1)  # each text in each font once
KNOWN = {"fixed": signs.HERE / "known-text.json", "all": signs.HERE / "known-text-all.json"}
OUT = signs.HERE.parents[1] / "target/signs"
CHUNK = 24  # cases for one start of the reader
SMALL_LETTERS = {"x", "h", "g", "a", "m"}  # the single strokes have capitals only: a fit h6 is not set in them


def subject(seed):
    """What stands there, in which font, how high and how it lies. Seeds that follow each other go through the texts, then through the fonts."""
    luck, at = random.Random(f"{seed}/text"), seed - 1
    row = TEXTS[at % len(TEXTS)]
    face = FACES[(at + at // len(TEXTS)) % len(FACES)]
    if row["kind"] == "fit" and SMALL_LETTERS & set(row["text"]) and face in text_page.faces.CAD:
        face = luck.choice([f for f in FACES if f not in text_page.faces.CAD])
    way = luck.choice(("level",) * 5 + ("upright",) * 3 + ("slanted",) * 2)
    line = luck.choice(text_page.LINES)
    mm, angle = luck.choice(text_page.HEIGHTS), luck.choice((-60, -45, -30, -15, 15, 30, 45, 60))
    lies = f"slanted by {angle} degrees" if way == "slanted" else way
    stands = {"below": "its line close below", "gap": "in a gap of its line", "touching": "its line touches a letter"}[line]
    return {**row, "face": face, "mm": mm, "way": way, "line": line, "angle": angle, "name": f"{text_rows.shown(row['text'])} in {face}, {mm} mm, {lies}, {stands}"}


@functools.lru_cache(maxsize=64)
def clean(face, text, mm, way, line, angle):
    return text_page.sheet(face, text, mm, way, line, angle)


def picture(c, seed, steps):
    p, dpi = clean(c["face"], c["text"], c["mm"], c["way"], c["line"], c["angle"]), c.get("dpi", text_page.DPI)
    if dpi != text_page.DPI:  # the grid of text_table.py
        p = damage.shrunk(p, dpi / text_page.DPI, dpi / text_page.DPI)
    return fuzz.damaged(p, seed, steps)


def load(c, steps):
    """As in fuzz.py: how much of what a person can stand is used up. A point and other small parts are lost first."""
    is_fine = set(c["text"]) & set(".,'\"°±-+") or text_rows.is_stacked(c["text"])
    return fuzz.load({"sign": "point" if is_fine else ""}, steps)


def on_its_side(said, apart):
    """What was read of the text that is judged: the other one on the sheet is only there for the height of its letters."""
    a, b, d = apart
    def is_ours(at):
        return a * at[0] + b * at[1] + d > 0
    ours = [r for r in said["rows"] if is_ours(r["at"])]
    left = [x[:2] for x in said["left"] if is_ours(x[2]) and x[1] != "line"]
    beside = {r["text"] for r in said["rows"] if r not in ours} | {text_page.BESIDE}
    sizes = [without(s, beside, [r["text"] for r in ours] + [x[0] for x in left]) for s in said["sizes"] if is_ours(s["at"])]
    return {**said, "rows": ours, "sizes": sizes, "left": left}


def without(size, beside, ours):
    """A size without what it says of the other text: that is no mark of a letter that was misread. A hint that also names a text of ours stays."""
    hints = [h for h in size["hints"] if not any(text_judge.is_word(t, h) for t in beside) or any(text_judge.is_word(t, h) for t in ours if t != size["text"])]
    words = size["words"] or ""
    for t in beside:
        words = re.sub(rf"(?<!\w){re.escape(t)}(?!\w)", "", words)
    return {**size, "hints": hints, "words": words.strip(" .,") if words != (size["words"] or "") else size["words"]}


def part_said(job):
    """What the reader says of [(seed, chain, case)]."""
    folder, some = job
    head, grey, sides = [], bytearray(), []
    for seed, steps, c in some:
        p = picture(c, seed, steps)
        head.append({"w": p["w"], "h": p["h"], "width": p["width"], "height": p["width"] * p["h"] / p["w"], "at": len(grey)})
        grey += p["grey"]
        sides.append(p["apart"])
    words = json.dumps(head).encode()
    with tempfile.TemporaryDirectory() as place:
        pack = pathlib.Path(place) / "pack"
        pack.write_bytes(struct.pack("<I", len(words)) + words + grey)
        done = subprocess.run(["node", signs.HERE / "by_text.mjs", folder, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        raise RuntimeError(done.stderr)
    return [{**json.loads(line), "apart": side} for line, side in zip(done.stdout.splitlines(), sides, strict=True)]


class Reader:
    def __init__(self, folder, jobs):
        self.folder, self.pool = folder, multiprocessing.Pool(jobs)

    def said_of(self, some):
        jobs = [(self.folder, some[i:i + CHUNK]) for i in range(0, len(some), CHUNK)]
        return [said for part in self.pool.imap(part_said, jobs) for said in part]

    def asked(self, some):
        """[(seed, chain, case, grade, what was read)] of [(seed, chain)]. The case has both answers: `letters`, `size`, and the `cause` of a fault."""
        some = [(seed, steps, subject(seed)) for seed, steps in some]
        return [judged(seed, steps, c, said) for (seed, steps, c), said in zip(some, self.said_of(some), strict=True)]

    def shrunk(self, wrong):
        return fuzz.shrunk(None, wrong, lambda _, some: self.asked(some), load)


def judged(seed, steps, c, raw):
    said = on_its_side(raw, raw["apart"])
    letters, size = text_judge.of_letters(c, said), text_judge.of_size(c, said)
    grade = text_judge.worst((letters[0], size[0]))
    c = {**c, "letters": letters, "size": size, "cause": text_judge.cause(c, said) if grade not in GRADES[:3] else "", "read": text_judge.rows_read(c, said), "said": raw}
    return seed, steps, c, grade, f"{letters[1]} => {size[1]}"


def places(c):
    return " and ".join(name for name in ("letters", "size") if c[name][0] == WRONG)


def known_of(reader, results):
    """{cause: {"slice", "says", "tests": {seed: [what it is, where it is WRONG, the smallest damage, read then, read with all the damage]}}}"""
    wrong, out = [r for r in results if r[3] == WRONG], {}
    least = reader.shrunk(wrong)
    then = {seed: (c, shown) for seed, _, c, _, shown in reader.asked([(r[0], least[r[0]][0]) for r in wrong])}
    for seed, _, c, _, shown in wrong:
        small, read = then[seed]
        out.setdefault(small["cause"], {})[str(seed)] = [c["name"], places(small), fuzz.title(seed, least[seed][0]), read, shown]
    return {key: {"slice": number, "says": says, "tests": out[key]} for key, (number, says) in text_judge.CAUSES.items() if key in out}


def written(known):
    def say(x):
        return json.dumps(x, ensure_ascii=False)
    parts = (f"{say(key)}: {{\n \"slice\": {group['slice']},\n \"says\": {say(group['says'])},\n \"tests\": {{\n" + ",\n".join(f"  {say(seed)}: {say(row)}" for seed, row in group["tests"].items()) + "}}"
             for key, group in known.items())
    return "{\n" + ",\n".join(parts) + "\n}\n"


def compared(reader, results, known):
    """What differs from the list, also when it got better; and does the smallest damage of each still give the same answer?"""
    had = {int(seed): row for group in known.values() for seed, row in group["tests"].items()}
    now = {seed: (c, shown) for seed, _, c, grade, shown in results if grade == WRONG}
    out = [f"NEW FAULT: {fuzz.title(seed, fuzz.chain(seed))}: {c['name']}: read {shown}" for seed, (c, shown) in now.items() if seed not in had]
    out += [f"CHANGED: {seed}: {row[0]}: read {now[seed][1]}, known is {row[4]}" for seed, row in had.items() if seed in now and now[seed][1] != row[4]]
    out += [f"NO FAULT NOW: {seed}: {row[0]}: run with --write" for seed, row in had.items() if seed not in now]
    for seed, steps, c, grade, shown in reader.asked([fuzz.parsed(row[2]) for row in had.values()]):
        if grade != WRONG or shown != had[seed][3]:
            out.append(f"CHANGED at its smallest damage: {fuzz.title(seed, steps)}: {c['name']}: {grade}, read {shown}, known is {had[seed][3]}")
    return out


def summary(results):
    lines = []
    for place in ("letters", "size"):
        n = collections.Counter(r[2][place][0] for r in results)
        lines.append(f"{place}: " + ", ".join(f"{g} {n[g]}" for g in GRADES))
    n = collections.Counter(r[2]["cause"] for r in results if r[3] == WRONG)
    return "\n".join([*lines, "WRONG without a mark at one of both: " + (", ".join(f"{key} {k}" for key, k in n.most_common()) or "none")])


def one_case(reader, words):
    seed, steps = fuzz.parsed(words)
    _, _, c, grade, shown = reader.asked([(seed, steps)])[0]
    p = picture(c, seed, steps)
    OUT.mkdir(parents=True, exist_ok=True)
    (OUT / "text-case.png").write_bytes(paint.png(p["w"], p["h"], p["grey"]))
    print(f"{fuzz.title(seed, steps)}: {c['name']}: {grade} {c['cause']}: letters {c['letters'][0]}, size {c['size'][0]}: {shown}; load {load(c, steps):.2f}")


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("page")
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--all", action="store_true")
    ask.add_argument("--new", type=int)
    ask.add_argument("--start", type=int)
    ask.add_argument("--case")
    ask.add_argument("--jobs", type=int, default=2)
    given = ask.parse_args()
    begin, reader = time.monotonic(), Reader(given.page, given.jobs)
    if given.case:
        one_case(reader, given.case)
        return
    first = given.start or random.SystemRandom().randrange(10**6, 10**9)
    seeds = range(first, first + given.new) if given.new else ALL if given.all else FIXED
    results = reader.asked([(seed, fuzz.chain(seed)) for seed in seeds])
    print(f"seeds {seeds[0]} to {seeds[-1]}, in {time.monotonic() - begin:.1f} s\n{summary(results)}")
    if given.all:
        OUT.mkdir(parents=True, exist_ok=True)
        (OUT / "text-all.json").write_text(json.dumps(results, ensure_ascii=False, default=sorted), encoding="utf-8")
    file, faults = KNOWN["all" if given.all else "fixed"], []
    if given.new:
        for key, group in known_of(reader, results).items():
            print("\n".join(f"{key}: {row[2]}: {row[0]}: WRONG at the {row[1]}: {row[3]}" for row in group["tests"].values()))
    elif given.write:
        file.write_text(written(known_of(reader, results)), encoding="utf-8")
    else:
        faults = compared(reader, results, json.loads(file.read_text(encoding="utf-8")))
        print("\n".join(faults))
    print(f"in {time.monotonic() - begin:.1f} s")
    sys.exit(1 if faults else 0)


if __name__ == "__main__":
    main()
