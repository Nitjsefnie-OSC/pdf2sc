"""Writes the cases for `solidcraft-cli plugin test`, each with the file that SolidCraft opens: python3 -I cases.py <out>.

The drawings are those of this repository; the files that have to be refused are made here. Original code."""

import json
import pathlib
import shutil
import sys

TESTS = pathlib.Path(__file__).resolve().parents[2] / "tests"
OPEN = "The drawing is open. No part is built yet."
DRAWINGS = {"plate": "drawings/01-plate.pdf", "crowded": "drawings/12-crowded.pdf", "shop-sheet": "drawings/15-shop-sheet.pdf",
            "old-gear": "old-us-sheets/49-spur-gear/clean.pdf"}


def pdf(content, count=1, trailer=b""):
    """A PDF whose pages all show this content."""
    kids = b" ".join(b"%d 0 R" % (4 + i) for i in range(count))
    objects = [b"<< /Type /Catalog /Pages 2 0 R >>", b"<< /Type /Pages /Kids [%s] /Count %d >>" % (kids, count),
               b"<< /Length %d >>\nstream\n%s\nendstream" % (len(content), content)]
    objects += [b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 600 400] /Contents 3 0 R /Resources << >> >>"] * count
    out, places = b"%PDF-1.7\n", []
    for i, body in enumerate(objects, 1):
        places.append(len(out))
        out += b"%d 0 obj\n%s\nendobj\n" % (i, body)
    table = b"".join(b"%010d 00000 n \n" % p for p in places)
    size = len(objects) + 1
    return out + b"xref\n0 %d\n0000000000 65535 f \n%strailer\n<< /Size %d /Root 1 0 R %s >>\nstartxref\n%d\n%%%%EOF\n" % (
        size, table, size, trailer, len(out))


LOCK = b"/ID [<00> <00>] /Encrypt << /Filter /Standard /V 1 /R 2 /P -4 /O <%s> /U <%s> >>" % (b"00" * 32, b"00" * 32)
LINE = b"100 100 m 300 100 l S"
REFUSED = {  # what the sentence has in it
    "no-pdf": (b"60 x 40 x 8\n", "it is damaged, or it is no PDF file"),
    "password": (pdf(LINE, trailer=LOCK), "protected with a password"),
    "scan": (pdf(b"q 600 0 0 400 0 0 cm BI /W 1 /H 1 /CS /G /BPC 8 ID a\nEI Q"), "a scan or a photo"),
    "empty": (pdf(b""), "no lines on the page"),
}


def main(out):
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)

    def case(name, expect):
        text = json.dumps({"entry": "drawing", "file": f"{name}.pdf", "expect": expect}, indent=1)
        (out / f"{name}.json").write_text(text + "\n", encoding="utf-8")

    def opened(summary):
        return {"reply": {"bodies": 0, "loss_report": {"summary": summary, "items": []}}}

    for name, file in DRAWINGS.items():
        shutil.copyfile(TESTS / file, out / f"{name}.pdf")
        case(name, opened(OPEN))
    (out / "three-pages.pdf").write_bytes(pdf(LINE, count=3))
    case("three-pages", opened("Page 1 of 3 is open. No part is built yet."))
    for name, (data, words) in REFUSED.items():
        (out / f"{name}.pdf").write_bytes(data)
        case(name, {"error": "unsupported", "message": words})


if __name__ == "__main__":
    main(*sys.argv[1:])
