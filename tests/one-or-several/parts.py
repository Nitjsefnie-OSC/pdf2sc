"""The true part or parts of each sheet of this folder as boxes and rounds, and where its views stand (#360), for check.py.
Written by hand from the sizes on the sheets and truth.json, not taken from the scripts that draw them.
Provenance: original code, no packages. How a part is written stands in project.py; mm, a view's place in points of the page.
"""

from project import MM


def box(x0, y0, z0, x1, y1, z1):
    return "box", (x0, y0, z0), (x1, y1, z1)


def block(wide, high, deep, *cuts):
    return [("+", box(0, 0, 0, wide, high, deep)), *(("-", c) for c in cuts)]


def bore(axis, a, b, wide, low=-1, high=99):
    return "round", axis, (a, b), wide, low, high


def turned(*pieces, hole=None):
    """Round pieces (length, diameter) one behind the other along x; the middle is at y = z = 0."""
    out, x = [], 0
    for long, wide in pieces:
        out.append(("+", ("round", 0, (0, 0), wide, x, x + long)))
        x += long
    return out + ([("-", bore(0, 0, 0, hole, -1, x + 1))] if hole else [])


def view(side, x, y, part=0, **more):
    """`more`: cut (a box that is cut away), window (u0, v0, u1, v1) with scale, gap (from, to, how much of the part is left out)."""
    return {"side": side, "at": (x, y), "part": part, **more}


def step(wide, high, deep, x, y):
    """A block without its corner at the upper right, seen from the front."""
    return block(wide, high, deep, box(x, y, -1, wide + 1, high + 1, deep + 1))


def alone(*places):
    """Parts of which each has the one view from the front."""
    return [view("front", x, y, part=i) for i, (x, y) in enumerate(places)]


NOTCHED = step(60, 36, 18, 36, 20) + [("-", bore(2, 18, 18, 10))]
DRILLED = block(60, 36, 14, bore(2, 30, 18, 12))
YOKE = block(70, 36, 16, box(16, 14, -1, 54, 37, 17))
SLOTTED = block(66, 40, 20, box(20, 26, -1, 46, 41, 21))
BAR = block(76, 30, 18, box(40, 25, -1, 46, 31, 19))
PIN = turned((18, 32), (34, 18))
SPINDLE = turned((20, 14), (16, 28), (30, 14), (14, 24), (18, 14))
# On the assembled sheets: a plain shaft with a collar and a ring on it.
COLLAR = [("+", bore(0, 0, 0, 28, 20, 36)), ("-", bore(0, 0, 0, 14))]
RING = [("+", bore(0, 0, 0, 24, 66, 80)), ("-", bore(0, 0, 0, 14))]
ASSEMBLED = [turned((98, 14)), COLLAR, RING]
SPINDLE_VIEWS = [view("front", 128, 255), view("right", 488, 255)]
TOGETHER = [view("front", 128, 255, part=None), view("right", 488, 255, part=None)]
PLATE_21 = block(54, 38, 8, bore(2, 27, 19, 12))

# name -> (the parts, the views). Where the truth is "not sure": each way to read the sheet -> the same.
SHEETS = {
    "01a-two-views-third": ([step(60, 36, 20, 36, 20)], [view("front", 110, 195), view("right", 345, 195)]),
    "01b-two-views-first": ([step(60, 36, 20, 36, 20)], [view("right", 130, 195), view("front", 265, 195)]),
    "02a-three-views-third": ([NOTCHED], [view("front", 120, 175), view("top", 120, 330), view("right", 355, 175)]),
    "02b-three-views-first": ([NOTCHED], [view("right", 140, 255), view("front", 255, 255), view("top", 255, 150)]),
    "03a-moved-little": ([DRILLED], [view("front", 120, 175), view("right", 380, 175 + 3 * MM)]),
    "03b-moved-far": {
        "one part": ([DRILLED], [view("front", 120, 175), view("right", 380, 175 + 45 * MM)]),
        "two parts": (
            [DRILLED, block(14, 36, 16, bore(0, 18, 8, 12))],
            [view("front", 120, 175), view("front", 380, 175 + 45 * MM, part=1)],
        ),
    },
    "04a-tiny-end-view": ([block(110, 6, 6)], [view("front", 85, 240), view("right", 475, 240)]),
    "04b-mismatched-small-part": ([block(110, 6, 6), block(16, 16, 4)], alone((85, 240), (475, 165))),
    "05a-broken-shaft": (
        [turned((16, 30), (124, 18))],
        [view("front", 95, 245, gap=(52, 58, 44)), view("right", 475, 245)],
    ),
    "05b-two-pins-inline": ([turned((42, 18)), turned((48, 24))], alone((95, 245), (305, 245))),
    "06a-split-section-gap": (
        [YOKE],
        [view("front", 115, 145), view("top", 115, 325, cut=box(-1, 26, -1, 71, 37, 17))],
    ),
    "06b-plate-and-two-pads": (
        [block(70, 36, 10), block(16, 16, 6), block(16, 16, 8)],
        alone((115, 145), (115, 325), (115 + 54 * MM, 325)),
    ),
    "07a-loose-boss-in-view": (
        [[("+", box(0, 0, 10, 70, 46, 22)), ("+", box(25, 34, 0, 45, 44, 10))]],
        [view("front", 110, 175), view("right", 380, 175)],
    ),
    "07b-plate-and-loose-lug": (
        [block(70, 36, 12), block(20, 10, 8)],
        [view("front", 110, 175), view("front", 110 + 25 * MM, 335, part=1), view("right", 380, 175)],
    ),
    "08a-round-with-end": ([turned((20, 32), (40, 18))], [view("front", 110, 245), view("right", 410, 245)]),
    "08b-pin-and-bush": ([turned((50, 18)), turned((28, 32), hole=18)], alone((110, 245), (355, 245))),
    "09a-bushing-end-off-axis": ([turned((34, 32), hole=16)], [view("front", 120, 215), view("right", 435, 320)]),
    "09b-bushing-and-washer": (
        [turned((34, 32), hole=16), turned((4, 42), hole=22)],
        [view("front", 120, 215), view("right", 435, 320, part=1)],
    ),
    "10a-section-beside-view": (
        [SLOTTED],
        [view("front", 110, 195), view("right", 370, 195, cut=box(33, -1, -1, 67, 41, 21))],
    ),
    "10b-block-and-plate-beside": ([SLOTTED, block(20, 40, 8, bore(2, 10, 20, 10))], alone((110, 195), (410, 195))),
    "11a-detail-beside-view": (
        [BAR],
        [view("front", 95, 255), view("right", 370, 255), view("front", 490, 205, window=(35, 25, 51, 31), scale=2)],
    ),
    "11b-bar-and-small-plate": (
        [BAR, block(28, 18, 5, bore(2, 14, 9, 8))],
        [view("front", 95, 255), view("right", 370, 255), view("front", 495, 220, part=1)],
    ),
    "12a-block-with-isometric": (
        [step(60, 36, 18, 36, 20)],
        [view("front", 105, 165), view("top", 105, 330), view("right", 340, 165)],
    ),
    "12b-block-and-tab": (
        [step(60, 36, 18, 36, 20), block(34, 22, 6, bore(2, 17, 11, 8))],
        [view("front", 105, 165), view("top", 105, 330), view("right", 340, 165), view("front", 490, 315, part=1)],
    ),
    "13a-round-with-isometric": ([PIN], [view("front", 95, 215), view("right", 355, 215)]),
    "13b-round-and-flange": (
        [PIN, block(30, 30, 5, bore(2, 15, 15, 10))],
        [view("front", 95, 215), view("right", 355, 215), view("front", 515, 295, part=1)],
    ),
    "14a-one-block-aligned": ([block(60, 40, 24)], [view("front", 110, 195), view("right", 375, 195)]),
    "14b-two-plates-same-width": ([block(60, 40, 6), block(24, 40, 10)], alone((110, 195), (375, 195))),
    "15a-block-projected-holes": (
        [block(54, 40, 54, bore(2, 15, 10, 8), bore(2, 39, 10, 8), bore(0, 28, 27, 16))],
        [view("front", 100, 195), view("right", 370, 195)],
    ),
    "15b-two-plates-diff-holes": (
        [block(54, 40, 8, bore(2, 15, 10, 8), bore(2, 39, 10, 8)), block(54, 40, 8, bore(2, 27, 28, 16))],
        alone((100, 195), (370, 195)),
    ),
    "16a-three-views-in-row": (
        [step(54, 36, 22, 36, 22) + [("-", bore(2, 16, 18, 8))]],
        [view("left", 85 + 22 * MM, 195), view("front", 225, 195), view("right", 470, 195)],
    ),
    "16b-three-parts-in-row": (
        [
            block(40, 36, 6, bore(2, 20, 18, 10)),
            block(50, 36, 10, bore(2, 14, 18, 8), bore(2, 36, 18, 8)),
            block(26, 36, 8, bore(2, 13, 18, 12)),
        ],
        alone((75, 195), (270, 195), (500, 195)),
    ),
    "17a-circles-inspection": ([SPINDLE], SPINDLE_VIEWS),
    "17b-circles-part-balloons": (ASSEMBLED, TOGETHER),
    "18a-bom-one-row": ([SPINDLE], SPINDLE_VIEWS),
    "18b-bom-three-rows": (ASSEMBLED, TOGETHER),
    "19a-item-one-alone": ([block(60, 40, 20)], [view("front", 110, 200), view("right", 370, 200)]),
    "19b-item-1-and-item-2": ([block(60, 40, 10), block(20, 40, 10)], alone((110, 200), (370, 200))),
    "20a-aligned-unsettled": {
        "one part": ([block(60, 40, 26)], [view("front", 110, 195), view("right", 370, 195)]),
        "two parts": ([block(60, 40, 10), block(26, 40, 10)], alone((110, 195), (370, 195))),
    },
    "20b-aligned-step-settles": (
        [block(60, 40, 26, box(-1, 22, -1, 61, 41, 12))],
        [view("front", 110, 195), view("right", 370, 195)],
    ),
    "21a-aligned-no-hidden": {
        "one part": ([block(54, 38, 38, bore(2, 27, 19, 12))], [view("front", 110, 165), view("right", 380, 165)]),
        "two parts": ([PLATE_21, block(38, 38, 10)], alone((110, 165), (380, 165))),
    },
    "21b-two-parts-each-two-views": (
        [PLATE_21, block(38, 38, 12)],
        [view("front", 110, 165), view("top", 110, 330), view("front", 380, 165, part=1), view("top", 380, 330, part=1)],
    ),
}
# A slanted picture is no view: the lines right of and above this place belong to it.
PICTURES = {"12a-block-with-isometric": (430, 270), "13a-round-with-isometric": (450, 270)}
