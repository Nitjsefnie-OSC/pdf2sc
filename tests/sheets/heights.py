"""Made-up parts with places of different height (#362), as data: steps, pads, rims, pockets, and those that two solids or no feature of the
builder can be. All of them are our own shapes and sizes. Original code, no packages.
"""

from areas import Block
from parts import Part, Rod
from styles import Luck

TWO, THREE = ("front", "above"), ("front", "above", "side")


def part(title, views, adds, cuts=(), unit="mm"):
    return Part(title, unit, "STEEL" if unit == "mm" else "ALUMINUM", views, tuple(adds), tuple(cuts))


def one_step(views=TWO):
    return part("STEP", views, [Block((0, 0, 0), (80, 50, 32))], [Block((30, 0, 14), (80, 50, 32))])


def two_steps(views=TWO):
    return part("STAIR", views, [Block((0, 0, 0), (28, 40, 36)), Block((28, 0, 0), (60, 40, 22)), Block((60, 0, 0), (96, 40, 10))])


def pad(views=THREE):
    return part("PAD", views, [Block((0, 0, 0), (90, 60, 12)), Block((25, 18, 12), (61, 44, 27))])


def round_pad(views=TWO):
    """No slanted side can hide here: it would cut the round corners, and the front view would show that."""
    return part("ROUND PAD", views, [Block((0, 0, 0), (90, 60, 12)), Block((25, 18, 12), (61, 44, 27), r=8)])


def rim(views=THREE):
    return part("TRAY", views, [Block((0, 0, 0), (84, 64, 20))], [Block((8, 10, 6), (76, 54, 20))])


def round_rim(views=TWO):
    return part("ROUND TRAY", views, [Block((0, 0, 0), (84, 64, 20), r=14)], [Block((8, 10, 6), (76, 54, 20), r=9)])


def pocket_and_step(views=THREE):
    return part("POCKET AND STEP", views, [Block((0, 0, 0), (100, 60, 30))],
                [Block((62, 0, 16), (100, 60, 30)), Block((12, 14, 18), (46, 44, 30))])


def three_heights(views=THREE):
    return part("THREE HEIGHTS", views, [Block((0, 0, 0), (30, 60, 40)), Block((30, 0, 0), (80, 25, 12)), Block((30, 25, 0), (80, 60, 24))])


def window(views=THREE):
    return part("WINDOW", views, [Block((0, 0, 0), (100, 50, 28))], [Block((40, 0, 12), (100, 50, 28)), Block((56, 13, 0), (84, 36, 12), r=5)])


def corners(views=THREE):
    """The corner at the left is cut in the front view only, those at the right are round in the view from above only."""
    return part("CORNERS", views, [Block((0, 0, 0), (50, 46, 34), cut=8, along=1, at=((0, 1),)), Block((50, 0, 0), (90, 46, 15), r=10, at=((1, 0), (1, 1)))])


def cut_pad(views=THREE):
    """The pad has one long corner cut, and only the view from the side shows it slanted."""
    return part("CUT PAD", views, [Block((0, 0, 0), (90, 60, 12)), Block((25, 15, 12), (65, 45, 32), cut=9, along=0, at=((0, 1),))])


def holes(views=THREE):
    return part("STEP WITH HOLES", views, [Block((0, 0, 0), (3, 1.75, 1.25))],
                [Block((1.25, 0, 0.5), (3, 1.75, 1.25)), Rod(2, (2.25, 0.75), 0.406, 0, 0.5), Rod(2, (0.625, 1), 0.5, 0.625, 1.25)], "inch")


def boss(views=TWO):
    return part("STEP AND BOSS", views, [Block((0, 0, 0), (24, 60, 30)), Block((24, 0, 0), (96, 60, 12)), Rod(2, (60, 28), 32, 12, 24)], [Rod(2, (60, 28), 14, 0, 24)])


def side_hole(views=THREE):
    return part("HOLE FROM THE FRONT", views, [Block((0, 0, 0), (80, 44, 40))], [Block((34, 0, 14), (80, 44, 40)), Rod(1, (16, 26), 11, 0, 44)])


def deep_rim(views=THREE):
    """A rim with a pad in its pocket: one place in another in a third."""
    return part("PAD IN A TRAY", views, [Block((0, 0, 0), (100, 70, 26))],
                [Block((9, 11, 8), (91, 28, 26)), Block((9, 44, 8), (91, 59, 26)), Block((9, 28, 8), (38, 44, 26)), Block((66, 28, 8), (91, 44, 26)),
                 Block((38, 28, 19), (66, 44, 26))])


def either_pad(other=False):
    """Two low walls behind a high one: both are hidden from the front, so which of them is the higher one nobody can say."""
    a, b = (28, 18) if other else (18, 28)
    return part("WALLS", TWO, [Block((0, 0, 0), (90, 60, 10)), Block((0, 0, 10), (90, 12, 40)), Block((20, 20, 10), (70, 34, a)), Block((20, 42, 10), (70, 56, b))])


def either_slant(other=False):
    """A step that runs along the front view, or the same corner cut slanted: only a view from the side could tell."""
    if other:
        return part("LOW FRONT", TWO, [Block((0, 0, 0), (80, 50, 30), cut=16, along=0, at=((0, 1),))])
    return part("LOW FRONT", TWO, [Block((0, 0, 0), (80, 50, 30))], [Block((0, 0, 14), (80, 16, 30))])


def either_back(other=False, holes=False):
    """The same at the upper back edge: from the front its line is dashed. A step, or a slanted corner. `holes`: one that ends inside, from above,
    and one through it from the front, so that it can be no plate."""
    rods = (Rod(2, (20, 15), 8, 20, 30), Rod(1, (60, 7), 10, 0, 50)) if holes else ()
    if other:
        return part("LOW BACK", TWO, [Block((0, 0, 0), (80, 50, 30), cut=16, along=0, at=((1, 1),))], rods)
    return part("LOW BACK", TWO, [Block((0, 0, 0), (80, 50, 30))], [Block((0, 34, 14), (80, 50, 30)), *rods])


def unseen_floor(other=False):
    """Without dashed lines nothing shows how low the notch at the back goes: only the low corner at the front has a height between."""
    return part("NOTCH AT THE BACK", THREE, [Block((0, 0, 0), (80, 50, 32))], [Block((30, 0, 14), (80, 20, 32)), Block((5, 35, 14 if other else 20), (20, 50, 32))])


def unseen_pad(other=False):
    """High walls hide a pad from the front and from both sides, and no dashed line shows how high it is. The low ends of two walls have a height between."""
    return part("PAD BEHIND WALLS", THREE, [Block((0, 0, 0), (90, 60, 10)), Block((0, 0, 10), (90, 12, 40)),
                                           *(Block((x, y, 10), (x + 12, to, high)) for x in (0, 78) for y, to, high in ((12, 46, 40), (46, 60, 28))), Block((20, 24, 10), (50, 40, 28 if other else 22))])


def slanted():
    return part("SLANTED FLOOR", THREE, [Block((0, 0, 0), (90, 60, 30))], [Block((20, 15, 10), (70, 45, 30), cut=12, along=0, at=((0, 0),))])


def undercut():
    return part("UNDERCUT", THREE, [Block((0, 0, 0), (90, 60, 34))], [Block((24, 20, 16), (64, 42, 34)), Block((14, 10, 6), (74, 50, 16))])


def blind_side():
    return part("BLIND HOLE AT THE SIDE", THREE, [Block((0, 0, 0), (80, 44, 40))], [Block((50, 0, 14), (80, 44, 40)), Rod(0, (20, 28), 10, 0, 22)])


def round_root():
    """A rib whose foot runs into the base in two rounds. It does not go from edge to edge."""
    feet = [Block((n, 14, 12), (n + 6, 46, 18)) for n in (34, 50)]
    return part("ROUND ROOTS", THREE, [Block((0, 0, 0), (90, 60, 12)), Block((40, 14, 12), (50, 46, 40)), *feet], [Rod(1, (n, 18), 12, 14, 46) for n in (34, 56)])


# What has to come out. "part": the part, and when a size or a word is missing it may ask. "two": nobody can know it, so a part has a mark.
# "none": this shape is left out, so there is a question.
PARTS = {
    "one-step": ("a block with one step", one_step, "part"),
    "two-steps": ("a stair of three heights", two_steps, "part"),
    "pad": ("a raised pad in the middle", pad, "part"),
    "round-pad": ("a raised pad with round corners, in two views", round_pad, "part"),
    "rim": ("a raised rim around a flat floor", rim, "part"),
    "round-rim": ("a rim with round corners, in two views", round_rim, "part"),
    "pocket-and-step": ("a pocket beside a step", pocket_and_step, "part"),
    "three-heights": ("three places of three heights that meet in one corner", three_heights, "part"),
    "window": ("a step with a window through it", window, "part"),
    "corners": ("corners that are cut or round in one view only", corners, "part"),
    "cut-pad": ("a pad with a corner that is cut in the side view only", cut_pad, "part"),
    "holes": ("a step with a hole through it and one that ends", holes, "part"),
    "boss": ("a step and a round boss with a hole", boss, "part"),
    "side-hole": ("a step with a hole through it from the front", side_hole, "part"),
    "deep-rim": ("a pad in the pocket of a tray", deep_rim, "part"),
    "three-view-step": ("the block with one step in three views", lambda: one_step(THREE), "part"),
    "either-pad": ("two hidden walls: which of them is the higher one?", either_pad, "two"),
    "either-slant": ("a step along the front view, or a slanted corner?", either_slant, "two"),
    "flat-pad": ("a square pad in two views: its sides could be slanted", lambda: pad(TWO), "two"),
    "either-back": ("a step along the upper back edge, or a slanted corner?", either_back, "two"),
    "either-back-holes": ("the same with two holes, so that it can be no plate", lambda: either_back(holes=True), "two"),
    "slanted-back": ("a slanted corner along the upper back edge, or a step?", lambda: either_back(True), "two"),
    "slanted-back-holes": ("the same with two holes", lambda: either_back(True, True), "two"),
    "unseen-floor": ("a notch whose floor no line shows", unseen_floor, "two"),
    "unseen-pad": ("a pad whose height no line shows", unseen_pad, "two"),
    "slanted": ("a pocket with a slanted corner at its floor", slanted, "none"),
    "undercut": ("a pocket that is wider below", undercut, "none"),
    "blind-side": ("a hole from the side that ends inside", blind_side, "none"),
    "round-root": ("a rib with round roots", round_root, "none"),
}


# Sheets without any dashed line, as many are.
BARE = {"unseen-floor", "unseen-pad"}


def by_luck(seed, voxels=False):
    """A part by chance: up to three by three places, each with one of up to three heights. `voxels`: the places may be hollow below."""
    luck = Luck(f"heights/{seed}/{voxels}")
    while True:
        xs, ys = ([0, *sorted({6 * int(luck.between(1, most)) for _ in range(int(luck.between(1, 2.99)))}), 6 * int(luck.between(most + 1, most + 5))] for most in (12, 8))
        zs = [0, *sorted({4 * int(luck.between(1, 7.99)) + 1 for _ in range(int(luck.between(1, 3.4)))})]
        cells = [(i, j) for i in range(len(xs) - 1) for j in range(len(ys) - 1)]
        if voxels:
            full = {(i, j, k) for i, j in cells for k in range(len(zs) - 1) if luck.between(0, 1) < 0.7}
        else:
            high = {c: int(luck.between(0.6, len(zs) - 0.01)) for c in cells}
            full = {(*c, k) for c in cells for k in range(high[c])}
        made = part("BY LUCK", THREE, [Block((xs[i], ys[j], zs[k]), (xs[i + 1], ys[j + 1], zs[k + 1])) for i, j, k in sorted(full)])
        if len(full) > 1 and hangs_together(full) and made.box() == ([0, 0, 0], [xs[-1], ys[-1], zs[-1]]):
            return made


def hangs_together(full):
    """Is it one body, whose pieces share more than an edge or a corner everywhere?"""
    near = lambda c: {(c[0] + a, c[1] + b, c[2] + d) for a, b, d in ((1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1))}
    seen, now = set(), [min(full)]
    while now:
        c = now.pop()
        if c not in seen:
            seen.add(c)
            now += near(c) & full
    if seen != full:
        return False
    for c in full:  # two that share only an edge need a third beside both
        for d in full:
            off = [abs(a - b) for a, b in zip(c, d)]
            if max(off) == 1 and sum(off) == 2 and not near(c) & near(d) & full:
                return False
            if off == [1, 1, 1] and not any(near(c) & near(e) for e in near(d) & full if e in full and near(c) & near(e) & full):
                return False
    return True

