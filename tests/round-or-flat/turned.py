"""Round parts from the side: each size across them is a diameter, with the sign or without it. Original code, used by make.py."""

STEPS = [(25, 30), (40, 45), (18, 35)]


def stepped(page, signs, ends=True, long=True, **own):
    """`signs`: which of the three diameters have their sign. `ends`: is there a view of its end? `long`: its lengths."""
    s = page(**own)
    s.view(260, 150) if s.up else s.view(150, 330)
    s.side(STEPS)
    s.d(0, 25, -32, sign=0 in signs)
    s.on_part(52, 40, sign=1 in signs)
    s.d(110, 18, 32, sign=2 in signs)
    if long:
        for a, b in ((0, 30), (30, 75), (75, 110)):
            s.dim((a, -20), (b, -20), -30, b - a)
        s.dim((0, -20), (110, -20), -58, 110)
    if ends:
        s.rounds(160, 40, 25)
    return s


def one_without(page):
    return stepped(page, (0, 1)).end("STEPPED PIN")


def all_without(page):
    return stepped(page, ()).end("STEPPED PIN")


def one_view_one_without(page):
    return stepped(page, (0, 1), ends=False).end("STEPPED PIN")


def one_view_all_without(page):
    return stepped(page, (), ends=False).end("STEPPED PIN")


def one_view_turned(page):
    return stepped(page, (), ends=False).end("STEPPED PIN", ("TURN ALL OVER",), (("MATERIAL", "ROUND BAR"),))


def no_centre(page):
    return stepped(page, (0, 1), centre=False).end("STEPPED PIN")


def no_centre_all(page):
    return stepped(page, (), centre=False).end("STEPPED PIN")


def no_centre_one_view(page):
    return stepped(page, (), ends=False, centre=False).end("STEPPED PIN")


def upright(page):
    return stepped(page, (0,), long=False, up=True, scale=0.7).end("STEPPED PIN")


def upright_one_view(page):
    return stepped(page, (), ends=False, long=False, up=True).end("STEPPED PIN")


def tube(page, outer=False, ends=True, section=False, **own):
    """`outer`: has the outer diameter its sign? The bore has none."""
    s = page(**own).view(180, 330)
    long = s.side([(44, 60)], bore=24, section=section)
    s.d(0, 44, -58, sign=outer)
    s.d(long, 24, 34)
    s.dim((0, -22), (long, -22), -34, long)
    if ends:
        s.rounds(130, 44, 24)
    return s.end("BUSHING")


def bushing(page):
    return tube(page)


def bushing_bore_without(page):
    return tube(page, outer=True)


def bushing_one_view(page):
    return tube(page, ends=False)


def bushing_no_centre(page):
    return tube(page, centre=False)


def bushing_cut(page):
    return tube(page, section=True)


def pin(page, ends, **own):
    s = page(**own).view(200, 330)
    s.side([(20, 80)], cut=2)
    s.d(0, 20, -34)
    s.dim((0, -10), (80, -10), -36, 80)
    if ends:
        s.rounds(120, 20)
    return s.end("PIN")


def plain_pin(page):
    return pin(page, True)


def plain_pin_one_view(page):
    return pin(page, False)


def plain_pin_no_centre(page):
    return pin(page, True, centre=False)


def narrow(page):
    """A thin part: the arrows come from outside and the number stands beside them."""
    s = page().view(200, 330)
    s.side([(16, 40), (6, 40)])
    s.d(0, 16, -34, sign=True)
    s.d(80, 6, 34, narrow=True)
    s.dim((0, -8), (40, -8), -36, 40)
    s.dim((0, -8), (80, -8), -62, 80)
    return s.end("PIVOT")


def threaded(page):
    """A thread on one end, and the plain diameter beside it."""
    s = page().view(180, 330)
    s.side([(28, 50), (12, 30)])
    for v in (-5, 5):
        s.shape([(50, v), (80, v)], close=False, width=0.35)
    s.d(0, 28, -34)
    s.dim((0, -14), (50, -14), -36, 50)
    s.dim((0, -14), (80, -14), -62, 80)
    x, y = s.at(70, 6)
    s.arrow(x, y, 250)
    s.line(x, y, x + 16, y + 44, 0.25)
    s.line(x + 16, y + 44, x + 30, y + 44, 0.25)
    s.note(x + 33, y + 40.5, "M12", "thread")
    return s.end("STUD")


def end_view_number(page):
    """The number stands beside the round itself, between two extension lines from it."""
    s = page().view(180, 330)
    s.side([(50, 12)])
    s.rounds(80, 50, 20)
    s.dim((80, -25), (80, 25), 100, 50, kind="diameter")
    s.dim((0, -25), (12, -25), -36, 12)
    return s.end("DISC")


def cross_hole(page):
    """A hole through the shaft, on its centre line as a hole of a plate would be."""
    s = page().view(150, 330)
    s.side([(40, 60), (26, 40)])
    s.hole(80, 0, 8, centre=False)
    s.d(0, 40, -36)
    s.d(100, 26, 32)
    s.dim((0, -20), (60, -20), -36, 60)
    s.dim((60, -20), (100, -20), -36, 40)
    return s.end("SHAFT")


def broken(page):
    """A long shaft drawn shorter: two pieces, and one centre line through both."""
    s = page().view(150, 330)
    for a, b, way in ((0, 40, 1), (52, 92, -1)):
        end, cut = (a, b) if way > 0 else (b, a)
        s.shape([(cut, 15), (end, 15), (end, -15), (cut, -15)], close=False)
        s.shape([(cut, 15), (cut + 3, 7), (cut - 3, -7), (cut, -15)], close=False, width=0.35)
    s.middle_line(-4, 96)
    s.d(0, 30, -36)
    return s.end("LONG SHAFT")


def neck(page):
    """A groove, whose diameter stands on the part between its two shoulders."""
    s = page().view(150, 330)
    s.side([(44, 30), (30, 25), (44, 30)])
    s.d(0, 44, -36, sign=True)
    s.on_part(47, 30, sign=False)
    s.dim((0, -22), (30, -22), -36, 30)
    s.dim((0, -22), (85, -22), -62, 85)
    return s.end("ROLLER")


CASES = [one_without, all_without, one_view_one_without, one_view_all_without, one_view_turned, no_centre, no_centre_all,
         no_centre_one_view, upright, upright_one_view, bushing, bushing_bore_without, bushing_one_view, bushing_no_centre, bushing_cut,
         plain_pin, plain_pin_one_view, plain_pin_no_centre, narrow, threaded, end_view_number, cross_hole, broken, neck]
