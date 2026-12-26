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
from cad import run
from fixed import check, key, overlap
from linework import NotBuilt, View, outer_loop, slots_of, whole
from needs import Needs
from plan import Plan, digits
from score import score
from shape import LeftOut, load
from sheet import draw
from tables import causes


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

    def test_a_radius_needs_its_size(self):
        r = Thing(axis=2, radius=4.5, hollow=True, full=True, depth=None, through=True)
        needs = Thing(rounds=[r, r], rims=[], ties=[], places=[Thing(at=[0.0])] * 3)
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

    def test_slot_and_split_circle(self):
        half = lambda x, start: {"centre": (x, 20), "radius": 5, "from": start, "sweep": math.pi, "dash": False}
        v = View([((20, 15), (50, 15)), ((20, 25), (50, 25))], [half(20, math.pi / 2), half(50, -math.pi / 2)])
        self.assertEqual(len(slots_of(v, [])), 1)
        self.assertTrue(whole(View([], [half(20, 0), half(20, math.pi)]).arcs[0]))
        with self.assertRaises(NotBuilt):
            slots_of(View([((20, 15), (50, 15))], [half(20, math.pi / 2), half(50, -math.pi / 2)]), [])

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
        self.assertTrue(mirrored["volume"] and mirrored["box"] and mirrored["holes"])
        self.assertFalse(mirrored["same"], "volume, box and holes agree; only laying them on each other tells")
        moved = copy.deepcopy(commands)
        moved[-1][1]["base"][0] -= 1
        self.assertFalse(compare(step, plain, moved, own_parts.NAME)["same"])

    def test_left_out(self):
        ball = self.part("ball", [("solid.sphere", {"diameter": 20})])
        with self.assertRaisesRegex(LeftOut, "free, ball or ring"):
            load(ball)


if __name__ == "__main__":
    unittest.main()
