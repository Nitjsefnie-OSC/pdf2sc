"""Made-up sheets on which one size is missing and the lines show it (#469), through the importer, as test_tapped.py does it.
python3 test_missing.py <package folder> <empty folder> [solidcraft-cli]. Original code."""

import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parents[2] / "tests/sheets")]
from test_tapped import built, judged  # noqa: E402, I001 (first those of this folder: each of them puts another folder first)
from test_styles import ready  # noqa: E402
from test_import import MEASURE  # noqa: E402
import missing  # noqa: E402

SEEDS = 2
TYPED = {"mm": 20.0, "inch": 19.05}  # mm: another thickness than the lines of the sheet show


def a_typed_thickness_wins(host, scratch):
    """Over the one that the lines give by the scale of another view."""
    for unit, mm in TYPED.items():
        path = missing.write(scratch / "typed", f"plate-{unit}-other")
        part = missing.plate(unit, missing.HOWS["plate"]["other"]).truth()
        reply, (measured,) = host.open(path, MEASURE, how_thick=mm)
        right, got = part["volume_mm3"] / part["box_mm"][2] * mm, [b["volume_mm3"] for b in measured["bodies"]]
        assert len(got) == 1 and abs(got[0] / right - 1) < 1e-6, (unit, got, right, reply["loss_report"]["items"][:3])
        print(f"plate-{unit}-other with a typed thickness of {mm} mm: built so", flush=True)


def the_note_is_read(results):
    """The size of a chamfer stands on the sheet: it is not measured."""
    return [f"{form} {seed}: {why}" for (form, seed), (_, why) in results.items() if form.startswith("chamfer") and "measured" in why]


def main(package, scratch, cli="solidcraft-cli"):
    forms = {name: missing.HOWS[part][how] for name, (part, _, how) in missing.SHEETS.items()}
    scratch = pathlib.Path(scratch).resolve()
    a_typed_thickness_wins(ready(cli, package, scratch / "host-typed"), scratch)
    results = built(package, scratch, cli, forms, SEEDS, missing.write)
    assert not (lost := the_note_is_read(results)), lost
    judged(forms, results, (), "missing.py")


if __name__ == "__main__":
    main(*sys.argv[1:])
