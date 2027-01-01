"""Tests of judge.py with made-up callouts and parts, without the data of the set: python3 -I tools/draftforge/test_judge.py
Original code, no packages."""

import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from judge import count_of, differs, kind_of, more_of, reading  # noqa: E402

CALLOUTS = (  # the text, its value, what it is, how often
    ("8X Ø8 THRU", 8, "diameter", 8), ("4 HOLES Ø5", 5, "diameter", 4), ("Ø1 (2)", 1, "diameter", 2), ("(53)", 53, "length", 1),
    ("PCD 110.0", 110, "diameter", 1), ("SR21.5", 21.5, "radius", 1), ("4X R4", 4, "radius", 4), ("2 x 45°", 2, "chamfer", 1),
    ("2X 30°", 30, "angle", 2), ("C1.5", 1.5, "chamfer", 1), ("2X M6x1 - 8 DP", 6, "thread", 2), ("Ø16.2 X 1.1 WIDE, 2X", 16.2, "diameter", 2),
    ("7X SLOT 5 x 15.5", 5, "length", 7), ("Ø67 x 2.65", 2.65, "length", 1),
)


def size(text, kind, value, count=1, at=(50, 50), doubts=(), words=(), fits=True):
    x, y = at[0] / 100, at[1] / 100
    return {"kind": kind, "text": text, "value": value, "count": count, "words": list(words), "fits": fits, "doubts": list(doubts),
            "corners": [[x - 0.01, y - 0.01], [x + 0.01, y + 0.01]]}


def sheet(*texts):
    """One callout below the other, each in a box of 20 x 4 on a sheet of 100 x 100."""
    notes = [{"kind": "linear", "text": t, "value": v, "text_box": [40, y - 2, 60, y + 2]} for (t, v), y in zip(texts, range(10, 100, 20))]
    return {"drawing": {"image": {"width": 100, "height": 100}}, "annotations": notes}


def states(meta, *sizes, left=()):
    return [v["now"] for v in reading(meta, {"sizes": list(sizes), "notes": [], "left": list(left)})[0]]


def callouts():
    for text, value, kind, count in CALLOUTS:
        assert (kind_of(text, value), count_of(text, value)) == (kind, count), text


def verdicts():
    meta = sheet(("Ø8", 8), ("12", 12))
    first, second = size("Ø8", "diameter", 8, at=(50, 10)), size("12", "length", 12, at=(50, 30))
    assert states(meta, first, second) == ["right", "right"]
    assert states(meta, first) == ["right", "not found"]
    assert states(meta, first | {"doubts": ["?"]}, second | {"fits": False}) == ["right, marked"] * 2
    # Another value, another sign or another count is wrong, and a mark is told apart from none.
    assert states(meta, first | {"value": 3}, second | {"kind": "diameter"}) == ["wrong", "wrong"]
    assert states(meta, first | {"count": 2, "doubts": ["?"]}, second) == ["wrong, marked", "right"]


def invented():
    meta = sheet(("Ø8", 8))
    _, more = reading(meta, {"sizes": [size("1/1", "length", 1, at=(90, 90)), size("Ø8", "diameter", 8, at=(50, 10))], "notes": []})
    assert [(m["text"], m["marked"]) for m in more] == [("1/1", False)]


def second_line():
    """What stands below the box belongs to the callout only when it shares a number, so a pitch that lost a digit counts as a callout that lost a number, not as an invented one."""
    meta = sheet(("Ø5 THRU, C'BORE Ø10 X 4", 5))
    hole, bore = size("Ø5", "diameter", 5, at=(50, 10)), size("Ø10", "diameter", 10, at=(50, 16))
    found, more = reading(meta, {"sizes": [hole, bore], "notes": []})
    assert found[0]["now"] == "right" and found[0]["lost"] == [[4, False]] and not more
    _, more = reading(meta, {"sizes": [hole, bore | {"text": "Ø11", "value": 11}], "notes": []})
    assert [m["text"] for m in more] == ["Ø11"]
    assert more_of(meta["annotations"][0], [hole]) == [10, 4]
    thread = size("M12 x1.7", "thread", 12, at=(50, 15))
    del thread["value"]
    found, more = reading(sheet(("M12 x 1.75", 12)), {"sizes": [], "notes": [thread]})
    assert found[0]["now"] == "right" and found[0]["lost"] == [[1.75, False]] and not more
    assert found[0]["more"] == [["M12 x1.7", [1.7], False]]


def beside_a_right_one():
    """A wrong number in the box of a right one is seen, with its own mark or none."""
    right, wrong = size("12", "length", 12, at=(49, 10)), size("3", "length", 3, at=(51, 10))

    def more(text, value, *sizes):
        (found,), invented = reading(sheet((text, value)), {"sizes": list(sizes), "notes": []})
        assert found["now"].startswith("right") and not invented
        return found["more"]

    assert more("12", 12, right) == []
    assert more("12", 12, right, wrong) == more("12", 12, wrong, right) == [["3", [3], False]]
    assert more("12", 12, right | {"doubts": ["?"]}, wrong) == [["3", [3], False]]
    assert more("12", 12, right, wrong | {"doubts": ["?"]}) == [["3", [3], True]]
    # Once more than the callout has it, a wrong word, a wrong count; and a word that repeats the text, and the count, are none.
    assert more("12", 12, right, right) == [["12", [12], False]]
    assert more("12", 12, right | {"words": ["X 4"]}) == [["12", [4], False]]
    assert more("Ø5, C'BORE Ø10", 5, size("Ø5", "diameter", 5, at=(45, 10)), size("Ø10", "diameter", 10, count=3, at=(55, 10)))[0][1:] == [[3], False]
    assert more("4X 12", 12, right | {"count": 4, "words": ["12"]}) == []


def mark_of_the_lost():
    """A lost number has the mark of the reading that should have it, not one from elsewhere in the callout."""
    meta = sheet(("Ø5 THRU, C'BORE Ø10 X 4", 5))
    hole, bore = size("Ø5", "diameter", 5, at=(45, 10)), size("Ø10", "diameter", 10, at=(55, 10))
    for its, marked in (((hole | {"doubts": ["?"]}, bore), False), ((hole, bore | {"doubts": ["?"]}), True)):
        assert reading(meta, {"sizes": list(its), "notes": []})[0][0]["lost"] == [[4, marked]]


def parts():
    meta = {"check": {"volume_mm3": 6000, "bbox_mm": [0, 0, 0, 10, 20, 30]}}
    body = {"volume": 6000, "low": [5, 5, 5], "high": [15, 25, 35]}
    assert differs(meta, {"bodies": [body]}) == ""
    assert differs(meta, {"bodies": [body | {"volume": 6005.9, "high": [15.009, 25, 35]}]}) == ""
    assert differs(meta, {"bodies": [body | {"volume": 6007}]}) == "volume +0.12 %"
    assert differs(meta, {"bodies": [body | {"high": [35, 25, 15]}]}) == "turned"
    assert differs(meta, {"bodies": [body | {"high": [15.02, 25, 35]}]}).startswith("box 10.02 x")
    assert differs(meta, {"bodies": [body, body]}) == "2 bodies"


if __name__ == "__main__":
    for test in (callouts, verdicts, invented, second_line, beside_a_right_one, mark_of_the_lost, parts):
        test()
    print("7 tests, all as they should be")
