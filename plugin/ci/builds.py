"""The button "Build the part", on designs that are not empty: python3 -I builds.py <package folder> <scratch folder>

What is there already stays as it is, one Undo takes the part back, a changed parameter changes it, and a size that is
open, missing or wrong ends with its name and without a part. Whether the part is the right one is measured with the
round trip (tools/roundtrip/by_plugin.py). Original code."""
import copy
import json
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from clicks import LIST, MAKE, Host, by_name, example, opened, row, tick  # noqa: E402

BUILD = ("build", {"panel": "pdf2sc", "event": "press", "path": "build", "row": None, "value": None})
MEASURE = ("inspect.measure", {})
UNDO = ("edit.undo", {})
# The part of the example: 64 x 48 x 14 with a hole of 5.5 through it and one of 22 that is 9 deep.
PI = 3.141592653589793
WHOLE = 64 * 48 * 14 - PI * (2.75**2 * 14 + 11**2 * 9)


def part(**drawing):
    file = example("plate-with-lines")
    file["drawing"].update(file_name="own-plate.pdf")
    file["drawing"].update(drawing)
    return file


def bodies(reply):
    return {b["name"]: b for b in reply["bodies"]}


def box(body):
    return [round(b - a, 6) for a, b in zip(body["bbox"]["min"], body["bbox"]["max"])]


def beside_others(host):
    """A body of the same name at the same place, a parameter and a sketch of the person stay as they are."""
    name = "Part from own-plate.pdf"
    before = [("parameters.add", {"name": "mine", "expression": "50 mm"}),
              ("solid.box", {"corner": [-40, -40, -40], "length": "mine", "width": 80, "height": 80, "operation": "new", "body_name": name}), MEASURE]
    r, error = host.run(*before, opened(part()), BUILD, MEASURE, LIST, BUILD, MEASURE, UNDO, MEASURE, LIST)
    assert error is None, error
    old, new = bodies(r[2])[name], bodies(r[5])
    assert "Will be built: a plate of total_width (64 mm)" in r[3]["part"]["text"], r[3]["part"]
    assert set(new) == {name, f"{name} 2"}, set(new)
    assert (new[name]["bbox"], new[name]["volume_mm3"]) == (old["bbox"], old["volume_mm3"]), "another body was changed"
    built = new[f"{name} 2"]
    assert sorted(box(built)) == [14, 48, 64] and abs(built["volume_mm3"] - WHOLE) < 1e-4 * WHOLE, built
    said = r[4]["status"]
    assert "Built from the drawing own-plate.pdf" in said and "one body of 64 x 48 x 14 mm" in said, said
    assert "Compared only by the lines of the drawing: hole_2_depth" in said, said
    sizes = by_name(r[6])
    assert sizes["hole_2_depth"]["expression"] == "9 mm" and "a depth" in sizes["hole_2_depth"]["comment"], sizes
    assert "is built already" in r[7]["status"] and set(bodies(r[8])) == set(new), "it is not built twice"
    assert set(bodies(r[10])) == {name} and list(by_name(r[11])) == ["mine"], "one Undo takes all of it back"


def follows(host):
    """Each size of the part changes it, and only as far as it should."""
    def grown(name, by):
        r, error = host.run(opened(part()), BUILD, ("parameters.change", {"name": name, "expression": by}), MEASURE)
        assert error is None and not r[2].get("errors"), (name, error)
        (one,) = r[3]["bodies"]
        return box(one), one["volume_mm3"]

    assert grown("total_width", "70 mm")[0] == [70, 48, 14]
    size, volume = grown("total_depth", "20 mm")
    assert size == [64, 48, 20] and abs(volume - (64 * 48 * 20 - PI * (2.75**2 * 20 + 11**2 * 9))) < 1, volume
    size, volume = grown("hole_2_depth", "5 mm")
    assert size == [64, 48, 14] and abs(volume - (WHOLE + PI * 11**2 * 4)) < 1, volume
    size, volume = grown("hole_1_diameter", "8 mm")
    assert abs(volume - (WHOLE - PI * (4**2 - 2.75**2) * 14)) < 1, volume


def in_inches(host):
    file = part(unit="inch")
    for d in file["dimensions"]:
        d["unit"] = d["unit"] and "inch"
    r, error = host.run(opened(file), BUILD, MEASURE, LIST)
    assert error is None, error
    (one,) = r[2]["bodies"]
    assert [round(v / 25.4, 6) for v in box(one)] == [64, 48, 14], box(one)
    assert by_name(r[3])["total_width"]["expression"] == "64 in"


def with_parameters_made_before(host):
    r, error = host.run(opened(part()), MAKE, LIST, BUILD, MEASURE, UNDO, MEASURE, LIST)
    assert error is None, error
    assert len(r[4]["bodies"]) == 1 and "made or changed" not in r[3]["status"], r[3]["status"]
    assert not r[6]["bodies"] and r[7]["count"] == r[2]["count"], "the Undo takes back the part, not the sizes"


def in_a_component(host):
    """The part is built in the component that is active, whatever lies at the same place in others."""
    box_of = ("solid.box", {"corner": [-9, -9, -9], "length": 90, "width": 90, "height": 90, "operation": "new", "body_name": "Other"})
    new = ("component.create", {"name": "Mine", "activate": True})
    for steps in ([box_of, new], [new, box_of, ("component.activate.parent", {})]):
        r, error = host.run(*steps, opened(part()), BUILD, MEASURE)
        assert error is None, error
        assert "Built from" in r[-2]["status"] and set(bodies(r[-1])) == {"Other", "Part from own-plate.pdf"}, r[-2]["status"]
        assert round(bodies(r[-1])["Other"]["volume_mm3"]) == 90**3


def open_sizes(host):
    """Not ticked, or another value in the design: nothing is built, and the size has its name."""
    r, error = host.run(opened(part()), tick("d9"), BUILD, MEASURE, LIST)
    assert error is None, error
    assert "total_width" in r[2]["status"] and "not ticked" in r[2]["status"], r[2]["status"]
    assert not r[3]["bodies"] and r[4]["count"] == 0
    r, error = host.run(opened(part()), MAKE, ("parameters.change", {"name": "total_width", "expression": "70 mm"}), opened(part()), BUILD, MEASURE)
    assert error is None, error
    assert row(r[3], "d9")["take"] == "no" and "total_width" in r[4]["status"] and not r[5]["bodies"], r[4]["status"]


def refused(host):
    """What does not fit, is missing or can be understood in two ways, is a question that names the size."""
    def said(words, change):
        file = part()
        change(file, {d["id"]: d for d in file["dimensions"]})
        r, error = host.run(opened(file), BUILD, MEASURE, LIST)
        assert error is None, (words, error)
        assert r[0]["part"]["can_be_built"] is False and not r[2]["bodies"] and r[3]["count"] == 0, words
        for text in (r[0]["part"]["text"], r[1]["status"]):
            assert text.startswith("The part cannot be built: ") and words in text, (words, text)

    def without(*names):
        def change(file, _):
            file["dimensions"] = [d for d in file["dimensions"] if d["id"] not in names]
        return change

    said("does not name its projection", lambda f, _: f["drawing"].update(projection=None))
    said("no lines of the drawing", lambda f, _: f["drawing"].update(lines=None))
    said("nobody has confirmed (length_1 (14 mm))", lambda _, d: d["d1"].update(confirmed=False))
    said("without a place on the drawing (length_1 (14 mm))", lambda _, d: d["d1"].update(points=[]))
    said("nor has a depth (diameter_1 (Ø22 mm))", without("d10"))
    said("nor has a depth (diameter_2 (Ø5.5 mm))", lambda _, d: d["d4"].update(words=None))
    said("a place without a size", without("d8"))
    said("belongs to no hole", lambda _, d: d["d10"].update(belongs_to=None))


def not_like_the_drawing(host):
    """A line of the drawing that the sizes do not explain."""
    file = part()
    file["dimensions"][7].update(text="53", value=53)
    _, error = host.run(opened(file), BUILD)
    assert "Nothing was built" in error and "the size length_6 does not fit the place" in error, error
    file = part()
    for group in file["drawing"]["lines"]:
        if group["dash"] != "none" and group["lines"]:
            group["lines"] = group["lines"][:-1]
    r, error = host.run(opened(file), BUILD)
    if error is None:
        assert r[0]["part"]["can_be_built"] is False, r[1]["status"]
    else:
        assert "Nothing was built" in error and "does not look like the drawing" in error, error


def the_most_lines(host):
    """A drawing with nearly as many lines as a file may hold: the sizes are shown in any case."""
    for dash in ("none", "dash", "chain"):
        for step in (0, 5):
            file = part()
            lines = [[420 + i % 80 * 4.4, 220 + i // 80 * 2.5, 424.4 + i % 80 * 4.4, 220 + i // 80 * 2.5 + step] for i in range(7600)]
            file["drawing"]["lines"].append({"width": 1.42, "dash": dash, "lines": lines, "arcs": []})
            r, error = host.run(opened(file), LIST)
            assert error is None, (dash, error)
            assert len(r[0]["rows"]) == 10 and r[0]["part"]["can_be_built"] is False, (dash, r[0]["part"])


def main(package, scratch, cli="solidcraft-cli"):
    host = Host(cli, pathlib.Path(package).resolve(), pathlib.Path(scratch).resolve())
    for test in (beside_others, follows, in_inches, with_parameters_made_before, in_a_component, open_sizes, refused, not_like_the_drawing, the_most_lines):
        test(host)
        print(f"{test.__name__}: ok", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
