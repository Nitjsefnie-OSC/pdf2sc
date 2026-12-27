## #115 - Ten old US sheets, as scans and drawn new, are in the tests

**Proposed with the pull request that brings them; its review decides.**
- **41 files, unchanged**, in [tests/old-us-sheets](../../tests/old-us-sheets/README.md). [Their sums](../../tests/old-us-sheets.sha256) stand beside the folder, and the test allows no other file in it.
- **The sources** are two documents of the US Department of Defense and one of the US Army Research Laboratory. By all signs in them they are works of the US government, which have no copyright in the United States (17 U.S.C. 105). Each says that it is approved for public release; none prints a licence. Other countries may differ. The README of the sheets has the words and the links.
- **Apache-2.0 does not cover these sheets**, neither the scans nor the copies that are drawn new.
- **The font** inside of the SVG and PDF files is a changed Relief SingleLine under the SIL Open Font License 1.1. Its notice and the whole licence stand in the README of the sheets. It is not part of the page or the plugin.
- **The numbers may not get worse**: the table in [old-us-sheets.md](../old-us-sheets.md) is the limit for each sheet.

**Why.** Scan, clean copy and list of the same sheet show whether a fault comes from the letters of a scan or from the rules of the reader.

**Other than [#4](4-drawings-that-are-not-ours.md).** There a lowest number for each sheet was dropped, so that no reader is tuned to a few sheets. Here it is kept, because the table is meant to show when a change makes the reading worse. The danger stays: a better number here is no proof for other drawings.

**An SVG in `tests/` counts as a drawing** in [check.py](../../scripts/check.py): it needs its row in tests/README.md. The 400 lines and the rule for Base64 do not hold for it, because a program writes it and its font stands in it as Base64. Private paths are still looked for.

**Cost to change.** Small: a folder, a list of sums, a test and a table.
