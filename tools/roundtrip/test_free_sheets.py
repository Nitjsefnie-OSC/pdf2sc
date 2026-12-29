"""Tests of free_sheets.py without the network and without SolidCraft: python3 tools/roundtrip/test_free_sheets.py. Original code."""

import hashlib
import json
import pathlib
import tempfile

import free_sheets as free

KEPT = json.loads(free.LIST.read_text(encoding="utf-8"))
PLATE = {"volume_mm3": 15000.0, "box_mm": [10.0, 40.0, 40.0], "source": "made-up", "drawing": "a/plate.pdf", "what": "a plate"}
CHECK = {"code": "check", "title": "Check 10 mm"}


def body(volume, x, y, z):
    return {"volume_mm3": volume, "bbox": {"min": [-1, 0, 2], "max": [x - 1, y, z + 2]}}


def test_list():
    """Each sheet has its source, a licence that lets everybody copy, and sums; and no more than twelve are taken."""
    assert 5 <= len(KEPT["sheets"]) <= 12
    assert {s["source"] for s in KEPT["sheets"]} == set(KEPT["sources"])
    for name, source in KEPT["sources"].items():
        assert source["licence"] in ("public domain", "CC0-1.0", "CC-BY-4.0", "MIT"), name
        assert source["words"] and all(source[k].startswith("https://") for k in ("by", "licence_page")), name
        # A name that can move, such as `main`, is no source: the commit, or the sum of the zip.
        assert len(source.get("sha256", "")) == 64 or any(len(p) == 40 for p in source["files"].split("/")), name
    for s in KEPT["sheets"]:
        assert all(len(s[k]) == 64 for k in ("drawing_sha256", "model_sha256")) and s["volume_mm3"] > 0, s
        assert s["box_mm"] == sorted(s["box_mm"]) and s["volume_mm3"] < s["box_mm"][0] * s["box_mm"][1] * s["box_mm"][2], s
    assert len({s["model_sha256"] for s in KEPT["sheets"]}) == len(KEPT["sheets"])


def test_verdict():
    for bodies, rows, word in (
        ([body(15000, 40, 10, 40)], [], "right"), ([body(15000, 40, 10, 40)], [CHECK], "right"), ([body(15010, 40, 40, 10.02)], [], "right"),
        ([body(16000, 40, 40, 10)], [], "wrong"), ([body(16000, 40, 40, 10)], [CHECK], "asked"),
        ([body(15000, 60, 40, 10)], [], "wrong"), ([body(15000, 40, 40, 10)] * 2, [], "wrong"),
        ([], [{"code": "no-part", "title": "No part: why."}], "refused"),
    ):
        assert free.verdict(PLATE, bodies, {"items": rows})[0] == word, (bodies, rows, word)


def test_table():
    said, wrong = free.table([PLATE] * 4, [("right", ""), ("refused", "No part: why."), ("asked", ""), ("wrong", "")])
    assert wrong == 1 and "No part: why." in said
    assert said.endswith("1 of 4 come out right, 1 are refused, 1 are wrong and ask, 1 are wrong without a mark"), said


def test_another_file():
    """A file that is not the one of the list ends the run, also one that is there already."""
    right = {f"{k}_sha256": hashlib.sha256(b"this").hexdigest() for k in ("drawing", "model")}
    kept = {"sources": {"made-up": {}}, "sheets": [{"source": "made-up", "drawing": "a.pdf", "model": "a.step", **right}]}
    with tempfile.TemporaryDirectory() as folder:
        folder = pathlib.Path(folder)
        for name in ("a.pdf", "a.step"):
            (folder / f"made-up-{name}").write_bytes(b"this")
        assert set(free.fetch(kept, folder)) == {"a.pdf", "a.step"}
        (folder / "made-up-a.step").write_bytes(b"that")
        try:
            free.fetch(kept, folder)
        except SystemExit as end:
            assert "another file" in str(end)
        else:
            raise AssertionError("another file was taken")


if __name__ == "__main__":
    for test in (test_list, test_verdict, test_table, test_another_file):
        test()
    print("test_free_sheets: ok")
