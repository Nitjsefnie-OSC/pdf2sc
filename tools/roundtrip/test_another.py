#!/usr/bin/env python3
"""Tests of what let another part come out without a word (#8): a hole that ends inside of another one and was called THRU,
a built part that was never compared with its own drawing, and a comparison that could not measure and called that another
part. The sheets are made here from the lines of a part, so no PDF is needed. Needs solidcraft-cli. Original code.
Usage: python3 tools/roundtrip/test_another.py"""

import pathlib
import shutil
import tempfile
import unittest
from unittest import mock

import bodies
import own_parts
import random_parts
import roundtrip
import shape as shapes
from cad import run
from linework import NotBuilt
from looks import Built, look_again
from needs import Needs
from plan import Plan
from shape import VIEWS, LeftOut, frame_of, load
from tables import tables

BLOCK = [own_parts.box(0, 0, 0, 40, 40, 40), own_parts.hole(19, 11, 0, 9, 40)]
SCALE = 3.0  # points for a millimetre


class Spot:
    """A view with its middle at one place of the page."""

    def __init__(self, x, y):
        self.x0 = self.x1 = x
        self.y0 = self.y1 = y


def again(page, commands):
    look_again(page, "stepped block", commands)


def sheet(commands, roles=("front", "above")):
    """What read.mjs would give for a sheet of this part: its lines in two widths, and one size at the outline."""
    unit = lambda axis, sign: [float(sign) if k == axis else 0.0 for k in range(3)]
    shots = run([*commands, *(("drawing.view.snapshot", {"view": {"direction": unit(VIEWS[r][2][0], -VIEWS[r][2][1]), "up": unit(*VIEWS[r][1])}, "scale": "1:1", "visual_style": "visible_hidden", "tangent_edges": "show"}) for r in roles)])[-len(roles):]
    wide, thin = {"width": 1.4, "lines": [], "arcs": []}, {"width": 0.7, "lines": [], "arcs": []}
    for shot, (x, y) in zip(shots, [{"front": (300, 400), "above": (300, 150), "right": (550, 400)}[r] for r in roles]):
        part = Built(shot, Spot(x, y), SCALE)
        for group, part, dash in ((wide, part.seen, False), (wide, part.smooth, False), (thin, part.hidden, True)):
            group["lines"] += [(a, b, dash) for a, b in part.lines]
            group["arcs"] += [{**c, "dash": dash} for c in part.arcs]
    xs = [p[0] for a, b, _ in wide["lines"] for p in (a, b)]
    size = {"kind": "length", "points": [(min(xs), 500), (max(xs), 500)], "value": (max(xs) - min(xs)) / SCALE}
    return {"page": {"width": 1190, "height": 842}, "read": {"sizes": [size]}, "drawn": [wide, thin]}


@unittest.skipUnless(shutil.which("solidcraft-cli"), "needs solidcraft-cli")
class Another(unittest.TestCase):
    def texts(self, commands):
        """The callouts of the round faces that the drawing maker plans."""
        with tempfile.TemporaryDirectory() as folder:
            file = pathlib.Path(folder) / "part.step"
            run([*commands, ("file.export_step", {"path": str(file)})])
            shape, spin = load(file)
            return {(round(2 * d["round"].radius, 6), d["words"], d["depth"] and round(d["depth"], 6)) for d in Plan(Needs(shape), spin).rounds}

    def test_a_hole_that_ends_inside_of_another_is_not_through(self):
        self.assertEqual(self.texts([*BLOCK, own_parts.hole(19, 0, 16, 8, 11, "Y")]), {(9, "THRU", None), (8, None, None)})
        self.assertEqual(self.texts([*BLOCK, own_parts.hole(19, 11, 16, 8, 29, "Y")]), {(9, "THRU", None), (8, None, None)}, "from the other side")
        self.assertEqual(self.texts([*BLOCK, own_parts.hole(26, 0, 16, 8, 40, "Y")]), {(9, "THRU", None), (8, "THRU", None)}, "one that only cuts into it and goes on is")

    def test_a_hole_through_the_only_wall_stays_through(self):
        angle = [own_parts.box(0, 0, 0, 60, 40, 6), own_parts.box(0, 0, 6, 6, 40, 39, "join"), own_parts.hole(0, 20, 30, 7, 6, "X"), own_parts.hole(40, 20, 0, 9, 6)]
        self.assertEqual(self.texts(angle), {(7, "THRU", None), (9, "THRU", None)})
        self.assertEqual(self.texts(own_parts.PARTS["plate-counterbores"](0)), {(6.6, "THRU", None), (11, None, 6.4)})

    def test_a_built_part_has_to_look_like_its_drawing(self):
        into = [*BLOCK, own_parts.hole(19, 0, 16, 8, 11, "Y")]
        page = sheet(into)
        again(page, into)
        others = {
            "drilled on through the wall behind the bore": [*BLOCK, own_parts.hole(19, 0, 16, 8, 40, "Y")],
            "no second hole": BLOCK,
            "the hole from the other side": [*BLOCK, own_parts.hole(19, 11, 16, 8, 29, "Y")],
            "the hole 1 mm off": [*BLOCK, own_parts.hole(20, 0, 16, 8, 11, "Y")],
            "a wider hole": [*BLOCK, own_parts.hole(19, 0, 16, 8.6, 11, "Y")],
            "a pocket more": [*into, own_parts.box(28, 0, 30, 12, 40, 10, "cut")],
            "a longer block": [own_parts.box(0, 0, 0, 40, 42, 40), *into[1:]],
        }
        for name, other in others.items():
            with self.subTest(name), self.assertRaisesRegex(NotBuilt, "does not look like the drawing"):
                again(page, other)

    def test_steps_that_lie_on_the_same_planes(self):
        """A corner cut out and a step all along have their lines at the same places."""
        block = own_parts.box(0, 0, 0, 40, 40, 40)
        corner, step = [block, own_parts.box(20, 0, 20, 20, 20, 20, "cut")], [block, own_parts.box(20, 0, 20, 20, 40, 20, "cut")]
        for a, b in ((corner, step), (step, corner)):
            page = sheet(a)
            again(page, a)
            with self.assertRaises(NotBuilt):
                again(page, b)

    def test_a_step_as_deep_as_the_groove_beside_it(self):
        """No outline shows the step, and its line lies at the place of the groove's, which was taken as its reason."""
        groove = [own_parts.box(0, 0, 0, 38, 70.4, 54), own_parts.box(0, 0, 18, 38, 4, 18, "cut"), own_parts.hole(19, 35.2, 0, 16, 25)]
        page = sheet([*groove, own_parts.box(19, 0, 36, 19, 4, 18, "cut")])
        with self.assertRaises(NotBuilt):
            again(page, groove)

    def test_a_step_that_only_hidden_lines_tell(self):
        """A groove below that gets wider at the back: seen lines and outlines are those of the narrow one."""
        narrow = [own_parts.box(0, 0, 0, 60, 40, 30), own_parts.box(10, 0, 0, 20, 40, 10, "cut")]
        page = sheet([*narrow, own_parts.box(30, 0, 0, 10, 20, 10, "cut")])
        with self.assertRaises(NotBuilt):
            again(page, narrow)

    def test_good_parts_look_like_their_drawing(self):
        for name in ("plate-slot", "plate-blind-bore", "plate-counterbores", "plate-round-corners", "block-stairs", "bracket-angle", "block-groove-bore", "link-round-ends"):
            with self.subTest(name):
                commands = own_parts.PARTS[name](0)
                again(sheet(commands), commands)

    def test_a_middle_line_through_the_holes_is_no_hidden_round(self):
        plate = own_parts.plate(60, 60, 10) + own_parts.four(60, 60, 10, 15, 8)
        page = sheet(plate)
        middle = {"centre": (300, 400), "radius": 15 * 2 ** 0.5 * SCALE, "from": 0.0, "sweep": 6.2831853, "dash": True}
        page["drawn"].append({"width": 0.7, "chain": True, "lines": [], "arcs": [middle]})
        again(page, plate)
        middle["radius"] -= 5
        with self.assertRaisesRegex(NotBuilt, "middle line"):
            again(page, plate)

    def test_a_middle_line_ends_where_its_hole_ends(self):
        """A dashed line at the middle of a hole is no reason for it, and neither is a middle line beside the hole."""
        plate = own_parts.plate(80, 60, 40) + [own_parts.hole(20, 30, 30, 8, 10)]
        page = sheet(plate)
        x, face = 300 - 20 * SCALE, 150 + 20 * SCALE  # in the view from above, where the hole is seen from its side
        chain = {"width": 0.7, "chain": True, "lines": [((x, face - 12 * SCALE), (x, face), True)], "arcs": []}
        page["drawn"].append(chain)
        again(page, plate)
        chain["lines"][0] = ((x, face - 38 * SCALE), (x, face - 20 * SCALE), True)
        with self.assertRaisesRegex(NotBuilt, "middle line"):
            again(page, plate)
        chain["lines"][0] = ((x, face - 12 * SCALE), (x, face), True)
        chain["chain"] = False
        with self.assertRaisesRegex(NotBuilt, "hidden line"):
            again(page, plate)

    def test_each_size_is_there(self):
        """100 and 100.1 are one line on paper: the size tells them apart."""
        block = own_parts.plate(100, 60, 20)
        page = sheet(block)
        page["read"]["sizes"][0]["value"] = 100.1
        with self.assertRaisesRegex(NotBuilt, "a size that the part does not have"):
            again(page, block)

    def test_the_same_number_makes_the_same_part(self):
        for number in range(len(random_parts.KINDS)):
            self.assertEqual(random_parts.part(number), random_parts.part(number))


class Compared(unittest.TestCase):
    def compared(self, apart, off=0.0):
        """compare() with the replies of a SolidCraft that measured the difference as `apart`."""
        body = lambda name, volume: {"name": name, "volume_mm3": volume, "area_mm2": 600.0, "bbox": {"min": [0, 0, 0], "max": [10, 10, 10]}}
        both = {"bodies": [body("Part", 1000.0), body("Built", 1000.0 + off)]}
        replies = [[{"bodies": [body("Built", 1000.0)]}], [], [{"bodies": [body("Part", 1000.0)]}], [both],
                   [both, {"holes": []}, {"only_in_a": {"volume_mm3": apart}, "only_in_b": {"volume_mm3": 0.0}}]]
        with mock.patch.object(bodies, "run", side_effect=replies):
            return bodies.compare("part.step", [[1, 0, 0], [0, 1, 0], [0, 0, 1]], [], "Built")["same"]

    def test_what_could_not_be_measured_is_neither_the_same_nor_another_part(self):
        self.assertIs(self.compared(None), None)
        self.assertIs(self.compared(0.0), True)
        self.assertIs(self.compared(50.0), False)
        self.assertIs(self.compared(None, off=100.0), False, "the volumes alone say that it is another one")

    def test_a_flat_face_without_a_direction_is_left_out(self):
        faces = [{"surface_type": "plane", "plane_normal": [0, 0, 1]}, {"surface_type": "plane"}]
        body = {"name": "Part", "bbox": {"min": [0, 0, 0], "max": [1, 1, 1]}}
        with mock.patch.object(shapes, "run", return_value=[{"faces": faces}]), self.assertRaisesRegex(LeftOut, "does not give"):
            frame_of("part.step", body)

    def test_it_has_a_column_of_its_own(self):
        got = {"read": {"sizes": []}}
        with mock.patch.object(roundtrip, "build", return_value=("turned part", [], "Built")), mock.patch.object(roundtrip, "look_again"), mock.patch.object(roundtrip, "compare", return_value={"same": None}):
            state = roundtrip.built(got, "part.step", {"frame": [], "sheet": {"slip": 0.0}})
        self.assertEqual(state["state"], "not compared")
        read = {"sizes": 1, "right": 1, "not_joined": 0, "wrong": 0, "joined_wrongly": 0, "missed": 0, "invented": 0, "sure_but_wrong": 0, "faults": [], "scale": "agree"}
        text = tables({"a": {"state": "drawn", "read": read, "built": state, "ideal": state}})
        self.assertIn("| what was read | 0 | 0 | 1 | 0 | 0 |", text)
        self.assertIn("could not measure the difference", text)


if __name__ == "__main__":
    unittest.main()
