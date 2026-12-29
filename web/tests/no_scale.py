"""The plate and the bracket of tests/drawings with NOT TO SCALE on the sheet, for make.mjs and passed-over.mjs: nothing is measured
there, so the page asks for each place (#201). Usage: python3 -I web/tests/no_scale.py <folder>. Original code."""

import importlib.util
import pathlib
import sys

sys.dont_write_bytecode = True
PATH = pathlib.Path(__file__).resolve().parents[2] / "tests/drawings/make.py"
sys.path.insert(0, str(PATH.parent))
spec = importlib.util.spec_from_file_location("make", PATH)
make = importlib.util.module_from_spec(spec)
spec.loader.exec_module(make)

out = pathlib.Path(sys.argv[1])
out.mkdir(parents=True, exist_ok=True)
for draw in (make.plate, make.bracket):
    sheet = draw()
    sheet.text(60, sheet.height - 60, "NOT TO SCALE")
    (out / f"no-scale-{draw.__name__}.pdf").write_bytes(sheet.pdf())
