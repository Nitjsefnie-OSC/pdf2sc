"""Drawings that SolidCraft opens with the importer, as a drop on its window does (#168), without a window:
python3 test_import.py <package folder> <empty folder> [solidcraft-cli]

Each part has to have the volume of school arithmetic (sheets.py, tests/drawings/shop.py), the box, one body and no error; each
of its sizes has to be a parameter that changes it; as many are marked "check this" as the report says. Each other drawing of
tests/ has to show its sheet, no part, and the reason in tests/samples.json. Original code."""

import json
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(ROOT / "plugin/ci"), str(ROOT / "tests/drawings"), str(HERE)]
import shop  # noqa: E402
from clicks import LIST, Host  # noqa: E402
from sheets import SHEETS  # noqa: E402

MEASURE = ("inspect.measure", {})
MARK = "check this: "
INCH = 25.4
SHOP = "drawings/15-shop-sheet.pdf"
SHOP_BOX = [n * INCH for n in (shop.WIDE, shop.TOP + shop.ROUND, shop.DEEP)]


class Importer(Host):
    """An installed copy of the importer, in a folder of its own."""

    def __init__(self, cli, package, scratch):
        self.cli, self.scratch, self.n = cli, scratch, 0
        self.plugins = scratch / "plugins"
        self.plugins.mkdir(parents=True)
        plugin = scratch / "package" / package.name
        plugin.mkdir(parents=True)
        for name in ("pdf2sc-open.wasm", "plugin.json"):
            (plugin / name).write_bytes((package / name).read_bytes())
        zipped = scratch / "pdf2sc-open.zip"
        subprocess.run([sys.executable, "-m", "zipfile", "-c", str(zipped), str(plugin)], check=True)
        seen = self.exec("plugin.install", {"path": str(zipped), "dry_run": True})
        done = self.exec("plugin.install", {"path": str(zipped), "approval": seen["approval"], "archive": seen["archive"], "approve": {}})
        assert done["installed"] is True, done

    def open(self, path, *steps, **options):
        """(the reply of the import, those of the steps after it)"""
        ask = {"path": str(path)}
        if options:
            ask["options"] = options
        r, error = self.run(("file.import", ask), *steps)
        assert error is None, (path.name, error)
        return r[0], r[1:]


def volume_and_box(name, measured):
    assert len(measured["bodies"]) == 1, (name, measured)
    (body,) = measured["bodies"]
    return body["volume_mm3"], sorted(b - a for a, b in zip(body["bbox"]["min"], body["bbox"]["max"]))


def near(a, b):
    return abs(a - b) <= 1e-6 * abs(b)


def is_built(host, name, path, volume, box):
    reply, (measured, listed) = host.open(path, MEASURE, LIST)
    report = reply["loss_report"]
    assert not reply.get("errors"), (name, reply)
    assert report["summary"].startswith("The part is built, and nobody has checked it yet."), (name, report)
    got, its = volume_and_box(name, measured)
    assert near(got, volume), (name, got, volume)
    assert all(near(a, b) for a, b in zip(its, sorted(box))), (name, its, box)
    sizes = listed["parameters"]
    marked = sum(p["comment"].startswith(MARK) for p in sizes)
    assert (f"{marked} of its {len(sizes)} sizes" in report["summary"]) == (marked > 0), (name, report, marked)
    for p in sizes:
        change = ("parameters.change", {"name": p["name"], "expression": f"({p['expression']}) * 1.004"})
        _, (changed, after) = host.open(path, change, MEASURE)
        assert not changed.get("errors"), (name, p["name"], changed)
        now, other = volume_and_box(name, after)
        assert not near(now, got) or not all(near(a, b) for a, b in zip(other, its)), f"{name}: {p['name']} changes nothing"
    print(f"{name}: built, {got:.3f} mm3 as by school arithmetic, {len(sizes)} sizes that change it, {marked} to check", flush=True)
    return len(sizes)


def is_refused(host, name, why):
    reply, (measured, listed) = host.open(ROOT / "tests" / name, MEASURE, LIST)
    said = reply["loss_report"]["summary"]
    assert said.endswith(f" is open. No part is built: {why}."), (name, said)
    assert not measured["bodies"] and not listed["parameters"], name
    print(f"{name}: {said}", flush=True)


def review_first(host, name, path, needed):
    """All sizes, and no part."""
    reply, (measured, listed) = host.open(path, MEASURE, LIST, then="Review first")
    sizes, said = listed["parameters"], reply["loss_report"]["summary"]
    assert not measured["bodies"] and len(sizes) >= needed, (name, sizes)
    assert f"its {len(sizes)} sizes are in Parameters" in said, (name, said)
    print(f"{name}, review first: {len(sizes)} sizes and no part", flush=True)


def main(package, scratch, cli="solidcraft-cli"):
    scratch = pathlib.Path(scratch).resolve()
    host = Importer(cli, pathlib.Path(package).resolve(), scratch / "host")
    for name, draw in SHEETS.items():
        sheet, volume, box = draw()
        path = scratch / f"{name}.pdf"
        path.write_bytes(sheet.pdf())
        review_first(host, name, path, is_built(host, name, path, volume, box))
    samples = json.loads((HERE.parent / "tests/samples.json").read_text(encoding="utf-8"))
    there = {p.relative_to(ROOT / "tests").as_posix() for p in (ROOT / "tests").rglob("*.pdf")}
    assert there == set(samples), there ^ set(samples)
    for name, why in samples.items():
        if why is None:
            assert name == SHOP, f"{name}: its volume is not known here"
            path = ROOT / "tests" / name
            review_first(host, name, path, is_built(host, name, path, shop.volume(0.089) * INCH**3, SHOP_BOX))
        else:
            is_refused(host, name, why)


if __name__ == "__main__":
    main(*sys.argv[1:])
