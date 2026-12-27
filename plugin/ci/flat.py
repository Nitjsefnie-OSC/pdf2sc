"""A flat part from its outline and its thickness (#31): python3 -I flat.py <package folder> <scratch folder> [solidcraft-cli]

The plate of format/examples/flat-plate.pdf2sc.json, which web/tests/flat-paint.mjs draws. What SolidCraft measures is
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


def without(*names):
    file = example("flat-plate")
    file["dimensions"] = [d for d in file["dimensions"] if d["id"] not in names]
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
    cases = {"the angle": (("d4", "d6"), {}),
             "the length": (("d6", "d10"), {"foot": 80 - math.sqrt(33.94**2 - 24**2)}),
             "both": (("d3", "d6"), {"foot": 80 - 33.94 * math.cos(math.radians(45)),
                                      "right_edge_2": 58 - 14 - 33.94 * math.sin(math.radians(45))})}
    for what, (gone, other) in cases.items():
        r, error = host.run(opened(without(*gone)), BUILD, MEASURE)
        assert error is None, (what, error)
        same(r[2]["bodies"][0], by_hand(**other), what)
    # The formula goes by the angle: at 120 degrees the slope is steeper than the drawn 45.
    steeper = ("parameters.change", {"name": "corner_angle", "expression": "120 deg"})
    r, error = host.run(opened(without("d4", "d6")), BUILD, steeper, MEASURE)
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


def refused(host):
    """A size that is missing, open or does not fit: its name, and no part."""
    def said(words, file):
        r, error = host.run(opened(file), BUILD, MEASURE, LIST)
        assert error is None, (words, error)
        assert r[0]["part"]["can_be_built"] is False and not r[2]["bodies"] and r[3]["count"] == 0, words
        for text in (r[0]["part"]["text"], r[1]["status"]):
            assert text.startswith("The part cannot be built: ") and words in text, (words, text)

    def changed(name, **by):
        file = example("flat-plate")
        next(d for d in file["dimensions"] if d["id"] == name).update(by)
        return file

    said("a corner without a size", without("d9"))
    said("a corner without a size", without("d4", "d6", "d10"))
    said("do not add up", changed("d2", text="15", value=15))
    said("do not add up", changed("d10", text="130°", value=130))
    said("nobody has confirmed (thickness (10 mm))", changed("d11", confirmed=False))
    said("nobody has confirmed (total_width (80 mm))", changed("d8", confirmed=False))


def main(package, scratch, cli="solidcraft-cli"):
    host = Host(cli, pathlib.Path(package).resolve(), pathlib.Path(scratch).resolve())
    for test in (as_drawn, each_size_moves_it, from_the_slope, in_inches, refused):
        test(host)
        print(f"{test.__name__}: ok", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
