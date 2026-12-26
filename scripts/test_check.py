"""Tests of check.py with made-up files."""
import check


def test_rules():
    text = {"a.md": "x\n" * 401, "b.md": "see /Users/someone/x", "c.md": "fine"}
    got = check.problems(["a.md", "b.md", "c.md", "tests/new.pdf", "tests/old.pdf"], "| old.pdf | a plate |", text.get)
    assert got == ["a.md: more than 400 lines", "b.md: a private path", "tests/new.pdf: no row in tests/README.md"]


if __name__ == "__main__":
    test_rules()
    print("test_check: ok")
