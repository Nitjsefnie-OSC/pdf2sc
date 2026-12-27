"""Compares a part that was built from its drawing with its STEP file (#8): volume, box, holes, and the volume of what
only one of the two has when both lie on each other. The file's body is put into the frame of the sheet, which has a
right hand; so a mirrored part never fits, unless the part is its own mirror image. Original code."""

import math
import pathlib
import re
import tempfile

from cad import CadError, run

SHARE = 1e-5  # of the volume: what the reckoning itself can leave
LENGTH = 2e-3  # mm


def holes_of(reply, name):
    """The holes as (diameter, depth, through, where the axis passes the origin, its direction without a sign)."""
    out = []
    for h in reply["holes"]:
        if h["body"] == name:
            along = sum(c * a for c, a in zip(h["center"], h["axis"]))
            out.append((h["diameter"], h["depth"], h["through"], [c - along * a for c, a in zip(h["center"], h["axis"])], [abs(a) for a in h["axis"]]))
    return out


def same_holes(mine, others, by):
    """Has each hole its partner: as wide, as deep, on the same axis? `by`: mm that a size may be off."""
    left = list(others)
    for d, deep, through, foot, way in mine:
        k = next((k for k, o in enumerate(left) if abs(d - o[0]) <= by and abs(deep - o[1]) <= by and through == o[2] and math.dist(foot, o[3]) <= by and math.dist(way, o[4]) < 1e-4), None)
        if k is None:
            return False
        left.pop(k)
    return not left


def compare(step, frame, commands, body, slip=0.0, mirrored=False):
    """against() for the part that these commands build. It is built in a design of its own: a cut there can never touch
    the body of the file."""
    with tempfile.TemporaryDirectory(prefix="roundtrip-") as folder:
        file = str(pathlib.Path(folder) / "built.step")
        turn = [("solid.mirror", {"bodies": [body], "plane": "YZ"})] if mirrored else []
        made = run([*commands, *turn, ("inspect.measure", {})])[-1]["bodies"]
        name = next((b["name"] for b in made if b["name"] != body), body)
        if len(made) != (2 if mirrored else 1):
            raise CadError("the built part is in pieces")
        run([*commands, *turn, ("file.export_step", {"path": file, "bodies": [name]})])
        return against(step, frame, file, slip)


def against(step, frame, file, slip=0.0):
    """{same: True, False or None when it could not be told, volume, box, holes, apart: volume that only one of the two
    has, as a share of the part}. `file`: the built part as STEP. `slip`: by how many mm the numbers on the sheet are
    rounded. Only that much, on every face, may the two be apart; without rounding nearly nothing."""
    truth = run([("inspect.measure", {})], start=step)[0]["bodies"][0]
    place = [("solid.move", {"bodies": [truth["name"]], "matrix": [[*row, 0.0] for row in frame]}), ("file.insert_step", {"path": file})]
    both = run([*place, ("inspect.measure", {})], start=step)[-1]["bodies"]
    if len(both) != 2:
        raise CadError("the built part is no single body")
    mine = next(b for b in both if b["name"] == truth["name"])
    other = next(b for b in both if b["name"] != truth["name"])
    shift = [p - q for p, q in zip(mine["bbox"]["min"], other["bbox"]["min"])]
    longest = max(q - p for p, q in zip(mine["bbox"]["min"], mine["bbox"]["max"]))
    done = run([*place, ("solid.move", {"bodies": [other["name"]], "translate": shift}), ("inspect.measure", {}), ("inspect.holes", {}),
                ("inspect.compare", {"a": mine["name"], "b": other["name"], "spacing": max(0.5, longest / 200)})], start=step)
    after = {b["name"]: b for b in done[-3]["bodies"]}
    mine, other = after[mine["name"]], after[other["name"]]
    volume = truth["volume_mm3"]
    pieces = [done[-1][side]["volume_mm3"] for side in ("only_in_a", "only_in_b")]
    if abs(mine["volume_mm3"] - volume) > 1e-6 * volume:
        raise CadError("the body of the file changed while it was compared")
    most, by = SHARE + 4 * slip * truth["area_mm2"] / volume, LENGTH + 4 * slip
    out = {
        "volume": abs(other["volume_mm3"] - volume) <= most * volume,
        "box": all(abs(p - q) <= by for end in ("min", "max") for p, q in zip(mine["bbox"][end], other["bbox"][end])),
        "holes": same_holes(holes_of(done[-2], mine["name"]), holes_of(done[-2], other["name"]), by),
        "apart": None if None in pieces else sum(pieces) / volume,
    }
    # SolidCraft can fail to measure what only one of them has. Then nobody knows: it is neither the same nor another part.
    agree = out["volume"] and out["box"] and out["holes"]
    out["same"] = None if agree and out["apart"] is None else agree and out["apart"] <= most
    return out


def plain(text):
    """An error text without the names of bodies and files, so that it can be counted."""
    return re.sub(r"[`'\"].*?[`'\"]|\d[\d.]*", "…", text)[:120]
