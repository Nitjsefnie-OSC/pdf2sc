"""From a catalogue of shapes (examples/catalogue, #493) and two lists of labels to the table of what drawings use and what the
reader makes of it.

    python3 -I slices/02-letters/tests/catalogue.py table OUT [--a labels-a.tsv] [--b labels-b.tsv] [--all]
    python3 -I slices/02-letters/tests/catalogue.py differ OUT          where the two lists disagree

OUT is the folder that `catalogue` wrote, with the two lists in it: `key<TAB>label` with the key of `shapes.tsv`, a line for each shape, each made by somebody
who did not see the other. A label is the sign itself, or a name of NAMES, or `none` (no writing), `unsure`, `other` (a character that
the one who labels cannot name). Where the two disagree there is no label.

`table` prints counts by sign and by form, and no text of a drawing, so that it can be shown where the drawings are private. `--all`
adds the most frequent rows as they are written: that is for the folder OUT only. Original code, no packages; it shares no code with
the reader.
"""

import argparse
import collections
import csv
import difflib
import pathlib
import re
import sys

NAMES = {
    "diameter": "Ø", "depth": "↧", "counterbore": "⌴", "countersink": "⌵", "finish": "√", "finish-raw": "∀", "position": "⌖",
    "flatness": "⏥", "parallel": "∥", "perpendicular": "⟂", "concentric": "◎", "symmetry": "⌯", "runout": "↗", "straightness": "⏤",
    "cylindricity": "⌭", "profile": "⌓", "box": "□", "triangle": "△"}
MADE = ("right", "marked", "none", "wrong", "LOST", "WRONG")
SMALL = set(".,-:;'\"°*~")
NO_LABEL = ("unsure", "other")
# Two ways to write one sign, and large and small letters that are one shape: the reader may say either.
SAME = str.maketrans({"φ": "Ø", "Φ": "Ø", "×": "x", "X": "x", "⊥": "⟂", "—": "-", "–": "-", "‚": ","})
# Words of drawings in Chinese, by what they mean. The longer ones come first: what one has taken, the next does not count again.
WORDS = (
    ("完全贯穿", "through all"), ("贯穿", "through"), ("通孔", "through hole"), ("其余", "all other surfaces"), ("全部", "all over"),
    ("未注", "not stated on the sheet"), ("技术要求", "technical requirements"), ("公差", "tolerance"), ("倒角", "chamfer"),
    ("毛刺", "burrs"), ("均布", "equally spaced"), ("螺纹", "thread"), ("剖面", "section"), ("比例", "scale"), ("材料", "material"),
    ("表面", "surface"), ("焊", "weld"), ("深", "deep"), ("孔", "hole"), ("配", "fit with"))
# What a row can be as a whole, by how it is written. `n` is a number.
NUMBER = r"\d+(?:\.\d+)?"
FORMS = (
    ("a bare number", rf"{NUMBER}"), ("a tolerance, +n or -n", rf"[+-]{NUMBER}"), ("n ± n", rf"[Øx]?{NUMBER}±{NUMBER}°?"),
    ("± n alone", rf"±{NUMBER}°?"), ("Ø n", rf"Ø{NUMBER}"), ("R n", rf"R{NUMBER}"), ("C n, a chamfer", rf"C{NUMBER}"), ("n °", rf"{NUMBER}°"),
    ("n x, a count", rf"\d+x.*"), ("n - before a sign, a count", rf"\d+-[ØMRC].*"), ("M n, a thread", rf"(?:\d+[x-])?M{NUMBER}.*"),
    ("A-A, a section", r"[A-Z]-[A-Z]"), ("one letter", r"[A-Z]"))


def table_of(path):
    with open(path, encoding="utf-8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE))


def labels_of(out, name):
    """{shape: label}, by the keys of the shapes: their numbers change when a drawing is added."""
    said = {r["key"]: r["label"].strip() for r in table_of(out / name)}
    return {int(r["shape"]): said.get(r["key"], "unsure") for r in table_of(out / "shapes.tsv")}


def is_chinese(sign):
    return len(sign) == 1 and "\u4e00" <= sign <= "\u9fff"


def same(a, b):
    """Do two readers mean the same sign? A sign in two widths or a large and small x is one; 0 and O are two."""
    return a.translate(SAME) == b.translate(SAME)


def agreed(a, b):
    """{shape: label, or None where the two lists disagree or one has no label}"""
    out = {}
    for shape in sorted(set(a) | set(b)):
        one, two = a.get(shape, "unsure"), b.get(shape, "unsure")
        sure = one not in NO_LABEL and two not in NO_LABEL
        out[shape] = one if sure and same(one, two) else None
    return out


def signs_of(row, labels):
    """The signs of a row: [(shape, label, letter)] without what is no writing; the letter is `?` where there is no label."""
    out = []
    for word in row.split():
        if word != "_" and labels[int(word)] != "none":
            label = labels[int(word)]
            out.append((int(word), label, "?" if label is None else NAMES.get(label, label).translate(SAME)))
    return out


def judged(signs, read, sure):
    """What the reader made of each sign: `right`, `marked` (right, but the row has a doubt), `none` (not known, or nothing handed on),
    `wrong` (marked), and without a mark: `WRONG`, or `LOST` when the sign is missing in a row that is handed on as sure."""
    bad = ("LOST", "WRONG") if sure else ("none", "wrong")
    good = "right" if sure else "marked"
    out, at = [bad[0]] * len(signs), {-1: -1}
    # Letters first, without the small marks: a point that comes out as a text of its own is a lost point and no lost digit.
    large = [n for n, (_, _, letter) in enumerate(signs) if letter not in SMALL]
    got, behind = "", {-1: ""}
    for c in read.translate(SAME).replace(" ", ""):
        if c in SMALL:
            behind[len(got) - 1] += c
        else:
            got += c
            behind[len(got) - 1] = ""
    want = "".join(signs[n][2] for n in large)
    steps = difflib.SequenceMatcher(None, want, got, autojunk=False).get_opcodes()
    # As many letters as there should be: one against one, where that has no fewer right (`100` and `1O0`).
    straight = [("equal" if one == two else "replace", i, i + 1, i, i + 1) for i, (one, two) in enumerate(zip(want, got))]
    fits = lambda all_: sum(j - i for what, i, j, _, _ in all_ if what == "equal")
    if len(want) == len(got) and fits(straight) >= fits(steps):
        steps = straight
    for what, i, j, k, m in steps:
        for n in range(i, j):
            if what == "equal" or (what == "replace" and j - i == m - k):
                at[n] = k + n - i
                out[large[n]] = good if what == "equal" else bad[0] if got[at[n]] == "\ufffd" else bad[1]
    # A small mark is right when it stands behind the same letter.
    before = -1
    for n, (_, _, letter) in enumerate(signs):
        if letter not in SMALL:
            before += 1
            continue
        there = behind.get(at.get(before), "")
        if letter in there:
            out[n] = good
            behind[at[before]] = there.replace(letter, "", 1)
        elif there:
            out[n] = bad[1]
    return out


def kind_of(label):
    """What a sign is counted as: Chinese characters are one kind, the rest each its own."""
    sign = label.translate(SAME)
    return "a Chinese character" if is_chinese(label) else "diameter" if sign == NAMES["diameter"] else label if label in NAMES else sign


class Count:
    """How often, on which sheets, and what the reader made of it."""

    def __init__(self):
        self.places, self.sheets, self.stopped, self.made, self.ink = 0, set(), set(), collections.Counter(), collections.Counter()

    def add(self, sheet, made, ink=None):
        self.places += 1
        self.sheets.add(sheet)
        self.made[made] += 1
        self.ink[ink] += 1
        if made not in ("right", "marked"):
            self.stopped.add(sheet)

    def verdict(self):
        """Does the reader know it? By what it made of most places."""
        good = self.made["right"] + self.made["marked"]
        bad = self.made["wrong"] + self.made["WRONG"]
        if good >= 0.95 * self.places:
            return "knows it"
        if good == 0:
            return "never" if bad < 0.5 * self.places else "never, says another sign"
        return "not each time"


def worst(made):
    """A word or a row is as good as its worst sign."""
    return max(made, key=MADE.index)


def count(out, labels):
    """(by sign, by word, by form, rows by text, sheets, places with and without a label)"""
    said = {r["row"]: (r["read"] or "", r["sure"] == "true") for r in table_of(out / "rows.tsv")}
    ink = {int(r["shape"]): r["ink"] for r in table_of(out / "shapes.tsv")}
    signs, words, forms, rows = (collections.defaultdict(Count) for _ in range(4))
    sheets, places = set(), collections.Counter()
    for place in table_of(out / "places.tsv"):
        sheet, row = int(place["sheet"]), signs_of(place["row"], labels)
        sheets.add(sheet)
        if not row:
            continue
        made = judged(row, *said[place["row"]])
        text = "".join(letter for _, _, letter in row)
        for (shape, label, _), how in zip(row, made):
            places["labelled" if label else "open"] += 1
            if label:
                signs[kind_of(label)].add(sheet, how, ink[shape])
        left = text
        for word, means in WORDS:
            for at in re.finditer(word, left):
                words[means].add(sheet, worst(made[at.start():at.end()]))
            left = left.replace(word, " " * len(word))
        if "?" not in text:
            rows[text].add(sheet, worst(made))
            for form, pattern in FORMS:
                if re.fullmatch(pattern, text):
                    forms[form].add(sheet, worst(made))
                    break
    return signs, words, forms, rows, sheets, places


def lines(counts, sheets, first, most=None):
    """A table in Markdown, the one that stands on most sheets first."""
    yield f"| {first} | places | sheets | right | right, marked | nothing or not known | wrong, marked | left out without a mark | WRONG | the reader | sheets where it is missing or wrong |"
    yield "|---|---|---|---|---|---|---|---|---|---|---|"
    order = sorted(counts.items(), key=lambda c: (-len(c[1].sheets), -c[1].places, c[0]))
    for name, c in order[:most]:
        m = c.made
        name = name.replace("|", "\\|")
        name = f"{name} {NAMES[name]}" if name in NAMES else name
        yield (f"| {name} | {c.places:,} | {len(c.sheets)} ({100 * len(c.sheets) / len(sheets):.0f} %) | {m['right']:,} | {m['marked']:,} | {m['none']:,} "
               f"| {m['wrong']:,} | {m['LOST']:,} | {m['WRONG']:,} | {c.verdict()} | {len(c.stopped)} ({100 * len(c.stopped) / len(sheets):.0f} %) |")


def table(out, a, b, whole):
    labels = agreed(a, b)
    signs, words, forms, rows, sheets, places = count(out, labels)
    named = [l for l in labels.values() if l]
    writing = sum(places.values())
    yield (f"{len(sheets)} sheets, {len(labels):,} shapes: {sum(l != 'none' for l in named):,} are signs with a label, {named.count('none'):,} are no writing, "
           f"{len(labels) - len(named):,} have no label. {places['labelled']:,} of {writing:,} places of signs have a label ({100 * places['labelled'] / max(1, writing):.1f} %).")
    for title, counts, first in (("By sign", signs, "sign"), ("By word", words, "word, by its meaning"), ("By form of the whole row", forms, "form")):
        yield f"\n**{title}**\n"
        yield from lines(counts, sheets, first)
    missing = {**signs, **{f"word: {w}": c for w, c in words.items()}}
    order = sorted(missing.items(), key=lambda c: (-len(c[1].stopped), c[0]))
    yield "\n**What is missing most**\n"
    yield "| | sheets | places |\n|---|---|---|"
    for name, c in order[:25]:
        yield f"| {name} | {len(c.stopped)} ({100 * len(c.stopped) / len(sheets):.0f} %) | {sum(c.made[k] for k in MADE[2:]):,} of {c.places:,} |"
    if whole:
        yield "\n**Rows as they are written: private**\n"
        yield from lines(rows, sheets, "row", 200)


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("what", choices=("table", "differ"))
    ask.add_argument("out", type=pathlib.Path)
    ask.add_argument("--a", default="labels-a.tsv")
    ask.add_argument("--b", default="labels-b.tsv")
    ask.add_argument("--all", action="store_true")
    given = ask.parse_args()
    a, b = (labels_of(given.out, name) for name in (given.a, given.b))
    if given.what == "table":
        print("\n".join(table(given.out, a, b, given.all)))
        return
    for shape, label in agreed(a, b).items():
        if label is None:
            print(shape, a.get(shape), b.get(shape), sep="\t")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
