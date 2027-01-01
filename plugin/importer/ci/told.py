"""How a test tells scripts/groups.py what it did: how many sheets it judged, and each red one with the command that makes it again (#458).

told(389, [("rim 3", "python3 -I tests/sheets/levels.py rim --seed 3", False)])

The third word of a red sheet: is it a wrong part, and nothing says so? Without the variable TOLD, as when a person starts the test, nothing is
written. Original code."""

import json
import os


def told(sheets, red=()):
    """`red`: (the sheet, the command that makes it again, whether it is a wrong part without a mark)."""
    if file := os.environ.get("TOLD"):
        rows = [{"sheet": str(sheet), "again": again, "wrong_part": bool(wrong)} for sheet, again, wrong in red]
        with open(file, "a", encoding="utf-8") as out:
            out.write(json.dumps({"sheets": sheets, "red": rows}) + "\n")
