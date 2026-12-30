#!/usr/bin/env python3
"""Writes the made-up sheets of a pull request as files, for measuring (#328): the small set of tests/sheets (each part
once and each style once, with the seeds of plugin/importer/ci/test_styles.py), and the whole parts of tests/charts/whole.
python3 -I tools/measure/sheets.py <folder> [--pairs 100 3]

`--pairs FIRST COUNT`: also all pairs of part and style in these other looks, for the time of many sheets. A sheet that is
a picture (PNG) is written too; the importer opens only the PDFs. The sheets of the hunt are left in its folder by
tests/hunt/run.py itself. Original code."""

import json
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "plugin/importer/ci"), str(ROOT / "tests/sheets")]
from judge import row_of  # noqa: E402
from make import PARTS, STYLES, fits, small_set, write  # noqa: E402
from test_styles import KNOWN, seed_of  # noqa: E402


def main():
    out = pathlib.Path(sys.argv[1]).resolve()
    known = json.loads(KNOWN.read_text(encoding="utf-8"))
    for part, style in small_set(lambda name: row_of(known, name).get("is") == "question"):
        write(out / "made", part, style, seed_of(part, style))
    if "--pairs" in sys.argv:
        first, count = (int(n) for n in sys.argv[sys.argv.index("--pairs") + 1:][:2])
        for seed in range(first, first + count):
            for style in STYLES:
                for part in PARTS:
                    if fits(part, style):
                        write(out / "pairs", part, style, seed)
    subprocess.run([sys.executable, "-I", str(ROOT / "tests/charts/whole/run.py"), "--make", str(out / "whole")], check=True, stdout=subprocess.DEVNULL)
    for kind in sorted(p for p in out.iterdir() if p.is_dir()):
        print(f"{kind.name}: {len(list(kind.glob('*.pdf')))} PDF, {len(list(kind.glob('*.png')))} PNG")


if __name__ == "__main__":
    main()
