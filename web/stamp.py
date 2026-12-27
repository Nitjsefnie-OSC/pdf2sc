"""Gives each file that the built page loads the build's version in its address (`app.js?v=<commit>`), and
writes the version into the page.

GitHub Pages lets a browser keep a file for ten minutes, and each file by itself: after a release a
visitor could get the new page with the old style or the old script. A new address is always a new
file. Taken from our nc2sc (web/stamp.py, Apache-2.0), no packages.
Usage: python3 -I web/stamp.py <built page> <version>
"""

import pathlib
import re
import sys

out, version = pathlib.Path(sys.argv[1]), sys.argv[2]
if not re.fullmatch(r"[0-9A-Za-z._-]+", version):
    sys.exit(f"not a version for an address: {version!r}")
files = sorted(p.name for p in out.iterdir() if p.suffix in {".js", ".mjs", ".css", ".svg", ".bin", ".pdf"})
named = re.compile(r"""(["'`])((?:\./)?(?:%s))\1""" % "|".join(map(re.escape, files)))
seen = set()
# Not the .mjs files: they are pdf.js and stay as they came.
for page in [out / "index.html", out / "send.html", *sorted(out.glob("*.js"))]:
    text = page.read_text(encoding="utf-8")
    seen.update(name.removeprefix("./") for _, name in named.findall(text))
    text = named.sub(rf"\1\2?v={version}\1", text)
    if page.name == "index.html":
        if "commit not known" not in text:
            sys.exit("index.html has no place for the version")
        text = text.replace("commit not known", f"pdf2sc, commit {version}")
    page.write_text(text, encoding="utf-8")
missed = set(files) - seen
if missed:
    sys.exit(f"no file of the page loads {', '.join(sorted(missed))}")
