"""Parts that are not round, or not there: each number without a sign is a length, though a centre line runs through its middle, a
round stands in line with it, or its neighbour is a diameter. Original code, used by make.py."""

DIA = "\u00d8"


def plate(page):
    """A plate with a hole at its middle and centre lines both ways, and its edge beside it."""
    s = page().view(150, 330)
    s.box(0, 90, 50)
    s.rounds(45, 20)
    s.middle_line(-4, 94)
    s.middle_line(-29, 29, along=45)
    s.dim((0, -25), (90, -25), -36, 90)
    s.dim((0, -25), (0, 25), -36, 50)
    s.leader(45, 0, 10, 60, 24, f"{DIA}20", 20, drop=90)
    s.sizes[-1]["text"] = f"{DIA}20"
    s.box(130, 10, 50)
    s.dim((130, -25), (140, -25), -36, 10)
    return s.end("COVER")


def plate_one_view(page):
    s = page().view(150, 330)
    s.box(0, 90, 50)
    s.middle_line(-4, 94)
    s.middle_line(-29, 29, along=45)
    for x in (12, 78):
        for y in (-15, 15):
            s.hole(x, y, 8)
    s.dim((0, -25), (90, -25), -36, 90)
    s.dim((0, -25), (0, 25), -60, 50)
    s.dim((0, -15), (0, 15), -32, 30)
    s.dim((12, -25), (78, -25), -62, 66)
    s.leader(78, 15, 4, 60, 24, f"4X {DIA}8", 8, count=4, drop=60)
    s.sizes[-1]["text"] = f"4X {DIA}8"
    return s.end("COVER", ("THICKNESS 6",))


def block(page):
    """Two views in line, even about one centre line, and no round at all."""
    s = page().view(150, 330)
    s.box(0, 70, 40)
    s.middle_line(-4, 74)
    s.dim((0, -20), (0, 20), -36, 40)
    s.dim((0, -20), (70, -20), -36, 70)
    s.box(110, 25, 40)
    s.middle_line(106, 139)
    s.dim((110, -20), (135, -20), -36, 25)
    return s.end("BLOCK")


def block_from_above(page):
    """The other view shows the depth: a round part is as wide from all sides."""
    s = page().view(150, 400)
    s.box(0, 70, 40)
    s.middle_line(-4, 74)
    s.dim((0, -20), (0, 20), -36, 40)
    s.dim((0, 20), (70, 20), 36, 70)
    s.shape([(0, -70), (70, -70), (70, -45), (0, -45)])
    s.dim((0, -70), (0, -45), -36, 25)
    return s.end("BLOCK")


def stepped_block(page):
    """Even steps, as of a shaft, but its end is a rectangle."""
    s = page().view(150, 330)
    s.side([(50, 30), (24, 40)])
    s.dim((0, -25), (0, 25), -36, 50)
    s.dim((70, -12), (70, 12), 30, 24)
    s.dim((0, -25), (30, -25), -36, 30)
    s.dim((0, -25), (70, -25), -62, 70)
    s.box(130, 20, 50)
    for v in (-12, 12):
        s.shape([(130, v), (150, v)], close=False)
    return s.end("T BLOCK")


def tongue_plate(page):
    """One view with even steps, and its thickness in words."""
    s = page().view(150, 330)
    s.side([(50, 30), (24, 40)], lines=False)
    s.dim((0, -25), (0, 25), -36, 50)
    s.dim((70, -12), (70, 12), 30, 24)
    s.dim((0, -25), (70, -25), -62, 70)
    return s.end("TONGUE", ("6 THK",))


def round_ends(s, a, b, wide):
    """A slot from a to b between the middles of its ends."""
    r = wide / 2
    for v in (-r, r):
        s.shape([(a, v), (b, v)], close=False)
    s.arc(*s.at(a, 0), r * s.unit, 90, 270)
    s.arc(*s.at(b, 0), r * s.unit, 270, 450)


def slot(page):
    """A slot on the centre line of a plate, and a hole as wide as the slot in line with it."""
    s = page().view(150, 330)
    s.box(0, 110, 60)
    s.middle_line(-4, 114)
    round_ends(s, 25, 60, 20)
    s.hole(90, 0, 20)
    s.leader(90, 0, 10, 60, 24, f"{DIA}20", 20, drop=110)
    s.sizes[-1]["text"] = f"{DIA}20"
    s.dim((0, -30), (0, 30), -36, 60)
    s.dim((0, -30), (110, -30), -36, 110)
    s.dim((42, -10), (42, 10), 4.5, 20)
    s.box(140, 25, 60)
    s.dim((140, -30), (165, -30), -36, 25)
    return s.end("SLIDE")


def notch(page):
    """An open slot: two sides and a floor, even about the centre line."""
    s = page().view(150, 330)
    s.shape([(0, -25), (80, -25), (80, -8), (50, -8), (50, 8), (80, 8), (80, 25), (0, 25)])
    s.middle_line(-4, 84)
    s.dim((0, -25), (0, 25), -36, 50)
    s.dim((80, -8), (80, 8), 34, 16)
    s.dim((0, -25), (80, -25), -36, 80)
    s.box(130, 30, 50)
    for v in (-8, 8):
        s.shape([(130, v), (160, v)], close=False)
    s.dim((130, -25), (160, -25), -36, 30)
    return s.end("FORK")


def hexagon(s, along, wide):
    """A hexagon with two sides level with the axis, `wide` across them."""
    r = wide / 3**0.5
    s.shape([(along - r, 0), (along - r / 2, -wide / 2), (along + r / 2, -wide / 2), (along + r, 0), (along + r / 2, wide / 2), (along - r / 2, wide / 2)])


def bolt(page, ends):
    """The head is as wide as a key; the edge between two of its sides runs along its middle."""
    s = page().view(180, 330)
    s.side([(30, 16), (16, 60)])
    if not ends:
        s.shape([(0, 0), (16, 0)], close=False)
    s.dim((0, -15), (0, 15), -36, 30)
    s.d(76, 16, 32, sign=True)
    s.dim((0, -15), (16, -15), -36, 16)
    s.dim((16, -15), (76, -15), -36, 60)
    if ends:
        hexagon(s, 125, 30)
        s.middle_line(103, 147)
        s.middle_line(-18, 18, along=125)
    return s.end("BOLT")


def bolt_with_end(page):
    return bolt(page, True)


def bolt_one_view(page):
    return bolt(page, False)


def keyway(page):
    """A shaft with a keyway: its width is a length on a part that is round."""
    s = page().view(150, 330)
    s.side([(50, 60), (24, 40)])
    round_ends(s, 18, 42, 20)
    s.d(0, 50, -36, sign=True)
    s.d(100, 24, 32, sign=True)
    s.dim((30, -10), (30, 10), 4.5, 20)
    s.dim((0, -25), (60, -25), -36, 60)
    s.dim((60, -25), (100, -25), -36, 40)
    s.rounds(150, 50, 24)
    return s.end("SHAFT")


def square_end(page):
    """A square at the end of a shaft, with the two thin slanted lines that say that a face is flat."""
    s = page().view(150, 330)
    s.side([(36, 60), (20, 30)])
    for v in (-10, 10):
        s.shape([(60, v), (90, -v)], close=False, width=0.25)
    s.d(0, 36, -36, sign=True)
    s.dim((90, -10), (90, 10), 32, 20)
    s.dim((0, -18), (60, -18), -36, 60)
    s.dim((60, -18), (90, -18), -36, 30)
    return s.end("SPINDLE")


def square_end_seen(page):
    """The same without these lines: the view of the end shows the square."""
    s = page().view(150, 330)
    s.side([(36, 60), (20, 30)])
    s.d(0, 36, -36, sign=True)
    s.dim((90, -10), (90, 10), 32, 20)
    s.dim((0, -18), (60, -18), -36, 60)
    s.rounds(140, 36)
    s.box(130, 20, 20)
    return s.end("SPINDLE")


def bored_block(page):
    """A block with a round bore: the bore is a diameter, the block is not."""
    s = page().view(150, 330)
    s.side([(50, 60)], bore=22)
    s.dim((0, -25), (0, 25), -36, 50)
    s.d(60, 22, 32, sign=True)
    s.dim((0, -25), (60, -25), -36, 60)
    s.box(110, 40, 50)
    s.rounds(130, 22)
    s.dim((110, -25), (150, -25), -36, 40)
    return s.end("BEARING BLOCK")


def boss(page):
    """A square foot under a round boss."""
    s = page().view(150, 330)
    s.side([(56, 16), (30, 30)])
    s.dim((0, -28), (0, 28), -36, 56)
    s.d(46, 30, 32, sign=True)
    s.dim((0, -28), (16, -28), -36, 16)
    s.dim((0, -28), (46, -28), -62, 46)
    s.box(80, 56, 56)
    s.rounds(108, 30)
    return s.end("FOOT")


def flat_bar(page):
    s = page().view(150, 330)
    s.box(0, 110, 30)
    s.middle_line(-4, 114)
    for x in (15, 95):
        s.hole(x, 0, 10)
    s.dim((0, -15), (0, 15), -36, 30)
    s.dim((0, -15), (15, -15), -34, 15)
    s.dim((15, -15), (95, -15), -34, 80)
    s.dim((0, -15), (110, -15), -60, 110)
    return s.end("LINK", more=(("MATERIAL", "FLAT BAR 6 X 30"),))


def one_line_for_both(page):
    """One centre line runs through both views of a block."""
    s = page().view(150, 330)
    s.box(0, 70, 40)
    s.box(110, 25, 40)
    s.middle_line(-4, 139)
    s.hole(35, 0, 14)
    s.leader(35, 0, 7, 60, 24, f"{DIA}14", 14, drop=90)
    s.sizes[-1]["text"] = f"{DIA}14"
    s.dim((0, -20), (0, 20), -36, 40)
    s.dim((0, -20), (70, -20), -36, 70)
    s.dim((110, -20), (135, -20), -36, 25)
    return s.end("BLOCK")


def boss_on_one_line(page):
    """A square flange with a round boss just as wide. One centre line runs through its side and through the view of its end."""
    s = page().view(150, 330)
    s.box(0, 46, 40)
    s.shape([(16, -20), (16, 20)], close=False)
    s.box(80, 40, 40)
    s.arc(*s.at(*s.p(100, 0)), 20 * s.unit)
    s.middle_line(-4, 124)
    s.middle_line(-24, 24, along=100)
    s.dim((0, -20), (0, 20), -36, 40)
    s.dim((0, -20), (16, -20), -36, 16)
    s.dim((0, -20), (46, -20), -62, 46)
    return s.end("FLANGE")


def holes_on_a_circle(page):
    """Two holes on a bolt circle, and how far they are apart: that is as far as the circle is wide, and it is a length all the same."""
    s = page().view(190, 330)
    s.rounds(0, 90)
    s.arc(*s.at(0, 0), 32 * s.unit, dash="10 3 2 3", width=0.25)
    for x in (-32, 32):
        s.hole(x, 0, 9)
    s.dim((-32, 0), (32, 0), -160, 64)
    s.dim((-45, 0), (45, 0), -190, 90, words=f"{DIA}90", kind="diameter")
    return s.end("COVER", ("THICKNESS 6",))


def hidden_slot(page):
    """A slot behind the front: its two sides are hidden lines, as of a bore, and the end view shows that they are flat."""
    s = page().view(150, 330)
    s.box(0, 70, 50)
    for v in (-9, 9):
        s.shape([(0, v), (70, v)], "4 2", False, 0.35)
    s.middle_line(-4, 74)
    s.dim((0, -25), (0, 25), -36, 50)
    s.dim((70, -9), (70, 9), 32, 18)
    s.dim((0, -25), (70, -25), -36, 70)
    s.shape([(110, -25), (140, -25), (140, -9), (128, -9), (128, 9), (140, 9), (140, 25), (110, 25)])
    s.dim((110, -25), (140, -25), -36, 30)
    return s.end("RAIL")


def round_corners(page):
    """A plate with round corners and four holes, and its edge beside it."""
    s = page().view(150, 330)
    s.shape([(8, -25), (72, -25)], close=False)
    s.shape([(8, 25), (72, 25)], close=False)
    s.shape([(0, -17), (0, 17)], close=False)
    s.shape([(80, -17), (80, 17)], close=False)
    for x, y, start in ((72, 17, 0), (8, 17, 90), (8, -17, 180), (72, -17, 270)):
        s.arc(*s.at(x, y), 8 * s.unit, start, start + 90)
        s.hole(x, y, 6)
    s.middle_line(-4, 84)
    s.dim((0, -25), (0, 25), -44, 50)
    s.dim((0, -25), (80, -25), -44, 80)
    s.box(120, 8, 50)
    return s.end("COVER")


def link(page):
    """A flat link as wide as its round ends, with a hole in each: no whole round is that wide."""
    s = page().view(190, 330)
    round_ends(s, 0, 70, 36)
    for x in (0, 70):
        s.hole(x, 0, 14)
    s.middle_line(-22, 92)
    s.dim((35, -18), (35, 18), 4.5, 36)
    s.dim((0, 0), (70, 0), -90, 70)
    s.shape([(-18, -60), (88, -60), (88, -50), (-18, -50)])
    return s.end("LINK")


CASES = [plate, plate_one_view, block, block_from_above, stepped_block, tongue_plate, slot, notch, bolt_with_end, bolt_one_view, keyway,
         square_end, square_end_seen, bored_block, boss, flat_bar, one_line_for_both, boss_on_one_line,
         holes_on_a_circle, hidden_slot, round_corners, link]
