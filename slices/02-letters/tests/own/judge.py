"""Is what was read of a value of our own right (#529)? The judge knows the value from the generator and the answer from the reader, and shares no
code with either. Original code, no packages.

A value has parts: the size, its upper and its lower limit, each row of a note. Every part has to be read at its own place, so a 4 with a lower
limit of 0 beside it that is read as 40 is wrong: a text belongs to the one part that it is nearest to. A blank is not judged, nor whether an x is
small. A part that comes as several texts is right only when it is cut at its blanks, and is counted apart: nothing says that they belong together.
"""

import math

RIGHT, MARKED, PIECES, WRONG_MARKED, WRONG, NOTHING = VERDICTS = ("right", "right, marked", "right, in pieces", "wrong, marked", "WRONG", "nothing")
FAR = 1.0  # capitals: a text whose middle is farther from each part than this is no part of the value
SAME = str.maketrans({"×": "X", "x": "X", "−": "-", "–": "-", "⌀": "Ø", " ": None})


def plain(text):
    return text.translate(SAME)


def away(place, box):
    (x, y), (x0, y0, x1, y1) = place, box
    return math.hypot(max(x0 - x, 0, x - x1), max(y0 - y, 0, y - y1))


def cut_at_blanks(says, texts):
    """Do the texts make up the part, and is each cut where it has a blank?"""
    blanks, at, cuts = set(), 0, set()
    for c in says:
        if c == " ":
            blanks.add(at)
        else:
            at += 1
    at = 0
    for text in texts[:-1]:
        at += len(plain(text))
        cuts.add(at)
    return cuts <= blanks


def judged(parts, asks, floor, texts):
    """(the verdict, what was read). `parts`: [(what it says, its box)]. `texts`: [(letters, is it sure, its middle)], in the places of the value as
    it is written. Below `floor` stands another text."""
    texts = [t for t in texts if t[2][1] > floor]
    near = [min(range(len(parts)), key=lambda i: away(t[2], parts[i][1])) for t in texts]
    mine = [[t for t, i in zip(texts, near) if i == part and away(t[2], parts[i][1]) <= FAR] for part in range(len(parts))]
    own = [t for some in mine for t in some]
    added = [t[0] for t in texts if t not in own and t[1] and any(c.isalnum() for c in t[0])]  # a sure text where nothing is written
    for some in mine:
        some.sort(key=lambda t: t[2][0])
    read = " ¦ ".join(" | ".join(t[0] for t in some) or "nothing" for some in mine) + "".join(f" + {a}" for a in added) if own or added else ""
    if not own and not added:
        return NOTHING, read
    sure = all(t[1] for t in own)
    if asks:  # two numbers over each other: whoever names one of them without a mark guessed
        return (WRONG if any(t[1] and any(c.isdigit() for c in t[0]) for t in own) or added else MARKED), read
    right = all(plain(says) == plain("".join(t[0] for t in some)) for (says, _), some in zip(parts, mine))
    pieces = any(len(some) > 1 for some in mine)
    if added or not right or pieces and not all(cut_at_blanks(says, [t[0] for t in some]) for (says, _), some in zip(parts, mine)):
        return (WRONG if sure else WRONG_MARKED), read
    return (PIECES if pieces else RIGHT if sure else MARKED), read
