"""One value, one test (#525): the values of `values_made.py`, each cut out by `examples/values` and read alone.

    cargo build --release -p pdf2sc-letters --example values
    python3 -I slices/02-letters/tests/test_values.py              the test, and the table by way
    python3 -I slices/02-letters/tests/test_values.py --write      writes values.tsv, what each value gives today

`values.tsv` names each value that is not right today, with what was read. The test is red when a value does worse or is new there,
and when one does better, so that the list is brought up to date by the one who repairs it. Original code, no packages.
"""

import collections
import pathlib
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import drawn  # noqa: E402
import values  # noqa: E402
import values_made  # noqa: E402

TODAY = HERE / "values.tsv"
FORGE = HERE / "draftforge" / "cases.tsv"  # sizes cut out of sheets of DraftForge, with what they say


def cut(out, files):
    done = subprocess.run([values.TOOL, "cut", out, *files], capture_output=True, text=True, encoding="utf-8", check=False)
    if done.returncode:
        raise RuntimeError(done.stderr)
    return values.table_of(out / "cases.tsv")


def forge():
    """[(name, way, verdict, read)] for the sizes of DraftForge."""
    with tempfile.TemporaryDirectory() as folder:
        bare = pathlib.Path(folder) / "cases.tsv"  # without the lines of its source, which are no cases
        bare.write_text("".join(line for line in FORGE.read_text(encoding="utf-8").splitlines(keepends=True) if not line.startswith("#")), encoding="utf-8")
        cases, said = values.table_of(bare), values.ask(bare)
    out = []
    for case, line in zip(cases, said, strict=True):
        whole = values.Part(f"main 0,0,{case['wide']},{case['high']}")
        whole.says = case["says"]
        sure, texts = values.texts_of(line)
        name = f"DraftForge: {case['says']} at {case['place']} of {case['sheet']}"
        out.append((name, "sizes of DraftForge", values.judge([whole], sure, texts), values.LIMITS.join(t for _, t in texts)))
    return out


def cell_of(case):
    """Which place of its page a value stands at."""
    left, _, _, foot = (float(n) for n in case["place"].split(","))
    across = round((left - 30 - 15) / values_made.CELL[0])
    return across + values_made.PLACES * round((foot - 50 - 2) / values_made.CELL[1])


class Seen:
    """Each made-up value with what was cut and what was read."""

    def __init__(self):
        self.rows, self.broken, self.at = [], [], collections.defaultdict(list)
        with tempfile.TemporaryDirectory() as folder:
            folder = pathlib.Path(folder)
            pages = values_made.write(folder)
            found = cut(folder / "out", [path for path, _ in pages])
            said = values.ask(folder / "out" / "cases.tsv")
        for case, line in zip(found, said, strict=True):
            self.at[int(case["sheet"]), cell_of(case)].append((case, line))
        for sheet, (_, own) in enumerate(pages):
            for n, (name, way, value, want) in enumerate(own):
                self.add(name, way, want, self.at.pop((sheet, n), []))
        self.rows += forge()

    def add(self, name, way, want, here):
        parts = [values.Part(p) for p in here[0][0]["parts"].split("|")] if len(here) == 1 else []
        shape = [(p.kind.replace("small", "main"), p.around, sum(k.strip("_") != "" for k in p.keys)) for p in parts]
        # A sign of strokes that stand apart (∥, ◎) can be two shapes; what it says is known here all the same.
        right = [(k.replace("small", "main"), a, 1 if k == "sign" else len(t.replace(" ", ""))) for k, a, t in want]
        if [s[:2] for s in shape] != [r[:2] for r in right] or sum(s[2] for s in shape) < sum(r[2] for r in right):
            self.broken.append(f"{name}: cut as {[h[0]['parts'] for h in here]}")
            return
        for part, (_, _, text) in zip(parts, want):
            part.says, part.loose = text, values_made.WIDE_POINT in name
        sure, texts = values.texts_of(here[0][1])
        self.rows.append((name, way, values.judge(parts, sure, texts), values.LIMITS.join(t for _, t in texts)))

    def table(self):
        yield "| way | " + " | ".join(values.VERDICTS) + " |"
        yield "|---|" + "---|" * len(values.VERDICTS)
        for way in (*values_made.WAYS, "sizes of DraftForge", "all"):
            made = collections.Counter(v for _, w, v, _ in self.rows if way in (w, "all"))
            yield f"| {way} | " + " | ".join(str(made[v]) for v in values.VERDICTS) + " |"

    def today(self):
        return [f"{name}\t{verdict}\t{read}" for name, _, verdict, read in self.rows if verdict != "right"]


class OneValueOneTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.seen = Seen()
        print("\n".join(cls.seen.table()))

    def test_each_value_is_cut_whole_and_as_one(self):
        self.assertEqual(self.seen.broken, [])
        self.assertEqual({k: [c["parts"] for c, _ in v] for k, v in self.seen.at.items()}, {}, "a piece that belongs to no value")

    def test_each_value_gives_what_the_list_says(self):
        known = {line for line in TODAY.read_text(encoding="utf-8").splitlines() if line and not line.startswith("#")}
        now = set(self.seen.today())
        self.assertEqual(sorted(now - known), [], "new or changed: look at it, and then --write")
        self.assertEqual(sorted(known - now), [], "better or changed: bring the list up to date with --write")

    def test_each_way_has_at_least_five_values_and_each_name_is_used_once(self):
        names = [name for name, *_ in values_made.cases()]
        self.assertEqual(len(names), len(set(names)))
        self.assertGreaterEqual(min(len(set(v)) for v in values_made.WAYS.values()), 5)


def part(text, box=(0, 0, 800, 800), kind="main", around=""):
    out = values.Part(f"{kind}{around} {','.join(map(str, box))}")
    out.says = text
    return out


class Judge(unittest.TestCase):
    """What the judge calls right, on answers that are written here."""

    LIMITED = [part("2xØ4"), part("0", (1000, 300, 1400, 860), "small")]

    def test_a_limit_of_0_beside_a_4_is_not_40(self):
        judge = lambda *texts: values.judge(self.LIMITED, True, list(texts))
        self.assertEqual(judge(([0, 0, 1400, 860], "2xØ40")), "WRONG")
        self.assertEqual(judge(([0, 0, 1400, 860], "2x Ø4 0")), "right")
        self.assertEqual(judge(([0, 0, 800, 800], "2xØ4"), ([1000, 300, 1400, 860], "0")), "right")
        self.assertEqual(judge(([0, 0, 800, 800], "2xØ4")), "WRONG")

    def test_the_lower_of_two_limits_may_stay_in_the_row_of_its_size_behind_a_blank(self):
        size = [part("36"), part("+0.1", (1000, 0, 1500, 400), "small"), part("-0.2", (1000, 500, 1500, 900), "small")]
        upper = ([1000, 0, 1500, 400], "+0.1")
        self.assertEqual(values.judge(size, False, [([0, 0, 1500, 900], "36 -0.2"), upper]), "right, marked")
        self.assertEqual(values.judge(size, False, [([0, 0, 1500, 900], "36-0.2"), upper]), "wrong, marked")
        self.assertEqual(values.judge(size, False, [([0, 0, 1500, 900], "36 +0.1"), ([1000, 500, 1500, 900], "+0.1")]), "wrong, marked")

    def test_a_blank_within_a_number_is_wrong(self):
        self.assertEqual(values.judge([part("40")], True, [([0, 0, 800, 800], "4 0")]), "WRONG")
        self.assertEqual(values.judge([part("4x Ø5")], True, [([0, 0, 800, 800], "4 x Ø5")]), "right")

    def test_a_number_in_two_texts_is_wrong_also_when_its_digits_stand_wide(self):
        wide = part("2.5")
        wide.loose = True
        self.assertEqual(values.judge([wide], True, [([0, 0, 800, 800], "2 .5")]), "right")
        self.assertEqual(values.judge([wide], True, [([0, 0, 400, 800], "2."), ([500, 0, 800, 800], "5")]), "WRONG")

    def test_plus_minus_needs_no_blank_before_it_but_its_place(self):
        size = [part("35.5"), part("±0.1", (1000, 0, 1500, 800), "small")]
        self.assertEqual(values.judge(size, True, [([0, 0, 1500, 800], "35.5±0.1")]), "right")
        self.assertEqual(values.judge(size, True, [([0, 0, 1500, 800], "35.5 0.1"), ([1000, 0, 1100, 800], "±")]), "WRONG")

    def test_only_the_number_of_a_sign_is_wrong_and_not_half_right(self):
        sign = [part("3.2", (0, 0, 600, 500)), part("finish", (0, 500, 1400, 2000), "sign")]
        self.assertEqual(values.judge(sign, False, [([0, 0, 600, 500], "3.2")]), "wrong, marked")
        self.assertEqual(values.judge(sign, True, [([0, 0, 600, 500], "3.2"), ([0, 500, 1400, 2000], "√")]), "right")
        self.assertEqual(values.judge([part("A", around="[]")], True, [([0, 0, 800, 800], "A")]), "WRONG")

    def test_pieces_of_one_row_are_one_row_and_the_counterbore_stands_before_its_size(self):
        note = [part("4 x", (0, 0, 300, 100)), part("Ø9 ↧ 20", (500, 0, 1500, 100)), part("Ø15 ↧ 9", (300, 160, 1400, 260)), part("⌴", (0, 165, 200, 260), "sign")]
        self.assertEqual(values.whole(values.rows_of(note)), "4 x Ø9 ↧ 20 ⏎ ⌴ Ø15 ↧ 9")

    def test_a_piece_is_no_value(self):
        for text in ("4 x", "2-", "Ø", "↧ 14 ⏎ ↧ 10", "205.", "( 90.0", "M4 - ↧ 8", "- ..-", "2-R", "[0.02][A]", "surface finish, machined, M6"):
            self.assertTrue(values.is_piece(text), text)
        for text in ("4 x Ø9 ↧ 20", "0.5", "A", "(3)", "C", "M6-6H ↧ 12", "Ø10 ¦ +0.02 ¦ 0", "[⟂][0.02][A]", "surface finish, machined", "45°", "1."):
            self.assertFalse(values.is_piece(text), text)

    def test_nothing_read_is_told_apart(self):
        self.assertEqual(values.judge([part("7")], False, [([0, 0, 800, 800], "\ufffd")]), "nothing")
        self.assertEqual(values.judge([part("7")], True, []), "nothing")

    def test_a_value_is_written_for_a_person(self):
        self.assertEqual(values.whole(self.LIMITED), "2xØ4 ¦ 0")
        self.assertEqual(values.whole([part("+0.05"), part("Ø12 +0.03")]), "Ø12 ¦ +0.05 ¦ +0.03")
        self.assertEqual(values.whole([part("3.2"), part("finish", kind="sign")]), "surface finish, machined, 3.2")
        self.assertEqual(values.whole([part("⟂", (0, 0, 9, 9), around="[]"), part("0.02", (20, 0, 50, 9), around="[]")]), "[⟂][0.02]")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    if sys.argv[1:] == ["--write"]:
        head = "# What a value alone gives today where it is not right (#525): its name, the verdict, what was read. test_values.py --write makes it.\n"
        TODAY.write_text(head + "\n".join(Seen().today()) + "\n", encoding="utf-8")
    else:
        unittest.main()
