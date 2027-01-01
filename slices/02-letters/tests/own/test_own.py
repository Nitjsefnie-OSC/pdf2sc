"""Checks the tests of our own values without a reader (#529): the judge with answers that are put in by hand, the table of patterns, and the ink.
`python3 -I slices/02-letters/tests/own/test_own.py`. Needs the fonts: `python3 tests/signs/fonts.py --fetch`. Original code, no packages.
"""

import pathlib
import random
import re
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import run  # noqa: E402  first: draw.py opens tests/signs, which has a run.py too
import draw  # noqa: E402
import judge  # noqa: E402
import patterns  # noqa: E402

SIZE, UPPER, LOWER = (0, 0, 2, 1), (2.3, 0.6, 4, 1.2), (2.3, -0.3, 2.8, 0.3)


def said(parts, *texts, asks=False, floor=-9):
    """texts: (letters, is it sure, its middle)"""
    return judge.judged(parts, asks, floor, texts)[0]


class Judge(unittest.TestCase):
    def test_one_text(self):
        for letters, sure, verdict in (("12.5", True, judge.RIGHT), ("12.5", False, judge.MARKED), ("125", True, judge.WRONG), ("125", False, judge.WRONG_MARKED)):
            self.assertEqual(said([("12.5", SIZE)], (letters, sure, (1, 0.5))), verdict, (letters, sure))
        self.assertEqual(said([("12.5", SIZE)]), judge.NOTHING)
        self.assertEqual(said([("4 x ⌀5", SIZE)], ("4X Ø5", True, (1, 0.5))), judge.RIGHT, "a blank and a large X are no fault")

    def test_a_lower_limit_of_0(self):
        four = [("4", SIZE), ("0", LOWER)]
        self.assertEqual(said(four, ("4", True, (1, 0.5)), ("0", True, (2.5, 0))), judge.RIGHT)
        self.assertEqual(said(four, ("40", True, (1.4, 0.4))), judge.WRONG, "a 4 is never a 40")
        self.assertEqual(said(four, ("4", True, (1, 0.5))), judge.WRONG, "a limit that is lost is a fault")
        self.assertEqual(said(four, ("0", True, (1, 0.5)), ("4", True, (2.5, 0))), judge.WRONG, "each at its own place")

    def test_limits(self):
        value = [("20", SIZE), ("+0.1", UPPER), ("-0.2", LOWER)]
        right = [("20", True, (1, 0.5)), ("+0.1", True, (3, 0.9)), ("-0.2", True, (2.5, 0))]
        self.assertEqual(said(value, *right), judge.RIGHT)
        self.assertEqual(said(value, *right[:2], ("-0.2", False, (2.5, 0))), judge.MARKED)
        self.assertEqual(said(value, right[0], ("+0.1", True, (2.5, 0)), ("-0.2", True, (3, 0.9))), judge.WRONG, "the limits are not changed over")

    def test_pieces(self):
        self.assertEqual(said([("6 - M5", SIZE)], ("6", True, (0.2, 0.5)), ("- M5", True, (1.2, 0.5))), judge.PIECES)
        self.assertEqual(said([("94.8", SIZE)], ("94.", True, (0.5, 0.5)), ("8", True, (1.7, 0.5))), judge.WRONG, "a number is never cut")
        self.assertEqual(said([("94.8", SIZE)], ("94.", True, (0.5, 0.5)), ("8", False, (1.7, 0.5))), judge.WRONG_MARKED)

    def test_what_is_not_there(self):
        right = ("12", True, (1, 0.5))
        self.assertEqual(said([("12", SIZE)], right, ("7", True, (9, 0.5))), judge.WRONG, "a sure number where nothing is written")
        self.assertEqual(said([("12", SIZE)], right, ("7", False, (9, 0.5))), judge.RIGHT, "a doubt there is no fault of the value")
        self.assertEqual(said([("12", SIZE)], right, ("SECTION", True, (1, -3)), floor=-1), judge.RIGHT, "the other text is not judged")

    def test_two_numbers_over_each_other(self):
        both = [("12", SIZE)]
        self.assertEqual(said(both, ("12", True, (1, 0.5)), asks=True), judge.WRONG, "nobody can know it")
        self.assertEqual(said(both, ("12", False, (1, 0.5)), asks=True), judge.MARKED)
        self.assertEqual(said(both, asks=True), judge.NOTHING)


class Patterns(unittest.TestCase):
    def test_the_table_holds_patterns_only(self):
        rows = [line.split("\t") for line in patterns.TABLE.read_text(encoding="utf-8").splitlines()[1:]]
        self.assertGreater(len(rows), 300)
        self.assertEqual(len({r[0] for r in rows}), len(rows))
        for pattern, places, sheets in rows:
            self.assertTrue(patterns.usable(pattern), pattern)
            self.assertIsNone(re.search(r"\d", pattern), f"{pattern}: no digit of a private sheet")
            self.assertGreaterEqual(int(sheets), patterns.LEAST, f"{pattern}: of too few sheets")
            self.assertGreaterEqual(int(places), int(sheets), pattern)

    def test_what_stays_out(self):
        for pattern in ("SCALE #:#", "#-Ø# THRU", "A#", "No. ##", "Ra #.#", "Ø", "名 ##"):
            self.assertFalse(patterns.usable(pattern), pattern)

    def test_values_keep_their_pattern(self):
        for p in patterns.good():
            for seed in range(3):
                value = patterns.value(p, random.Random(f"{p}/{seed}"))
                self.assertEqual(re.sub(r"\d", "#", value), p)
        self.assertGreaterEqual(len(patterns.good()), len(patterns.table()) - 3)

    def test_sensible(self):
        for value, good in (("20 ¦ +0.2 ¦ -0.1", True), ("20 ¦ -0.2 ¦ +0.1", False), ("2 ¦ +5 ¦ 0", False), ("20±0.1", True), ("2±1.9", False), ("M6x1", True), ("M6x3", False),
                            ("M6 ⏎ Ø 5", True), ("M6 ⏎ Ø 7", False), ("Ø0", False), ("1:2", True), ("3:2", False)):
            self.assertEqual(patterns.sensible(value, patterns.roles(re.sub(r"\d", "#", value))), good, value)


class Ink(unittest.TestCase):
    def test_a_seed_is_always_the_same_value(self):
        for seed in range(1, 40):
            case = run.by_seed(seed)
            self.assertEqual(case, run.by_seed(seed))
            _, page, picture = run.page_of(case)
            _, again, same = run.page_of(case)
            self.assertEqual((page.marks, picture), (again.marks, same))

    def test_each_trouble_adds_ink_and_keeps_the_answer(self):
        plain, _ = draw.made(run.one("##", "58"))
        for done in draw.DONE:
            value, _ = draw.made(run.one("##", "58", done=done), "37")
            self.assertEqual(value.parts[0], plain.parts[0], done)
            self.assertEqual(len(value.marks) > len(plain.marks), done != draw.CLEAN, done)
            self.assertEqual(value.asks, done == draw.TWO)
        self.assertEqual(draw.made(run.one("##", "58", done=draw.ZERO))[0].parts[-1][0], "0")

    def test_a_place_on_turned_paper_is_found_again(self):
        for angle in (0, 37, 90, -135, 180):
            value, page, _ = run.page_of(run.one("##.#", "46.5", angle=angle, door="lines"))
            x0, y0, x1, y1 = draw.box(page.marks)
            a0, b0, a1, b1 = draw.box(value.marks)
            x, y = page.level((x0 + x1) / 2, (y0 + y1) / 2)
            self.assertTrue(a0 < x < a1 and b0 < y < b1, angle)

    def test_the_letters_of_a_pdf_are_drawn(self):
        file = run.page_of(run.one("Ø##", "Ø24", door="pdf"))[1].pdf()
        self.assertTrue(file.startswith(b"%PDF-1.4"))
        for word in (b"/Font", b" Tj", b" Tf", b"BT"):
            self.assertNotIn(word, file)
        start = int(file.rsplit(b"startxref\n", 1)[1].split(b"\n")[0])
        self.assertTrue(file[start:].startswith(b"xref"))

    def test_the_fixed_set_has_each_kind(self):
        cases = [c for c, _, _ in run.fixed()]
        self.assertEqual(len(set(cases)), len(cases))
        for field, all_ in (("font", draw.FACES), ("done", draw.DONE), ("quality", draw.QUALITY), ("door", run.DOORS), ("pattern", patterns.good())):
            self.assertLessEqual(set(all_), {getattr(c, field) for c in cases}, field)
        self.assertLessEqual(set(range(-175, 181, 5)), {c.angle for c in cases})
        self.assertTrue(all(c.seed >= 0 for c in cases), "below 0 are the seeds of whoever teaches")

    def test_an_answer_that_differs_is_told(self):
        case = run.one("##", "58")
        row, known = (case, judge.RIGHT, "58", 0), (case, judge.RIGHT, "58")
        self.assertEqual(run.compared([row], [known]), [])
        self.assertEqual(len(run.compared([(case, judge.WRONG, "53", 0)], [known])), 1)
        self.assertEqual(len(run.compared([row], [(case, judge.WRONG, "53")])), 1, "a better answer too")


if __name__ == "__main__":
    unittest.main()
