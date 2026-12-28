"""For test_import.py (#201): a bore that only the view of the end shows goes through and is asked about, and stays out when a note
speaks of a depth; and the first parameter of each design names the unit. By itself it writes the sheets for the tests of
the page: python3 -I only_end.py <folder>. Original code."""

import json
import math
import pathlib
import sys
import zipfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from sheets import DIA, block, box, rod, sheet  # noqa: E402

UNIT = "drawing_unit"
CHECK = "check this: "


def ring(note=None, beside=None):
    """60 across and 8 long, with a bore of 40. No line is hidden, and nothing but the note says how deep the bore is. `beside`: how
    far the note stands from the number of the bore, in points; none: below the views."""
    s = sheet("RING").view(150, 260)
    box(s, 8, 60)
    s.line(*s.at(-4, 30), *s.at(12, 30), 0.25, "10 2 2 2")
    s.across((0, 0), (8, 0), -34, "8", 8, narrow=True)
    s.across((0, 0), (0, 60), 34, f"{DIA}60", 60, kind="diameter")
    s.view(470, 260)
    s.hole(30, 30, 60)
    s.hole(30, 30, 40, centre=False)
    x, y = s.leader(30, 30, 20, 40, 60, f"{DIA}40", 40)
    if note:
        s.text(*((x + beside[0], y + beside[1]) if beside else (40, 80)), note)
    return s, rod(60, 8) - rod(40, 8)


def goes_through(host, scratch, measure, sizes):
    def opened(name, *note):
        s, volume = ring(*note)
        path = scratch / f"{name}.pdf"
        path.write_bytes(s.pdf())
        reply, (measured, listed) = host.open(path, measure, sizes)
        return volume, measured["bodies"], [i["title"] for i in reply["loss_report"]["items"]], listed["parameters"]

    volume, bodies, rows, listed = opened("ring")
    assert len(bodies) == 1 and math.isclose(bodies[0]["volume_mm3"], volume, rel_tol=1e-6), (bodies, volume, rows)
    assert [r for r in rows if "does it go through?" in r and "40" in r], rows
    marked = [p["value"] for p in listed if p["comment"].startswith(CHECK) and p["name"] != UNIT]
    assert marked == [40], listed
    for i, (note, beside) in enumerate((n, b) for n in ("BORE DEPTH 5", "BLIND", "5 TIEF") for b in (None, (0, 14), (0, -14), (30, 0))):
        _, bodies, rows, _ = opened(f"ring-with-a-depth-{i}", note, beside)
        assert not bodies and rows[0].startswith("No part: "), (note, beside, rows)
        assert beside or rows[0] == "No part: the depth of one hole was not found.", rows
    print(f"a ring whose side view shows no bore: {volume:.3f} mm3 and one question; with a depth in a note there is no part", flush=True)


def without_unit(name, listed, word=None, sure=None):
    """The sizes. The parameter before them names the unit, and says so when nobody did."""
    first, *sizes = listed["parameters"]
    assert first["name"] == UNIT and all(p["name"] != UNIT for p in sizes), (name, listed)
    assert word in (None, first["text"]), (name, first)
    assert sure in (None, not first["comment"].startswith(CHECK)), (name, first)
    return sizes


def in_the_file(path):
    """(its word, its note) in a saved design, where it is a text and has the star that puts it first."""
    with zipfile.ZipFile(path) as parts:
        design = json.loads(parts.read("document.json"))
    (one,) = design["text_params"]
    assert design["favorites"] == [one["name"]] and one["name"].startswith(UNIT), (path.name, design["favorites"], one)
    return one["text"], one["comment"]


if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, drawn in (("ring", ring()), ("ring-noted", ring("BORE DEPTH 5")), ("block-no-depth", block(""))):
        (out / f"{name}.pdf").write_bytes(drawn[0].pdf())
