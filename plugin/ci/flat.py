"""A flat part from its outline and its thickness (#31): python3 -I flat.py <package folder> <scratch folder> [solidcraft-cli]

The plates of format/examples/flat-plate.pdf2sc.json and flat-holes.pdf2sc.json: web/tests/flat-paint.mjs draws them. What SolidCraft measures is
compared with the corners as they are worked out here, by hand, from the numbers on the drawing. Original code."""
import json
import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from builds import BUILD, MEASURE, UNDO, box  # noqa: E402
from clicks import LIST, Host, by_name, example, opened  # noqa: E402

# What the drawing says, by the names of the parameters.
SAYS = {"total_width": 80, "total_height": 58, "upper_edge": 36, "right_edge": 14, "right_edge_2": 20, "lower_edge": 44,
        "width_between_corners": 12, "height_between_corners": 9, "thickness": 10}


def by_hand(**other):
    """The volume and the box. The outline from its upper left corner on; y goes up from the lowest edge."""
    s = SAYS | other
    width, height, step = s["total_width"], s["total_height"], s["right_edge"]
    low = height - step - s["right_edge_2"]
    left = s["width_between_corners"]
    at = [(0, height), (s["upper_edge"], height), (s["upper_edge"], height - step), (width, height - step), (width, low),
          (s.get("foot", left + s["lower_edge"]), 0), (left, 0), (0, s["height_between_corners"])]
    twice = sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(at, at[1:] + at[:1]))
    return abs(twice) / 2 * s["thickness"], [width, height, s["thickness"]]


def without(*texts, plate="flat-plate"):
    """The plate without the sizes with these texts."""
    file = example(plate)
    assert all(sum(d["text"] == t for d in file["dimensions"]) == 1 for t in texts), texts
    file["dimensions"] = [d for d in file["dimensions"] if d["text"] not in texts]
    return file


def changed(old, plate="flat-plate", **by):
    file = example(plate)
    (size,) = [d for d in file["dimensions"] if d["text"] == old]
    size.update(by)
    return file


def same(body, wanted, what, by=1.0):
    volume, size = wanted
    assert abs(body["volume_mm3"] - volume * by**3) < 1e-7 * volume * by**3, (what, body["volume_mm3"], volume * by**3)
    assert all(abs(a - b * by) < 1e-6 for a, b in zip(box(body), size)), (what, box(body), size)


def as_drawn(host):
    r, error = host.run(opened(example("flat-plate")), BUILD, MEASURE, LIST, UNDO, MEASURE, LIST)
    assert error is None, error
    (body,) = r[2]["bodies"]
    assert by_hand() == (36820, [80, 58, 10]), by_hand()
    same(body, by_hand(), "as drawn")
    assert body["closed"] and body["face_types"] == {"plane": 10}, body
    said = r[1]["status"]
    assert "9 sizes compared by number and right" in said and "80 x 58 x 10 mm" in said, said
    sizes = by_name(r[3])
    assert {n: sizes[n]["value"] for n in SAYS} == SAYS, sizes
    assert (sizes["slope"]["value"], sizes["corner_angle"]["value"]) == (33.94, 135), sizes
    assert not r[5]["bodies"] and r[6]["count"] == 0, "one Undo takes all of it back"


def each_size_moves_it(host):
    """One size after the other is made 1 larger, and the part is the one with that size."""
    for name, value in SAYS.items():
        change = ("parameters.change", {"name": name, "expression": f"{value + 1} mm"})
        r, error = host.run(opened(example("flat-plate")), BUILD, change, MEASURE)
        assert error is None and not r[2].get("errors"), (name, error)
        same(r[3]["bodies"][0], by_hand(**{name: value + 1}), name)


def from_the_slope(host):
    """The lower edge is not given: its right end follows from the slope's angle, from its length, or from both."""
    cases = {"the angle": (("33.94", "44"), {}),
             "the length": (("44", "135°"), {"foot": 80 - math.sqrt(33.94**2 - 24**2)}),
             "both": (("20", "44"), {"foot": 80 - 33.94 * math.cos(math.radians(45)),
                                      "right_edge_2": 58 - 14 - 33.94 * math.sin(math.radians(45))})}
    for what, (gone, other) in cases.items():
        r, error = host.run(opened(without(*gone)), BUILD, MEASURE)
        assert error is None, (what, error)
        same(r[2]["bodies"][0], by_hand(**other), what)
    # The formula goes by the angle: at 120 degrees the slope is steeper than the drawn 45.
    steeper = ("parameters.change", {"name": "corner_angle", "expression": "120 deg"})
    r, error = host.run(opened(without("33.94", "44")), BUILD, steeper, MEASURE)
    assert error is None and not r[2].get("errors"), error
    same(r[3]["bodies"][0], by_hand(foot=80 - 24 / math.tan(math.radians(60))), "120 degrees")


def in_inches(host):
    file = example("flat-plate")
    file["drawing"]["unit"] = "inch"
    for d in file["dimensions"]:
        d["unit"] = "inch" if d["kind"] == "length" else d["unit"]
    r, error = host.run(opened(file), BUILD, MEASURE)
    assert error is None, error
    same(r[2]["bodies"][0], by_hand(), "inches", 25.4)


def refuses(host):
    def said(words, file):
        r, error = host.run(opened(file), BUILD, MEASURE, LIST)
        assert error is None, (words, error)
        assert r[0]["part"]["can_be_built"] is False and not r[2]["bodies"] and r[3]["count"] == 0, words
        for text in (r[0]["part"]["text"], r[1]["status"]):
            assert text.startswith("The part cannot be built: ") and words in text, (words, text)

    return said


def refused(host):
    """A size that is missing, open or does not fit: its name, and no part."""
    said = refuses(host)
    said("a corner without a size", without("9"))
    said("a corner without a size", without("33.94", "44", "135°"))
    said("do not add up", changed("14", text="15", value=15))
    said("do not add up", changed("135°", text="130°", value=130))
    said("nobody has confirmed (thickness (10 mm))", changed("10", confirmed=False))
    said("nobody has confirmed (total_width (80 mm))", changed("80", confirmed=False))


# The same for the plate with holes: format/examples/flat-holes.pdf2sc.json.
HOLES = {"hole": 9, "hole_2": 20, "total_width": 90, "total_height": 60, "thickness": 10}


def with_holes(host):
    """Four holes of 9 mm and one of 20 mm: what they take away, one Undo, and what moves with a size."""
    def by_numbers(**other):
        s = HOLES | other
        bored = math.pi / 4 * (4 * s["hole"] ** 2 + s["hole_2"] ** 2)
        size = [s["total_width"], s["total_height"], s["thickness"]]
        return (size[0] * size[1] - bored) * size[2], size

    r, error = host.run(opened(example("flat-holes")), BUILD, MEASURE, LIST, UNDO, MEASURE, LIST)
    assert error is None, error
    (body,) = r[2]["bodies"]
    same(body, by_numbers(), "with holes")
    assert body["closed"] and body["face_types"] == {"plane": 6, "cylinder": 5}, body
    sizes = by_name(r[3])
    assert {n: sizes[n]["value"] for n in HOLES} == HOLES, sizes
    assert not r[5]["bodies"] and r[6]["count"] == 0, "one Undo takes all of it back"
    for name, value in HOLES.items():
        change = ("parameters.change", {"name": name, "expression": f"{value + 1} mm"})
        r, error = host.run(opened(example("flat-holes")), BUILD, change, MEASURE)
        assert error is None and not r[2].get("errors"), (name, error)
        same(r[3]["bodies"][0], by_numbers(**{name: value + 1}), name)


def holes_that_are_open(host):
    """A hole whose size, number, depth or place the drawing does not give: its reason, and no part."""
    said = refuses(host)
    said("a size for another number of holes", changed("Ø9", "flat-holes", count=5))
    said("a hole without a size of its own", changed("Ø9", "flat-holes", count=3))
    said("a hole without a size of its own", without("Ø20", plate="flat-holes"))
    said("a hole without a place", without("45", plate="flat-holes"))
    said("neither THRU nor has a depth", changed("Ø20", "flat-holes", words=None))
    deep = changed("Ø20", "flat-holes", words=None)
    (hole,) = [d for d in deep["dimensions"] if d["text"] == "Ø20"]
    deep["dimensions"].append(hole | {"id": "d12", "key": "000000000000000c", "kind": "note", "about": "depth", "belongs_to": hole["id"],
                                      "name": None, "text": "5 DEEP", "value": None, "unit": None, "points": [[620, 330]]})
    said("does not go through", deep)


def main(package, scratch, cli="solidcraft-cli"):
    host = Host(cli, pathlib.Path(package).resolve(), pathlib.Path(scratch).resolve())
    for test in (as_drawn, each_size_moves_it, from_the_slope, in_inches, refused, with_holes, holes_that_are_open):
        test(host)
        print(f"{test.__name__}: ok", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
