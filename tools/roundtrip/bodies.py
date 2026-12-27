"""Compares a part that was built from its drawing with its STEP file (#8): volume, box, holes, and the volume of what
only one of the two has when both lie on each other. The file's body is put into the frame of the sheet, which has a
right hand; so a mirrored part never fits, unless the part is its own mirror image. Original code."""

import pathlib
import re
import tempfile

from cad import CadError, run

SHARE = 1e-3  # of the volume: what rounding on the sheet can leave
LENGTH = 0.02  # mm


def holes_of(reply, name):
    """The holes as (diameter, depth, through), each rounded, sorted."""
    return sorted((round(h["diameter"], 1), round(h["depth"], 1), h["through"]) for h in reply["holes"] if h["body"] == name)


def compare(step, frame, commands, body, mirrored=False):
    """{same: True, False or None when it could not be told, volume, box, holes, apart: volume that only one of the two
    has, as a share of the part}. The part is built
    in a design of its own: a cut there can never touch the body of the file."""
    with tempfile.TemporaryDirectory(prefix="roundtrip-") as folder:
        file = str(pathlib.Path(folder) / "built.step")
        turn = [("solid.mirror", {"bodies": [body], "plane": "YZ"})] if mirrored else []
        made = run([*commands, *turn, ("inspect.measure", {})])[-1]["bodies"]
        name = next((b["name"] for b in made if b["name"] != body), body)
        if len(made) != (2 if mirrored else 1):
            raise CadError("the built part is in pieces")
        run([*commands, *turn, ("file.export_step", {"path": file, "bodies": [name]})])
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
    out = {
        "volume": abs(other["volume_mm3"] - volume) <= SHARE * volume,
        "box": all(abs(p - q) <= LENGTH for end in ("min", "max") for p, q in zip(mine["bbox"][end], other["bbox"][end])),
        "holes": holes_of(done[-2], mine["name"]) == holes_of(done[-2], other["name"]),
        "apart": None if None in pieces else sum(pieces) / volume,
    }
    # SolidCraft can fail to measure what only one of them has. Then nobody knows: it is neither the same nor another part.
    agree = out["volume"] and out["box"] and out["holes"]
    out["same"] = None if agree and out["apart"] is None else agree and out["apart"] <= SHARE
    return out


def plain(text):
    """An error text without the names of bodies and files, so that it can be counted."""
    return re.sub(r"[`'\"].*?[`'\"]|\d[\d.]*", "…", text)[:120]
