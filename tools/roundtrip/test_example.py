"""The page's own example all the way (#151): python3 test_example.py <package folder> <built page> <empty folder> [chrome]

web/tests/example.mjs opens it in the page, confirms all and saves, with a mouse, a finger and keys. The plugin takes the file that
the page saved, unchanged, and builds the part. It has to have the box, the volume and the holes of web/example.py, and each
size has to change it. Original code."""

import concurrent.futures
import importlib.util
import json
import math
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "plugin/ci"))
from clicks import LIST, Host, opened  # noqa: E402

spec = importlib.util.spec_from_file_location("example", ROOT / "web/example.py")
example = importlib.util.module_from_spec(spec)
spec.loader.exec_module(example)
BUILD, MEASURE, HOLES = ("build", {}), ("inspect.measure", {}), ("inspect.holes", {})


def saved(page, scratch, chrome):
    """What the page saved, once for each way through it; only the random keys of the marks may differ."""
    def go(way):
        subprocess.run(["node", str(ROOT / "web/tests/example.mjs"), page, str(scratch), chrome, f"the example {way}"], check=True)

    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        list(pool.map(go, ("with a mouse", "on a phone", "with keys only")))
    files = [json.loads(p.read_text(encoding="utf-8")) for p in sorted(scratch.glob("*/the example.pdf2sc.json"))]
    assert len(files) == 3, f"{len(files)} files"
    plain = [{**f, "dimensions": [{k: v for k, v in d.items() if k != "key"} for d in f["dimensions"]]} for f in files]
    assert plain[0] == plain[1] == plain[2], "the same file, however a person goes through the page"
    return files[0]


def shape(measured, holes):
    """The box and the volume, and each hole: its place from the left end and from the lower edge, and its diameter."""
    (body,) = measured["bodies"]
    low, high = body["bbox"]["min"], body["bbox"]["max"]
    box = [b - a for a, b in zip(low, high)]
    thin = box.index(min(box))
    across, up = sorted((i for i in range(3) if i != thin), key=lambda i: -box[i])
    places = sorted((h["center"][across] - low[across], h["center"][up] - low[up], h["diameter"]) for h in holes["holes"])
    return [box[across], box[up], box[thin], body["volume_mm3"], *(n for hole in places for n in hole)]


def same(a, b):
    return len(a) == len(b) and all(math.isclose(x, y, rel_tol=1e-6) for x, y in zip(a, b))


def main(package, page, scratch, chrome="google-chrome"):
    scratch = pathlib.Path(scratch).resolve()
    file = saved(page, scratch / "page", chrome)
    (scratch / "host").mkdir()
    host = Host("solidcraft-cli", pathlib.Path(package).resolve(), scratch / "host")
    r, error = host.run(opened(file), BUILD, MEASURE, HOLES, LIST)
    assert error is None, error
    said = r[0]["part"]["text"]
    assert not any(words in said for words in ("cannot be built", "Assumed", "Not built")), said
    assert len(r[2]["bodies"]) == 1, r[1]["status"]
    built = shape(r[2], r[3])
    right = [example.LONG, example.WIDE, example.THICK, example.volume(), *(n for x, y in sorted(example.HOLES) for n in (x, y, example.HOLE))]
    assert same(built, right), (built, right)
    sizes = r[4]["parameters"]
    assert len(sizes) == len(file["dimensions"]), sizes
    for p in sizes:
        r, error = host.run(opened(file), BUILD, ("parameters.change", {"name": p["name"], "expression": f"({p['expression']}) * 1.01"}), MEASURE, HOLES)
        assert error is None and not r[2].get("errors"), (p["name"], error, r[2:])
        assert not same(shape(r[3], r[4]), built), f"{p['name']} changes nothing"
    print(f"the example: built from the page's own file, {example.LONG} x {example.WIDE} x {example.THICK} mm, {built[3]:.3f} mm3, "
          f"{len(example.HOLES)} holes at their places; each of its {len(sizes)} sizes changes it")


if __name__ == "__main__":
    main(*sys.argv[1:])
