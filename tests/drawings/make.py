"""Makes the test drawings for the reader of CAD PDFs (#6) and truth.json beside them. All parts are made up; none is
a real part or a copy of a drawing. Each drawing has another style, because a reader that knows one look is no
reader. Original code, no packages.
Usage: python3 -I tests/drawings/make.py [folder]            the drawings (default: the folder of this file)
       python3 -I tests/drawings/make.py <folder> --styles   each of them again in every style of STYLES
"""

import json
import pathlib
import sys

sys.dont_write_bytecode = True

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import pen, shop, signs  # noqa: E401, E402

MM, INCH = pen.MM, pen.INCH
STYLE = {}  # what all sheets of this run have instead of their own look


def Sheet(*place, **look):
    return pen.Sheet(*place, **{**look, **STYLE})


O, PM, DEG, DOWN, CBORE, POSITION, SQUARE = "\u00d8", "\u00b1", "\u00b0", "\u21a7", "\u2334", "\u2316", "\u27c2"


def title(name, scale, unit, more=()):
    return [("TITLE", name), ("SCALE", scale), ("DIMENSIONS IN", unit), ("DRAWN", "BY A SCRIPT 2026"), *more, ("SHEET 1 OF 1", "REV 3")]


def plate():
    """ISO look: words above the line and turned with it, full arrows, signs as letters."""
    s = Sheet().view(130, 190)
    s.edge([(0, 0), (130, 0), (130, 80), (0, 80)], close=True)
    for x, y in ((15, 15), (115, 15), (15, 65), (115, 65)):
        s.hole(x, y, 9)
    s.hole(65, 40, 32)
    s.across((0, 0), (130, 0), -52, "130", 130)
    s.across((0, 0), (15, 0), -22, "15", 15)
    s.across((15, 0), (115, 0), -34, f"100 {PM}0.1", 100, tolerance=[0.1, -0.1])
    s.across((0, 0), (0, 80), 46, "80", 80)
    s.across((0, 15), (0, 65), 24, "50", 50)
    s.leader(65, 40, 16, 40, 30, f"{O}32 H7", 32, drop=70, told="H7")
    s.leader(115, 65, 4.5, 60, 25, f"4x {O}9", 9, count=4, drop=60)
    s.frame(title("BASE PLATE", "1:1", "MILLIMETERS", [("MATERIAL", "S235"), ("TOLERANCES", f"{PM}0.3")]), notes=("NOTES:", "1. BREAK SHARP EDGES 0.5 MAX", "2. ALL HOLES THROUGH"))
    return s


def bracket():
    """US look: level words in a gap of the line, inches, limits above each other, half size."""
    s = Sheet(792, 612, INCH, 0.5, words="gap").view(120, 210)
    s.edge([(0, 0), (6, 0), (6, 1), (1.25, 1), (1.25, 4.5), (0, 4.5)], close=True)
    s.hole(3, 0.5, 0.375)
    s.hole(5, 0.5, 0.375)
    s.across((0, 0), (6, 0), -60, "6.000", 6)
    s.across((0, 0), (3, 0), -36, "3.00", 3)
    s.across((3, 0), (5, 0), -36, "2.00", 2)
    s.across((0, 0), (0, 4.5), 50, "4.50", 4.5)
    s.across((0, 4.5), (1.25, 4.5), 26, "", 1.25, stack=("1.250", "1.245"), tolerance=[0, -0.005])
    s.across((6, 1), (6, 0), 40, "1.00", 1)
    s.leader(5, 0.5, 0.1875, 60, 20, f"2X {O}.375 THRU", 0.375, count=2, drop=80, told="THRU")
    s.view(520, 210)
    s.edge([(0, 0), (2, 0), (2, 4.5), (0, 4.5)], close=True)
    s.edge([(0, 1), (2, 1)])
    s.hole(1, 3.25, 0.75)
    s.across((0, 0), (2, 0), -40, f"2.00{PM}.01", 2, tolerance=[0.01, -0.01])
    s.across((2, 3.25), (2, 0), 40, "3.25", 3.25)
    s.leader(1, 3.25, 0.375, 45, 18, f"{O}.750", 0.75, drop=60)
    s.frame(title("ANGLE BRACKET", "1:2", "INCHES", [("MATERIAL", "6061-T6")]), zones=True, notes=("UNLESS OTHERWISE SPECIFIED:", f".XX {PM}.01   .XXX {PM}.005"))
    return s


def shaft():
    """Fractions, some with a bar, and slashes for arrows."""
    s = Sheet(792, 612, INCH, 1, arrows="slash").view(150, 330)
    s.edge([(0, -0.5), (2.5, -0.5), (2.5, -0.875), (4.25, -0.875), (4.25, -0.375), (6, -0.375), (6, 0.375), (4.25, 0.375), (4.25, 0.875), (2.5, 0.875), (2.5, 0.5), (0, 0.5)], close=True)
    s.edge([(2.5, -0.5), (2.5, 0.5)])
    s.edge([(4.25, -0.375), (4.25, 0.375)])
    s.edge([(-0.2, 0), (6.2, 0)], width=0.25, dash="10 3 2 3")
    s.across((0, -0.5), (6, -0.5), -95, '6"', 6)
    s.across((0, -0.5), (2.5, -0.5), -62, "2 1/2", 2.5)
    x1, x2 = s.at(2.5, 0)[0], s.at(4.25, 0)[0]
    y = s.at(0, -0.875)[1]
    words, s.words = s.words, "above"
    s.across((2.5, -0.875), (4.25, -0.875), -35, "1", 1.75)
    s.words = words
    s.sizes.pop()
    mid, base = (x1 + x2) / 2, y - 35 + 3
    s.text(mid + 4.5, base + 5.5, "3", 7)
    s.text(mid + 4.5, base - 1.5, "4", 7)
    s.line(mid + 3.8, base + 4.6, mid + 9.2, base + 4.6, 0.4)
    s.know("length", 1.75, mid + 2, base + 4, [(x1, y - 35), (x2, y - 35)])
    s.across((0, -0.5), (0, 0.5), 30, f"{O}1", 1, kind="diameter")
    s.across((6, 0.375), (6, -0.375), 40, f"{O}3/4", 0.75, kind="diameter")
    s.across((2.5, 0.875), (4.25, 0.875), 40, "(1 3/4)", 1.75, reference=True)
    s.view(330, 520)
    s.frame(title("STEP PIN", "FULL SIZE", "INCHES", [("MATERIAL", "1018 CRS")]), notes=("1) CENTER DRILL #3 BOTH ENDS", "2) 63 FINISH ALL OVER"))
    return s


def tolerances():
    """Tolerance frames, basic sizes, datums; all signs are drawn as lines, circles as short lines."""
    s = Sheet(842, 595, MM, 1, signs="drawn", words="gap", round_="lines").view(150, 200)
    s.edge([(0, 0), (110, 0), (110, 75), (0, 75)], close=True)
    for x, y in ((20, 20), (90, 20), (20, 55), (90, 55)):
        s.hole(x, y, 8)
    s.hole(55, 37.5, 25)
    for a, b, off, words, value in (((20, 0), (90, 0), -36, "70", 70), ((0, 0), (20, 0), -36, "20", 20)):
        s.across(a, b, off, words, value)
        x, y = [v / 1 for v in (s.at((a[0] + b[0]) / 2, 0)[0] - s.wide(words) / 2, s.at(0, 0)[1] + off - 3.5)]
        for e in ((x - 2.5, y - 3, x + s.wide(words) + 2.5, y - 3), (x - 2.5, y + 10, x + s.wide(words) + 2.5, y + 10), (x - 2.5, y - 3, x - 2.5, y + 10), (x + s.wide(words) + 2.5, y - 3, x + s.wide(words) + 2.5, y + 10)):
            s.line(*e, 0.35)
    s.across((0, 0), (110, 0), -62, "110", 110)
    s.across((0, 0), (0, 75), 44, f"75{PM}0.2", 75, tolerance=[0.2, -0.2])
    x, y = s.leader(90, 55, 4, 50, 22, f"4X {O}8", 8, count=4, drop=70, told=f"{POSITION} | {O}0.1 | A | B")
    s.box(x, y - 18, [POSITION, f"{O}0.1", "A", "B"])
    x, y = s.leader(55, 37.5, 12.5, 115, -20, f"{O}25", 25, drop=114, told=f"{SQUARE} | 0.02 | A")
    s.box(x, y - 18, [SQUARE, "0.02", "A"])
    s.corner(110, 0, 90, 180, 34, f"90{DEG}", 90)
    s.box(60, 260, ["B"])
    s.box(300, 90, ["A"])
    s.view(640, 260)
    s.edge([(0, 0), (12, 0), (12, 75), (0, 75)], close=True)
    s.across((0, 75), (12, 75), 24, "12", 12, stack=("+0.1", "-0.05"), tolerance=[0.1, -0.05], narrow=True)
    s.frame(title("FLANGE PLATE", "1:1", "MM", [("MATERIAL", "STEEL")]), zones=True, notes=("INTERPRET PER ISO 1101",))
    return s


def angles():
    """Angles, radii and chamfers; open arrows."""
    s = Sheet(842, 595, MM, 1.5, arrows="open").view(130, 190)
    s.edge([(0, 0), (90, 0), (90, 30), (60, 60), (0, 60)], close=True)
    s.corner(90, 0, 90, 180, 40, f"90{DEG}", 90)
    s.view(130, 190)
    s.corner(60, 60, 180, 315, 34, f"135{DEG}", 135)
    s.across((0, 0), (90, 0), -40, "90", 90)
    s.across((0, 0), (0, 60), 40, "60", 60)
    s.across((0, 60), (60, 60), 30, "60", 60)
    s.across((90, 30), (90, 0), 50, "30", 30)
    s.hole(30, 25, 20)
    s.leader(30, 25, 10, 215, -10, "R10", 10, kind="radius", drop=18)
    s.view(600, 330)
    s.edge([(0, 0), (40, 0), (0, 30)], close=True)
    s.corner(40, 0, 143.13, 180, 70, f"36{DEG} 52'", 36 + 52 / 60)
    s.across((0, 0), (40, 0), -30, "40", 40)
    x, y = s.at(0, 30)
    s.line(x, y, x + 25, y + 25, 0.25)
    s.note(x + 28, y + 22, f"2 x 45{DEG}", "other")
    s.frame(title("WEDGE", "1.5:1", "MM"), notes=(f"ANGLES {PM}0.5{DEG}",))
    return s


def turned():
    """A turned part at twice its size: diameters with limits from the side, a thread, narrow grooves."""
    s = Sheet(842, 595, MM, 2, words="gap", signs="drawn").view(150, 330)
    s.edge([(0, -12.5), (40, -12.5), (40, -9), (43, -9), (43, -10), (70, -10), (70, 10), (43, 10), (43, 9), (40, 9), (40, 12.5), (0, 12.5)], close=True)
    s.edge([(-5, 0), (75, 0)], width=0.25, dash="10 3 2 3")
    s.across((0, -12.5), (0, 12.5), 45, O, 25, kind="diameter", stack=("25.00", "24.98"), tolerance=[0, -0.02])
    s.across((0, -12.5), (70, -12.5), -80, "70", 70)
    s.across((0, -12.5), (40, -12.5), -48, "40", 40, stack=("0", "-0.1"), tolerance=[0, -0.1])
    s.across((40, -9), (43, -9), -45, "3", 3, narrow=True)
    s.across((43, 10), (70, 10), 36, "27", 27)
    x, y = s.at(60, 10)
    s.line(x, y, x + 30, y + 60, 0.25)
    s.line(x + 30, y + 60, x + 45, y + 60, 0.25)
    s.note(x + 48, y + 56, "M20 x 1.5 - 6g", "thread")
    s.view(620, 330)
    s.hole(0, 0, 25)
    s.hole(0, 0, 8)
    x, y = s.leader(0, 0, 4, 60, 20, f"{O}8 {DOWN} 30", 8, drop=70)
    s.sizes.append({"kind": "note", "about": "depth", "at": s.sizes[-1]["at"]})
    s.frame(title("SPINDLE", "2:1", "MM", [("MATERIAL", "C45")]), notes=("NOTES:", "1. CENTER HOLES DIN 332 A2.5"))
    return s


def printed():
    """The plate of another sheet, printed to 94 percent: the title block is not true any more."""
    s = Sheet(792, 612, INCH, 1, words="gap", printed=0.94).view(150, 230)
    s.edge([(0, 0), (4, 0), (4, 2.5), (0, 2.5)], close=True)
    s.hole(1, 1.25, 0.5)
    s.hole(3, 1.25, 0.5)
    s.across((0, 0), (4, 0), -60, "4.00", 4)
    s.across((0, 0), (1, 0), -34, "1.00", 1)
    s.across((1, 0), (3, 0), -34, "2.00", 2)
    s.across((0, 0), (0, 2.5), 45, "2.50", 2.5)
    s.leader(3, 1.25, 0.25, 50, 25, f"2X {O}.50", 0.5, count=2, drop=95)
    s.across((4, 1.25), (4, 0), 40, "1.25", 1.25)
    s.frame(title("GUIDE", "1:1", "INCHES"), zones=True)
    return s


def details():
    """A detail with a scale of its own, a chain, a slot with arrows from outside and words after a bend."""
    s = Sheet(842, 595, MM, 0.5, words="bend").view(110, 260)
    s.edge([(0, 0), (240, 0), (240, 90), (150, 90), (150, 82), (142, 82), (142, 90), (0, 90)], close=True)
    for x in (30, 80, 130):
        s.hole(x, 40, 12)
    s.across((0, 0), (30, 0), -28, "30", 30)
    s.across((30, 0), (80, 0), -28, "50", 50)
    s.across((80, 0), (130, 0), -28, "50", 50)
    s.across((0, 0), (240, 0), -54, "240", 240)
    s.across((0, 0), (0, 90), 36, "90", 90)
    s.across((240, 82), (240, 90), -30, "8", 8, narrow=True)
    s.leader(130, 40, 6, 50, 20, f"3x {O}12", 12, count=3, drop=50)
    s.arc(*s.at(146, 86), 18, width=0.4)
    s.text(*[v + d for v, d in zip(s.at(146, 86), (20, 14))], "A")
    s.view(560, 330, 2 * MM)
    s.edge([(0, 14), (10, 14), (10, 0), (18, 0), (18, 14), (30, 14)])
    s.across((10, 14), (18, 14), 24, "8", 8, fits=False)
    s.across((10, 0), (10, 14), 40, "14", 14, fits=False)
    s.text(590, 292, "DETAIL A")
    s.text(588, 279, "SCALE 2:1")
    s.frame(title("RAIL", "1:2", "MILLIMETERS", [("MATERIAL", "AlMgSi1")]), notes=("NOTES:", "1) ANODIZE 10 UM BLACK"))
    return s


def lying():
    """The page lies on its side in the file; commas, lines as thin filled boxes, circles as short lines."""
    s = Sheet(595, 842, MM, 1, round_="lines", lines="box", rotate=90).view(110, 380)
    s.edge([(0, 0), (100, 0), (100, 100), (0, 100)], close=True)
    s.hole(50, 50, 62.5)
    s.hole(50, 50, 40)
    for x, y in ((12.5, 12.5), (87.5, 12.5), (12.5, 87.5), (87.5, 87.5)):
        s.hole(x, y, 6.5)
    s.across((0, 0), (100, 0), -60, "100", 100)
    s.across((0, 0), (12.5, 0), -30, "12,5", 12.5)
    s.across((12.5, 0), (87.5, 0), -44, "75", 75)
    s.across((0, 0), (0, 100), 40, f"100 {PM}0,2", 100, tolerance=[0.2, -0.2])
    s.leader(50, 50, 31.25, 75, 20, f"{O}62,5", 62.5, drop=95)
    s.leader(50, 50, 20, 110, -20, f"{O}40", 40, drop=125)
    s.leader(87.5, 12.5, 3.25, 300, 12, f"4 x {O}6,5", 6.5, count=4, drop=60)
    s.frame(title("GASKET", "1:1", "MM", [("MATERIAL", "NBR 70")]), notes=("THICKNESS 2 MM",))
    return s


def two_units():
    """Inches with millimeters in brackets, a size for reference, a counterbore with two circles."""
    s = Sheet(792, 612, INCH, 0.75, words="gap", signs="drawn").view(120, 220)
    s.edge([(0, 0), (5, 0), (5, 3), (0, 3)], close=True)
    s.hole(1.5, 1.5, 0.75)
    s.hole(1.5, 1.5, 0.406, centre=False)
    s.hole(4, 1.5, 1.25)
    s.across((0, 0), (5, 0), -58, "5.00 [127.0]", 5)
    s.across((0, 0), (1.5, 0), -32, "1.50", 1.5)
    s.across((1.5, 0), (4, 0), -32, "2.500 [63.50]", 2.5)
    s.across((4, 0), (5, 0), -32, "(1.00)", 1, reference=True)
    s.across((0, 0), (0, 3), 48, "3.00", 3)
    x, y = s.leader(1.5, 1.5, 0.375, 120, 20, f"{O}.406 THRU", 0.406, drop=150, told="THRU")
    cx, cy = s.at(1.5, 1.5)
    s.sizes[-1]["circle"][2] = round(0.203 * s.unit * s.printed, 2)
    words = f"{CBORE} {O}.750 {DOWN} .25"
    s.text(x, y - 14, words)
    s.know("diameter", 0.75, x + s.wide(words) / 2, y - 11, circle=(cx, cy, 0.375 * s.unit), told="counterbore")
    s.sizes.append({"kind": "note", "about": "depth", "at": s.sizes[-1]["at"]})
    s.leader(4, 1.5, 0.625, 40, 22, f"{O}1.250", 1.25, drop=70, tolerance=None)
    s.frame(title("CLAMP BLOCK", "3:4", "INCHES", [("MATERIAL", "A36")]), notes=("BRACKETED DIMENSIONS ARE FOR INFORMATION",))
    return s


def no_scale():
    """No scale and no unit on the sheet, and one length that is not drawn true: 200 stands at 120."""
    s = Sheet(842, 595, MM, 1).view(130, 230)
    s.edge([(0, 0), (120, 0), (120, 60), (0, 60)], close=True)
    s.hole(30, 30, 20)
    s.across((0, 0), (120, 0), -50, "200", 200, fits=False)
    s.across((0, 0), (30, 0), -24, "30", 30)
    s.across((0, 0), (0, 60), 44, "60", 60)
    s.across((0, 30), (0, 60), 22, "30", 30)
    s.leader(30, 30, 10, 45, 20, f"{O}20", 20, drop=60)
    s.leader(120, 60, 0, 45, 18, "3 SIDES", 0, drop=30)
    s.sizes.pop()  # words with a number at an arrow are no size
    x, y = s.at(80, 30)
    s.arc(x, y, 9, width=0.5)
    s.text(x - 2.8, y - 3.5, "2")
    s.frame([], title=False, notes=("SKETCH FOR A QUOTE", "DO NOT SCALE"))
    return s


def crowded():
    """Many sizes close together, chains in both directions, limits with a diameter sign, fourteen holes."""
    s = Sheet(1420, 842, MM, 2, words="gap", signs="drawn", round_="lines", size=9).view(190, 260)
    s.edge([(0, 0), (150, 0), (150, 90), (100, 90), (100, 70), (50, 70), (50, 90), (0, 90)], close=True)
    xs = (10, 30, 55, 85, 115, 140)
    for x in xs:
        s.hole(x, 15, 6)
        s.hole(x, 50, 5)
    s.hole(25, 80, 8)
    s.hole(125, 80, 8)
    for i, (a, b) in enumerate(zip((0, *xs), xs)):
        s.across((a, 0), (b, 0), -28, str(b - a), b - a)
    s.across((10, 0), (140, 0), -50, "130", 130)
    s.across((0, 0), (150, 0), -72, "150", 150, stack=("0", "-0.25"), tolerance=[0, -0.25])
    ys = (15, 50, 80)
    for a, b in zip((0, *ys), ys):
        s.across((0, a), (0, b), 30, str(b - a), b - a)
    s.across((0, 0), (0, 90), 58, f"90{PM}0.1", 90, tolerance=[0.1, -0.1])
    s.across((50, 90), (100, 90), 30, "50", 50, stack=("+0.05", "0"), tolerance=[0.05, 0])
    s.across((150, 90), (150, 70), 30, "20", 20)
    s.leader(140, 50, 2.5, 20, 24, f"6X {O}5 H7", 5, count=6, drop=60, told="H7")
    s.leader(140, 15, 3, 340, 24, f"6X {O}6.6 THRU", 6.6, count=6, drop=60, fits=False, told="THRU")
    s.leader(125, 80, 4, 60, 24, f"2X {O}8", 8, count=2, drop=60)
    s.view(1220, 260)
    s.edge([(0, 0), (20, 0), (20, 90), (0, 90)], close=True)
    s.across((0, 0), (20, 0), -30, "20", 20)
    s.across((0, 70), (20, 70), 70, "", 20.02, stack=("20.02", "20.00"), tolerance=[0, -0.02])
    s.frame(title("MANIFOLD", "2:1", "MILLIMETERS", [("MATERIAL", "EN AW-6082"), ("WEIGHT", "0.68 KG")]), zones=True, notes=("NOTES:", "1. DEBURR 0.2-0.5", "2. PRESSURE TEST 10 BAR 5 MIN"))
    return s


def apart():
    """Tolerances, a fit and a count that stand apart from their number, as texts of their own."""
    s = Sheet().view(130, 190)
    s.edge([(0, 0), (130, 0), (130, 80), (0, 80)], close=True)
    s.hole(30, 40, 32)
    for x in (80, 115):
        s.hole(x, 15, 9)
        s.hole(x, 65, 9)
    s.across((0, 0), (130, 0), -76, "130", 130)
    s.aside(f"{PM}0.1", tolerance=[0.1, -0.1])
    s.across((0, 0), (60, 0), -40, "60", 60)
    s.aside(f"{PM}0.2", right=-s.wide("60"), up=-12, size=7, tolerance=[0.2, -0.2])
    s.across((60, 0), (130, 0), -40, "70", 70)
    s.aside("TYP", told="TYP")
    s.across((0, 0), (0, 80), 46, "80", 80)
    s.aside("+0.2", right=10, up=5, size=8, tolerance=[0.2, -0.1])
    s.aside("-0.1", right=10, up=-4, size=8)
    s.leader(30, 40, 16, 110, -20, f"{O}32", 32, drop=100)
    s.aside("H7", told="H7")
    s.leader(115, 65, 4.5, 60, 60, f"{O}9", 9, drop=60)
    s.aside("4X", right=-s.wide(f"{O}9") - s.wide("4X") - 0.8 * s.size, count=4)
    s.frame(title("COVER", "1:1", "MILLIMETERS", [("MATERIAL", "S235")]), notes=("NOTES:", "1. BREAK SHARP EDGES 0.5 MAX"))
    return s


def worded():
    """Words behind the numbers that change what they mean: fits of a shaft, limits, typical, basic, a bolt circle."""
    s = Sheet().view(120, 340)
    s.edge([(0, -10), (60, -10), (60, -8), (100, -8), (100, 8), (60, 8), (60, 10), (0, 10)], close=True)
    s.edge([(-5, 0), (105, 0)], width=0.25, dash="10 3 2 3")
    s.across((0, -10), (0, 10), 40, f"{O}20 h7", 20, kind="diameter", told="h7")
    s.across((100, 8), (100, -8), 40, f"{O}16 g6", 16, kind="diameter", told="g6")
    s.across((0, -10), (60, -10), -36, "60 MAX", 60, told="MAX")
    s.across((60, -8), (100, -8), -42, "40 MIN", 40, told="MIN")
    s.across((0, -10), (100, -10), -70, "100 BSC", 100, told="BSC")
    s.view(590, 370)
    s.hole(0, 0, 60)
    s.arc(*s.at(0, 0), 20 * MM, width=0.3, dash="10 3 2 3")
    for x, y in ((20, 0), (-20, 0), (0, 20), (0, -20)):
        s.hole(x, y, 6, centre=False)
    s.leader(0, 0, 20, 135, -20, f"{O}40 B.C.", 40, drop=80, told="B.C.")
    s.leader(20, 0, 3, 50, 10, f"4X {O}6 THRU", 6, count=4, drop=80, told="THRU")
    s.leader(0, 0, 30, 250, -20, f"{O}60 TYP", 60, drop=30, told="TYP")
    s.frame(title("PIN AND FLANGE", "1:1", "MM", [("MATERIAL", "C45")]))
    return s


DRAWINGS = {"01-plate": plate, "02-bracket": bracket, "03-shaft": shaft, "04-tolerances": tolerances, "05-angles": angles, "06-turned": turned,
            "07-printed-smaller": printed, "08-details": details, "09-lying": lying, "10-two-units": two_units, "11-no-scale": no_scale, "12-crowded": crowded, "13-apart": apart, "14-words": worded,
            "15-shop-sheet": lambda: shop.draw(Sheet, title, (O, DEG, DOWN, CBORE)), "16-sign-apart": lambda: signs.apart(Sheet, title), "17-letter-for-sign": lambda: signs.letter(Sheet, title), "18-both-units": lambda: signs.both(Sheet, title), "19-parts-list": lambda: signs.listed(Sheet, title), "20-small-fractions": lambda: signs.small(Sheet, title)}
# What the page must say about the scale: [state, unit].
SCALES = {"07-printed-smaller": ["differ", "inch"], "11-no-scale": ["lines", None], "18-both-units": ["lines", "mm"], "19-parts-list": ["lines", "inch"]}
INCHES = {"02-bracket", "03-shaft", "10-two-units", "15-shop-sheet", "20-small-fractions"}
STYLES = {
    "filled arrows": {"arrows": "fill"}, "open arrows": {"arrows": "open"}, "slashes": {"arrows": "slash"}, "short and wide arrows": {"arrows": "wide"},
    "signs as letters": {"signs": "text"}, "signs as lines": {"signs": "drawn"}, "signs as short strokes": {"signs": "strokes"}, "signs as strokes, twice": {"signs": "twice"},
    "words beside the line": {"words": "above"}, "words in a gap": {"words": "gap"}, "words after a bend": {"words": "bend"},
    "circles as short lines": {"round_": "lines"}, "lines as boxes": {"lines": "box"}, "places with one digit": {"digits": 1}, "turned page": {"rotate": 90},
    "printed at 60 %": {"printed": 0.6}, "printed at 140 %": {"printed": 1.4}, "small letters": {"size": 7}, "large letters": {"size": 13},
}


def main():
    out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    if "--styles" in sys.argv:
        for style, look in STYLES.items():
            STYLE.clear()
            STYLE.update(look)
            folder = out / style
            folder.mkdir(parents=True, exist_ok=True)
            write(folder)
    else:
        write(out)


def write(out):
    truth = {}
    for name, draw in DRAWINGS.items():
        s = draw()
        (out / f"{name}.pdf").write_bytes(s.pdf())
        truth[name] = {"about": " ".join((draw.__doc__ or getattr(signs, {"16": "apart", "17": "letter", "18": "both", "19": "listed", "20": "small"}.get(name[:2], ""), shop.draw).__doc__).split()), "scale": SCALES.get(name, ["differ" if s.printed != 1 else "agree", "inch" if name in INCHES else "mm"]), "sizes": s.sizes}
    # One line for each size, so that a person can compare it with the drawing.
    lines = lambda sizes: ",\n".join("   " + json.dumps(s, ensure_ascii=False) for s in sizes)
    parts = [f' "{name}": {{\n  "about": {json.dumps(t["about"])},\n  "scale": {json.dumps(t["scale"])},\n  "sizes": [\n{lines(t["sizes"])}\n  ]\n }}' for name, t in truth.items()]
    (out / "truth.json").write_text("{\n" + ",\n".join(parts) + "\n}\n", encoding="utf-8")


if __name__ == "__main__":
    main()
