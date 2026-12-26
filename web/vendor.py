"""Puts pdf.js (Mozilla, Apache-2.0, https://mozilla.github.io/pdf.js/) into the built page.

The build downloads one named release from the npm registry, checks its SHA-512 against the value
below, and takes only the named files. Not taken: pdf.sandbox and quickjs (they run the scripts that
a PDF can carry), and the viewer. Fonts, character maps and decoders go into one file, `engine.bin`,
so that the page has all of it before a drawing is opened and asks for nothing afterwards.
Original code, no packages. Usage: python3 -I web/vendor.py <cache folder> <built page>
"""

import base64
import hashlib
import json
import pathlib
import sys
import tarfile
import urllib.request

VERSION = "6.5.438"
URL = f"https://registry.npmjs.org/pdfjs-dist/-/pdfjs-dist-{VERSION}.tgz"
# The registry's own value: npm view pdfjs-dist@6.5.438 dist.integrity
SHA512 = "vg8Pw1x+AFKy4AMDvhuWl5cOYV8d698UoEANoFFhc79hqXDnZQqnOXoxw3HG907WHOg1JYOvLhP756boddFxpA=="
SCRIPTS = {"pdf.min.mjs": "legacy/build/pdf.min.mjs", "pdf.worker.min.mjs": "legacy/build/pdf.worker.min.mjs"}
DATA_FOLDERS = ("cmaps/", "standard_fonts/")
DATA_FILES = ("wasm/jbig2.wasm", "wasm/openjpeg.wasm")
LICENCES = (
    "LICENSE", "cmaps/LICENSE", "standard_fonts/LICENSE_FOXIT", "standard_fonts/LICENSE_LIBERATION",
    "wasm/LICENSE_JBIG2", "wasm/LICENSE_PDFJS_JBIG2", "wasm/LICENSE_OPENJPEG", "wasm/LICENSE_PDFJS_OPENJPEG",
)
MAX_BYTES = 32 * 1024 * 1024


def checksum(data):
    return base64.b64encode(hashlib.sha512(data).digest()).decode()


def archive(cache):
    file = cache / f"pdfjs-dist-{VERSION}.tgz"
    if not file.exists():
        cache.mkdir(parents=True, exist_ok=True)
        with urllib.request.urlopen(URL, timeout=120) as answer:
            data = answer.read(MAX_BYTES + 1)
        if checksum(data) != SHA512:
            sys.exit(f"{URL}: not the file that this build expects (SHA-512)")
        file.write_bytes(data)
    if checksum(file.read_bytes()) != SHA512:
        sys.exit(f"{file.name} in the cache is not the file that this build expects (SHA-512); delete it")
    return file


def pack(files):
    """One file: the length of the index (4 bytes, little-endian), the index as JSON, then the data."""
    index, data = {}, b""
    for name, content in sorted(files.items()):
        index[name] = [len(data), len(content)]
        data += content
    head = json.dumps(index, separators=(",", ":")).encode()
    return len(head).to_bytes(4, "little") + head + data


def main():
    cache, out = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
    with tarfile.open(archive(cache), "r:gz") as tar:
        read = {m.name.removeprefix("package/"): tar.extractfile(m).read() for m in tar if m.isfile()}
    for name, source in SCRIPTS.items():
        (out / name).write_bytes(read[source])
    data = {n: c for n, c in read.items() if n in DATA_FILES or (n.startswith(DATA_FOLDERS) and "LICENSE" not in n)}
    (out / "engine.bin").write_bytes(pack(data))
    parts = [
        f"This page contains files of pdf.js {VERSION} (pdfjs-dist), copyright Mozilla Foundation, unchanged.\n"
        f"Source: {URL}\nSHA-512: {SHA512}\n"
        "Its parts and their licences follow. pdf2sc itself is Apache-2.0, the same text as the first one.\n"
    ]
    parts += [f"\n{'=' * 72}\n{name}\n{'=' * 72}\n{read[name].decode('utf-8', 'replace')}" for name in LICENCES]
    (out / "licences.txt").write_text("".join(parts), encoding="utf-8")


if __name__ == "__main__":
    main()
