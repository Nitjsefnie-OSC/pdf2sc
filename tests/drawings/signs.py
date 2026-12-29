"""Five sheets as CAD programs also write them: the sign for a diameter a little away from its number, as a text or a drawn
sign, or as the letter n, which some CAD fonts draw as the sign (#126); each size in inches and in millimeters (#125);
numbers of notes and parts that are no sizes (#135); and fractions in small digits with a slanted line (#49).
Made up; no real part. Original code. Used by make.py.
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


def both(sheet, title):
    """Each size in inches and, in brackets, in millimeters, on a sheet in millimeters that says no scale."""
    s = sheet(842, 595, pen.MM, 1, words="gap").view(150, 220)
    s.edge([(0, 0), (101.6, 0), (101.6, 63.5), (0, 63.5)], close=True)
    s.across((0, 0), (101.6, 0), -50, "4.00in [101.6mm]", 101.6)
    s.across((0, 0), (0, 63.5), 50, "2.50in (63.5mm)", 63.5)
    for x, y, value, angle, words, more in ((30, 32, 22.2, 100, f"{O}0.87in [22.2mm]", {}), (75, 40, 15.9, 50, f"{O}0.63in [15.9mm] THRU", {"told": "THRU"})):
        s.hole(x, y, value)
        s.leader(x, y, value / 2, angle, 30, words, value, drop=70, **more)
    for known, inch in zip(s.sizes, (4, 2.5, 0.87, 0.63)):
        known["inch"] = inch  # a scan does not read the title block, and takes the unit of the first number
    s.frame(title("COVER PLATE", "NONE", "MILLIMETERS"))
    return s


def listed(sheet, title):
    """The unit only in a note, UNITS: IN, notes numbered from below, and a list of parts without lines around it."""
    s = sheet(792, 612, pen.INCH, 0.75, words="gap").view(130, 330)
    s.edge([(0, 0), (4, 0), (4, 2.5), (0, 2.5)], close=True)
    s.across((0, 0), (4, 0), -50, "4.00", 4)
    s.across((0, 0), (0, 2.5), 50, "2.50", 2.5)
    s.hole(2, 1.25, 0.75)
    s.leader(2, 1.25, 0.375, 60, 30, f"{O}.75 THRU", 0.75, drop=90, told="THRU")
    row = 1.5 * s.size
    s.text(40, 150, "NOTES: UNLESS OTHERWISE SPECIFIED")
    for i, (number, words) in enumerate((("3.", "MACHINE FROM .75 PLATE"), ("2.", "BREAK SHARP EDGES .010 MAX"), ("1.", "UNITS: IN"))):
        s.text(40, 150 - (i + 1) * row, number)
        s.text(40 + 2.2 * s.size, 150 - (i + 1) * row, words)
    for i, cells in enumerate((("ITEM", "PART NO", "NAME"), ("1", "4471-02", "PLATE"), ("2", "91251", "SCREW"), ("3", "10.250", "PIN"))):
        for x, words in zip((520, 575, 660), cells):
            s.text(x, 540 - i * row, words)
    s.frame([("TITLE", "ADAPTER"), ("SCALE", "NONE"), ("DRAWN", "BY A SCRIPT 2026"), ("SHEET 1 OF 1", "REV 3")])
    return s


def small(sheet, title):
    """A length, a diameter and a thread with a fraction in small digits and a slanted line."""
    s = sheet(842, 595, pen.INCH, 1, words="gap").view(150, 220)
    s.edge([(0, 0), (4, 0), (4, 2.5), (0, 2.5)], close=True)
    s.across((0, 0), (4, 0), -50, "4.00", 4)
    s.across((0, 0), (0, 2.5), 50, "2 1\u20442", 2.5)
    s.hole(0.95, 1.25, 1.25)
    s.leader(0.95, 1.25, 0.625, 100, 30, "1 1\u20444 - 7 UNC 2B", 0, drop=90)
    s.sizes[-1] = {"kind": "note", "about": "thread", "at": s.sizes[-1]["at"]}
    s.hole(2.9, 1.25, 1.5)
    s.leader(2.9, 1.25, 0.75, 50, 30, f"{O}1 1\u20442", 1.5, drop=70)
    s.frame(title("COVER PLATE", "1:1", "INCHES"))
    return s
