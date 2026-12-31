"""The sheets of crowded.py (#367) without any reader: the same bytes each time, nothing upon a view, and each crowd is one.
python3 tests/sheets/test_crowded.py. Original code."""

import pathlib
import re
import sys
import unittest
import zlib

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from crowded import CROWDS, HOLES, PARTS, sheet  # noqa: E402
from paper import apart  # noqa: E402

MOST = 1500  # the limit of the builder (plugin/src/build/page.rs)
EACH = [(crowd, part) for crowd in CROWDS for part in PARTS]


def strokes(pdf):
    """How many straight lines and curves the file draws."""
    streams = re.findall(rb"stream\r?\n(.*?)\r?\nendstream", pdf, re.S)
    said = b"\n".join(zlib.decompress(s) if s[:1] == b"x" else s for s in streams)
    return len(re.findall(rb"\b[lc]\b", said))


class Crowded(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for crowd, part in EACH:
            self.assertEqual(sheet(crowd, part, 1)[0].pdf(), sheet(crowd, part, 1)[0].pdf(), (crowd, part))

    def test_nothing_stands_upon_a_view(self):
        for crowd, part in EACH:
            for seed in range(3):
                s = sheet(crowd, part, seed)[0]
                boxes = [v["box"] for v in s.labels["views"]] + [o["box"] for o in s.labels["others"] if o["kind"] in ("table", "logo", "line picture")]
                for i, a in enumerate(boxes):
                    self.assertTrue(min(a) >= 0 and a[2] <= s.width and a[3] <= s.height, (crowd, part, seed))
                    self.assertTrue(all(apart(a, b) for b in boxes[i + 1:]), (crowd, part, seed))

    def test_each_crowd_is_one_and_the_plain_sheet_is_none(self):
        for crowd, part in EACH:
            many = strokes(sheet(crowd, part)[0].pdf())
            if crowd in ("plain", "hatch"):
                self.assertLess(many, 500, (crowd, part))
            else:
                self.assertTrue(MOST < many < 8000, (crowd, part, many))

    def test_the_part_is_the_same_in_each_crowd(self):
        for part in PARTS:
            truth = sheet("plain", part)[1]
            self.assertTrue(all(sheet(crowd, part)[1] == truth for crowd in CROWDS), part)

    def test_the_lost_hole_is_one_round_more_and_has_to_be_asked(self):
        for crowd in ("plain", "frame", "picture"):
            without = strokes(sheet(crowd, "cover")[0].pdf())
            for hole in HOLES:
                s, truth = sheet(crowd, "cover", 0, hole)
                self.assertEqual(strokes(s.pdf()) - without, 4, (crowd, hole))
                self.assertIn("must_ask", truth)


if __name__ == "__main__":
    unittest.main()
