"""The notes of notes.py without the sign for diameter (#317), as many inch sheets have them: `.25 DRILL C'BORE .5 X .2 DEEP`. Each form
that has the sign, once without it and once more with a count at four holes; and the same words in another order, with the mouth
drawn and not drawn. The words and the numbers are made up. Original code, no packages.
"""

import math
from dataclasses import replace

from letters import DEG, DIA

BORE = ((0.5, 0.2), (0.25, None))
SINK = ((0.5, round(0.125 / math.tan(math.radians(41)), 6)), (0.25, None))
# (the name, the words, their first size, at which of the two rounds they point when both are drawn)
BORES = [("drill-bore", ".25 DRILL C'BORE .5 X .2 DEEP", 0.25, 1), ("thru-bore", ".25 THRU C/BORE .5 X .2 DEEP", 0.25, 1),
         ("bore-deep-size", ".25 THRU C/BORE .2 DEEP X .5", 0.25, 1), ("size-bore", ".25 THRU .5 C'BORE X .2 DEEP", 0.25, 1),
         ("size-deep-bore", ".25 THRU .5 X .2 DEEP C'BORE", 0.25, 1), ("deep-bore-size", ".25 DRILL .2 DEEP C'BORE .5", 0.25, 1),
         ("bore-before-hole", "C'BORE .5 X .2 DEEP, .25 DRILL THRU", 0.5, 0)]
SINKS = [("sink", f".25 THRU CSK .5 X 82{DEG}", 0.25, 1), ("sink-angle-size", f".25 THRU CSK 82{DEG} X .5", 0.25, 1),
         ("size-sink", f".25 THRU .5 X 82{DEG} CSK", 0.25, 1), ("angle-sink", f".25 THRU 82{DEG} CSK .5", 0.25, 1)]
COUNTED = [("places-behind", ".25 THRU C'BORE .5 X .2 DEEP 4 PLCS"), ("holes-between", ".25 DRILL 4 HOLES C'BORE .5 X .2 DEEP"),
           ("holes-before", "4 HOLES .25 DRILL C'BORE .5 X .2 DEEP"), ("count-dash", "4-.25 DRILL C'BORE .5 X .2 DEEP"),
           ("cross-behind", ".25 4X C'BORE .5 X .2 DEEP")]
# Drawn with both circles these say all, in an order that can mean one thing only.
SURE = ("thru-bore", "bore-deep-size", "sink", "sink-angle-size", "places-behind")
# Of these only one thing is not said: how deep the hole goes.
NO_DEPTH = ("drill-bore", "deep-bore-size", "holes-between", "holes-before", "cross-behind")
FOR_ALL = ["ALL .281 HOLES THRU", "ALL HOLES .281 THRU", ".281 HOLES THRU", "THRU ALL .281 HOLES", "ALL 9/32 HOLES THRU"]


def bare(words):
    return words.replace(DIA, "")


def without_sign(old):
    """Each form of notes.py that has the sign, without it; and with a count when its two places are the same."""
    out = {}
    for name, one in old.items():
        if any(DIA in words for words, *_ in one.notes):
            notes = tuple((bare(words), *more) for words, *more in one.notes)
            out[f"bare-{name}"] = replace(one, about=f"{one.about}, without {DIA}", notes=notes, words=bare(one.words))
            if not one.second:
                (first, *more), *others = notes
                out[f"four-{name}"] = replace(one, about=f"{one.about}, without {DIA}, at four holes", notes=((f"4X {first}", *more), *others), times=4)
    return out


def in_order(form):
    """The words of a hole and its mouth in each order, with and without a count, and the mouth drawn or not."""
    out = {}
    some = [("bare", 1, "", one, BORE, ()) for one in BORES] + [("bare", 1, "", one, SINK, (0, 0.25)) for one in SINKS]
    some += [("four", 4, "4X ", *more) for *_, one, cut, cone in list(some) for more in [(one, cut, cone)]]
    some += [("four", 4, "", (name, words, 0.25, 1), BORE, ()) for name, words in COUNTED]
    for begins, times, count, (name, words, value, at), cut, cone in some:
        said = count + words
        out[f"{begins}-{name}"] = form(said, "part" if name in SURE else "mark", "inch", cut, ((said, value, at),), cone=cone, times=times,
                                        asks="depth" if name in NO_DEPTH else "part")
        # Without a circle of its own the mouth can only be named at the hole.
        out[f"{begins}-{name}-not-drawn"] = form(f"{said}, and the mouth is not drawn", "mark", "inch", cut, ((said, value, 1),), cone=cone, gone=0, times=times)
    return out


def unsigned(old, form):
    """The new forms by name. `old`: those of notes.py; `form`: their class."""
    out = without_sign(old) | in_order(form)
    # The number before the word is that of the mouth: two circles say so, and one circle does not.
    own = (".5 C'BORE X .2 DEEP", 0.5, 0)
    out["bare-own-size-before"] = form("a counterbore with its size before its name, and the hole has a note of its own", "part", "inch", BORE,
                                       (own, (".25 THRU", 0.25, 1, {"way": "left"})))
    out["bare-own-size-before-not-drawn"] = form("the same, and the hole is not drawn", "mark", "inch", BORE, (own,), gone=1)
    for n, words in enumerate(FOR_ALL, 1):
        out[f"bare-all-of-a-size-{n}"] = form(f"a note for all holes of one size, and there is another: {words}", "mark", "inch", ((0.281, None),),
                                              ((".281", 0.281, 0, {"way": "left"}),), second=((0.5, 0.7),), words=words, asks="depth")
    for name, words in (("count", "ALL 8 HOLES THRU"), ("unit", "ALL 8 MM HOLES THRU")):
        out[f"bare-all-of-a-{name}"] = form(f"the same in mm, where the 8 can be a count: {words}", "mark", "mm", ((8, None),),
                                            (("8", 8, 0, {"way": "left"}),), second=((10, 12),), words=words, asks="depth")
    out["count-thread"] = form("a count with a dash before the fraction of a thread", "mark", "inch", ((0.25, None),),
                               (("2-1/4-20 UNC-2B THRU", None, 0, {"kind": "thread"}),), outside=6.35, times=2)
    return out
