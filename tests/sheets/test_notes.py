"""The sheets of notes.py (#317) without any reader: the same bytes each time, no words upon others, and a truth that is right by hand.
python3 tests/sheets/test_notes.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from make import clear  # noqa: E402
from notes import FORMS, sheet  # noqa: E402

INCH = 25.4**3


class Notes(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for name in FORMS:
            self.assertEqual(sheet(name, 1)[0].pdf(), sheet(name, 1)[0].pdf(), name)

    def test_nothing_stands_upon_another_thing_or_beside_the_paper(self):
        for name in FORMS:
            for seed in range(4):
                s = sheet(name, seed)[0]
                self.assertTrue(clear(s.labels), (name, seed))
                for one in s.labels["sizes"]:
                    left, top, right, bottom = one["box"]
                    self.assertTrue(0 < left and 0 < top and right < s.width and bottom < s.height, (name, seed, one["text"]))

    def test_the_whole_note_is_one_label(self):
        for name, form in FORMS.items():
            texts = [one["text"] for one in sheet(name)[0].labels["sizes"]]
            self.assertTrue(all(words in texts for words, *_ in form.notes), name)

    def test_the_volume_by_hand(self):
        disc = lambda d, high: math.pi / 4 * d * d * high
        want = {"two-mouths": (3 * 2 * 1.25 - disc(0.75, 0.25) - disc(0.5, 0.25) - disc(0.25, 0.75)) * INCH,
                # The cone is .05 deep, from .5 to .6: a third of its height times the three areas of a cone that is cut off.
                "mouth-and-cone": (3 * 2 * 1.25 - math.pi / 3 * 0.05 * (0.09 + 0.075 + 0.0625) - disc(0.5, 0.2) - disc(0.25, 1)) * INCH,
                "dash-deep": (3 * 2 * 2 - disc(0.5, 1.5)) * INCH,
                "fraction-deep": 70 * 45 * 30 - disc(10, 3 / 8 * 25.4),
                "all-but": 70 * 45 * 30 - disc(8, 12) - disc(10, 30)}
        for name, volume in want.items():
            self.assertAlmostEqual(sheet(name)[1]["volume_mm3"], volume, 3, name)

    def test_what_is_not_sure_says_so(self):
        for name, form in FORMS.items():
            self.assertEqual("must_ask" in sheet(name)[1], form.comes == "mark", name)


if __name__ == "__main__":
    unittest.main()
