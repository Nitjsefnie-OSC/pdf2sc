"""The pairs of pairs.py (#492) without any reader: one sheet but for its letters, no text where they are drawn, the kept pair is that of
the command, and the judge sees what is wrong. python3 tests/sheets/test_pairs.py. Original code."""

import pathlib
import re
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import pairs  # noqa: E402

SHOWS = re.compile(rb"\((?:[^()\\]|\\.)*\) Tj")


def size(value, doubts=(pairs.GENERAL,), at=(0, 0), kind="length"):
    return {"kind": kind, "count": 1, "value": value, "text": str(value), "at": at, "doubts": [[d, ""] for d in doubts]}


class Pairs(unittest.TestCase):
    def test_the_kept_pair_is_that_of_the_command_and_one_of_them_has_no_text(self):
        with tempfile.TemporaryDirectory() as out:
            pairs.write(pathlib.Path(out), 1, 32)
            made = sorted(pathlib.Path(out).glob("*.pdf"))
            kept = sorted((HERE.parent / "drawn-letters").glob("*.pdf"))
            self.assertEqual([p.name for p in made], [p.name for p in kept])
            for one, other in zip(made, kept):
                self.assertEqual(one.read_bytes(), other.read_bytes(), one.name)
            drawn, text = (p.read_bytes() for p in made)
            self.assertFalse(SHOWS.search(drawn))
            self.assertTrue(SHOWS.search(text))

    def test_a_pair_has_one_part_and_one_set_of_sizes(self):
        with tempfile.TemporaryDirectory() as out:
            pairs.write(pathlib.Path(out), 4)
            for path in pathlib.Path(out).glob("*.text.truth.json"):
                others = path.parent.glob(path.name.split(".")[0] + ".*.truth.json")
                self.assertEqual({p.read_bytes() for p in others}, {path.read_bytes()})

    def test_the_judge_tells_a_wrong_size_with_a_mark_from_one_without(self):
        said = pairs.compare([size(5), size(6, at=(200, 0)), size(7, at=(400, 0)), size(8, at=(600, 0))],
                             [size(5), size(9, ("Sign",), (200, 0)), size(1, at=(400, 0)), size(3, at=(900, 0))])
        self.assertEqual([what for what, _, _ in said], ["same", "marked", "plain", "missing", "MORE"])

    def test_strict_stops_too_few_and_what_has_no_mark(self):
        good = {"same": 96, "missing": 4, "marked": 0, "plain": 0, "MORE": 0, "unmarked": 0}
        self.assertFalse(pairs.faults({"outlines": good}))
        self.assertTrue(pairs.faults({"outlines": {**good, "same": 90, "missing": 10}}))
        for bad in ("plain", "MORE", "unmarked"):
            self.assertTrue(pairs.faults({"filled": {**good, bad: 1}}), bad)


if __name__ == "__main__":
    unittest.main()
