"""Draws the 42 made-up sheets of tests/one-or-several (#360) as PDF, and renders 14 of them (one third) as 150 dpi grayscale PNGs from the PDF.
truth.json is authored by hand and never overwritten here.
Provenance: original code, no Python packages; uses tests/drawings/pen.py and pdftoppm/magick for PNG output.
Usage: python3 -I tests/one-or-several/make.py [folder]
"""

import json
import pathlib
import shutil
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import pairs_many  # noqa: E402
import pairs_one  # noqa: E402

SHEETS = {**pairs_one.SHEETS, **pairs_many.SHEETS}


def render_png(pdf_path, png_path):
    """Renders a 150 dpi grayscale PNG from `pdf_path` and packs it compactly."""
    stem = str(png_path.with_suffix(""))
    subprocess.run(
        ["pdftoppm", "-png", "-r", "150", "-gray", "-singlefile", str(pdf_path), stem],
        check=True,
    )
    magick = shutil.which("magick") or shutil.which("convert")
    if magick:
        subprocess.run(
            [magick, str(png_path), "-strip", "-define", "png:compression-level=9", str(png_path)],
            check=True,
        )


def main():
    out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    out.mkdir(parents=True, exist_ok=True)
    truth = json.loads((HERE / "truth.json").read_text(encoding="utf-8"))
    if set(truth) != set(SHEETS):
        raise SystemExit(f"truth.json and SHEETS differ: {set(truth) ^ set(SHEETS)}")
    pdfs = pngs = 0
    for name, draw in sorted(SHEETS.items()):
        pdf_path = out / f"{name}.pdf"
        pdf_path.write_bytes(draw().pdf())
        pdfs += 1
        if truth[name].get("png"):
            render_png(pdf_path, out / f"{name}.png")
            pngs += 1
    print(f"wrote {pdfs} PDFs and {pngs} PNGs into {out}")


if __name__ == "__main__":
    main()
