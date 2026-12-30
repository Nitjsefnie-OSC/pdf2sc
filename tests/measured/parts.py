"""The made-up parts of the trial "sizes from the lines" (#143): turned parts, plates and brackets, in mm, in decimal inches
and in fractions, and those that make it hard: sizes that are not round, sizes converted from the other unit, two or three
lengths only.
Provenance: original; every part and size is made up here, none is taken from a drawing. Do not make real parts from them."""
import random
from fractions import Fraction

INCH = 25.4


def turned(steps, bore=None, end=False):
    """steps: (length, diameter) from left to right. The side view has the places of the shoulders across and each
    diameter as a length of its own that runs up; the view of the end has the circles."""
    xs, at = [0], 0
    for long, _ in steps:
        at += long
        xs.append(at)
    wide = sorted({d for _, d in steps}, reverse=True) + ([bore] if bore else [])
    views = [dict(name="side", xs=xs, ys=[], circles=[], lone=wide, steps=steps, bore=bore)]
    if end:
        views.append(dict(name="end", xs=[], ys=[], circles=[(0, 0, d) for d in wide], lone=[]))
    return views


def plate(wide, high, thick, holes=(), side=True):
    """holes: (x, y, diameter) from the lower left corner."""
    xs = [0, wide] + sorted({x for x, _, _ in holes})
    ys = [0, high] + sorted({y for _, y, _ in holes})
    views = [dict(name="front", xs=xs, ys=ys, circles=list(holes), lone=[], box=(wide, high))]
    if side:
        views.append(dict(name="side", xs=[0, thick], ys=[], circles=[], lone=[], box=(thick, high)))
    return views


def bracket(wide, high, thick, deep, holes=()):
    """An angle: the front view is an L, the view from above has the holes of the foot."""
    front = dict(name="front", xs=[0, thick, wide], ys=[0, thick, high], circles=[], lone=[], angle=(wide, high, thick))
    xs = [0, wide] + sorted({x for x, _, _ in holes})
    ys = [0, deep] + sorted({y for _, y, _ in holes})
    return [front, dict(name="top", xs=xs, ys=ys, circles=list(holes), lone=[], box=(wide, deep))]


F = Fraction


def _parts():
    """name, kind, unit, how its numbers are written, what is hard about it, views."""
    mm, dec, frac = ("mm", "mm"), ("inch", "decimal"), ("inch", "fraction")
    yield "pin-a", "turned", mm, None, turned([(30, 20), (50, 32), (20, 16)])
    yield "pin-b", "turned", mm, None, turned([(12, 10), (45, 25), (8, 18), (35, 12)], end=True)
    yield "shaft-a", "turned", mm, None, turned([(25, 15), (110, 22), (40, 17), (18, 12)])
    yield "bush-a", "turned", mm, None, turned([(6, 40), (34, 28)], bore=20, end=True)
    yield "roller-a", "turned", mm, None, turned([(7.5, 12), (60, 35), (7.5, 12)])
    yield "spacer-a", "turned", mm, None, turned([(14, 24), (3, 30), (14, 24)], bore=12.5)
    yield "plate-a", "plate", mm, None, plate(80, 50, 8, [(10, 10, 6), (70, 10, 6), (10, 40, 6), (70, 40, 6)])
    yield "plate-b", "plate", mm, None, plate(120, 60, 10, [(15, 30, 9), (60, 30, 22), (105, 30, 9)])
    yield "plate-c", "plate", mm, None, plate(65, 45, 6, [(12.5, 12.5, 5.5), (52.5, 32.5, 5.5)])
    yield "plate-d", "plate", mm, None, plate(150, 100, 12, [(20, 20, 11), (130, 20, 11), (75, 50, 40), (20, 80, 11), (130, 80, 11)])
    yield "plate-e", "plate", mm, None, plate(44, 28, 4, [(7, 14, 4.5), (37, 14, 4.5)])
    yield "plate-f", "plate", mm, None, plate(96, 72, 15, [(16, 16, 8), (48, 36, 30), (80, 56, 8)])
    yield "angle-a", "bracket", mm, None, bracket(60, 40, 5, 30, [(20, 15, 7), (45, 15, 7)])
    yield "angle-b", "bracket", mm, None, bracket(100, 75, 8, 50, [(30, 25, 9), (80, 25, 9)])
    yield "angle-c", "bracket", mm, None, bracket(45, 45, 4, 25, [(27, 12.5, 5.5)])
    yield "angle-d", "bracket", mm, None, bracket(130, 60, 10, 70, [(35, 20, 13), (35, 50, 13), (105, 20, 13), (105, 50, 13)])
    yield "angle-e", "bracket", mm, None, bracket(72, 36, 6, 40, [(24, 20, 6.5), (54, 20, 6.5)])

    yield "pin-in-a", "turned", dec, None, turned([(1.25, 0.75), (2.0, 1.25), (0.75, 0.5)])
    yield "pin-in-b", "turned", dec, None, turned([(0.4, 0.3), (1.6, 0.9), (0.35, 0.6)], end=True)
    yield "shaft-in-a", "turned", dec, None, turned([(1.1, 0.62), (4.5, 0.87), (1.3, 0.62)])
    yield "bush-in-a", "turned", dec, None, turned([(0.25, 1.5), (1.25, 1.12)], bore=0.75, end=True)
    yield "plate-in-a", "plate", dec, None, plate(3.5, 2.0, 0.25, [(0.4, 0.4, 0.26), (3.1, 0.4, 0.26), (0.4, 1.6, 0.26), (3.1, 1.6, 0.26)])
    yield "plate-in-b", "plate", dec, None, plate(4.75, 2.5, 0.38, [(0.6, 1.25, 0.34), (2.4, 1.25, 1.0), (4.15, 1.25, 0.34)])
    yield "plate-in-c", "plate", dec, None, plate(2.2, 1.4, 0.19, [(0.35, 0.7, 0.2), (1.85, 0.7, 0.2)])
    yield "plate-in-d", "plate", dec, None, plate(6.0, 4.0, 0.5, [(0.75, 0.75, 0.41), (5.25, 0.75, 0.41), (3.0, 2.0, 1.5), (0.75, 3.25, 0.41), (5.25, 3.25, 0.41)])
    yield "angle-in-a", "bracket", dec, None, bracket(2.5, 1.5, 0.19, 1.25, [(0.8, 0.6, 0.28), (1.9, 0.6, 0.28)])
    yield "angle-in-b", "bracket", dec, None, bracket(4.0, 3.0, 0.25, 2.0, [(1.2, 1.0, 0.34), (3.2, 1.0, 0.34)])
    yield "angle-in-c", "bracket", dec, None, bracket(1.8, 1.8, 0.12, 1.0, [(1.1, 0.5, 0.2)])

    yield "pin-fr-a", "turned", frac, None, turned([(F(1, 2), F(3, 8)), (F(7, 4), F(3, 4)), (F(5, 8), F(1, 2))])
    yield "pin-fr-b", "turned", frac, None, turned([(F(3, 4), F(5, 8)), (F(5, 2), F(9, 8)), (F(3, 8), F(7, 8)), (1, F(5, 8))], end=True)
    yield "bush-fr-a", "turned", frac, None, turned([(F(3, 16), F(7, 4)), (F(11, 8), F(5, 4))], bore=F(7, 8))
    yield "plate-fr-a", "plate", frac, None, plate(3, F(7, 4), F(1, 4), [(F(3, 8), F(3, 8), F(9, 32)), (F(21, 8), F(3, 8), F(9, 32)), (F(3, 8), F(11, 8), F(9, 32)), (F(21, 8), F(11, 8), F(9, 32))])
    yield "plate-fr-b", "plate", frac, None, plate(F(9, 2), F(5, 2), F(3, 8), [(F(5, 8), F(5, 4), F(13, 32)), (F(9, 4), F(5, 4), F(9, 8)), (F(31, 8), F(5, 4), F(13, 32))])
    yield "plate-fr-c", "plate", frac, None, plate(F(17, 8), F(11, 8), F(3, 16), [(F(5, 16), F(11, 16), F(7, 32)), (F(29, 16), F(11, 16), F(7, 32))])
    yield "angle-fr-a", "bracket", frac, None, bracket(F(5, 2), F(3, 2), F(3, 16), F(5, 4), [(F(3, 4), F(5, 8), F(9, 32)), (F(15, 8), F(5, 8), F(9, 32))])
    yield "angle-fr-b", "bracket", frac, None, bracket(4, 3, F(1, 4), 2, [(F(5, 4), 1, F(11, 32)), (F(13, 4), 1, F(11, 32))])
    yield "angle-fr-c", "bracket", frac, None, bracket(F(7, 4), F(7, 4), F(1, 8), 1, [(F(9, 8), F(1, 2), F(7, 32))])

    # Not round: as from a part that was fitted to another one, or drawn by eye. Made by a generator of its own.
    r = random.Random(143)
    u = lambda low, high: round(r.uniform(low, high), 2)  # noqa: E731
    yield "odd-pin", "turned", mm, "not round", turned([(u(10, 40), u(8, 20)), (u(30, 70), u(22, 40)), (u(10, 30), u(8, 20))])
    yield "odd-plate", "plate", mm, "not round", plate(u(60, 120), u(30, 60), u(4, 12), [(u(8, 20), u(8, 20), u(4, 9)), (u(40, 55), u(20, 28), u(4, 9))])
    yield "odd-angle", "bracket", mm, "not round", bracket(u(50, 100), u(30, 60), u(3, 9), u(25, 45), [(u(15, 40), u(8, 20), u(5, 9))])
    v = lambda low, high: round(r.uniform(low, high), 3)  # noqa: E731
    yield "odd-plate-in", "plate", dec, "not round", plate(v(2, 5), v(1, 2.5), v(0.1, 0.5), [(v(0.3, 0.8), v(0.3, 0.8), v(0.15, 0.4)), (v(1.2, 1.9), v(0.5, 0.9), v(0.15, 0.4))])

    # Converted: made in one unit and given in the other, so each number is round only in the unit that the sheet does not name.
    to_mm = lambda *inches: [round(float(i) * INCH, 2) for i in inches]  # noqa: E731
    a, b, c, d, e, f = to_mm(3, 1.75, 0.25, 0.375, 2.625, 0.281)
    yield "conv-plate", "plate", mm, "converted", plate(a, b, c, [(d, d, f), (e, d, f)])
    a, b, c, d, e, f = to_mm(1.25, 0.75, 2.0, 1.25, 0.75, 0.5)
    yield "conv-pin", "turned", mm, "converted", turned([(a, b), (c, d), (e, f)])
    to_in = lambda *mms: [round(m / INCH, 3) for m in mms]  # noqa: E731
    a, b, c, d, e, f, g = to_in(80, 50, 8, 10, 70, 40, 6)
    yield "conv-plate-in", "plate", dec, "converted", plate(a, b, c, [(d, d, g), (e, f, g)])
    a, b, c, d, e, f, g = to_in(60, 40, 5, 30, 20, 15, 7)
    yield "conv-angle-in", "bracket", dec, "converted", bracket(a, b, c, d, [(e, f, g)])

    # Few: two or three lengths are all that the sheet shows.
    yield "few-pin", "turned", mm, "few", turned([(60, 12)])
    yield "few-plate", "plate", mm, "few", plate(90, 35, 5, side=False)
    yield "few-pin-in", "turned", dec, "few", turned([(2.5, 0.5)])
    yield "few-block", "plate", mm, "few", plate(75, 40, 20)
    yield "few-block-fr", "plate", frac, "few", plate(F(13, 4), F(3, 2), F(5, 8))


def parts():
    all_parts = []
    for name, kind, (unit, written), hard, views in _parts():
        all_parts.append(dict(name=name, kind=kind, unit=unit, written=written, hard=hard, views=views))
    return all_parts


def lengths(part):
    """How many things of the part a designer gives a size: each edge after the first of its row, each round, each lone one."""
    count = 0
    for view in part["views"]:
        count += max(len(view["xs"]) - 1, 0) + max(len(view["ys"]) - 1, 0) + len(view["circles"]) + len(view["lone"])
    return count


def words(value, written, sign=""):
    """A size as its sheet writes it."""
    if written == "fraction":
        value = Fraction(value)
        whole, rest = divmod(value, 1)
        text = f"{whole} {rest}" if whole and rest else str(rest if rest else whole)
    elif written == "decimal":
        text = f"{float(value):.3f}".rstrip("0").rstrip(".")
        text = text[1:] if text.startswith("0.") else text
    else:
        text = f"{float(value):.2f}".rstrip("0").rstrip(".")
    return sign + text
