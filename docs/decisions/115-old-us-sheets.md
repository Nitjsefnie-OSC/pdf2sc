## #115 - Ten old US sheets, as scans and drawn new, are in the tests

**Proposed with the pull request that brings them; its review decides.**
- **41 files, unchanged**, in [tests/old-us-sheets](../../tests/old-us-sheets/README.md). [Their sums](../../tests/old-us-sheets.sha256) stand beside the folder, and the test allows no other file in it.
- **The sources** are two documents of the US Department of Defense and one of the US Army Research Laboratory. By all signs in them they are works of the US government, which have no copyright in the United States (17 U.S.C. 105). Each says that it is approved for public release; none prints a licence. Other countries may differ. The README of the sheets has the words and the links.
- **Apache-2.0 does not cover these sheets**, neither the scans nor the copies that are drawn new.
- **The font** inside of the SVG and PDF files is a changed Relief SingleLine under the SIL Open Font License 1.1. Its notice and the whole licence stand in the README of the sheets. It is not part of the page or the plugin.
- **The numbers may not get worse**: the table in [old-us-sheets.md](../old-us-sheets.md) is the limit for each sheet.
- **Added later, proposed with its own pull request: two more scans**, `32-box-exploded` and `33-box-the-views`, from one of the same documents. That makes 43 files. They have no list and no clean copy, because nobody can read them for certain. They have no row in the table; the test only asks that no size on them is called sure.

**Why.** Scan, clean copy and list of the same sheet show whether a fault comes from the letters of a scan or from the rules of the reader.

**An open exception to [#4](4-drawings-that-are-not-ours.md).** There one thing fails the test, a size that is wrong without a mark, and a lowest number for each sheet was dropped, so that no reader is tuned to a few sheets. The first holds here too. The second does not: a row that gets worse also fails. Why it is kept:
- A number that is only printed is seen by nobody when a change of the reader makes it worse.
- It stands for each sheet and not only for all, because a gain on one sheet would hide a loss on another.
- It is no goal. A pull request may lower a number when it says why, and none has to raise one.

The danger that #4 names stays: a better number here is no proof for other drawings. Whether the exception holds is not decided. Without it, the test only prints the rows and fails for a size that is wrong without a mark, as in #4.

**An SVG in `tests/` counts as a drawing** in [check.py](../../scripts/check.py): it needs its row in tests/README.md. The 400 lines and the rule for Base64 do not hold for it, because a program writes it and its font stands in it as Base64. Private paths are still looked for.

**Cost to change.** Small: a folder, a list of sums, a test and a table.
