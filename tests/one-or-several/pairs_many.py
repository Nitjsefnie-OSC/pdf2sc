"""Pairs 12 to 21 of tests/one-or-several (#360): isometric wireframes, alignment traps, three in a row, circles, BOM, ITEM labels, not sure.
Provenance: original code, no external packages; uses helpers.py and tests/drawings/pen.py of this repository.
"""

from helpers import (
    DIA,
    balloon,
    dashed_hole,
    iso_block,
    iso_cylinder,
    label,
    parts_list,
    rect,
    sheet,
    stepped_shaft,
    vdashed_hole,
    vlabel,
)


def _block_iso_or_tab(tab=False):
    s = sheet("STEPPED BLOCK" if not tab else "BLOCK AND TAB")
    s.view(105, 165)
    s.edge([(0, 0), (60, 0), (60, 20), (36, 20), (36, 36), (0, 36)], close=True)
    s.across((0, 0), (60, 0), -26, "60", 60)
    s.across((0, 0), (0, 36), 28, "36", 36)
    s.across((0, 36), (36, 36), 22, "36", 36)
    s.across((60, 0), (60, 20), -26, "20", 20)
    s.view(105, 330)
    rect(s, 60, 18)
    s.edge([(36, 0), (36, 18)])
    s.across((0, 0), (0, 18), 28, "18", 18)
    s.view(340, 165)
    rect(s, 18, 36)
    s.edge([(0, 20), (18, 20)])
    if not tab:
        iso_block(s, 520, 340, scale=1.5)
    else:
        s.view(490, 315)
        rect(s, 34, 22)
        s.hole(17, 11, 8)
        s.across((0, 0), (34, 0), -24, "34", 34)
        s.across((34, 0), (34, 22), -26, "22", 22)
        s.leader(17, 11, 4, 50, 18, f"{DIA}8 THRU", 8, drop=28)
        vlabel(s, 17, -20, "6 THK")
    return s


def _round_iso_or_flange(flange=False):
    s = sheet("STEPPED PIN" if not flange else "PIN AND FLANGE")
    s.view(95, 215)
    # Head Ø32 x 18 on left, shank Ø18 x 34 on right so both circles are visible in third-angle right end view.
    s.edge([(0, -16), (18, -16), (18, -9), (52, -9), (52, 9), (18, 9), (18, 16), (0, 16)], close=True)
    s.edge([(18, -9), (18, 9)])
    s.line(*s.at(-4, 0), *s.at(56, 0), 0.25, "8 2 2 2")
    s.across((0, -16), (18, -16), -26, "18", 18)
    s.across((0, -16), (52, -16), -52, "52", 52)
    s.across((0, -16), (0, 16), 28, f"{DIA}32", 32)
    s.across((52, -9), (52, 9), -28, f"{DIA}18", 18)
    s.view(355, 215)
    s.hole(0, 0, 32, centre=True)
    s.hole(0, 0, 18, centre=False)
    if not flange:
        iso_cylinder(s, 495, 315, scale=1.5)
    else:
        s.view(515, 295)
        rect(s, 30, 30)
        s.hole(15, 15, 10)
        s.across((0, 0), (30, 0), -24, "30", 30)
        s.across((30, 0), (30, 30), -26, "30", 30)
        s.leader(15, 15, 5, 45, 16, f"{DIA}10 THRU", 10, drop=28)
        vlabel(s, 15, -20, "5 THK")
    return s


def _same_width_trap(two_plates=False):
    s = sheet("PLAIN BLOCK" if not two_plates else "TWO PLATES")
    s.view(110, 195)
    rect(s, 60, 40)
    s.across((0, 0), (60, 0), -28, "60", 60)
    s.across((0, 0), (0, 40), 30, "40", 40)
    if two_plates:
        vlabel(s, 30, -24, "6 THK")
    s.view(375, 195)
    rect(s, 24, 40)
    s.across((0, 0), (24, 0), -28, "24", 24)
    if two_plates:
        s.across((24, 0), (24, 40), -30, "40", 40)
        vlabel(s, 12, -24, "10 THK")
    return s


def _same_box_holes(two_plates=False):
    s = sheet("CROSS-DRILLED BLOCK" if not two_plates else "TWO DRILLED PLATES")
    s.view(100, 195)
    rect(s, 54, 40)
    for hx in (15, 39):
        s.hole(hx, 10, 8)
    if not two_plates:
        dashed_hole(s, 0, 54, 28, 16)
    s.across((0, 0), (15, 0), -26, "15", 15)
    s.across((15, 0), (39, 0), -26, "24", 24)
    s.across((0, 0), (54, 0), -52, "54", 54)
    s.across((0, 0), (0, 10), 26, "10", 10)
    s.across((0, 0), (0, 40), 54, "40", 40)
    s.leader(39, 10, 4, 72, 16, f"2X {DIA}8 THRU", 8, count=2, drop=92)
    if two_plates:
        vlabel(s, 27, -30, "8 THK")
    s.view(370, 195)
    rect(s, 54, 40)
    s.hole(27, 28, 16)
    if not two_plates:
        dashed_hole(s, 0, 54, 10, 8)
    s.across((0, 0), (27, 0), -26, "27", 27)
    s.across((0, 0), (54, 0), -52, "54", 54)
    s.leader(27, 28, 8, 70, 18, f"{DIA}16 THRU", 16, drop=42)
    if two_plates:
        s.across((54, 0), (54, 28), -26, "28", 28)
        s.across((54, 0), (54, 40), -54, "40", 40)
        vlabel(s, 27, -30, "8 THK")
    else:
        s.across((54, 0), (54, 28), -26, "28", 28)
    return s


def _three_in_row(three_parts=False):
    s = sheet("STEPPED BLOCK" if not three_parts else "THREE PLATES")
    if not three_parts:
        s.view(85, 195)
        rect(s, 22, 36)
        s.edge([(0, 22), (22, 22)], width=0.35, dash="4 2")
        dashed_hole(s, 0, 22, 18, 8)
        s.across((0, 0), (22, 0), -28, "22", 22)
        s.view(225, 195)
        s.edge([(0, 0), (54, 0), (54, 22), (36, 22), (36, 36), (0, 36)], close=True)
        s.hole(16, 18, 8)
        s.across((0, 0), (16, 0), -26, "16", 16)
        s.across((0, 0), (54, 0), -52, "54", 54)
        s.across((0, 36), (36, 36), 24, "36", 36)
        s.across((0, 0), (0, 18), 26, "18", 18)
        s.across((0, 0), (0, 36), 54, "36", 36)
        s.across((54, 0), (54, 22), -26, "22", 22)
        s.leader(16, 18, 4, 55, 16, f"{DIA}8 THRU", 8, drop=58)
        s.view(470, 195)
        rect(s, 22, 36)
        s.edge([(0, 22), (22, 22)])
        dashed_hole(s, 0, 22, 18, 8)
    else:
        s.view(75, 195)
        rect(s, 40, 36)
        s.hole(20, 18, 10)
        s.across((0, 0), (40, 0), -26, "40", 40)
        s.across((0, 0), (0, 36), 26, "36", 36)
        s.leader(20, 18, 5, 70, 14, f"{DIA}10 THRU", 10, drop=58)
        vlabel(s, 20, -24, "6 THK")
        s.view(270, 195)
        rect(s, 50, 36)
        for hx in (14, 36):
            s.hole(hx, 18, 8)
        s.across((0, 0), (50, 0), -26, "50", 50)
        s.across((0, 0), (0, 36), 26, "36", 36)
        s.leader(36, 18, 4, 70, 14, f"2X {DIA}8 THRU", 8, count=2, drop=58)
        vlabel(s, 25, -24, "10 THK")
        s.view(500, 195)
        rect(s, 26, 36)
        s.hole(13, 18, 12)
        s.across((0, 0), (26, 0), -26, "26", 26)
        s.across((26, 0), (26, 36), -26, "36", 36)
        s.leader(13, 18, 6, 70, 14, f"{DIA}12 THRU", 12, drop=56)
        vlabel(s, 13, -24, "8 THK")
    return s


def _circles(balloons=False):
    s = sheet("SPINDLE", rows=[("MATERIAL", "STEEL")])
    stepped_shaft(s)
    if not balloons:
        for i, one in enumerate(list(s.sizes)[:3], 1):
            x, y = one["at"][0], s.height - one["at"][1]
            balloon(s, x, y - 15, str(i), r=7)
    else:
        for words, px, py in (("1", 51, 3), ("2", 28, 10), ("3", 73, 8)):
            u, v = s.at(px + 6, 0)
            balloon(s, u, v + 82, words, s.at(px, py))
    return s


def _bom(three=False):
    s = sheet("SPINDLE", rows=[("MATERIAL", "STEEL")])
    stepped_shaft(s)
    if not three:
        u, v = s.at(55, 0)
        balloon(s, u, v + 82, "1", s.at(51, 3))
        parts_list(s, (("1", "1", "SPINDLE", "STEEL"),))
    else:
        for words, px, py in (("1", 51, 3), ("2", 28, 10), ("3", 73, 8)):
            u, v = s.at(px + 6, 0)
            balloon(s, u, v + 82, words, s.at(px, py))
        rows = (("1", "1", "SHAFT", "STEEL"), ("2", "1", "COLLAR", "BRONZE"), ("3", "1", "RING", "BRONZE"))
        parts_list(s, rows)
    return s


def _item_labels(two=False):
    s = sheet("MOUNTING BLOCK" if not two else "PLATES")
    s.view(110, 200)
    rect(s, 60, 40)
    s.across((0, 0), (60, 0), -26, "60", 60)
    s.across((0, 0), (0, 40), 28, "40", 40)
    s.view(370, 200)
    rect(s, 20, 40)
    s.across((0, 0), (20, 0), -26, "20", 20)
    if not two:
        label(s, 268, 125, "ITEM 1", 10)
    else:
        label(s, 195, 125, "ITEM 1", 10)
        label(s, 398, 125, "ITEM 2", 10)
    return s


def _aligned_unsettled(with_step=False):
    s = sheet("BLOCK", proj="THIRD ANGLE" if with_step else None)
    s.view(110, 195)
    rect(s, 60, 40)
    s.across((0, 0), (60, 0), -28, "60", 60)
    if with_step:
        s.across((0, 0), (0, 22), 26, "22", 22)
        s.across((0, 0), (0, 40), 54, "40", 40)
        s.edge([(0, 22), (60, 22)])
    else:
        s.across((0, 0), (0, 40), 30, "40", 40)
    s.view(370, 195)
    if with_step:
        s.edge([(0, 0), (26, 0), (26, 40), (12, 40), (12, 22), (0, 22)], close=True)
        s.across((0, 0), (26, 0), -28, "26", 26)
        s.across((12, 40), (26, 40), 24, "14", 14)
    else:
        rect(s, 26, 40)
        s.across((0, 0), (26, 0), -28, "26", 26)
        s.across((26, 0), (26, 40), -30, "40", 40)
    return s


def _unsettled_vs_two_groups(two_groups=False):
    s = sheet("PLATE" if not two_groups else "TWO PARTS", proj="THIRD ANGLE" if two_groups else None)
    s.view(110, 165)
    rect(s, 54, 38)
    s.hole(27, 19, 12)
    s.across((0, 0), (27, 0), -26, "27", 27)
    s.across((0, 0), (54, 0), -52, "54", 54)
    s.across((0, 0), (0, 19), 26, "19", 19)
    s.across((0, 0), (0, 38), 54, "38", 38)
    tag = f"{DIA}12 THRU" if two_groups else f"{DIA}12"
    s.leader(27, 19, 6, 65, 18, tag, 12, drop=52)
    s.view(380, 165)
    rect(s, 38, 38)
    s.across((0, 0), (38, 0), -26, "38", 38)
    if two_groups:
        s.across((38, 0), (38, 38), -28, "38", 38)
        s.view(110, 330)
        rect(s, 54, 8)
        vdashed_hole(s, 0, 8, 27, 12)
        s.across((0, 0), (0, 8), 28, "8", 8, narrow=True)
        s.view(380, 330)
        rect(s, 38, 12)
        s.across((38, 0), (38, 12), -28, "12", 12, narrow=True)
    return s


SHEETS = {
    "12a-block-with-isometric": lambda: _block_iso_or_tab(False),
    "12b-block-and-tab": lambda: _block_iso_or_tab(True),
    "13a-round-with-isometric": lambda: _round_iso_or_flange(False),
    "13b-round-and-flange": lambda: _round_iso_or_flange(True),
    "14a-one-block-aligned": lambda: _same_width_trap(False),
    "14b-two-plates-same-width": lambda: _same_width_trap(True),
    "15a-block-projected-holes": lambda: _same_box_holes(False),
    "15b-two-plates-diff-holes": lambda: _same_box_holes(True),
    "16a-three-views-in-row": lambda: _three_in_row(False),
    "16b-three-parts-in-row": lambda: _three_in_row(True),
    "17a-circles-inspection": lambda: _circles(False),
    "17b-circles-part-balloons": lambda: _circles(True),
    "18a-bom-one-row": lambda: _bom(False),
    "18b-bom-three-rows": lambda: _bom(True),
    "19a-item-one-alone": lambda: _item_labels(False),
    "19b-item-1-and-item-2": lambda: _item_labels(True),
    "20a-aligned-unsettled": lambda: _aligned_unsettled(False),
    "20b-aligned-step-settles": lambda: _aligned_unsettled(True),
    "21a-aligned-no-hidden": lambda: _unsettled_vs_two_groups(False),
    "21b-two-parts-each-two-views": lambda: _unsettled_vs_two_groups(True),
}
