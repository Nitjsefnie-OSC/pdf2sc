"""Does check.py see a wrong part (#360)? Good sheets are compared with parts that are a little wrong, and each must be named.
Provenance: original code, no packages. Usage: python3 -I tests/one-or-several/test_check.py
"""

import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

from check import FULL, HIDDEN, NONE, SEEN, faults  # noqa: E402
from parts import ASSEMBLED, SHEETS, TOGETHER, block, bore, box, turned, view  # noqa: E402


def found(name, parts=None, views=None):
    own_parts, own_views = SHEETS[name]
    return set(faults(parts or own_parts, views or own_views, HERE / f"{name}.pdf"))


STEP, FRONT_ONLY = "20b-aligned-step-settles", "14b-two-plates-same-width"
assert found(STEP) == set()
# The tall piece at the front: the step is hidden from the front, and the profile is the other way round.
behind = [block(60, 40, 26, box(-1, 22, 14, 61, 41, 27))]
assert found(STEP, behind) == {(1, FULL), (2, FULL), (2, SEEN)}
# A boss that hangs 2 mm above its plate, a hole that is not on the sheet, and a hole that is elsewhere.
loose = [[("+", box(0, 0, 0, 60, 18, 26)), ("+", box(0, 20, 0, 60, 40, 26))]]
assert (0, "a part falls into pieces") in found(STEP, loose)
drilled = [block(60, 40, 26, box(-1, 22, -1, 61, 41, 12), bore(2, 30, 10, 8))]
assert found(STEP, drilled) == {(1, SEEN), (2, HIDDEN)}
moved = [block(54, 40, 54, bore(2, 15, 10, 8), bore(2, 39, 10, 8), bore(0, 20, 27, 16))]
assert {(1, NONE), (1, HIDDEN), (2, FULL), (2, SEEN)} <= found("15a-block-projected-holes", moved)
# Rounds: another diameter; views: the wrong side, out of line, one that is forgotten; a list with a piece too many.
assert {(1, FULL), (1, SEEN), (2, FULL), (2, SEEN)} <= found("08a-round-with-end", [turned((20, 32), (40, 22))])
first = [view("front", 345, 195), view("right", 110, 195)]
assert (2, "at the wrong side of the front view") in found("01a-two-views-third", views=first)
assert (0, "2 lines belong to no view") not in found(FRONT_ONLY)
assert (0, "4 lines belong to no view") in found(FRONT_ONLY, views=[view("front", 110, 195)])
assert (0, "the parts list asks for 3 pieces and 2 are drawn") in found("18b-bom-three-rows", ASSEMBLED[:2], TOGETHER)
print("check.py: ok")
