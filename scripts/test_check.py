"""Tests of check.py with made-up files."""
import check


def test_rules():
    text = {"a.md": "x\n" * 401, "b.md": "see /Users/someone/x", "c.md": "fine", "send/package-lock.json": "x\n" * 401}
    got = check.problems([*text, "tests/new.pdf", "tests/old.pdf"], "| old.pdf | a plate |", text.get)
    assert got == ["a.md: more than 400 lines", "b.md: a private path", "tests/new.pdf: no row in tests/README.md"]


def test_base64():
    text = {"web/a.mjs": 'x = "' + "Ab+/" * 60 + '"', "web/b.mjs": 'x = "Ab+/"'}
    assert check.problems(list(text), "", text.get) == ["web/a.mjs: a picture in Base64, and no row in tests/README.md"]
    assert check.problems(list(text), "| [a](../web/a.mjs) |", text.get) == []


if __name__ == "__main__":
    test_rules()
    test_base64()
    print("test_check: ok")
