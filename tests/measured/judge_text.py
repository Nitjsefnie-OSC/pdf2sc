"""The owner's question in #143: is a size better read from its text, measured on its line, or both? The same sheets, now
with their sizes, three ways. The texts of a scan are damaged by make.py; the reader of "text alone" here is the simplest one:
a text that is a number is taken as that number, any other is a question.
Provenance: original. It shares no code with the finder."""
from collections import Counter, defaultdict
from fractions import Fraction

import run

HEADS = ["right", "right and marked", "asked", "wrong and marked", "wrong without a mark"]


def number(text):
    """The number of a text, or None. A sign of a diameter before it is left out."""
    text = text.removeprefix("Ø").strip()
    try:
        if "/" in text:
            return float(sum(Fraction(piece) for piece in text.split(" ")))
        return float(text)
    except (ValueError, ZeroDivisionError):
        return None


def same(a, b):
    return abs(a - b) <= 1e-4 * max(abs(b), 1)


def text_alone(dim):
    value = number(dim["read"])
    return "asked" if value is None else "right" if same(value, dim["value"]) else "wrong without a mark"


def of_finder(what, value, true):
    if what == "ask":
        return "asked"
    marked = what in ("slip", "measured")
    if same(value, true):
        return "right and marked" if marked else "right"
    return "wrong and marked" if marked else "wrong without a mark"


def rows_of(counters):
    out = ["| | sizes | " + " | ".join(HEADS) + " |", "|---|--:|" + "--:|" * len(HEADS)]
    for name, counts in counters.items():
        total = sum(counts.values())
        cells = [f"{counts[h]} ({100 * counts[h] / total:.1f} %)" for h in HEADS]
        out.append(f"| {name} | {total} | " + " | ".join(cells) + " |")
    return "\n".join(out) + "\n"


def tables(out_dir, truths):
    cases = run.split((out_dir / "texts.txt").read_text())
    answers = run.ask(cases)
    ways = ("text alone", "lines alone", "both")
    all_, by_sheet, by_slip = defaultdict(Counter), defaultdict(Counter), defaultdict(Counter)
    spoiled = 0
    for name, _ in cases:
        truth, answer = truths[name], answers[name]
        if "refused" in answer:
            continue
        for n, dim in enumerate(truth["dims"]):
            got = {"text alone": text_alone(dim), "lines alone": of_finder(*answer["line"][n], dim["value"]),
                   "both": of_finder(*answer["read"][n], dim["value"])}
            for way in ways:
                all_[way][got[way]] += 1
                by_sheet[f"{truth['sheet']}, {way}"][got[way]] += 1
            if dim["slip"]:
                for way in ("text alone", "both"):
                    by_slip[f"{dim['slip']}, {way}"][got[way]] += 1
            elif got["both"].startswith("wrong"):
                spoiled += 1
    order = [f"{sheet}, {way}" for sheet in ("vector", "scan300", "scan200", "scan100") for way in ways]
    total = sum(all_["both"].values())
    text = ["## Against and with the text\n",
            f"The same sheets, with their sizes: {total} sizes. Every size of \"lines alone\" has the mark \"measured, check this\". "
            "In \"both\" a size has a mark when its number did not fit its line and one near reading did, or when no number was "
            "read and the line gave a neat one.\n",
            rows_of(all_), "**By the sheet**\n", rows_of({k: by_sheet[k] for k in order}),
            "**The damaged texts, by their damage**\n", rows_of(dict(sorted(by_slip.items()))),
            f"A text that was read right and that \"both\" made wrong: {spoiled}.\n"]
    right = lambda way: 100 * (all_[way]["right"] + all_[way]["right and marked"]) / total  # noqa: E731
    return "\n".join(text), "/".join(f"{right(way):.1f}%" for way in ways)
