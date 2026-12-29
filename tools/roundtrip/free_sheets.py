#!/usr/bin/env python3
"""Free drawings of other people that have a 3D model of the same part (#115): each is opened by the importer without an
answer, as SolidCraft does it, and what comes is compared with the model. free-sheets.json has the source, the licence, the
sum of each file, and the volume and the box of each model as solidcraft-cli measures them. The files are fetched from their
sources and stay outside of the repository. Original code.
Usage: python3 tools/roundtrip/free_sheets.py <package folder pdf2sc-open> <folder for the files>
It ends with an error only for a part that is wrong and asks about nothing, or for a file that is another one."""

import concurrent.futures
import hashlib
import io
import json
import pathlib
import sys
import tempfile
import urllib.parse
import urllib.request
import zipfile

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
LIST = pathlib.Path(__file__).with_name("free-sheets.json")
SHARE, LENGTH = 1e-3, 0.05  # of the volume, and mm of the box: what the rounding of the sizes on a sheet can make
MOST = 20_000_000  # bytes of one file
MEASURE = ("inspect.measure", {})
sys.path[:0] = [str(ROOT / "scripts")]
from download import download  # noqa: E402


class Ask(urllib.request.Request):
    """An address, with a name of our own: nist.gov refuses the one that Python gives."""

    def __init__(self, url):
        super().__init__(url, headers={"User-Agent": "free-sheets/1.0"})

    def __str__(self):
        return self.full_url


def checked(data, right, name):
    if hashlib.sha256(data).hexdigest() != right:
        sys.exit(f"{name}: the source has another file now, or it did not come whole")
    return data


def fetch(kept, folder):
    """{name in the list: path}. A file that is there already is not fetched again; each one is checked."""
    paths, zips = {}, {}
    for s in kept["sheets"]:
        source = kept["sources"][s["source"]]
        for kind in ("drawing", "model"):
            name, right = s[kind], s[f"{kind}_sha256"]
            path = paths[name] = folder / f"{s['source']}-{pathlib.PurePosixPath(name).name}"
            if path.exists():
                checked(path.read_bytes(), right, path.name)
                continue
            if "zip" in source:
                if source["zip"] not in zips:
                    zips[source["zip"]] = checked(download(Ask(source["zip"]), MOST), source["sha256"], source["zip"])
                with zipfile.ZipFile(io.BytesIO(zips[source["zip"]])) as z:
                    data = z.read(source["files"] + name)
            else:
                data = download(Ask(source["files"] + urllib.parse.quote(name)), MOST)
            path.write_bytes(checked(data, right, name))
    return paths


def is_like(body, sheet):
    """The volume and the box of the model. A part that differs in less, such as by a mirrored hole, is not seen."""
    low, high = body["bbox"]["min"], body["bbox"]["max"]
    box = sorted(b - a for a, b in zip(low, high))
    volume = sheet["volume_mm3"]
    return abs(body["volume_mm3"] - volume) <= SHARE * volume and all(abs(a - b) <= LENGTH for a, b in zip(box, sheet["box_mm"]))


def verdict(sheet, bodies, report):
    """(right, asked, wrong or refused, why): `asked` is a wrong part that has sizes to check."""
    rows = report.get("items", [])
    if not bodies:
        return "refused", rows[0]["title"] if rows else "no reason is given"
    marks = sum(r["code"] == "check" for r in rows)
    if len(bodies) == 1 and is_like(bodies[0], sheet):
        return "right", f"{marks} sizes to check"
    got = ", ".join(f"{b['volume_mm3']:.3f}" for b in bodies)
    return "asked" if marks else "wrong", f"{got} mm3 and not {sheet['volume_mm3']}, {marks} sizes to check"


def look(sheet, paths, package, scratch):
    from cad import run
    from test_import import Importer

    (model,) = run([MEASURE], start=paths[sheet["model"]])[0]["bodies"]
    # The list has three decimals.
    if abs(model["volume_mm3"] - sheet["volume_mm3"]) > 1e-3 + 1e-6 * sheet["volume_mm3"] or not is_like(model, sheet):
        sys.exit(f"{sheet['model']}: the model is not measured as in the list: {model['volume_mm3']}")
    host = Importer("solidcraft-cli", package, scratch)
    replies, error = host.run(("file.import", {"path": str(paths[sheet["drawing"]])}), MEASURE)
    if error:
        # The importer says no in one sentence; anything else is a fault of the test.
        said = json.loads(error[: error.rindex("}") + 1])["error"] if error.startswith("{") else error
        if "pdf2sc does not support" not in said:
            sys.exit(f"{sheet['drawing']}: {said}")
        return "refused", said
    return verdict(sheet, replies[1]["bodies"], replies[0]["loss_report"])


def table(sheets, found):
    out = [f"{word:8} {s['source']}, {pathlib.PurePosixPath(s['drawing']).name}, {s['what']}: {why}" for s, (word, why) in zip(sheets, found)]
    count = {word: sum(f[0] == word for f in found) for word in ("right", "refused", "asked", "wrong")}
    return "\n".join([*out, f"{count['right']} of {len(sheets)} come out right, {count['refused']} are refused, "
                      f"{count['asked']} are wrong and ask, {count['wrong']} are wrong without a mark"]), count["wrong"]


def main(package, folder):
    sys.path[:0] = [str(ROOT / "plugin/importer/ci")]
    package, folder = pathlib.Path(package).resolve(), pathlib.Path(folder).resolve()
    if folder.is_relative_to(ROOT) and not folder.is_relative_to(ROOT / "target"):
        sys.exit("the folder must lie outside of the repository, or in its target/")
    folder.mkdir(parents=True, exist_ok=True)
    kept = json.loads(LIST.read_text(encoding="utf-8"))
    paths, sheets = fetch(kept, folder), kept["sheets"]
    with tempfile.TemporaryDirectory(prefix="free-sheets-") as scratch, concurrent.futures.ThreadPoolExecutor(4) as pool:
        jobs = [pool.submit(look, s, paths, package, pathlib.Path(scratch) / str(i)) for i, s in enumerate(sheets)]
        said, wrong = table(sheets, [j.result() for j in jobs])
    print(said)
    return 1 if wrong else 0


if __name__ == "__main__":
    if len(sys.argv) != 3:
        sys.exit(__doc__)
    sys.exit(main(*sys.argv[1:]))
