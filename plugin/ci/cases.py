"""Writes the cases for `solidcraft-cli plugin test`, one file each: python3 -I cases.py <cases.json> <out>.

A text {"$example": "plate"} becomes the text of format/examples/plate.pdf2sc.json, so that the plugin
is tested with the files that the format's own checker holds right. {"$root": "/"} becomes the root folder of this system,
which is C:\\ or the like on Windows: there "/" alone is no absolute path. Original code."""
import json
import pathlib
import sys

EXAMPLES = pathlib.Path(__file__).resolve().parents[2] / "format" / "examples"


def filled(value):
    if isinstance(value, dict):
        if set(value) == {"$example"}:
            return (EXAMPLES / f"{value['$example']}.pdf2sc.json").read_text(encoding="utf-8")
        if set(value) == {"$root"}:
            return str(pathlib.Path(value["$root"]).resolve())
        return {k: filled(v) for k, v in value.items()}
    return [filled(v) for v in value] if isinstance(value, list) else value


def main(source, out):
    cases = json.loads(pathlib.Path(source).read_text(encoding="utf-8"))
    for name, case in cases.items():
        text = json.dumps(filled(case), indent=1)
        (pathlib.Path(out) / f"{name}.json").write_text(text, encoding="utf-8")


if __name__ == "__main__":
    main(*sys.argv[1:])
