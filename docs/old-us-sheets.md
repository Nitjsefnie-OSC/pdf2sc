# Ten old US sheets: what the page reads on them

[tests/old-us-sheets](../tests/old-us-sheets/README.md) holds ten drawing sheets from documents of the US government: each as a scan, drawn new as a clean PDF, and with a list of every text on it ([#115](https://github.com/mkinney/pdf2sc/issues/115)). [old-us.mjs](../web/tests/old-us.mjs) reads each scan and each clean PDF with the reader of the page and compares the sizes with that list.

**Do not make parts from these sheets.** Some values on them are not the printed ones; their README says which.

Measured on 2026-12-27, with the reader of `7ff3524`:

| Sheet | Read from | Sizes | Right | Right, but marked | Wrong, but marked | **Wrong and not marked** | Missed | Not a size, marked |
|---|---|---|---|---|---|---|---|---|
| 16-sleeve-bolt | clean | 8 | 4 | 4 | 0 | 0 | 0 | 0 |
| 21-chassis-front-panel | clean | 30 | 11 | 18 | 0 | 0 | 1 | 1 |
| 31-arm-with-gdt | clean | 16 | 3 | 1 | 10 | 0 | 2 | 9 |
| 41-changed-bolt | clean | 7 | 0 | 1 | 6 | 0 | 0 | 8 |
| 44-spring | clean | 2 | 0 | 1 | 1 | 0 | 0 | 0 |
| 45-torsion-spring | clean | 13 | 1 | 6 | 4 | 0 | 2 | 1 |
| 46-changed-set-screw | clean | 5 | 0 | 2 | 3 | 0 | 0 | 0 |
| 47-terminal | clean | 10 | 0 | 0 | 9 | 0 | 1 | 0 |
| 49-spur-gear | clean | 22 | 0 | 0 | 11 | 0 | 11 | 5 |
| 50-double-gear | clean | 14 | 0 | 0 | 12 | 0 | 2 | 3 |
| **all** | clean | 127 | 19 | 33 | 56 | 0 | 19 | 27 |
| 16-sleeve-bolt | scan | 2 | 0 | 0 | 0 | 0 | 2 | 16 |
| 21-chassis-front-panel | scan | 30 | 0 | 11 | 1 | 0 | 18 | 2 |
| 31-arm-with-gdt | scan | 13 | 0 | 0 | 4 | 0 | 9 | 16 |
| 41-changed-bolt | scan | 7 | 0 | 0 | 1 | 0 | 6 | 15 |
| 44-spring | scan | 1 | 0 | 1 | 0 | 0 | 0 | 5 |
| 45-torsion-spring | scan | 11 | 0 | 1 | 4 | 0 | 6 | 5 |
| 46-changed-set-screw | scan | 5 | 0 | 0 | 2 | 0 | 3 | 5 |
| 47-terminal | scan | 9 | 0 | 0 | 3 | 0 | 6 | 14 |
| 49-spur-gear | scan | 14 | 0 | 0 | 3 | 0 | 11 | 10 |
| 50-double-gear | scan | 12 | 0 | 0 | 4 | 0 | 8 | 9 |
| **all** | scan | 104 | 0 | 13 | 22 | 0 | 69 | 97 |

## What this says

- **No size is wrong without a mark**, on the clean copies and on the scans.
- **Tolerance frames are not in this table, and five are wrong without a mark**, all on the clean copy of `31-arm-with-gdt`: four lose their Ⓜ, and one shows `⌴.002` for `.002` ([#147](https://github.com/mkinney/pdf2sc/issues/147)). They are shown to the person and not used for the part.
- **The reader is weak on these sheets.** On the clean copies 52 of 127 sizes are right, on the scans 13 of 104, and 11 of those 13 are on one sheet.
- **54 of the 56 wrong ones on the clean copies have one cause:** a tolerance with one side only, such as `.985-.010`. The page reads the number, does not take `-.010` as its tolerance, shows it as words beside the number and asks for a look. The other two are a thread (`NO. 2-56UNC-2B`) and a length that is read as a diameter (`3.050`).
- On a scan the page marks every size, so "Right" is always 0 there.

## Two more scans, too blotted to count

`32-box-exploded` and `33-box-the-views` have no list and no row above: nobody can read their fractions for certain ([why](../tests/old-us-sheets/README.md#two-more-scans-that-nobody-can-read-for-certain)). The test asks one thing of them: **no size may be called sure**, whatever it is. On 2026-12-27, with the reader of `ac57734`, the page offers 9 and 4 numbers as sizes there, and asks for a look at each of them.

## How it is counted

- **A size** is an entry of `truth.json` of the kind `size`, `hole`, `angle`, `basic` or `thread`. A size that stands there in pieces is put together first; the test lists these pieces. Tolerance frames, surface signs, notes, tables, the title block and the general tolerance are no sizes here.
- **Clean copy:** what `drawn` says, else `text`. All sizes count.
- **Scan:** entries with `sure: "no"` are left out, so there are fewer sizes. With `"both read it"` only a point or a small letter cannot be seen, so `drawn` is what has to be read.
- **Right** means kind, value, tolerance, count, words such as THRU or MAX, and "for reference". One of them wrong is wrong. A word THRU, HEX, MAX, MIN or X 45° that the page adds and the sheet does not have is wrong too. Any other text beside the number, such as a note nearby, is wrong when the page does not ask for a look.
- **Marked** means that the page asks for a look at this size. **Not marked** means that it could pass without one.
- **Missed** means that the page offers no size at that place; on the clean copies all 19 are still shown to the person, 14 in the list of texts that are no sizes and 5 as words beside another size that is marked (for the scans this was not checked).
- **Not a size, marked:** the page offers a number as a size that is none, such as the number of a note, and marks it. Without a mark it counts as wrong and not marked. On a scan a marked reading at a place that is left out does not count.

## When the test fails

The table is the limit; the test reads it from this file. A row fails when fewer sizes are right, fewer are right with or without a mark, more are missed, or more numbers are offered that are no sizes. One size that is wrong and not marked fails always.

A change that makes a number better, or that trades one for another with a good reason, brings the table up to date in the same pull request. `-v` lists each size that is not right:

```sh
sh web/build.sh target/web-page
node web/tests/old-us.mjs target/web-page target/smoke google-chrome clean -v   # or scans-1, scans-2
```

The reader was not changed for these sheets.
