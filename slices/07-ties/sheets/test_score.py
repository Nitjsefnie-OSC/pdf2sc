"""Tests of the judge and of the gate of slices 6 to 8: no size leaves the table without a word. Original code, no packages.

    python3 -I slices/07-ties/sheets/test_score.py
"""

import contextlib
import io
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import damage  # noqa: E402
import judge  # noqa: E402
import score  # noqa: E402

LINE = {"kind": "length", "text": "60", "line": [[100, 200], [220, 200]], "measures": {"points": [[100, 180], [220, 180]]}}
CHAMFER = {"kind": "chamfer", "text": "2 X 45°", "line": None, "measures": {"points": [[100, 100], [104, 104]]}}
PLACES = {0: {"view": 0, "way": "inside", "tips": [100, 200, 220, 200]}, 1: {"view": 0, "way": "leader", "tips": [102, 102, 102, 102]}}


def tie(place, *doubts):
    return {"place": place, "sure": not doubts, "doubts": list(doubts)}


def sheet(*states, of=None, **more):
    sizes = [{"state": s, "kind": "length"} for s in states]
    return {"name": "a", "style": "tidy", "took": 0, "sizes": sizes, "scales": [], "refused": "", "of": len(states) if of is None else of, **more}


class Judged(unittest.TestCase):
    def test_a_size_whose_place_nobody_knows_is_not_judged_and_never_right(self):
        self.assertEqual(judge.state(CHAMFER, tie(1), PLACES), "not judged")
        self.assertEqual(judge.state(CHAMFER, tie(1, "as-good"), PLACES), "not judged")

    def test_the_other_states(self):
        self.assertEqual(judge.state(LINE, tie(0), PLACES), "right")
        self.assertEqual(judge.state(LINE, tie(0, "no-scale"), PLACES), "right, marked")
        self.assertEqual(judge.state(LINE, tie(1), PLACES), "WRONG")
        self.assertEqual(judge.state(CHAMFER, tie(None, "no-place"), PLACES), "asked")
        self.assertEqual(judge.state(CHAMFER, tie(None), PLACES), "WRONG")

    def test_a_wrong_number_that_is_sure_is_wrong_at_whichever_place(self):
        for true, place in ((LINE, 0), (CHAMFER, 1)):
            self.assertEqual(damage.state("wrong", {"size": 7}, true, tie(place), {"places": PLACES}, 7), "WRONG")
            self.assertNotEqual(damage.state("wrong", {"size": 7}, true, tie(place, "not-as-long"), {"places": PLACES}, 7), "WRONG")


class Gate(unittest.TestCase):
    def test_each_state_has_its_column(self):
        every = sheet(*judge.STATES)
        self.assertEqual(score.counted([every]), [1] * len(judge.STATES))

    def test_right_sheets_pass(self):
        self.assertEqual(score.faults([sheet("right", "asked", "not judged")]), [])

    def test_a_size_that_is_missing_from_the_table_is_a_fault(self):
        for some in (sheet("right", of=2), sheet("right", None), sheet("right", "a new state")):
            self.assertIn("each size has to be counted", " ".join(score.faults([some])))

    def test_a_wrong_size_a_lost_one_and_a_refused_sheet_are_faults(self):
        for some in (sheet("WRONG"), sheet("right", lost="WRONG"), sheet("right", refused="broken")):
            self.assertEqual(len(score.faults([some])), 1)

    def test_a_sheet_that_is_left_out_does_not_stop_the_table(self):
        said = io.StringIO()
        with contextlib.redirect_stdout(said):
            score.printed([sheet("right", lost="asked"), sheet(left_out=True)], "missing")
        self.assertIn("the size that was taken away: asked 1\n", said.getvalue())

    def test_an_empty_score_is_no_pass(self):
        self.assertTrue(score.faults([]))
        self.assertTrue(score.faults([sheet("right")], at_least=2))


if __name__ == "__main__":
    unittest.main()
