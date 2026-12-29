#!/usr/bin/env python3
"""Tests of the round trip (#8). The first class needs only Python. The second one makes parts, draws and compares them,
and is skipped where solidcraft-cli is missing, as in CI. Original code.
Usage: python3 tools/roundtrip/test_roundtrip.py"""

import copy
import math
import pathlib
import shutil
import tempfile
import unittest
from types import SimpleNamespace as Thing

import own_parts
from bodies import compare
from corners import joint
from cad import run
from fixed import check, key, overlap
from explain import hidden_too
from linework import NotBuilt, View, outer_loop, whole
from needs import Needs
from places import Solver, roles
from plan import Plan, digits
from rebuild import without_marks
from score import score
from shape import SAME_VIEW, LeftOut, load
from sheet import draw
from tables import causes
from windows import windows_of


def box(at):
    return [[at[0] - 5, at[1] - 3], [at[0] + 5, at[1] - 3], [at[0] + 5, at[1] + 3], [at[0] - 5, at[1] + 3]]


def length(value, a, b, axis=0, at=(0, 0)):
    return {"kind": "length", "text": str(value), "value": value, "status": "ok", "axis": axis, "places": [a, b], "count": 1, "words": None, "depth": None, "at": list(at), "box": box(at), "tips": [[0, 0], [value, 0]]}


def reading(size, **other):
    return {"kind": size["kind"], "text": size["text"], "value": size["value"], "count": size["count"], "words": size["words"], "tolerance": None, "points": size["tips"], "at": size["at"], "fits": True, "sure": 0.98, "look": False, **other}


class Alone(unittest.TestCase):
    def setUp(self):
        self.needs = Thing(rounds=[], rims=[], ties=[], places=[Thing(at=[0.0, 30.0, 80.0]), Thing(at=[0.0]), Thing(at=[0.0])])

    def test_sizes_that_fix_the_part(self):
        check(self.needs, {"turned": False, "sizes": [length(80, 0, 2), length(30, 0, 1, at=(50, 50))]})

    def test_a_missing_size_is_found(self):
        with self.assertRaisesRegex(LeftOut, "a place without a size"):
            check(self.needs, {"turned": False, "sizes": [length(80, 0, 2)]})

    def test_a_wrong_text_is_found(self):
        with self.assertRaisesRegex(LeftOut, "do not add up"):
            check(self.needs, {"turned": False, "sizes": [length(80, 0, 2), length(31, 0, 1, at=(50, 50))]})

    def test_numbers_on_top_of_each_other(self):
        with self.assertRaisesRegex(LeftOut, "on top"):
            check(self.needs, {"turned": False, "sizes": [length(80, 0, 2), length(30, 0, 1, at=(4, 2))]})
        self.assertFalse(overlap(box((0, 0)), box((10, 0))))

    def test_a_pair_too_close_is_the_reason_only_for_a_place_that_it_hides(self):
        # The places 0 and 0.001 are one line, which goes to the first of them.
        for at, known, picks, k, close in (
            ([0.0, 0.001, 40.0, 70.0], {0, 2}, {0, 2}, 3, False),
            ([0.0, 0.001, 40.0], {0}, {0, 2}, 1, True),
            ([0.001, 0.0, 40.0], {1}, {0, 2}, 2, True),
        ):
            here = Thing(needs=Thing(places=[Thing(at=at)]), known=[known], spin=False, picks=lambda view, axis, held=picks: held)
            with self.subTest(at=at, k=k):
                self.assertEqual(Plan._too_close(here, 0, k), close)

    def test_a_radius_needs_its_size(self):
        r, other, behind = (Thing(axis=2, centre=[x, 0.0, None], radius=4.5, hollow=True, full=True, depth=None, through=True) for x in (0.0, 20.0, 20.0))
        needs = Thing(rounds=[r, other, behind], rims=[], ties=[], places=[Thing(at=[0.0])] * 3)
        size = {**length(9, 0, 0), "kind": "diameter", "text": "2× Ø9 THRU", "round_key": key(r)}
        check(needs, {"turned": False, "sizes": [size]})
        with self.assertRaisesRegex(LeftOut, "a count"):
            check(needs, {"turned": False, "sizes": [{**size, "text": "Ø9 THRU"}]})
        with self.assertRaisesRegex(LeftOut, "a radius without"):
            check(needs, {"turned": False, "sizes": []})

    def test_digits(self):
        self.assertEqual([digits(v) for v in (6, 6.6, 64.95, 1.5875)], [0, 1, 2, 3])

    def counts(self, sizes, found):
        return score(sizes, {"sizes": found, "scale": {"state": "agree"}})

    def test_score(self):
        s = length(80, 0, 2)
        self.assertEqual(self.counts([s], [reading(s)])["right"], 1)
        self.assertEqual(self.counts([s], [reading(s, points=[])])["not_joined"], 1)
        wrong = self.counts([s], [reading(s, value=8)])
        self.assertEqual((wrong["wrong"], wrong["sure_but_wrong"]), (1, 1))
        self.assertEqual(self.counts([s], [reading(s, points=[[0, 0], [40, 0]])])["joined_wrongly"], 1)
        self.assertEqual(self.counts([s], [])["missed"], 1)
        far = self.counts([s], [reading(s), reading(s, at=[300, 300])])
        self.assertEqual((far["right"], far["invented"]), (1, 1))

    def test_outline_with_a_line_inside(self):
        v = View([((0, 0), (90, 0)), ((90, 0), (90, 40)), ((90, 40), (0, 40)), ((0, 40), (0, 0)), ((30, 0), (30, 40))], [])
        self.assertEqual({tuple(p) for p, _, _ in outer_loop(v)}, {(0, 0), (90, 0), (90, 40), (0, 40)})

    def test_windows_and_split_circle(self):
        half = lambda x, start: {"centre": (x, 20), "radius": 5, "from": start, "sweep": math.pi, "dash": False}
        rim = [((0, 0), (90, 0)), ((90, 0), (90, 40)), ((90, 40), (0, 40)), ((0, 40), (0, 0))]
        slot = [((20, 15), (50, 15)), ((20, 25), (50, 25))]
        of = lambda lines, arcs: windows_of(View(rim + lines, arcs), outer_loop(View(rim, [])))
        found = of(slot, [half(20, math.pi / 2), half(50, -math.pi / 2)])
        self.assertEqual([(len(w.lines), len(w.arcs), [round(x) for x in w.box]) for w in found], [(2, 2, [15, 15, 55, 25])])
        self.assertTrue(whole(View([], [half(20, 0), half(20, math.pi)]).arcs[0]))
        with self.assertRaisesRegex(NotBuilt, "no closed window"):
            of(slot[:1], [half(20, math.pi / 2), half(50, -math.pi / 2)])
        with self.assertRaisesRegex(NotBuilt, "inside of a window"):
            of(slot, [half(20, math.pi / 2), half(50, -math.pi / 2), {"centre": (35, 20), "radius": 2, "from": 0, "sweep": 2 * math.pi, "dash": False}])

    def test_three_views_in_a_column(self):
        rect = lambda y: View([((0, y), (90, y)), ((90, y), (90, y + 40)), ((90, y + 40), (0, y + 40)), ((0, y + 40), (0, y))], [])
        views = [rect(200), rect(0), rect(100)]
        self.assertIs(roles(views), views[2])
        self.assertEqual([v.role for v in views], ["below", "above", "front"])

    def test_marks_of_a_section_are_no_outline(self):
        disc = {"centre": (50, 50), "radius": 40, "from": 0, "sweep": 2 * math.pi, "dash": False}
        self.assertEqual(without_marks(View([((50, 0), (50, 9.8)), ((50, 90.2), (50, 100))], [disc])).lines, [])
        square = [((10, 10), (90, 10)), ((90, 10), (90, 90)), ((90, 90), (10, 90)), ((10, 90), (10, 10))]
        self.assertEqual(len(without_marks(View(square, [disc])).lines), 4)

    def two_views(self, arcs=()):
        rect = lambda y, more=(): View([((0, y), (90, y)), ((90, y), (90, y + 40)), ((90, y + 40), (0, y + 40)), ((0, y + 40), (0, y))], list(more))
        views = [rect(100, arcs), rect(0)]
        roles(views)
        views[1].dashed = [((25, 0), (25, 40))]
        return Solver({"read": {"sizes": []}}, views), views, {id(v): outer_loop(v) for v in views}

    def test_a_dashed_line_needs_a_reason(self):
        with self.assertRaisesRegex(NotBuilt, "dashed lines"):
            hidden_too(*self.two_views(), [])
        hidden_too(*self.two_views([{"centre": (30, 120), "radius": 5, "from": 0, "sweep": 2 * math.pi, "dash": False}]), [])

    def test_a_corner_has_to_lie_on_its_round(self):
        # A side at x = 30 and a round of radius 50 about (0, 0): the corner is at y = 40, whatever place stands near it.
        arc, end = {"centre": (0, 0)}, (30, -40.1)
        loop = [((30, 0), None, True), (end, arc, True)]
        solver = Thing(true=lambda view, k, value: (k, {(0, 30): 30.0, (1, -40.1): 39.9, (0, 0): 0.0, (1, 0): 0.0}[(k, value)]))
        x, y = joint(solver, Thing(role="front"), loop, 1, [(arc, 50.0)])
        self.assertAlmostEqual(x, 30)
        self.assertAlmostEqual(y, 40)

    def test_causes_tell_whose_fault(self):
        records = [{"state": "left out", "why": "x"}, {"state": "drawn", "read": {"faults": [("not joined", "Ø9", "Ø9")], "scale": "agree"}, "ideal": {"state": "not built", "why": "y"}}]
        self.assertEqual({whose for whose, _ in causes(records)}, {"drawing", "reader", "building"})


@unittest.skipUnless(shutil.which("solidcraft-cli"), "needs solidcraft-cli")
class WithSolidCraft(unittest.TestCase):
    def setUp(self):
        self.folder = tempfile.TemporaryDirectory()
        self.addCleanup(self.folder.cleanup)

    def part(self, name, commands=None):
        file = pathlib.Path(self.folder.name) / f"{name}.step"
        run([*(commands or own_parts.PARTS[name](0)), ("file.export_step", {"path": str(file)})])
        return file

    def test_every_size_is_needed(self):
        for name in ("plate-blind-bore", "bracket-angle", "shaft-bevels", "plate-slot"):
            with self.subTest(name):
                shape, spin = load(self.part(name))
                needs = Needs(shape)
                here = pathlib.Path(self.folder.name)
                sheet = draw(Plan(needs, spin), name, here / "a.sc", here / "a.pdf")
                check(needs, copy.deepcopy(sheet))
                for i in range(len(sheet["sizes"])):
                    less = copy.deepcopy(sheet)
                    gone = less["sizes"].pop(i)
                    with self.assertRaises(LeftOut, msg=gone["text"]):
                        check(needs, less)

    def test_the_same_the_mirrored_and_another_part(self):
        commands = own_parts.PARTS["plate-blind-bore"](0)
        step = self.part("plate-blind-bore")
        plain = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]
        self.assertTrue(compare(step, plain, commands, own_parts.NAME)["same"])
        mirrored = compare(step, plain, commands, own_parts.NAME, mirrored=True)
        self.assertTrue(mirrored["volume"] and mirrored["box"])
        self.assertFalse(mirrored["holes"] or mirrored["same"], "volume and box agree; the places of the holes tell")
        moved = copy.deepcopy(commands)
        moved[-1][1]["base"][0] -= 1
        self.assertFalse(compare(step, plain, moved, own_parts.NAME)["same"])

    def test_the_number_on_the_sheet_counts(self):
        shape, spin = load(self.part("inch", [own_parts.box(0, 0, 0, 29.5275, 20, 10)]))
        here = pathlib.Path(self.folder.name)
        sheet = draw(Plan(Needs(shape), spin), "inch", here / "a.sc", here / "a.pdf")
        self.assertEqual({(s["text"], s["value"]) for s in sheet["sizes"]}, {("29.528", 29.528), ("20", 20.0), ("10", 10.0)})

    def test_left_out(self):
        ball = self.part("ball", [("solid.sphere", {"diameter": 20})])
        with self.assertRaisesRegex(LeftOut, "free, ball or ring"):
            load(ball)

    def stepped(self, wide, step, low=False, swap=False):
        """The texts on the sheet of a block with a step in its side, the lower one or the upper one. `swap`: as if the file had
        the two faces of the step the other way round."""
        shape, spin = load(self.part("step", [own_parts.box(0, -step if low else 0, 0, 30, wide + step, 10), own_parts.box(30, 0, 0, 30, wide, 10, "join")]))
        needs = Needs(shape)
        for axis, at in enumerate(places.at for places in needs.places) if swap else ():
            for i, j in [(i, j) for j in range(len(at)) for i in range(j) if abs(at[i] - at[j]) < SAME_VIEW]:
                at[i], at[j] = at[j], at[i]
                needs.planes[(axis, i)], needs.planes[(axis, j)] = needs.planes[(axis, j)], needs.planes[(axis, i)]
        here = pathlib.Path(self.folder.name)
        return {s["text"] for s in draw(Plan(needs, spin), "step", here / "a.sc", here / "a.pdf")["sizes"]}

    def test_a_step_that_no_view_shows(self):
        """It is never drawn as a plain block without a word, also when the step comes out a little less than 0.001 (#99)."""
        for wide, step in ((17, 0.001), (40, 0.001), (64.1, 0.001), (40, 0.0019)):
            with self.subTest(wide=wide, step=step), self.assertRaisesRegex(LeftOut, "too small to be seen"):
                self.stepped(wide, step)
        for low, swap in ((False, True), (True, False), (True, True)):
            with self.subTest(low=low, swap=swap), self.assertRaisesRegex(LeftOut, "too small to be seen"):
                self.stepped(40, 0.001, low, swap)
        self.assertTrue({"40", "40.003"} <= self.stepped(40, 0.003))


if __name__ == "__main__":
    unittest.main()
