# 301: The simplest parts that a person at home draws become a part

**Status:** accepted, 2026-12-29, for [#301](https://github.com/mkinney/pdf2sc/issues/301). The two points that it put before the owner (below) are accepted by the rule "build first, mark each guess" ([#188](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8187397863), [#301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8203088097)): one clear note about the thickness is taken and marked, and dashed lines that fit only one projection decide it, with a mark. The acceptance came to this branch with the order for its work and has no comment of its own on GitHub yet; the pull request asks for one. It is about the Rust reader and the builder that open a PDF in SolidCraft. The web page reads a PDF with the same reader ([#303](https://github.com/mkinney/pdf2sc/issues/303)), so it reads these texts the same way; it builds no part and takes none of the builder's rules.

An example of a home drawing, a plate 1 x 1 x 1/4 inch with a hole of 6 mm in its middle, was drawn cleanly in seven ways, and none of them gave a part ([the report](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8203078762)). Such sheets leave out what a drawing by the book has: the place of a hole in the middle, the unit, the scale, the sign Ø, a second view.

**What it rests on, decided by the owner:** the part is built on the first drop and each guess is marked ([#188](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8187397863)); a place without a size is measured when the scale is certain, and the scale is certain when two independent witnesses agree ([#301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8203088097)). A mark is "check this" at the size, a row among the first of the report, and `CHECK: ` before the name of the design.

## The rules

Each rule is general; none knows a plate.

| Rule | Mark |
|---|---|
| A line that the file writes as a closed path is that one line, not two. A leader drawn by hand, whose tip touches one circle only and misses its middle by less than 30 degrees, means that circle | none: it is how the file is read |
| `6mm HOLE` without Ø is the diameter of a hole. DRILL, REAM, BORE and HOLE at a round hole say nothing about its shape. `(4) 8 DIA` is four times. A depth may have its unit sign: `.25" DEEP` | as before: a number without Ø at a circle says "check this" |
| A hole and its counterbore in one line, `Ø5 THRU ⌴Ø9 ↧6`, are read as the two lines that a drawing by the book has. Three bare numbers, `5 DRILL 9 CBORE 6 DEEP`, stay a question | as two lines have it |
| **The scale of a view is certain** when two sizes of different length agree on it, the own size of a hole among them, or when one size on its line agrees with the scale that the sheet states (`SCALE 2:1`, a page in points). Then a place without a size is measured | each measured place |
| **A unit of its own.** The sheet names no unit, its stated scale fits two lines or more in one unit, and the own line of a size fits only in the other unit: that size is taken in the other unit | the size, and the unit of the sheet |
| **The thickness in a note.** A part of one view, no size and no typed number says how thick it is, and one note does: `1/4 THK`, `THICKNESS 6 MM`, or the stock with a unit, a point or a fraction (`1/4 PLATE`, `MATL .25 ALUM`, `MATL 3/16 IN ALUM`). The note has one number and no word that is not known, and all such notes agree. Each note of the sheet and the field MATERIAL are read for it | the thickness, and a row with the note |
| **How the views stand.** No word names the projection: when both make the same part, nobody is asked. When one makes a part and in the other the dashed lines of a view show nothing, the first one is taken. Not for a turned part, whose end view decides, and not for a file that the page saved: "Build the part" asks as before | "Assumed: … projection" |

## What stays a question

- A bare whole number beside a word for stock: `5 PLATE`, `MATL 4 ALUM`. It is never taken, and when it differs from what a clear note says, that note is not taken either. 304 STEEL and 6061 ALUM name an alloy and say nothing. That the lines of a second view confirm such a number is not looked at yet: a part with a second view has its thickness from that view.
- Two notes about the thickness that differ, and a part of one view that says nothing about it.
- A sheet without a unit whose lines fit both, and one whose signs speak against each other.
- A part that is not the same in both projections, when the views do not decide.
- With "Stop and tell me" nothing of the above is taken.

## What this changes (both accepted, see the status)

1. A thickness in a note was never taken ([#196](https://github.com/mkinney/pdf2sc/issues/196): the report names the text, the person types the number). Now one clear note is taken and marked.
2. A sheet that names no projection was always asked about when the two projections differ. Now dashed lines that only one of them explains decide it, with a mark, when a sheet is opened. A saved file is asked about as before.

## Not done

- A hole in the middle in one direction only, and a pair or a row that stands evenly about the middle: such places are measured and marked when the scale is certain, and asked about when it is not. [201-assumed.md](201-assumed.md) still holds for rows.
- Another view as a witness for the scale.
- A thread drawn in the middle of a part without a size for its place: only a plain hole is put there.
- The round ends of a slot, whose radius follows from its width, and a counterbore whose hidden lines the builder does not match: both end as a question. They are the largest groups left in the family.

## How it is held

- [tests/plain/seven](../../tests/plain/README.md): the seven sheets and two with the hole beside the middle. Each gives the plate (3917.224 mm3, its box, one hole of 6 mm at its place), marked.
- [tests/plain/make.py](../../tests/plain/make.py): a family of 208 made-up sheets of 13 simple parts, each with its true part. [test_family.py](../../plugin/importer/ci/test_family.py) opens them in SolidCraft and counts: right, right and marked, asked, wrong and marked, wrong without a mark. The last one fails the test, and so does a right part without a mark from a sheet that leaves something out.

## Dropped

- **To take the script that drew the seven sheets.** It imports a PDF library under the AGPL, which [AGENTS.md](../../AGENTS.md) does not let into the repository. The sheets are ours and are here; the family has its own maker without packages.
- **A special case for a plate with one hole.** It would pass the seven sheets and nothing else.
- **To put a hole in the middle because it is nearly there.** A hole beside the middle is measured, or asked about.
