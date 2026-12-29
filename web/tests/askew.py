"""Draws a sheet for the tests of the page: a made-up cover plate in two views at full size, on an A4 page that
lies 1.2 degrees askew, as a scan often does. The tests straighten it and mark it by hand (hands.mjs). It is no real part and no copy of a drawing. The PDF is
written by hand after the public specification (ISO 32000-1), without packages. Original code.
Usage: python3 -I web/tests/askew.py <file.pdf>
"""

import math
import pathlib
import sys

MM = 72 / 25.4
ASKEW = 1.2  # degrees clockwise
X, Y = 125, 235  # lower left corner of the front view on the page
SIDE = 575  # left edge of the side view
out = []


def at(x, y):
    """Millimeters on the plate to points on the page."""
    return X + x * MM, Y + y * MM


def line(x1, y1, x2, y2, width=0.7, dash=""):
    out.append(f"{width} w [{dash}] 0 d {x1:.2f} {y1:.2f} m {x2:.2f} {y2:.2f} l S")


def arc(x, y, r, start, end, width=1.4):
    """A circle's arc from Bezier curves of at most 90 degrees."""
    n = max(1, math.ceil((end - start) / 90))
    step = math.radians((end - start) / n)
    k = 4 / 3 * math.tan(step / 4) * r
    a = math.radians(start)
    path = f"{width} w [] 0 d {x + r * math.cos(a):.2f} {y + r * math.sin(a):.2f} m"
    for _ in range(n):
        b = a + step
        p = (x + r * math.cos(a) - k * math.sin(a), y + r * math.sin(a) + k * math.cos(a),
             x + r * math.cos(b) + k * math.sin(b), y + r * math.sin(b) - k * math.cos(b), x + r * math.cos(b), y + r * math.sin(b))
        path += " " + " ".join(f"{v:.2f}" for v in p) + " c"
        a = b
    out.append(path + " S")


def text(x, y, words, size=11, upright=False):
    """`words` as in a PDF string: \\330 is the diameter sign, \\261 is plus-minus."""
    turn = "0 1 -1 0" if upright else "1 0 0 1"
    out.append(f"BT /F1 {size} Tf {turn} {x:.2f} {y:.2f} Tm ({words}) Tj ET")


def arrow(x, y, angle):
    a = math.radians(angle)
    tips = [(x - 8 * math.cos(a + s), y - 8 * math.sin(a + s)) for s in (0.18, -0.18)]
    out.append(f"{x:.2f} {y:.2f} m " + " ".join(f"{u:.2f} {v:.2f} l" for u, v in tips) + " f")


def across(x1, x2, y, words, edge):
    """A dimension from x1 to x2 at the height y; its thin lines start at the edge."""
    for x in (x1, x2):
        line(x, edge, x, y + (4 if y > edge else -4), 0.4)
    line(x1, y, x2, y, 0.4)
    arrow(x1, y, 180)
    arrow(x2, y, 0)
    text((x1 + x2) / 2 - 3 * len(words), y + 4, words)


def leader(x, y, angle, to_x, to_y, words):
    line(x, y, to_x, to_y, 0.4)
    arrow(x, y, angle)
    text(to_x + 3, to_y - 3, words)


def plate():
    (left, low), (right, high) = at(0, 0), at(120, 80)
    r = 8 * MM
    for y in (low, high):
        line(left + r, y, right - r, y, 1.4)
    for x in (left, right):
        line(x, low + r, x, high - r, 1.4)
    for x, y, start in ((right - r, high - r, 0), (left + r, high - r, 90), (left + r, low + r, 180), (right - r, low + r, 270)):
        arc(x, y, r, start, start + 90)
    for hole in ((15, 15), (105, 15), (15, 65), (105, 65)):
        x, y = at(*hole)
        arc(x, y, 4.5 * MM, 0, 360)
        line(x - 19, y, x + 19, y, 0.4, "8 2 2 2")
        line(x, y - 19, x, y + 19, 0.4, "8 2 2 2")
    x, y = at(60, 40)
    arc(x, y, 15 * MM, 0, 360)
    line(x - 55, y, x + 55, y, 0.4, "8 2 2 2")
    line(x, y - 55, x, y + 55, 0.4, "8 2 2 2")

    across(left, right, low - 55, "120", low)
    across(at(15, 0)[0], at(105, 0)[0], high + 28, "90", at(0, 65)[1] + 19)
    for y in (low, high):
        line(left, y, left - 44, y, 0.4)
    line(left - 40, low, left - 40, high, 0.4)
    arrow(left - 40, low, 270)
    arrow(left - 40, high, 90)
    text(left - 45, (low + high) / 2 - 6, "80", upright=True)
    a = math.radians(45)
    leader(x + 15 * MM * math.cos(a), at(0, 40)[1] + 15 * MM * math.sin(a), 225, x + 72, at(0, 40)[1] + 62, "\\330 30")
    leader(at(105, 15)[0] + 4.5 * MM * math.cos(a), at(105, 15)[1] - 4.5 * MM * math.sin(a), 135, right + 22, low - 26, "4 HOLES \\330 9")
    leader(right - r + r * math.cos(a), high - r + r * math.sin(a), 225, right + 16, high + 18, "R 8")

    end = SIDE + 10 * MM
    out.append(f"1.4 w [] 0 d {SIDE} {low:.2f} {10 * MM:.2f} {high - low:.2f} re S")
    for v in (25, 55, 10.5, 19.5, 60.5, 69.5):
        line(SIDE, at(0, v)[1], end, at(0, v)[1], 0.7, "5 3")
    across(SIDE, end, high + 28, "", high)
    text(end + 8, high + 24, "10 \\2610.1")


def title():
    out.append("1 w [] 0 d 24 24 794 547 re S 548 24 270 92 re S")
    for y in (47, 70, 93):
        line(548, y, 818, y, 0.5)
    for y, words in ((100, "COVER PLATE"), (77, "MATERIAL: STEEL"), (54, "SCALE 1:1    DIMENSIONS IN MILLIMETERS"), (31, "EXAMPLE BY A SCRIPT, NO REAL PART")):
        text(556, y, words)
    text(40, 60, "BREAK SHARP EDGES")
    text(40, 42, "TOLERANCES \\2610.2 IF NOT GIVEN")


def write(path):
    plate()
    title()
    a = math.radians(-ASKEW)
    c, s = math.cos(a), math.sin(a)
    middle = f"{421 - 421 * c + 297.5 * s:.4f} {297.5 - 421 * s - 297.5 * c:.4f}"
    drawn = "\n".join(out)
    body = f"q {c:.6f} {s:.6f} {-s:.6f} {c:.6f} {middle} cm\n{drawn}\nQ"
    objects = [
        "<< /Type /Catalog /Pages 2 0 R >>",
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 842 595] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>",
        f"<< /Length {len(body)} >>\nstream\n{body}\nendstream",
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>",
    ]
    data, places = "%PDF-1.4\n", []
    for i, o in enumerate(objects, 1):
        places.append(len(data))
        data += f"{i} 0 obj\n{o}\nendobj\n"
    table = "".join(f"{p:010d} 00000 n \n" for p in places)
    data += f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n{table}trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{len(data)}\n%%EOF\n"
    pathlib.Path(path).write_bytes(data.encode("ascii"))


if __name__ == "__main__":
    write(sys.argv[1])
