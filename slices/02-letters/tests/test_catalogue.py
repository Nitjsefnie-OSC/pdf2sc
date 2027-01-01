"""Tests the catalogue of shapes (#493): the tool `examples/catalogue` on sheets that are drawn here, and its judge `catalogue.py`.

    cargo build --release -p pdf2sc-letters --example catalogue
    python3 -I slices/02-letters/tests/test_catalogue.py

Each sheet of `drawn.py` is about one of the ten signs and words that real sheets use and that were missing most. What the reader of
this slice does not read there stands in `missing.txt`, a line for each row: the test is red when one is new, and when one went, so
that the list is brought up to date by the one who repairs it. Original code, no packages.
"""

import pathlib
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import catalogue  # noqa: E402
import drawn  # noqa: E402

TOOL = HERE.parents[2] / "target" / "release" / "examples" / "catalogue"
GOOD = ("right", "marked")
NAME = {sign: name for name, sign in catalogue.NAMES.items()}


def run(out, files):
    done = subprocess.run([TOOL, out, *files], capture_output=True, text=True, encoding="utf-8", check=False)
    if done.returncode:
        raise RuntimeError(done.stderr)
    return done.stdout


def found(out, upright=False):
    """{(sheet, row): [(the shapes, what the reader says, whether it is sure), for each text that stands there, from left to right]}"""
    said = {r["row"]: (r["read"], r["sure"] == "true") for r in catalogue.table_of(out / "rows.tsv")}
    rows = {}
    for p in catalogue.table_of(out / "places.tsv"):
        if (float(p["turned"]) != 0) != upright:
            continue
        foot, across = float(p["bottom"]), float(p["right"])
        n = round((across - drawn.WIDTH / 2) / drawn.STEP) if upright else round((foot - drawn.height(0)) / drawn.STEP)
        shapes = [int(s) for s in p["row"].split() if s != "_"]
        rows.setdefault((int(p["sheet"]), n), []).append((float(p["left"]), shapes, *said[p["row"]]))
    return {where: [r[1:] for r in sorted(own)] for where, own in rows.items()}


class OnTheSheets(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.folder.cleanup)
        cls.out = pathlib.Path(cls.folder.name) / "catalogue"
        cls.said = run(cls.out, drawn.write(pathlib.Path(cls.folder.name)))
        cls.rows = found(cls.out)
        cls.drawn = {(s, n): (name, about, row) for s, (name, (about, rows)) in enumerate(drawn.SHEETS.items()) for n, row in enumerate(rows)}

    def signs(self):
        """(font, sign, shape) for each place."""
        for where, (_, _, (font, _, words)) in self.drawn.items():
            own = [s for shapes, _, _ in self.rows[where] for s in shapes]
            for shape, c in zip(own, words.replace(" ", "")):
                yield font, c, shape

    def test_each_row_is_found_with_all_its_signs(self):
        self.assertEqual(set(self.rows), set(self.drawn))
        for where, (name, _, (font, _, words)) in self.drawn.items():
            shapes = [s for own, _, _ in self.rows[where] for s in own]
            self.assertEqual(len(shapes), len(words.replace(" ", "")), f"{name}: {words} in {font}")

    def test_a_shape_is_one_sign_and_a_sign_of_a_font_is_one_shape(self):
        signs, shapes, places = {}, {}, 0
        for font, c, shape in self.signs():
            signs.setdefault(shape, set()).add(c)
            shapes.setdefault((None if c in drawn.STROKES or c in drawn.CHINESE else font, c), set()).add(shape)
            places += 1
        self.assertEqual({s: c for s, c in signs.items() if len(c) > 1}, {})
        self.assertEqual({c: s for c, s in shapes.items() if len(s) > 1}, {})
        listed = catalogue.table_of(self.out / "shapes.tsv")
        self.assertEqual(len(listed), len(signs))
        self.assertEqual(sum(int(r["places"]) for r in listed), places)

    def test_no_sheet_is_named(self):
        text = self.said + "".join((self.out / f"{n}.tsv").read_text(encoding="utf-8") for n in ("shapes", "rows", "places"))
        self.assertEqual([name for name in drawn.SHEETS if f"{name}.pdf" in text], [])

    def test_what_the_reader_misses_is_what_the_list_says(self):
        missing, silent = set(), []
        for where, (name, about, (font, _, words)) in self.drawn.items():
            left = iter(words.replace(" ", ""))
            for shapes, read, sure in self.rows[where]:
                own = [next(left) for _ in shapes]
                made = catalogue.judged([(s, c, c.translate(catalogue.SAME)) for s, c in zip(shapes, own)], read, sure)
                silent += [f"{name}: {words} in {font}" for how in made if how in ("LOST", "WRONG")]
                if any(c in about and how not in GOOD for c, how in zip(own, made)):
                    missing.add(f"{name}: {words} in {font}")
        self.assertEqual(silent, [], "wrong or left out without a mark")
        lines = (HERE / "missing.txt").read_text(encoding="utf-8").splitlines()
        known = {line for line in lines if line and not line.startswith("#")}
        self.assertEqual(sorted(missing - known), [], "new: not read, and not in missing.txt")
        self.assertEqual(sorted(known - missing), [], "read now: take it out of missing.txt")

    def test_the_table_shows_counts_and_no_row(self):
        labels = {shape: NAME.get(c, c) for _, c, shape in self.signs()}
        text = "\n".join(catalogue.table(self.out, labels, labels, False))
        self.assertIn("(100.0 %)", text)
        for name in ("finish √", "counterbore ⌴", "through all", "all other surfaces"):
            self.assertIn(f"| {name} |", text)
        self.assertNotIn("0.8", text)


class Twins(unittest.TestCase):
    """Signs that are near to each other stay two; the size and the way a row is turned make no new shape."""

    def test_twins(self):
        words = "0O1l69,.'"
        with tempfile.TemporaryDirectory() as folder:
            file, out = pathlib.Path(folder) / "twins.pdf", pathlib.Path(folder) / "out"
            file.write_bytes(drawn.pdf([(drawn.EVEN, 10, words), (drawn.EVEN, 14, words)], [(drawn.EVEN, 10, words)]))
            run(out, [file])
            level, upright = found(out), found(out, upright=True)
        small, large, turned = level[0, 0][0][0], level[0, 1][0][0], upright[0, 0][0][0]
        self.assertEqual(len(set(small)), len(words))
        self.assertEqual(small, large)
        self.assertEqual(small, turned)


class Judge(unittest.TestCase):
    def made(self, words, read, sure=False):
        return catalogue.judged([(n, c, c) for n, c in enumerate(words)], read, sure)

    def test_a_point_that_comes_out_alone_is_a_lost_point_and_no_lost_digit(self):
        self.assertEqual(self.made("0.8", "0 8 ."), ["marked", "none", "marked"])
        self.assertEqual(self.made("0.8", "0.8", True), ["right"] * 3)
        self.assertEqual(self.made("0.8", "0,8"), ["marked", "wrong", "marked"])

    def test_another_sign_is_wrong_and_an_unknown_one_is_none(self):
        self.assertEqual(self.made("100", "1O0"), ["marked", "wrong", "marked"])
        self.assertEqual(self.made("85", "8\ufffd"), ["marked", "none"])

    def test_without_a_mark_it_is_told_apart(self):
        self.assertEqual(self.made("H7", "N7", True), ["WRONG", "right"])
        self.assertEqual(self.made("⌴8", "8", True), ["LOST", "right"])

    def test_no_label_where_two_readers_disagree(self):
        a, b = {1: "0", 2: "x", 3: "1", 4: "none", 5: "other"}, {1: "O", 2: "×", 3: "1", 4: "none", 5: "other"}
        self.assertEqual(catalogue.agreed(a, b), {1: None, 2: "x", 3: "1", 4: "none", 5: None})


if __name__ == "__main__":
    unittest.main()
