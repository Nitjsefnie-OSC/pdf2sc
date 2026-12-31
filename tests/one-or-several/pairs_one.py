"""Pairs 01 to 11 of tests/one-or-several (#360): projection angles, alignment slip, view sizes, gaps, loose bosses, round parts, sections, details.
Provenance: original code, no external packages; uses helpers.py and tests/drawings/pen.py of this repository.
"""

from helpers import DIA, dashed_hole, hatch, rect, sheet, vdashed_hole, vlabel


def _stepped_two(first=False):
    s = sheet("STEPPED BLOCK", proj="FIRST ANGLE" if first else "THIRD ANGLE")
    fx, sx = (265, 130) if first else (110, 345)
    s.view(fx, 195)
    s.edge([(0, 0), (60, 0), (60, 20), (36, 20), (36, 36), (0, 36)], close=True)
    s.across((0, 0), (60, 0), -28, "60", 60)
    s.across((0, 0), (0, 36), 30, "36", 36)
    s.across((0, 36), (36, 36), 24, "36", 36)
    s.across((60, 0), (60, 20), -26, "20", 20)
    s.view(sx, 195)
    rect(s, 20, 36)
    s.edge([(0, 20), (20, 20)])
    s.across((0, 0), (20, 0), -28, "20", 20)
    return s


def _three_views(first=False):
    s = sheet("NOTCHED PLATE", proj="FIRST ANGLE" if first else "THIRD ANGLE")
    if first:
        fx, fy, tx, ty, sx, sy = 255, 255, 255, 150, 140, 255
    else:
        fx, fy, tx, ty, sx, sy = 120, 175, 120, 330, 355, 175
    s.view(fx, fy)
    s.edge([(0, 0), (60, 0), (60, 20), (36, 20), (36, 36), (0, 36)], close=True)
    s.hole(18, 18, 10)
    if not first:
        s.across((0, 0), (18, 0), -26, "18", 18)
        s.across((0, 0), (60, 0), -52, "60", 60)
        s.across((0, 36), (36, 36), 24, "36", 36)
        s.across((0, 0), (0, 18), 26, "18", 18)
        s.across((0, 0), (0, 36), 54, "36", 36)
        s.across((60, 0), (60, 20), -26, "20", 20)
    else:
        s.across((0, 36), (18, 36), 24, "18", 18)
        s.across((0, 36), (36, 36), 48, "36", 36)
        s.across((60, 0), (60, 20), -26, "20", 20)
        s.across((60, 0), (60, 36), -54, "36", 36)
        s.across((0, 0), (0, 18), 26, "18", 18)
    s.leader(18, 18, 5, 45, 18, f"{DIA}10 THRU", 10, drop=28)
    s.view(tx, ty)
    rect(s, 60, 18)
    s.edge([(36, 0), (36, 18)])
    vdashed_hole(s, 0, 18, 18, 10)
    if first:
        s.across((0, 0), (60, 0), -26, "60", 60)
    s.across((0, 0), (0, 18), 28, "18", 18)
    s.view(sx, sy)
    rect(s, 18, 36)
    s.edge([(0, 20), (18, 20)])
    dashed_hole(s, 0, 18, 18, 10)
    return s


def _moved(dy_mm):
    s = sheet("DRILLED PLATE")
    s.view(120, 175)
    rect(s, 60, 36)
    s.hole(30, 18, 12)
    s.across((0, 0), (30, 0), -26, "30", 30)
    s.across((0, 0), (60, 0), -52, "60", 60)
    s.across((0, 0), (0, 18), 26, "18", 18)
    s.across((0, 0), (0, 36), 54, "36", 36)
    s.leader(30, 18, 6, 65, 20, f"{DIA}12 THRU", 12, drop=52)
    s.view(380, 175 + dy_mm * s.unit)
    rect(s, 14, 36)
    dashed_hole(s, 0, 14, 18, 12)
    s.across((0, 36), (14, 36), 24, "14", 14)
    return s


def _tiny_bar(mismatch=False):
    s = sheet("LONG BAR" if not mismatch else "BAR AND SHIM")
    s.view(85, 240)
    rect(s, 110, 6)
    s.across((0, 0), (110, 0), -28, "110", 110)
    s.across((0, 0), (0, 6), 28, "6", 6, narrow=True)
    if not mismatch:
        s.view(475, 240)
        rect(s, 6, 6)
        s.across((0, 6), (6, 6), 26, "6", 6, narrow=True)
    else:
        vlabel(s, 55, -24, "6 THK")
        s.view(475, 165)
        rect(s, 16, 16)
        s.across((0, 0), (16, 0), -26, "16", 16)
        s.across((0, 0), (0, 16), 28, "16", 16)
        vlabel(s, 8, -22, "4 THK")
    return s


def _broken_or_pins(two_pins=False):
    s = sheet("LONG SHAFT" if not two_pins else "TWO PINS")
    if not two_pins:
        s.view(95, 245)
        # Head Ø30 x 16, shank Ø18 drawn broken across a 10 pt gap, total length 140 mm.
        s.edge([(0, -15), (16, -15), (16, 15), (0, 15)], close=True)
        for x0, x1, close_r in ((16, 52, False), (58, 96, True)):
            s.edge([(x0, -9), (x1, -9)])
            s.edge([(x0, 9), (x1, 9)])
            if close_r:
                s.edge([(x1, -9), (x1, 9)])
        for bx in (52, 58):
            s.edge([(bx, -12), (bx, -3), (bx - 2.2, -1), (bx + 2.2, 1), (bx, 3), (bx, 12)], width=1.0)
        s.line(*s.at(-4, 0), *s.at(100, 0), 0.25, "8 2 2 2")
        s.across((0, -15), (16, -15), -26, "16", 16)
        s.across((0, -15), (96, -15), -52, "140", 140)
        s.across((0, -15), (0, 15), 28, f"{DIA}30", 30)
        s.across((96, -9), (96, 9), -30, f"{DIA}18", 18)
        s.view(475, 245)
        s.hole(0, 0, 30, centre=True)
        s.hole(0, 0, 18, centre=False)
    else:
        s.view(95, 245)
        s.edge([(0, -9), (42, -9), (42, 9), (0, 9)], close=True)
        s.line(*s.at(-4, 0), *s.at(46, 0), 0.25, "8 2 2 2")
        s.across((0, -9), (42, -9), -28, "42", 42)
        s.across((0, -9), (0, 9), 28, f"{DIA}18", 18)
        s.view(305, 245)
        s.edge([(0, -12), (48, -12), (48, 12), (0, 12)], close=True)
        s.line(*s.at(-4, 0), *s.at(52, 0), 0.25, "8 2 2 2")
        s.across((0, -12), (48, -12), -28, "48", 48)
        s.across((48, -12), (48, 12), -30, f"{DIA}24", 24)
    return s


def _split_or_pads(pads=False):
    s = sheet("FORK YOKE" if not pads else "PLATE AND PADS")
    s.view(115, 145)
    if not pads:
        s.edge([(0, 0), (70, 0), (70, 36), (54, 36), (54, 14), (16, 14), (16, 36), (0, 36)], close=True)
        s.across((0, 0), (70, 0), -28, "70", 70)
        s.across((0, 0), (0, 14), 26, "14", 14)
        s.across((0, 0), (0, 36), 54, "36", 36)
        s.across((0, 36), (16, 36), 22, "16", 16)
        s.across((54, 36), (70, 36), 22, "16", 16)
        # Cutting plane A-A across the two prongs
        s.line(*s.at(-5, 26), *s.at(75, 26), 0.5, "10 3 2 3")
        vlabel(s, -5, 29, "A", 9)
        vlabel(s, 75, 29, "A", 9)
        s.view(115, 325)
        for ox in (0, 54):
            s.edge([(ox, 0), (ox + 16, 0), (ox + 16, 16), (ox, 16)], close=True)
            hatch(s, ox, 0, ox + 16, 16)
        s.across((0, 0), (0, 16), 30, "16", 16)
        vlabel(s, 35, 22, "SECTION A-A", 9)
    else:
        rect(s, 70, 36)
        s.across((0, 0), (70, 0), -28, "70", 70)
        s.across((0, 0), (0, 36), 30, "36", 36)
        vlabel(s, 35, -24, "10 THK")
        s.view(115, 325)
        rect(s, 16, 16)
        s.across((0, 16), (16, 16), 22, "16", 16)
        s.across((0, 0), (0, 16), 28, "16", 16)
        vlabel(s, 8, -14, "6 THK")
        s.view(115 + 54 * s.unit, 325)
        rect(s, 16, 16)
        s.across((0, 16), (16, 16), 22, "16", 16)
        s.across((16, 0), (16, 16), -28, "16", 16)
        vlabel(s, 8, -14, "8 THK")
    return s


def _boss_or_lug(separate=False):
    s = sheet("BOSSED PLATE" if not separate else "PLATE AND LUG")
    s.view(110, 175)
    if not separate:
        # A boss on the face of the plate: in the front view its outline touches no other line.
        rect(s, 70, 46)
        s.edge([(25, 34), (45, 34), (45, 44), (25, 44)], close=True)
        s.across((0, 0), (25, 0), -26, "25", 25)
        s.across((0, 0), (70, 0), -52, "70", 70)
        s.across((0, 0), (0, 34), 28, "34", 34)
        s.across((0, 0), (0, 46), 56, "46", 46)
        s.across((25, 44), (45, 44), 28, "20", 20)
        s.across((45, 34), (45, 44), -97, "10", 10)
        # From the right: the boss stands 10 mm out of the front of the 12 mm plate.
        s.view(380, 175)
        s.edge([(10, 0), (22, 0), (22, 46), (10, 46)], close=True)
        s.edge([(10, 34), (0, 34), (0, 44), (10, 44)])
        s.across((10, 0), (22, 0), -28, "12", 12)
        s.across((0, 44), (10, 44), 28, "10", 10, narrow=True)
    else:
        rect(s, 70, 36)
        s.across((0, 0), (70, 0), -28, "70", 70)
        s.across((0, 0), (0, 36), 30, "36", 36)
        s.view(110 + 25 * s.unit, 335)
        rect(s, 20, 10)
        s.across((0, 10), (20, 10), 22, "20", 20)
        s.across((0, 0), (0, 10), 28, "10", 10)
        vlabel(s, 10, -14, "8 THK")
        s.view(380, 175)
        rect(s, 12, 36)
        s.across((0, 0), (12, 0), -28, "12", 12)
    return s


def _round_or_pin_bush(pin_bush=False):
    s = sheet("STEPPED SHAFT" if not pin_bush else "PIN AND BUSH")
    if not pin_bush:
        s.view(110, 245)
        s.edge([(0, -16), (20, -16), (20, -9), (60, -9), (60, 9), (20, 9), (20, 16), (0, 16)], close=True)
        s.edge([(20, -9), (20, 9)])
        s.line(*s.at(-4, 0), *s.at(64, 0), 0.25, "8 2 2 2")
        s.across((0, -16), (20, -16), -26, "20", 20)
        s.across((0, -16), (60, -16), -52, "60", 60)
        s.across((0, -16), (0, 16), 28, f"{DIA}32", 32)
        s.across((60, -9), (60, 9), -30, f"{DIA}18", 18)
        s.view(410, 245)
        s.hole(0, 0, 32, centre=True)
        s.hole(0, 0, 18, centre=False)
    else:
        s.view(110, 245)
        s.edge([(0, -9), (50, -9), (50, 9), (0, 9)], close=True)
        s.line(*s.at(-4, 0), *s.at(54, 0), 0.25, "8 2 2 2")
        s.across((0, -9), (50, -9), -28, "50", 50)
        s.across((0, -9), (0, 9), 28, f"{DIA}18", 18)
        s.view(355, 245)
        s.edge([(0, -16), (28, -16), (28, 16), (0, 16)], close=True)
        dashed_hole(s, 0, 28, 0, 18)
        s.line(*s.at(-4, 0), *s.at(32, 0), 0.25, "8 2 2 2")
        s.across((0, -16), (28, -16), -28, "28", 28)
        s.across((28, -16), (28, 16), -30, f"{DIA}32", 32)
        s.across((0, -9), (0, 9), 28, f"{DIA}18", 18)
    return s


def _bushing_off_axis(washer=False):
    s = sheet("BUSHING" if not washer else "BUSHING AND WASHER")
    s.view(120, 215)
    s.edge([(0, -16), (34, -16), (34, 16), (0, 16)], close=True)
    dashed_hole(s, 0, 34, 0, 16)
    s.line(*s.at(-4, 0), *s.at(38, 0), 0.25, "8 2 2 2")
    s.across((0, -16), (34, -16), -28, "34", 34)
    s.across((0, -16), (0, 16), 30, f"{DIA}32", 32)
    s.across((34, -8), (34, 8), -28, f"{DIA}16", 16)
    s.view(435, 320)
    if not washer:
        s.hole(0, 0, 32, centre=True)
        s.hole(0, 0, 16, centre=False)
    else:
        s.hole(0, 0, 42, centre=True)
        s.hole(0, 0, 22, centre=False)
        s.leader(0, 0, 21, 35, 22, f"{DIA}42", 42, drop=20)
        s.leader(0, 0, 11, -35, 22, f"{DIA}22 THRU", 22, drop=36)
        vlabel(s, 0, -29, "4 THK")
    return s


def _section_or_plate(separate=False):
    s = sheet("SLOTTED BLOCK" if not separate else "BLOCK AND PLATE")
    s.view(110, 195)
    s.edge([(0, 0), (66, 0), (66, 40), (46, 40), (46, 26), (20, 26), (20, 40), (0, 40)], close=True)
    s.across((0, 0), (66, 0), -36, "66", 66)
    s.across((0, 0), (0, 40), 30, "40", 40)
    s.across((0, 40), (20, 40), 32, "20", 20)
    s.across((20, 40), (46, 40), 32, "26", 26)
    if not separate:
        s.line(*s.at(33, -4), *s.at(33, 44), 0.5, "10 3 2 3")
        vlabel(s, 36, 45, "A", 9)
        vlabel(s, 36, -7, "A", 9)
        s.view(370, 195)
        rect(s, 20, 40)
        s.edge([(0, 26), (20, 26)])
        hatch(s, 0, 0, 20, 26)
        s.across((0, 0), (20, 0), -28, "20", 20)
        s.across((20, 26), (20, 40), -28, "14", 14)
        vlabel(s, 10, 46, "SECTION A-A", 9)
    else:
        s.across((66, 26), (66, 40), -28, "14", 14)
        vlabel(s, 33, -24, "20 THK")
        s.view(410, 195)
        rect(s, 20, 40)
        s.hole(10, 20, 10)
        s.across((0, 0), (10, 0), -24, "10", 10)
        s.across((0, 0), (20, 0), -48, "20", 20)
        s.across((20, 0), (20, 20), -26, "20", 20)
        s.across((20, 0), (20, 40), -52, "40", 40)
        s.leader(10, 20, 5, 70, 18, f"{DIA}10 THRU", 10, drop=58)
        vlabel(s, 10, -30, "8 THK")
    return s


def _detail_or_plate(separate=False):
    s = sheet("SLOTTED BAR" if not separate else "BAR AND SMALL PLATE")
    s.view(95, 255)
    s.edge([(0, 0), (76, 0), (76, 30), (46, 30), (46, 25), (40, 25), (40, 30), (0, 30)], close=True)
    s.across((0, 0), (76, 0), -28, "76", 76)
    s.across((0, 0), (0, 30), 28, "30", 30)
    s.across((0, 30), (40, 30), 24, "40", 40)
    if separate:
        s.across((40, 30), (46, 30), 48, "6", 6, narrow=True)
        s.across((76, 25), (76, 30), -28, "5", 5, narrow=True)
    else:
        cx, cy = s.at(43, 27.5)
        s.arc(cx, cy, 20, width=0.35, dash="6 2")
        s.text(cx + 16, cy + 16, "A", 9)
    s.view(370, 255)
    rect(s, 18, 30)
    s.edge([(0, 25), (18, 25)], width=0.35, dash="4 2")
    s.across((0, 0), (18, 0), -28, "18", 18)
    if not separate:
        # Enlarged DETAIL A at 2:1 showing the 6x5 slot
        s.view(490, 205, scale=2.0 * s.unit)
        s.edge([(0, 5), (5, 5), (5, 0), (11, 0), (11, 5), (16, 5)])
        s.across((5, 5), (11, 5), 22, "6", 6)
        s.across((11, 0), (11, 5), -46, "5", 5)
        vlabel(s, 8, -10, "DETAIL A (2:1)", 9)
    else:
        s.view(495, 220)
        rect(s, 28, 18)
        s.hole(14, 9, 8)
        s.across((0, 0), (28, 0), -26, "28", 28)
        s.across((28, 0), (28, 18), -28, "18", 18)
        s.leader(14, 9, 4, 50, 18, f"{DIA}8 THRU", 8, drop=28)
        vlabel(s, 14, -22, "5 THK")
    return s


SHEETS = {
    "01a-two-views-third": lambda: _stepped_two(False),
    "01b-two-views-first": lambda: _stepped_two(True),
    "02a-three-views-third": lambda: _three_views(False),
    "02b-three-views-first": lambda: _three_views(True),
    "03a-moved-little": lambda: _moved(3.0),
    "03b-moved-far": lambda: _moved(45.0),
    "04a-tiny-end-view": lambda: _tiny_bar(False),
    "04b-mismatched-small-part": lambda: _tiny_bar(True),
    "05a-broken-shaft": lambda: _broken_or_pins(False),
    "05b-two-pins-inline": lambda: _broken_or_pins(True),
    "06a-split-section-gap": lambda: _split_or_pads(False),
    "06b-plate-and-two-pads": lambda: _split_or_pads(True),
    "07a-loose-boss-in-view": lambda: _boss_or_lug(False),
    "07b-plate-and-loose-lug": lambda: _boss_or_lug(True),
    "08a-round-with-end": lambda: _round_or_pin_bush(False),
    "08b-pin-and-bush": lambda: _round_or_pin_bush(True),
    "09a-bushing-end-off-axis": lambda: _bushing_off_axis(False),
    "09b-bushing-and-washer": lambda: _bushing_off_axis(True),
    "10a-section-beside-view": lambda: _section_or_plate(False),
    "10b-block-and-plate-beside": lambda: _section_or_plate(True),
    "11a-detail-beside-view": lambda: _detail_or_plate(False),
    "11b-bar-and-small-plate": lambda: _detail_or_plate(True),
}
