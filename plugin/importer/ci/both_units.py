"""A plate that names no unit and has each length in inches with the mm below it (#201). Its thickness is .39 in, and beside it stands
10 mm, which is .394 in. The part has the volume of the inches, and the report says so with that difference. A hole that is only in
inches keeps its size. When the other numbers are too far away they are other sizes, and there is no part. Original code."""

import math
import re

from sheets import module

unit = module("tests/unit/make.py")
PLATE = unit.Plate(25.4, 4, 2.5, 0.39, 0.25, 0.5)
WORDS = {4: '4.00"', 2.5: '2.50"', 0.39: '.39"', 0.25: '.25"', 0.5: '.50"', 3: '3.00"', 1.5: '1.50"'}
IN_MM = {'4.00"': "101.6 mm", '2.50"': "63.5 mm", '.39"': "10 mm", '.50"': "12.7 mm", '3.00"': "76.2 mm", '1.50"': "38.1 mm"}
FAR = {'4.00"': "120 mm", '2.50"': "80 mm", '3.00"': "90 mm"}
AT = re.compile(r"BT /F1 \S+ Tf (\S+ \S+ \S+ \S+) (\S+) (\S+) Tm \(([^()]*)\) Tj ET")


def sheet(in_mm):
    """Below each number, on the other side of its line, the one of `in_mm`, in small letters: no other line goes through them."""
    s = unit.draw(PLATE, WORDS)
    for words in list(s.out):
        found = AT.fullmatch(words)
        if found and found[4] in in_mm:
            cos, sin = map(float, found[1].split()[:2])
            x, y = float(found[2]) + 11 * sin, float(found[3]) - 11 * cos
            s.out.append(f"BT /F1 7 Tf {found[1]} {x:.3f} {y:.3f} Tm ({in_mm[found[4]]}) Tj ET")
    return s.pdf()


def both_units(host, scratch, measure):
    path, volume = scratch / "both-units.pdf", PLATE.truth()["volume_mm3"]
    path.write_bytes(sheet(IN_MM))
    for options in (dict(), dict(unit="Inches")):
        reply, (measured,) = host.open(path, measure, **options)
        rows = [i["title"] for i in reply["loss_report"]["items"] if i["code"] == "unit"]
        assert rows == ["The sheet gives mm and inches: inches taken, up to 0.094 mm apart"], (options, reply)
        (body,) = measured["bodies"]
        assert math.isclose(body["volume_mm3"], volume, rel_tol=1e-6), (options, body, volume)
    path.write_bytes(sheet(IN_MM | FAR))
    reply, (measured,) = host.open(path, measure)
    assert not measured["bodies"] and "both mm and inches" in reply["loss_report"]["items"][0]["title"], reply
    print(f"the plate with each length in both units: {volume:.3f} mm3 as in inches, and the difference is said", flush=True)
