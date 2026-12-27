"""Draws the example of the page (#151): a made-up mounting plate, straight and at full size, in two views on an A4 page. Each
size that the part needs stands there once, so the plugin can build it: tools/roundtrip/test_example.py does that. It is no
real part and no copy of a drawing. Original code, no packages; it draws with tests/drawings/pen.py.
Usage: python3 -I web/example.py <file.pdf>
"""

import importlib.util
import math
import pathlib
import sys

sys.dont_write_bytecode = True

spec = importlib.util.spec_from_file_location("pen", pathlib.Path(__file__).resolve().parents[1] / "tests/drawings/pen.py")
pen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pen)

# Millimeters: the plate, its round corners, and four holes. The holes are not at the middles of the rounds: there their
# distances would follow from the other sizes, and a person who changes one would see nothing happen.
LONG, WIDE, THICK, ROUND, HOLE, EDGE = 100, 60, 8, 10, 7, 15
HOLES = [(x, y) for x in (EDGE, LONG - EDGE) for y in (EDGE, WIDE - EDGE)]
FRONT, SIDE = (170, 260), (570, 260)  # the lower left corners of the views, in points of the page


def volume():
    """Cubic millimeters of the part, by school arithmetic."""
    return THICK * (LONG * WIDE - (4 - math.pi) * ROUND**2 - len(HOLES) * math.pi / 4 * HOLE**2)


def draw():
    s = pen.Sheet(size=12).view(*FRONT)
    right, top = LONG - ROUND, WIDE - ROUND
    for a, b in (((ROUND, 0), (right, 0)), ((LONG, ROUND), (LONG, top)), ((right, WIDE), (ROUND, WIDE)), ((0, top), (0, ROUND))):
        s.edge([a, b])
    for x, y, start in ((right, top, 0), (ROUND, top, 90), (ROUND, ROUND, 180), (right, ROUND, 270)):
        s.arc(*s.at(x, y), ROUND * s.unit, start, start + 90)
    for x, y in HOLES:
        s.hole(x, y, HOLE)
    s.across((0, 0), (EDGE, 0), -34, f"{EDGE}", EDGE)
    s.across((EDGE, 0), (LONG - EDGE, 0), -34, f"{LONG - 2 * EDGE}", LONG - 2 * EDGE)
    s.across((0, 0), (LONG, 0), -64, f"{LONG}", LONG)
    s.across((0, 0), (0, EDGE), 34, f"{EDGE}", EDGE)
    s.across((0, EDGE), (0, WIDE - EDGE), 34, f"{WIDE - 2 * EDGE}", WIDE - 2 * EDGE)
    s.across((0, 0), (0, WIDE), 64, f"{WIDE}", WIDE)
    s.leader(EDGE, WIDE - EDGE, HOLE / 2, 60, 24, f"4X \u00d8{HOLE} THRU", HOLE, count=4, drop=88, told="THRU")
    s.leader(right, top, ROUND, 45, 20, f"4X R{ROUND}", ROUND, kind="radius", count=4, drop=40)
    s.view(*SIDE)
    s.edge([(0, 0), (THICK, 0), (THICK, WIDE), (0, WIDE)], close=True)
    for y in (EDGE, WIDE - EDGE):
        for side in (y - HOLE / 2, y + HOLE / 2):
            s.edge([(0, side), (THICK, side)], width=0.35, dash="4 2")
        s.edge([(-2, y), (THICK + 2, y)], width=0.25, dash="6 2 1 2")
    s.across((0, WIDE), (THICK, WIDE), 34, f"{THICK}", THICK)  # above: in one line with the 70, the page has to ask whose line it is
    s.frame([("TITLE", "MOUNTING PLATE"), ("MATERIAL", "STEEL"), ("DIMENSIONS IN", "MILLIMETERS"), ("TOLERANCES", "\u00b10.2"), ("SCALE", "1:1"),
             ("PROJECTION", "THIRD ANGLE")], notes=("EXAMPLE, DRAWN BY A SCRIPT. NO REAL PART.",))
    return s


if __name__ == "__main__":
    pathlib.Path(sys.argv[1]).write_bytes(draw().pdf())
