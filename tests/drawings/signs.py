"""Two sheets with the sign for a diameter as CAD programs also write it (#126): as a text or a drawn sign a little away from
its number, and as the letter n, which some CAD fonts draw as the sign. Made up; no real part. Original code. Used by make.py.
"""

import pen

O = "\u00d8"


def plate(s):
    s.edge([(0, 0), (100, 0), (100, 70), (0, 70)], close=True)
    s.across((0, 0), (100, 0), -50, "100", 100)
    s.across((0, 0), (0, 70), 50, "70", 70)
    return s


def callout(s, x, y, angle, sign, gap, words, value, **truth):
    """A leader that ends at the sign, with the number `gap` letter heights behind it."""
    s.hole(x, y, value)
    u, v = s.leader(x, y, value / 2, angle, 30, sign, value, drop=70, **truth)
    x = u + s.wide(sign) + gap * s.size
    s.text(x, v, words)
    s.sizes[-1]["at"] = s.shown((u + x + s.wide(words)) / 2, v + 0.35 * s.size)


def apart(sheet, title):
    """The sign for a diameter stands a little away from its number, as a text of its own."""
    s = plate(sheet(842, 595, pen.MM, 1, words="gap").view(150, 220))
    callout(s, 30, 35, 100, O, 0.8, "24", 24)
    callout(s, 75, 45, 50, O, 1.4, "16 THRU", 16, told="THRU")
    s.frame(title("COVER PLATE", "1:1", "MILLIMETERS"))
    return s


def letter(sheet, title):
    """The letter n where the sheet shows the sign for a diameter: some CAD fonts have the sign at its place."""
    s = plate(sheet(842, 595, pen.MM, 1, words="gap").view(150, 220))
    for x, y, value, angle, words, more in ((30, 35, 24, 100, "n24", {}), (75, 45, 16.5, 50, "n16,5 THRU", {"told": "THRU"})):
        s.hole(x, y, value)
        s.leader(x, y, value / 2, angle, 30, words, value, drop=70, **more)
    s.frame(title("COVER PLATE", "1:1", "MILLIMETERS"))
    return s
