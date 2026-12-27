"""An ordinary shop sheet, whole enough to build its part from it: a base with four ribs, a slot between them, a
counterbored hole and four threads, in three views of which one is a section, with a frame, centering marks and a title
block. All sizes are made up; the part is no real one. Original code. Used by make.py, and the volume by
tools/roundtrip/test_sheet.py.
"""

import math

# Inches: the base; the ribs from the side (foot, inner side, middle and radius of the round) and in the depth.
WIDE, DEEP, HIGH = 5, 3, 0.5
FOOT, INNER, TOP, ROUND = 0.62, 1.5, 1.5, 0.25
RIBS = ((0.75, 1.25), (1.75, 2.25))
BORE, WIDER, DOWN = 0.406, 0.75, 0.25
THREADS = [(x, y) for x in (0.5, 4.5) for y in (0.4, 2.6)]
MAJOR = 0.112  # of #4-40, and the hole as the sheet draws it
DRAWN = 0.089


def slope():
    """Where the sloping side runs into the round, and the angle of that place as seen from the middle of the round."""
    x, y = FOOT - (INNER - ROUND), HIGH - TOP
    away = math.hypot(x, y)
    turn = math.atan2(y, x) - math.acos(ROUND / away)
    return INNER - ROUND + ROUND * math.cos(turn), TOP + ROUND * math.sin(turn), math.degrees(turn) % 360


def volume(drill):
    """Cubic inches of the part, by school arithmetic: the area of a rib from its corners and the piece of its round."""
    x, y, turn = slope()
    corners = [(FOOT, HIGH), (INNER, HIGH), (INNER, TOP), (INNER - ROUND, TOP), (x, y)]
    area = abs(sum(a * d - b * c for (a, b), (c, d) in zip(corners, corners[1:] + corners[:1]))) / 2 + math.radians(turn) / 2 * ROUND**2
    holes = math.pi / 4 * (BORE**2 * HIGH + (WIDER**2 - BORE**2) * DOWN + len(THREADS) * drill**2 * HIGH)
    return WIDE * DEEP * HIGH + 2 * area * sum(b - a for a, b in RIBS) - holes


def hatch(s, boxes, step=8):
    """Lines at 45 degrees over boxes of the part that lie beside each other."""
    boxes = [(*s.at(a, b), *s.at(c, d)) for a, b, c, d in boxes]
    low, high = min(b[1] - b[2] for b in boxes), max(b[3] - b[0] for b in boxes)
    for n in range(math.floor(low / step), math.ceil(high / step) + 1):
        off = n * step + 3.1  # y = x + off
        spans = sorted((max(a, b - off), min(c, d - off)) for a, b, c, d in boxes)
        joined = []
        for a, b in spans:
            if b - a < 0.01:
                continue
            if joined and a <= joined[-1][1] + 0.01:
                joined[-1][1] = max(joined[-1][1], b)
            else:
                joined.append([a, b])
        for a, b in joined:
            s.line(a, a + off, b, b + off, 0.25)


def cutting_line(s, x, letter):
    """Where the section is: a chain line over the view, and thick ends with arrows that point to the left."""
    (u, low), (_, high) = s.at(x, 0), s.at(x, DEEP)
    s.line(u, low - 22, u, high + 22, 0.35, "10 3 2 3")
    for y, way in ((low - 22, -1), (high + 22, 1)):
        s.line(u, y, u, y - 12 * way, 1.0)
        s.line(u, y, u - 16, y, 1.0)
        s.arrow(u - 16, y, 180)
        s.text(u - 34, y - 3.5, letter)


def frame(s, rows):
    """The frame in the width of the outlines, with marks at the middle of each side, and the title block at it."""
    w, h, m = s.width, s.height, 24
    for a in ((m, m, w - m, m), (w - m, m, w - m, h - m), (w - m, h - m, m, h - m), (m, h - m, m, m),
              (w / 2, 10, w / 2, 41), (w / 2, h - 41, w / 2, h - 10), (10, h / 2, 41, h / 2), (w - 41, h / 2, w - 10, h / 2)):
        s.line(*a, 1.0)
    left, step = w - m - 250, 17
    top = m + step * len(rows)
    for x in (left, left + 125):
        s.line(x, m, x, top, 1.0)
    for i, (what, says) in enumerate(rows):
        y = top - i * step
        s.line(left, y, w - m, y, 1.0)
        s.text(left + 4, y - 12, what, 8)
        s.text(left + 129, y - 12, says, 8)


def draw(sheet, title, signs):
    """The whole way: base with four ribs, slot, counterbore, four threads, a section, frame with centering marks."""
    dia, deg, down, cbore = signs
    s = sheet(1224, 792, 72.0, 1).view(190, 150)
    x, y, turn = slope()
    mirror = lambda points: [(WIDE - a, b) for a, b in points]
    # The front view.
    s.edge([(0, 0), (WIDE, 0), (WIDE, HIGH), (0, HIGH)], close=True)
    for side in (lambda p: p, mirror):
        s.edge(side([(FOOT, HIGH), (x, y)]))
        s.edge(side([(INNER, TOP), (INNER, HIGH)]))
    s.arc(*s.at(INNER - ROUND, TOP), ROUND * 72, 0, turn)
    s.arc(*s.at(WIDE - INNER + ROUND, TOP), ROUND * 72, 180 - turn, 180)
    middle = WIDE / 2
    for a, b, half in ((HIGH - DOWN, HIGH, WIDER / 2), (0, HIGH - DOWN, BORE / 2)):
        for u in (middle - half, middle + half):
            s.edge([(u, a), (u, b)], width=0.35, dash="4 2")
    s.edge([(middle - WIDER / 2, HIGH - DOWN), (middle + WIDER / 2, HIGH - DOWN)], width=0.35, dash="4 2")
    for u in (0.5, 4.5):
        for half in (DRAWN / 2, MAJOR / 2):
            for v in (u - half, u + half):
                s.edge([(v, 0), (v, HIGH)], width=0.35, dash="4 2")
    for u in (0.5, middle, 4.5):
        s.edge([(u, -0.07), (u, HIGH + 0.07)], width=0.25, dash="6 2 1 2")
    s.across((0, 0), (FOOT, 0), -28, ".62", 0.62)
    s.across((INNER, 0), (WIDE - INNER, 0), -28, "2.00", 2)
    s.across((WIDE - FOOT, 0), (WIDE, 0), -28, ".62", 0.62)
    s.across((0, 0), (INNER, 0), -50, "1.50", 1.5)
    s.across((0, 0), (middle, 0), -72, "2.50", 2.5)
    s.across((0, 0), (WIDE, 0), -96, "5.000", 5)
    s.across((0, 0), (0, HIGH), 28, ".50", 0.5)
    s.across((0, 0), (0, TOP), 54, "1.50", 1.5)
    s.across((WIDE, TOP + ROUND), (WIDE, 0), 44, "(1.750)", 1.75, reference=True)
    s.corner(FOOT, HIGH, 0, 70, 24, f"(70{deg})", 70, reference=True)
    s.leader(INNER - ROUND, TOP, ROUND, 120, -24, "R.25 TYP", 0.25, kind="radius", drop=34, told="TYP")
    # From above.
    s.view(190, 400)
    s.edge([(0, 0), (WIDE, 0), (WIDE, DEEP), (0, DEEP)], close=True)
    for a, b in RIBS:
        for side in (lambda p: p, mirror):
            s.edge(side([(FOOT, a), (INNER, a), (INNER, b), (FOOT, b)]), close=True)
    s.hole(middle, 1.5, WIDER)
    s.hole(middle, 1.5, BORE, centre=False)
    for u, v in THREADS:
        s.hole(u, v, DRAWN)
        s.arc(*s.at(u, v), MAJOR / 2 * 72, 100, 370, 0.35)
    cutting_line(s, middle, "A")
    s.across((0, DEEP), (0.5, DEEP), 30, ".50", 0.5)
    s.across((0.5, DEEP), (4.5, DEEP), 54, "4.00", 4)
    s.across((0, 0), (0, 0.4), 30, ".40", 0.4)
    s.across((0, 0.4), (0, 2.6), 30, "2.20", 2.2)
    s.across((0, 0), (0, 1.5), 56, "1.50", 1.5)
    s.leader(4.5, 2.6, MAJOR / 2, 40, 24, "4X #4-40 UNC-2B THRU", 0, drop=86)
    s.sizes[-1] = {"kind": "note", "about": "thread", "at": s.sizes[-1]["at"]}
    u, v = s.leader(middle, 1.5, WIDER / 2, 4, 24, f"{dia}{BORE:.3f} THRU".replace("0.", "."), BORE, drop=170, told="THRU")
    cx, cy = s.at(middle, 1.5)
    s.sizes[-1]["circle"][2] = round(BORE / 2 * s.unit * s.printed, 2)
    words = f"{cbore} {dia}.750 {down} .25"
    s.text(u, v - 1.4 * s.size, words)
    s.know("diameter", WIDER, u + s.wide(words) / 2, v - 1.4 * s.size + 3, circle=(cx, cy, WIDER / 2 * s.unit), told="counterbore")
    s.sizes.append({"kind": "note", "about": "depth", "at": s.sizes[-1]["at"]})
    # The section, seen from the right.
    s.view(690, 150)
    s.edge([(0, 0), (DEEP, 0), (DEEP, HIGH), (0, HIGH)], close=True)
    for a, b in RIBS:
        s.edge([(a, HIGH), (a, TOP + ROUND), (b, TOP + ROUND), (b, HIGH)])
    s.edge([(1.5 - WIDER / 2, HIGH - DOWN), (1.5 + WIDER / 2, HIGH - DOWN)])
    for way in (-1, 1):
        s.edge([(1.5 + way * WIDER / 2, HIGH), (1.5 + way * WIDER / 2, HIGH - DOWN)])
        s.edge([(1.5 + way * BORE / 2, HIGH - DOWN), (1.5 + way * BORE / 2, 0)])
    s.edge([(1.5, -0.07), (1.5, HIGH + 0.07)], width=0.25, dash="6 2 1 2")
    hatch(s, [(0, 0, 1.5 - WIDER / 2, HIGH), (1.5 - WIDER / 2, 0, 1.5 - BORE / 2, HIGH - DOWN)])
    hatch(s, [(1.5 + BORE / 2, 0, 1.5 + WIDER / 2, HIGH - DOWN), (1.5 + WIDER / 2, 0, DEEP, HIGH)])
    s.across((0, 0), (0.75, 0), -28, ".75", 0.75)
    for a, b in ((0.75, 1.25), (1.25, 1.75), (1.75, 2.25)):
        s.across((a, 0), (b, 0), -28, ".50", 0.5)
    s.across((0, 0), (DEEP, 0), -54, "3.000", 3)
    s.text(765, 66, "SECTION A-A")
    frame(s, title("RIBBED BASE", "1:1", "INCHES", [("MATERIAL", "6061-T6"), ("PROJECTION", "THIRD ANGLE")]))
    return s
