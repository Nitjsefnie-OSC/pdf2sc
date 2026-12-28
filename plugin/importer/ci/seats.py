"""For test_import.py (#201): a block with a seat for a screw, whose section shows a chamfer around the mouth of the hole. Both
diameters are measured beside their circles, no line is hidden and no word says that the hole goes through. Once upright, and
once as a sheet that was scanned into the file on its side and a little askew, with the symbol for the third angle in place
of its words. The third one has a wider chamfer, and its face is drawn in pieces: its circles and its section have the lines of
the symbol for the first angle, but the sheet says THIRD ANGLE. Original code. By itself it writes both: python3 -I seats.py <folder>."""

import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from sheets import DIA, FRONT, SIDE, TOP, box, cone, module, pen, rod  # noqa: E402

shop = module("tests/drawings/shop.py")
WIDE, DEEP, HIGH = 60, 40, 20
BORE, SEAT, DOWN, LEG = 10, 20, 8, 1
X, Y = 25, 20  # the middle of the hole


def symbol(s, x, y):
    """The circles stand at the narrow end of the cone, which they are seen from: the third angle."""
    for r in (4, 8):
        s.arc(x, y, r, width=0.5)
    corners = [(x + 16, y - 4), (x + 36, y - 8), (x + 36, y + 8), (x + 16, y + 4)]
    for a, b in zip(corners, corners[1:] + corners[:1]):
        s.line(*a, *b, 0.5)


def views(s, seat=SEAT, leg=LEG, pieces=False):
    s.view(*FRONT)
    low, half, wide = HIGH - DOWN, BORE / 2, seat / 2
    if pieces:
        left, right = X - wide - leg, X + wide + leg
        s.edge([(left, HIGH), (0, HIGH), (0, 0), (WIDE, 0), (WIDE, HIGH), (right, HIGH)])
        s.edge([(left, HIGH), (right, HIGH)])
    else:
        box(s, WIDE, HIGH)
    for side in (-1, 1):
        s.edge([(X + side * half, 0), (X + side * half, low)])
        s.edge([(X + side * wide, low), (X + side * wide, HIGH - leg), (X + side * (wide + leg), HIGH)])
    s.edge([(X - wide, low), (X + wide, low)])
    s.edge([(X - wide, HIGH - leg), (X + wide, HIGH - leg)])
    shop.hatch(s, [(0, 0, X - wide, HIGH - leg), (X - wide, 0, X - half, low)])
    shop.hatch(s, [(X + half, 0, X + wide, low), (X + wide, 0, WIDE, HIGH - leg)])
    s.across((0, 0), (WIDE, 0), -34, f"{WIDE}", WIDE)
    s.across((0, 0), (0, HIGH), 34, f"{HIGH}", HIGH)
    s.across((WIDE, low), (WIDE, HIGH), -34, f"{DOWN}", DOWN, narrow=True)
    s.leader(X + wide + leg / 2, HIGH - leg / 2, 0, 60, 40, f"{leg} X 45\u00b0", leg, kind="length", drop=30)
    s.view(*SIDE)
    box(s, DEEP, HIGH)
    s.view(*TOP)
    box(s, WIDE, DEEP)
    s.hole(X, Y, BORE)
    s.hole(X, Y, seat, centre=False)
    s.hole(X, Y, seat + 2 * leg, centre=False)
    s.across((X - half, Y), (X + half, Y), -80, f"{DIA}{BORE}", BORE, kind="diameter")
    s.across((X - wide, Y), (X + wide, Y), -100, f"{DIA}{seat}", seat, kind="diameter")
    s.across((0, DEEP), (X, DEEP), 12, f"{X}", X)
    s.across((0, 0), (0, Y), 34, f"{Y}", Y)
    s.across((WIDE, 0), (WIDE, DEEP), -34, f"{DEEP}", DEEP)
    ring = cone(seat, seat + 2 * leg, leg) - rod(seat, leg)
    return s, WIDE * DEEP * HIGH - rod(BORE, HIGH - DOWN) - rod(seat, DOWN) - ring, (WIDE, DEEP, HIGH)


def seat(*last):
    s = pen.Sheet(size=11)
    rows = [("TITLE", "SCREW SEAT"), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1"), *last]
    s.frame(rows, notes=("MADE UP. NO REAL PART.",))
    return s


def upright():
    return views(seat(("PROJECTION", "THIRD ANGLE")))


def like_a_symbol():
    return views(seat(("PROJECTION", "THIRD ANGLE")), seat=14, leg=3, pieces=True)


def lying():
    s = seat()
    symbol(s, 500, 50)
    s, *truth = views(s)
    turn = math.radians(91)
    sin, cos = math.sin(turn), math.cos(turn)
    s.out.insert(0, f"{cos:.6f} {sin:.6f} {-sin:.6f} {cos:.6f} {s.height + 7} 5 cm")
    s.width, s.height = s.height, s.width
    return s, *truth


SEATS = {"seat": upright, "seat-lying-askew": lying, "seat-like-a-symbol": like_a_symbol}

if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    out.mkdir(exist_ok=True)
    for name, draw in SEATS.items():
        (out / f"{name}.pdf").write_bytes(draw()[0].pdf())
