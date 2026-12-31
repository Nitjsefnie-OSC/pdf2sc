"""Nothing on a sheet of step_sheets.py is false (#415): python3 tools/roundtrip/test_step_true.py

Made-up parts on which THRU or ALL FILLETS is easily said and wrong: two ears with holes of two widths on one axis, a thin wall in a long part, a wall
that only the rim of the hole meets, a stepped bore, rings of two sizes, and a round end whose radius nobody asks for. The maker says it right, and
the check refuses the sheet on which somebody wrote it wrong. It needs build123d (Apache-2.0). Original code."""

import copy
import math
import pathlib
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[1] / "tests/sheets")]
from build123d import Box, Cylinder, GeomType, Pos, Rot, export_step, fillet  # noqa: E402
from step_part import load  # noqa: E402
from step_sheets import make  # noqa: E402
from test_step_sheets import goes_through, refused  # noqa: E402

PI = math.pi


def block(x, y, z, a, b, c):
    """From the corner (x, y, z) on, a x b x c."""
    return Pos(x + a / 2, y + b / 2, z + c / 2) * Box(a, b, c)


def bore(x, y, z, d, long):
    """Along x, from x on."""
    return Pos(x + long / 2, y, z) * Rot(0, 90, 0) * Cylinder(d / 2, long)


def ears(first=10, second=5):
    """Two ears on a plate, with holes on one axis."""
    part = block(0, 0, 0, 80, 40, 10) + block(0, 0, 10, 10, 40, 40) + block(65, 0, 10, 15, 40, 40)
    return part - bore(0, 20, 35, first, 10) - bore(65, 20, 35, second, 15), 80 * 40 * 10 + 25 * 40 * 40 - PI / 4 * (first**2 * 10 + second**2 * 15)


def wall(high):
    """A long plate with a hole in the wall at its end, and a wall of 1.5 mm far behind it, `high` above the plate; the hole is 25 above it."""
    part = block(0, 0, 0, 200, 40, 10) + block(0, 0, 10, 10, 40, 40) + block(101, 0, 10, 1.5, 40, high)
    return part - bore(0, 20, 35, 10, 10), 200 * 40 * 10 + 10 * 40 * 40 + 1.5 * 40 * high - PI * 5**2 * 10


def stepped():
    """A bore in three steps through a block."""
    part = block(0, 0, 0, 60, 40, 40)
    for x, d, long in ((0, 24, 12), (12, 16, 28), (40, 8, 20)):
        part -= bore(x, 20, 20, d, long)
    return part, 60 * 40 * 40 - PI / 4 * (24**2 * 12 + 16**2 * 28 + 8**2 * 20)


def ring(r, foot, way):
    """What a fillet of `foot` adds in the corner at a cylinder of radius r: outside of it (way 1) or inside (-1). Pappus."""
    square, quarter = foot**2, PI * foot**2 / 4
    return 2 * PI * (square * (r + way * foot / 2) - quarter * (r + way * (foot - 4 * foot / 3 / PI)))


def edge(part, r, z):
    return part.edges().filter_by(GeomType.CIRCLE).filter_by(lambda e: abs(e.radius - r) < 1e-6 and abs(e.center().Z - z) < 1e-6)


def rings():
    """A neck on a plate with a fillet of 5 at its foot, and a blind bore with one of 2 at its floor, which no view shows open."""
    part = Pos(0, 0, 5) * Box(90, 70, 10) + Pos(0, 0, 25) * Cylinder(18, 30)
    part = fillet(edge(part, 18, 10), 5) - Pos(0, 0, 25) * Cylinder(10, 30)
    part = fillet(edge(part, 10, 10), 2)
    return part, 90 * 70 * 10 + PI * (18**2 - 10**2) * 30 + ring(18, 5, 1) + ring(10, 2, -1)


def lug():
    """A plate with a round end as wide as itself, and a boss with a rounded rim."""
    part = block(0, 0, 0, 60, 40, 10) + Pos(60, 20, 5) * Cylinder(20, 10) + Pos(20, 20, 15) * Cylinder(10, 10)
    return fillet(edge(part, 10, 20), 2), 60 * 40 * 10 + PI * 20**2 * 10 / 2 + PI * 10**2 * 10 - ring(10, 2, -1)


def texts(labels, *words):
    return [one["text"] for one in labels["sizes"] if all(w in one["text"] for w in words)]


def rewritten(part, labels, old, new):
    """The sheet with another text at the size that holds `old`: it has to be refused."""
    other = copy.deepcopy(labels)
    one = next(one for one in other["sizes"] if old in one["text"])
    one["text"] = new(one["text"])
    refused(part, other, f"{old}: {one['text']}")


def main():
    drawn = 0
    with tempfile.TemporaryDirectory(prefix="step-true-") as scratch:
        folder, said = pathlib.Path(scratch), {}
        parts = {"ears": ears, "same-ears": lambda: ears(10, 10), "thin-wall": lambda: wall(40), "low-wall": lambda: wall(22), "stepped": stepped, "rings": rings, "lug": lug}
        for name, build in parts.items():
            drawn += goes_through(folder, name, build, ("40",) if name == "lug" else ())[0]  # the lug is 40 wide because of its R20
            path = folder / f"{name}.step"
            said[name] = load(path)[0], make(path, "plain", "mm")[0].labels
        blind = lambda text: text + " THRU"
        for name in ("ears", "thin-wall", "low-wall"):
            part, labels = said[name]
            assert texts(labels, "\u00d810") and not texts(labels, "\u00d810", "THRU"), (name, texts(labels, "\u00d8"))
            rewritten(part, labels, "\u00d810", blind)
        assert texts(said["ears"][1], "\u00d85", "THRU") and texts(said["same-ears"][1], "\u00d810", "THRU"), "a hole with a free way is THRU"
        part, labels = said["stepped"]
        assert texts(labels, "THRU") == texts(labels, "\u00d88", "THRU") != [], texts(labels, "\u00d8")
        part, labels = said["rings"]
        assert texts(labels, "R5") and texts(labels, "ALL FILLETS R2", "UNLESS NOTED"), texts(labels, "R")
        rewritten(part, labels, "ALL FILLETS", lambda text: text.replace(" UNLESS NOTED", ""))
        part, labels = said["lug"]
        assert texts(labels, "R20") and texts(labels, "ALL ROUNDS R2", "UNLESS NOTED"), texts(labels, "R")
        rewritten(part, labels, "ALL ROUNDS", lambda text: text.replace(" UNLESS NOTED", ""))
    print(f"{drawn} sheets of {len(parts)} parts say nothing false, and a false THRU or ALL is refused")


if __name__ == "__main__":
    main()
