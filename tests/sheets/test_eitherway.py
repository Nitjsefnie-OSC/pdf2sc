"""The sheets of eitherway.py (#375) without any reader: volumes by hand, and no sheet names its projection.
python3 tests/sheets/test_eitherway.py. Original code."""

import math
import pathlib
import sys
import unittest
from unittest import mock

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import eitherway  # noqa: E402
from eitherway import SHAPES, SHEETS, comes, sheet  # noqa: E402
from paper import apart  # noqa: E402

ROD = math.pi / 4
# By hand, from the sizes on the sheets.
VOLUMES = {
    ("groove", "mm"): 60 * 40 * 36 - 8 * 11 * 40 - ROD * 10**2 * 15,
    ("groove", "inch"): 2.5 * 1.5 * 1.375 - 0.375 * 0.375 * 1.5 - ROD * 0.375**2 * 0.625,
    ("slanted", "mm"): 64 * 42 * 30 - 18 * 18 / 2 * 42 - ROD * 9**2 * 13,
    ("slanted", "inch"): 2.75 * 1.75 * 1.25 - 0.75 * 0.75 / 2 * 1.75 - ROD * 0.375**2 * 0.5,
    ("even", "mm"): 56 * 38 * 24 - ROD * 12**2 * 24,
    ("even", "inch"): 2.25 * 1.5 * 1 - ROD * 0.5**2,
    ("mirrored", "mm"): 56 * 38 * 24 - ROD * 10**2 * 24,
    ("mirrored", "inch"): 2.25 * 1.5 * 1 - ROD * 0.375**2,
}


def looks_of(name, seed):
    """{view: (its level edges from side to side that are seen, those that are hidden)}, as the sheet has them."""
    views, draw = {}, eitherway.Spoiled.draw

    def kept(view):
        wide = view.size[0]
        whole = [one for one in view.lines if abs(one[0][1] - one[1][1]) < 1e-6 and abs(one[0][0] - one[1][0]) > 0.99 * wide]
        views[view.name] = sum(one[2] for one in whole) - 2, sum(not one[2] for one in whole)  # without its two sides
        draw(view)

    with mock.patch.object(eitherway.Spoiled, "draw", kept):
        sheet(name, seed)
    return views


class Eitherway(unittest.TestCase):
    def test_the_volume_is_the_one_by_hand(self):
        for (shape, unit), volume in VOLUMES.items():
            mm = 25.4**3 if unit == "inch" else 1
            self.assertAlmostEqual(SHAPES[shape](unit).truth()["volume_mm3"] / (volume * mm), 1, 9, (shape, unit))

    def test_no_sheet_names_its_projection(self):
        for name in SHEETS:
            for seed in (0, 1):
                s, truth = sheet(name, seed)
                boxes = [v["box"] for v in s.labels["views"]]
                self.assertTrue(all(apart(a, b) for i, a in enumerate(boxes) for b in boxes[i + 1:]), name)
                self.assertNotIn("ANGLE", str(s.labels).upper(), name)
                self.assertNotIn("projection symbol", str(s.labels), name)
                self.assertEqual("must_ask" in truth, comes(name) == "question", name)

    def test_an_edge_is_seen_from_the_one_side_and_hidden_from_the_other(self):
        for shape, edges in (("groove", 2), ("slanted", 1)):
            self.assertEqual(looks_of(f"{shape}-mm-fits", 0)["right"], (edges, 0))
            self.assertEqual(looks_of(f"{shape}-mm-fits", 1)["left"], (0, edges))
        self.assertEqual(looks_of("groove-mm-neither", 0)["right"], (1, 1))
        self.assertEqual(looks_of("slanted-mm-neither", 1)["left"], (0, 0))


if __name__ == "__main__":
    unittest.main()
