"""The sheets of levels.py (#362) without any reader: volumes by hand, views as a person would draw them, and pairs of solids that look the same.
python3 tests/sheets/test_levels.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import areas  # noqa: E402
import solid  # noqa: E402
from heights import PARTS, by_luck, either_back, either_pad, either_slant, one_step, pad, rim, three_heights, unseen_floor, unseen_pad  # noqa: E402
from levels import sheet  # noqa: E402
from make import PARTS as OLD  # noqa: E402
from paper import apart  # noqa: E402
from slants import EDGES, VIEWS, by_luck_slanted, one_block  # noqa: E402

ROUND = math.pi / 4
SPARE = 1 - ROUND  # what a round corner takes from its square, for a radius of 1
# (volume, box) in the unit of the part, by hand.
BY_HAND = {
    "one-step": (30 * 50 * 32 + 50 * 50 * 14, (80, 50, 32)),
    "three-view-step": (30 * 50 * 32 + 50 * 50 * 14, (80, 50, 32)),
    "two-steps": (40 * (28 * 36 + 32 * 22 + 36 * 10), (96, 40, 36)),
    "pad": (90 * 60 * 12 + 36 * 26 * 15, (90, 60, 27)),
    "flat-pad": (90 * 60 * 12 + 36 * 26 * 15, (90, 60, 27)),
    "round-pad": (90 * 60 * 12 + (36 * 26 - 4 * SPARE * 8**2) * 15, (90, 60, 27)),
    "rim": (84 * 64 * 20 - 68 * 44 * 14, (84, 64, 20)),
    "round-rim": ((84 * 64 - 4 * SPARE * 14**2) * 20 - (68 * 44 - 4 * SPARE * 9**2) * 14, (84, 64, 20)),
    "pocket-and-step": (62 * 60 * 30 + 38 * 60 * 16 - 34 * 30 * 12, (100, 60, 30)),
    "three-heights": (30 * 60 * 40 + 50 * 25 * 12 + 50 * 35 * 24, (80, 60, 40)),
    "window": (40 * 50 * 28 + 60 * 50 * 12 - (28 * 23 - 4 * SPARE * 5**2) * 12, (100, 50, 28)),
    "corners": ((50 * 34 - 8 * 8 / 2) * 46 + (40 * 46 - 2 * SPARE * 10**2) * 15, (90, 46, 34)),
    "cut-pad": (90 * 60 * 12 + 40 * (30 * 20 - 9 * 9 / 2), (90, 60, 32)),
    "holes": (1.25 * 1.75 * 1.25 + 1.75 * 1.75 * 0.5 - ROUND * (0.406**2 * 0.5 + 0.5**2 * 0.625), (3, 1.75, 1.25)),
    "boss": (24 * 60 * 30 + 72 * 60 * 12 + ROUND * (32**2 * 12 - 14**2 * 24), (96, 60, 30)),
    "side-hole": (34 * 44 * 40 + 46 * 44 * 14 - ROUND * 11**2 * 44, (80, 44, 40)),
    "deep-rim": (100 * 70 * 26 - 82 * 48 * 18 + 28 * 16 * 11, (100, 70, 26)),
    "either-pad": (90 * 60 * 10 + 90 * 12 * 30 + 50 * 14 * (8 + 18), (90, 60, 40)),
    "either-back": (80 * (50 * 30 - 16 * 16), (80, 50, 30)),
    "either-back-holes": (80 * (50 * 30 - 16 * 16) - ROUND * (8**2 * 10 + 10**2 * 50), (80, 50, 30)),
    "slanted-back": (80 * (50 * 30 - 16 * 16 / 2), (80, 50, 30)),
    "slanted-back-holes": (80 * (50 * 30 - 16 * 16 / 2) - ROUND * (8**2 * 10 + 10**2 * 50), (80, 50, 30)),
    "unseen-floor": (80 * 50 * 32 - 50 * 20 * 18 - 15 * 15 * 12, (80, 50, 32)),
    "unseen-pad": (90 * 60 * 10 + 90 * 12 * 30 + 2 * (12 * 34 * 30 + 12 * 14 * 18) + 30 * 16 * 12, (90, 60, 40)),
    "either-slant": (80 * (50 * 30 - 16 * 16), (80, 50, 30)),
}


def looks(part, name):
    lines, rounds = areas.view(part, name)
    return set(lines), set(rounds)


def level(lines, k, seen=None):
    """{where: the pieces there} of the lines along the paper's 1 - k."""
    out = {}
    for a, b, there in lines:
        if a[k] == b[k] and seen in (None, there):
            out.setdefault(a[k], []).append(tuple(sorted((a[1 - k], b[1 - k]))))
    return {at: sorted(some) for at, some in out.items()}


class Levels(unittest.TestCase):
    def test_volumes_by_hand(self):
        self.assertEqual(set(BY_HAND), {n for n, (_, _, comes) in PARTS.items() if comes != "none"})
        for name, (volume, box) in BY_HAND.items():
            part = PARTS[name][1]()
            truth, mm = part.truth(), 25.4 if part.unit == "inch" else 1
            with self.subTest(name):
                self.assertAlmostEqual(truth["volume_mm3"] / (volume * mm**3), 1, 9)
                for a, b in zip(truth["box_mm"], box):
                    self.assertAlmostEqual(a, b * mm, 9)
                about, twice = areas.by_rays(part)
                self.assertAlmostEqual(about / volume, 1, delta=0.03)
                self.assertLess(twice, 1e-6, "two bodies share room, so the volume of the truth is wrong")

    def test_old_parts_look_as_before(self):
        """The two ways to work out a view share only the rays: both have to draw the same."""
        for name in ("block", "bracket", "step", "plate", "cover"):
            for view in ("front", "above", "right"):
                part = OLD[name]()
                bars = tuple(b if isinstance(b, areas.Rod) else None for b in part.adds)
                if None in bars:
                    continue
                self.assertEqual(looks(part, view), tuple(map(set, solid.view(part, view))), (name, view))

    def test_a_step(self):
        lines, _ = areas.view(one_step(), "front")
        self.assertEqual(level(lines, 1), {0: [(0, 80)], 14: [(30, 80)], 32: [(0, 30)]})
        lines, _ = areas.view(one_step(), "above")
        self.assertEqual(level(lines, 0), {0: [(0, 50)], 30: [(0, 50)], 80: [(0, 50)]})
        self.assertTrue(all(there for *_, there in lines))

    def test_a_pad_and_a_rim(self):
        lines, _ = areas.view(pad(), "front")
        self.assertEqual(level(lines, 1, True), {0: [(0, 90)], 12: [(0, 90)], 27: [(25, 61)]})
        self.assertEqual(level(lines, 1, False), {})
        lines, _ = areas.view(rim(), "front")
        self.assertEqual(level(lines, 1, False), {6: [(8, 76)]})
        self.assertEqual(level(lines, 0, False), {8: [(6, 20)], 76: [(6, 20)]})
        lines, _ = areas.view(three_heights(), "right")
        self.assertEqual(level(lines, 1, True), {0: [(0, 60)], 12: [(0, 25)], 24: [(25, 60)], 40: [(0, 60)]})

    def test_a_round_corner_makes_no_line_where_it_begins(self):
        lines, _ = areas.view(PARTS["round-pad"][1](), "front")
        self.assertEqual(set(level(lines, 0)), {0, 25, 61, 90})
        _, rounds = areas.view(PARTS["round-pad"][1](), "above")
        self.assertEqual({(r, seen, b - a) for _, r, seen, a, b in rounds}, {(8, True, 90)})
        self.assertEqual(len(rounds), 4)

    def test_two_solids_with_the_same_views(self):
        for make in (either_pad, either_slant, either_back, lambda other=False: either_back(other, True)):
            one, other = make(), make(True)
            for name in ("front", "above"):
                self.assertEqual(looks(one, name), looks(other, name), (make.__name__, name))
            self.assertNotEqual(looks(one, "right"), looks(other, "right"), make.__name__)

    def test_two_solids_with_the_same_full_lines(self):
        """The sheets without dashed lines: nothing on them tells the two apart."""
        for make in (unseen_floor, unseen_pad):
            for name in ("front", "above", "right", "left"):
                one, other = ({p for p in areas.view(make(n), name)[0] if p[2]} for n in (False, True))
                self.assertEqual(one, other, (make.__name__, name))

    def test_a_block_with_one_slanted_edge(self):
        """Each of the 12 edges: a triangle is gone, and only the view along the edge shows a slanted line."""
        legs, size = (14, 13, 9), (80, 50, 30)
        for way in VIEWS:
            for along, high in EDGES:
                part = one_block((along, high), way, False)
                i, j = areas.others(along)
                self.assertAlmostEqual(part.truth()["volume_mm3"], 80 * 50 * 30 - legs[i] * legs[j] / 2 * size[along], 6)
                self.assertAlmostEqual(areas.by_rays(part, 90)[0] / part.truth()["volume_mm3"], 1, delta=0.03)
                for k, name in enumerate(("right", "front", "above")):
                    lines = areas.view(part, name)[0]
                    slanted = [one for one in lines if one[0][0] != one[1][0] and one[0][1] != one[1][1]]
                    self.assertEqual((len(slanted), len(lines)), (int(k == along), 5), (way, along, high, name))

    def test_parts_by_chance_with_one_slanted_edge(self):
        for seed in range(9):
            part = by_luck_slanted(seed, seed % 2 == 1, list(VIEWS)[seed % 3])
            self.assertAlmostEqual(areas.by_rays(part, 90)[0] / part.truth()["volume_mm3"], 1, delta=0.05)
            sides = [(a, b) for piece in part.adds for a, b in zip(piece.ends, piece.ends[1:] + piece.ends[:1])]
            self.assertTrue(any(a[0] != b[0] and a[1] != b[1] for a, b in sides))

    def test_a_square_pad_can_be_a_wedge(self):
        """Why two views do not say it: a pad that rises from nothing at the front has the same front view and the same view from above."""
        wedge = areas.Part("WEDGE", "mm", "", ("front", "above"), (areas.Block((0, 0, 0), (90, 60, 12)), areas.Block((25, 18, 12), (61, 44, 38), cut=26, along=0, at=((0, 1),))))
        square = areas.Part("PAD", "mm", "", ("front", "above"), (areas.Block((0, 0, 0), (90, 60, 12)), areas.Block((25, 18, 12), (61, 44, 38))))
        for name in ("front", "above"):
            self.assertEqual(looks(wedge, name), looks(square, name), name)

    def test_parts_by_chance(self):
        for voxels in (False, True):
            for seed in range(12):
                part = by_luck(seed, voxels)
                about, twice = areas.by_rays(part, 60)
                self.assertLess(twice, 1e-6)
                self.assertAlmostEqual(about / part.truth()["volume_mm3"], 1, delta=0.05)

    def test_the_sheets(self):
        for name, (_, make, comes) in PARTS.items():
            for seed in range(2):
                s, truth = sheet(name, make(), comes, seed)
                again, _ = sheet(name, make(), comes, seed)
                self.assertEqual(s.pdf(), again.pdf(), name)
                self.assertEqual("must_ask" in truth, comes != "part", name)
                boxes = [v["box"] for v in s.labels["views"]]
                self.assertTrue(all(apart(a, b) for i, a in enumerate(boxes) for b in boxes[i + 1:]), name)
                words = [one["box"] for one in s.labels["sizes"]]
                self.assertTrue(all(apart(a, b) for i, a in enumerate(words) for b in words[i + 1:]), (name, seed, "two sizes lie on each other"))


if __name__ == "__main__":
    unittest.main()
