"""The same part on each system (#130), from the packed file and one saved sheet, through solidcraft-cli without a window:

python3 -I systems.py write <package folder> <empty folder> <folder for the result>     on Linux: what the others have to get
python3 -I systems.py compare <package folder> <empty folder> <folder with that result>  on Windows and macOS

All folders and files here have spaces and letters such as ä and 日 in their names, the sheet has the line ends of Unix and
of Windows, and the design that Linux saved is opened and changed on the other system. Original code."""

import json
import math
import pathlib
import platform
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "plugin/ci"), str(ROOT / "tools/roundtrip")]
from clicks import LIST, Host  # noqa: E402
from test_sheet import BUILD, DRILL, HOLES, LISTED, MEASURE, has_its_holes, is_the_part, the_one  # noqa: E402

NAME = "Träger 日本 no 1.pdf2sc.json"
OTHER_DRILL = ("parameters.change", {"name": DRILL, "expression": ".0935 in"})
NEAR = 1e-9  # of a number, or of a mm: processors may round the last digits in another way


def farthest(a, b, at=""):
    """(how far the numbers of two replies are apart at most, where); everything that is no number has to be equal."""
    if isinstance(a, dict) and isinstance(b, dict):
        assert a.keys() == b.keys(), f"{at}: {sorted(a)} and {sorted(b)}"
        return max((farthest(a[k], b[k], f"{at}/{k}") for k in a), default=(0, at))
    if isinstance(a, list) and isinstance(b, list):
        assert len(a) == len(b), f"{at}: {len(a)} and {len(b)} entries"
        return max((farthest(x, y, f"{at}/{i}") for i, (x, y) in enumerate(zip(a, b))), default=(0, at))
    if all(isinstance(x, (int, float)) and not isinstance(x, bool) for x in (a, b)):
        return abs(a - b) / max(1, abs(a), abs(b)), at
    assert type(a) is type(b) and a == b, f"{at}: {a!r} and {b!r}"
    return 0, at


def build(host, folder, text):
    """The sheet as a file in a folder, its part, and the part again with another drill."""
    (folder / NAME).write_bytes(text)
    r, error = host.run(("open", {"folder": str(folder), "file": NAME}), BUILD, MEASURE, HOLES, LIST,
                        ("file.save", {"path": str(folder / "Entwurf ä 日.sc")}), OTHER_DRILL, MEASURE)
    assert error is None, error
    assert r[0]["status"].startswith(f"Opened {NAME}"), r[0]["status"]
    body = the_one(r[2], r[1]["status"])
    is_the_part(body, LISTED)
    has_its_holes(r[3], body, LISTED)
    assert not r[6].get("errors"), r[6]
    is_the_part(the_one(r[7], "with another drill"), 0.0935)
    return {"said before": r[0]["part"]["text"], "said after": r[1]["status"], "part": r[2], "holes": r[3], "parameters": r[4],
            "with another drill": r[7]}


def main(what, package, scratch, results):
    assert what in ("write", "compare"), __doc__
    package, results = pathlib.Path(package).resolve(), pathlib.Path(results).resolve()
    here = pathlib.Path(scratch).resolve() / "Zeichnungen für 日本 (neu)"
    folder = here / "Teile & Maße"
    folder.mkdir(parents=True)
    host = Host("solidcraft-cli", package, here / "Wirt ö", folder)
    unix = (ROOT / "format/examples/shop-sheet.pdf2sc.json").read_bytes().replace(b"\r\n", b"\n")
    got = build(host, folder, unix)
    assert build(host, folder, unix.replace(b"\n", b"\r\n")) == got, "the line ends change something"
    design = folder / "Entwurf ä 日.sc"
    if what == "write":
        results.mkdir(parents=True, exist_ok=True)
        (results / "part.json").write_text(json.dumps(got, indent=1), encoding="utf-8")
        (results / "design.sc").write_bytes(design.read_bytes())
        print(f"the part of {platform.system()} {platform.machine()} is written")
        return
    linux = json.loads((results / "part.json").read_text(encoding="utf-8"))
    far, where = farthest(linux, got)
    assert far <= NEAR, f"another part than on Linux: {where} is {far:.3g} apart"
    print(f"the same part as on Linux: no number is more than {far:.2g} apart{f' ({where})' if far else ''}")
    # The design of Linux: the file has the name that people give it, and the part still follows its parameter.
    design.write_bytes((results / "design.sc").read_bytes())
    r, error = host.run(("doc.open", {"path": str(design)}), MEASURE, LIST, OTHER_DRILL, MEASURE)
    assert error is None, error
    for a, b in ((linux["part"], r[1]), (linux["parameters"], r[2]), (linux["with another drill"], r[4])):
        far, where = farthest(a, b)
        assert far <= NEAR, f"the design of Linux is another one here: {where} is {far:.3g} apart"
    print("the design that Linux saved opens here with the same part, and its drill can be changed")


if __name__ == "__main__":
    assert farthest({"a": [1.0, "x"]}, {"a": [1.0, "x"]})[0] == 0 and math.isclose(farthest([2.0], [2.1])[0], 0.1 / 2.1)
    main(*sys.argv[1:])
