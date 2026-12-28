"""What the page says before the save is what the plugin says of the saved file (#152): python3 test_said.py <package folder>
<built page> <empty folder> [chrome]

web/tests/said.mjs opens the five drawings of the issue in the page, confirms all sizes, notes what step 3 says about the part,
and saves. The plugin opens each file unchanged in SolidCraft. Both have to give the same reason, and the part that both say can
be built is built. Original code."""

import concurrent.futures
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "plugin/ci"))
from clicks import Host, opened  # noqa: E402

# The test in said.mjs, and the reason; None: it is built.
FIVE = {
    "said of a plate with one view": "only one view.",
    "said of a bracket that lacks a size": "a place without a size (the front view, about 4 in from its upper end).",
    "said of a hole without a depth": "a circle that is neither THRU nor has a depth (",
    "said of a drawing that lies askew": "a drawing that does not lie straight (it is turned by -1.2 degrees).",
    "said of a shop sheet": None,
}


def from_page(page, scratch, chrome):
    """{test: (the file, the words)}"""
    def go(name):
        subprocess.run(["node", str(ROOT / "web/tests/said.mjs"), page, str(scratch), chrome, name], check=True)
        folder = scratch / name.replace(" ", "-")
        (saved,) = folder.glob("*.pdf2sc.json")  # it is called after the drawing
        read = [json.loads(f.read_text(encoding="utf-8")) for f in (saved, folder / "said.json")]
        return name, (read[0], read[1]["text"])

    with concurrent.futures.ThreadPoolExecutor(3) as pool:
        return dict(pool.map(go, FIVE))


def same(host, file, said, reason):
    r, error = host.run(opened(file), ("build", {}), ("inspect.measure", {}))
    assert error is None, error
    part, bodies = r[0]["part"], r[2]["bodies"]
    if reason is None:
        assert said.startswith("The SolidCraft plugin can build this part."), said
        assert part["can_be_built"] is True and len(bodies) == 1, (part, r[1]["status"])
    else:
        assert said.startswith(f"The SolidCraft plugin cannot build this part: {reason}"), said
        assert part["text"].startswith(f"The part cannot be built: {reason}"), part["text"]
        assert part["can_be_built"] is False and not bodies, part


def main(package, page, scratch, chrome="google-chrome"):
    scratch = pathlib.Path(scratch).resolve()
    all_said = from_page(page, scratch / "page", chrome)
    (scratch / "host").mkdir()
    host = Host("solidcraft-cli", pathlib.Path(package).resolve(), scratch / "host")
    for name, reason in FIVE.items():
        same(host, *all_said[name], reason)
        print(f"{name}: the page and the plugin say the same: {reason or 'it is built'}")


if __name__ == "__main__":
    main(*sys.argv[1:])
