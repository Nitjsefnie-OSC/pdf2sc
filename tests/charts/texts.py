"""The text chart (#266): what stands on drawings, as rows of words without a part, in one kind of letters, one height and one direction. Each row
knows what it means: a size with its value, a thread, or no size. All values are made up. Original code, no packages.
"""

import math

from alphabet import MINUS
from ink import Ink
from paper import CBORE, DEEP, DEG, DIA, PM, around
from title import MARGIN

PAPERS = ((1191, 842), (1684, 1191), (2384, 1684))  # A3, A2, A1
TURNS = {"level": 0, "slanted": 30, "upright": 90}
HEIGHTS = (2.0, 2.5, 3.5)
SLASHED, SIGN, SINK, TIMES, SQUARE = "\u00f8", "\u2300", "\u2335", "\u00d7", "\u25a1"


def size(kind, value, upper=None, lower=None, count=1, **more):
    return {"kind": kind, "value": value, **({"tolerance": [upper, lower]} if upper is not None else {}), "count": count, **more}


def length(*of, **more):
    return size("length", *of, **more)


def round_(*of, **more):
    return size("diameter", *of, **more)


def thread(words, count=1):
    return {"kind": "thread", "says": words, "count": count}


NO = {"kind": "none"}  # a number that is no size
row = lambda *of: ("row", *of)
ROWS = {
    # None: only the letters count, it means nothing.
    "digits and letters": [(w, None) for w in ("0 1 2 3 4 5 6 7 8 9", "0 O 0 O", "1 l I 7 1", "5 S 5 S", "6 8 9 6 8", "3 8 3 8", "2 Z 2 Z", "ABCDEFGHIJKLM", "NOPQRSTUVWXYZ")],
    "decimals": [(".5", length(0.5)), ("0.5", length(0.5)), (".500", length(0.5)), ("12.70", length(12.7)), ("1,234.5", length(1234.5)), ("12,7", length(12.7))],
    "fractions": [
        ("1/2", length(0.5)), ("1-1/2", length(1.5)), ("1 1/2", length(1.5)), ("13/64", length(13 / 64)), ("63/64", length(63 / 64)),
        (("bar", "1", "2"), length(0.5)), (row("1", ("bar", "1", "2")), length(1.5)), (("bar", "13", "64"), length(13 / 64)),
        (("slant", "1", "2"), length(0.5)), (row("1", ("slant", "1", "2")), length(1.5)), (("slant", "63", "64"), length(63 / 64))],
    "angles": [(f"45{DEG}", size("angle", 45)), (f"7.5{DEG}", size("angle", 7.5)), (f"36{DEG}52'", size("angle", 36 + 52 / 60)),
               (f"36{DEG} 52' 12\"", size("angle", 36.87)), (f"30{DEG} {PM}1{DEG}", size("angle", 30, 1, -1))],
    "signs": [
        (f"{DIA}.500", round_(0.5)), (f"{SLASHED}.500", round_(0.5)), (f"{SIGN}.500", round_(0.5)), (".500 DIA", round_(0.5)), ("R.25", size("radius", 0.25)),
        (".25 R", size("radius", 0.25)), ("SR.50", size("radius", 0.5)), (f"S{DIA}.75", round_(0.75)), ("2X .75", length(0.75, count=2)), (f"2{TIMES} .75", length(0.75, count=2)),
        (f"{SQUARE}.625", length(0.625)), (f".06 X 45{DEG}", {"kind": "chamfer", "value": 0.06}), (f".06 {TIMES} 45{DEG}", {"kind": "chamfer", "value": 0.06}),
        (f"{DEEP}.75", {"kind": "depth", "value": 0.75}), (f"{CBORE}{DIA}.500", round_(0.5)), (f"{SINK}{DIA}.500", round_(0.5)), ("\u23121.25", length(1.25)),
        ("\u2333.125:1", NO), ("\u2332.2:1", NO)],
    "threads": [(w, thread(w)) for w in ("1/4-20 UNC-2B", "1/2-13 UNC 2A", "#10-24", "#10-24 UNC", "M6x1.0", f"M6 {TIMES} 1", "M6", "1/8 NPT", "G1/4")],
    "tolerances": [
        (f".500 {PM}.005", length(0.5, 0.005, -0.005)), (row(".500", ("stack", "+.002", "-.000")), length(0.5, 0.002, 0)), (row(".500", ("stack", "+.002", f"{MINUS}.001")), length(0.5, 0.002, -0.001)),
        (".500 +.002 -.000", length(0.5, 0.002, 0)), (".500 +.002/-.001", length(0.5, 0.002, -0.001)), (("stack", ".502", ".498"), length(0.502, 0, -0.004)),
        (".498-.502", length(0.502, 0, -0.004, also=[[0.498, 0.004, 0]])), ("25 H7", length(25, fit="H7")), ("25 g6", length(25, fit="g6")), ("25 H7/g6", length(25, fit="H7/g6")),
        ("1.50 MAX", length(1.5)), (".38 MIN", length(0.38)), (("box", "1.250"), length(1.25, basic=True)), ("(1.500)", length(1.5, reference=True)), ("1.500 REF", length(1.5, reference=True))],
    "counts": [(f"2X {DIA}.250", round_(0.25, count=2)), (f"{DIA}.250 4 PLCS", round_(0.25, count=4)), ("R.12 TYP", size("radius", 0.12)), (f"{DIA}.250 3 HOLES", round_(0.25, count=3)),
               (f"6X {DIA}.250 EQ SP", round_(0.25, count=6)), (f"4X {DIA}.250 THRU", round_(0.25, count=4))],
    "frames": [(("frame", *cells), NO) for cells in (("\u2316", f"{DIA}.010\u24c2", "A", "B", "C"), ("\u23e5", ".002"), ("\u27c2", ".005", "A"), ("\u2225", ".003", "B"), ("\u2197", ".002", "A-B"),
                                                      ("\u25ce", f"{DIA}.004", "A"), ("\u2313", ".010", "A", "B"), ("\u25cb", ".001"), ("\u232d", ".002"), ("\u2220", ".015", "C"), ("A",))],
    "title block": [(w, NO) for w in ("DWG NO D4471", "REV C", "MATERIAL: 6061-T6", "SHEET 1 OF 3", "DATE 2026-03-14", "WEIGHT 1.25 LB", "SCALE 1:1")],
    "general notes": [(w, NO) for w in (
        "NOTES:", "1. BREAK ALL SHARP EDGES .010 MAX.", "2. HEAT TREAT TO 58-62 HRC AT 1550 F FOR 45 MINUTES.", "3. PAINT WITH 2 COATS, 24 HOURS APART.",
        "4. MARK EACH PART WITH D4471-03 IN 1/8 HIGH LETTERS.", "5. PACK 25 PARTS IN A BOX, 4 BOXES ON A PALLET.")],
}
SMALL = 6  # the numbers in circles and the heads, in points: smaller than each text that is read


def chart_name(font, form, high, turn):
    return f"{font}, {form}, {high:g} mm, {turn}".replace(" ", "-").replace(",", "")


class Block:
    """The rows of one kind, one after the other across their direction, so that each stands by itself."""

    def __init__(self, s, name, first, turn):
        self.name, self.first, self.turn, self.rows = name, first, turn, ROWS[name]
        high = s.size
        apart = 1.75 if name == "general notes" else 3.6
        steps = []
        for parts, _ in self.rows:  # what is written in two rows, or has a frame, needs more room
            steps.append((apart + (0 if isinstance(parts, str) else 0.8)) * high)
        a = math.radians(turn)
        self.starts, at = [], 0.0
        for step in steps:
            at += step
            self.starts.append((at / math.sin(a), 0.0) if turn == 90 else (0.0, -at / math.cos(a)))
        self.before = 4.6 * high + 2 * SMALL  # from the number in its circle to the words
        boxes = []
        for (x, y), (parts, _) in zip(self.starts, self.rows):
            long = s.long(parts)
            for u, v in ((-self.before - SMALL, -0.5 * high), (long, -0.5 * high), (-self.before - SMALL, 1.2 * high), (long, 1.2 * high)):
                boxes.append((x + u * math.cos(a) - v * math.sin(a), y + u * math.sin(a) + v * math.cos(a)) * 2)
        self.box = around(*boxes)
        self.wide = max(self.box[2] - self.box[0], s.wide(name.upper(), SMALL)) + 5 * high
        self.high = self.box[3] - self.box[1] + 5.5 * high + 2 * SMALL

    def draw(self, s, x, top):
        """With its upper left corner at (x, top)."""
        s.put(x, top - SMALL, self.name.upper(), SMALL + 1)
        a = math.radians(self.turn)
        dx, dy = x - self.box[0], top - 2 * SMALL - 3.5 * s.size - self.box[3]
        for i, ((u, v), (parts, means)) in enumerate(zip(self.starts, self.rows)):
            u, v = u + dx, v + dy
            box = s.write(u, v, parts, turn=self.turn)
            number = str(self.first + i)
            if self.name != "general notes" or not i:
                mx, my = u - self.before * math.cos(a) - 0.35 * s.size * math.sin(a), v - self.before * math.sin(a) + 0.35 * s.size * math.cos(a)
                s.ring(mx, my, SMALL + 0.5, 0.35)
                s.put(mx - s.wide(number, SMALL) / 2, my - 0.36 * SMALL, number, SMALL)
            s.labels["texts"].append({"number": self.first + i, "family": self.name, "parts": parts, "means": means, "box": s.box_down(box), "turn": self.turn})


def bar(s):
    """One small bar with its length, beside the title block. A page of numbers without one dimension line is no drawing, and a reader is right
    to take no size from it: then the chart would say nothing about its letters."""
    x, y, long = MARGIN + 60, MARGIN + 25, 108
    s.path([(x, y), (x + long, y), (x + long, y + 11), (x, y + 11)], 1.4, close=True)
    low, half = y - 13, s.long("1.50") / 2 + 4
    for u, way in ((x, 180), (x + long, 0)):
        s.line(u, y - 2, u, low - 5, 0.5)
        s.line(u, low, x + long / 2 + (half if way == 0 else -half), low, 0.5)
        s.tip(u, low, way)
    box = s.write(x + long / 2 - half + 4, low - 0.36 * s.size, "1.50")
    s.is_other("a dimension", box, "1.50")


def chart(font, form="text", high=2.5, turn="level"):
    """The sheet with all rows, on the smallest paper that has room."""
    for width, height in PAPERS:
        s = Ink(width, height, font, form, high)
        s.labels["texts"] = []
        blocks, first = [], 1
        for name in ROWS:
            blocks.append(Block(s, name, first, TURNS[turn]))
            first += len(ROWS[name])
        left, low = MARGIN + 14, s.titled("LETTERS AND SIGNS", "A", "INCHES") + 10
        # From the highest block to the lowest, each as far up as there is room below those that are there.
        places = []
        for block in sorted(blocks, key=lambda b: -b.high):
            spots = []
            for x in (left, *(x + b.wide for b, x, _ in places)):
                over = [top - b.high for b, u, top in places if u < x + block.wide - 0.01 and x < u + b.wide - 0.01]
                if x + block.wide <= width - MARGIN - 6:
                    spots.append((-min(over, default=height - MARGIN - 12), x))
            if not spots or -min(spots)[0] - block.high < low:
                break
            places.append((block, min(spots)[1], -min(spots)[0]))
        if len(places) < len(blocks):
            continue
        bar(s)
        for block, x, top in places:
            block.draw(s, x, top)
        s.labels["texts"].sort(key=lambda t: t["number"])
        s.labels = {"format": "pdf2sc chart, 1", "made": {"chart": "text", "font": font, "form": form, "high_mm": high, "turn": turn},
                    "page": {"width": width, "height": height, "unit": "point", "from": "top left"}, "unit": "inch", "scale": "1:1", **s.labels}
        return s
    raise ValueError(f"{font}, {high} mm, {turn}: no paper has room for it")
