# One value, one test: what does it say?

A whole sheet that fails does not say why. So each value is cut out and read alone ([#525](https://github.com/mkinney/pdf2sc/issues/525), kind A). What it measures (kind B) is tested in [slice 7](../../07-ties/sheets/README.md#one-value-with-its-line). One feature with all its sizes (kind C) is still to come.

**What is one value:** a size with its limits above each other (size, upper, lower), a note with all its rows, a sign with its number (a surface finish sign and which of the three it is, a datum letter in its box, a number in a ring, a weld sign), a frame with all its cells.

**A gap counts.** `4` with a lower limit of 0 is never `40`. A sign of which only the number is read is wrong.

| File | What it does |
|---|---|
| `examples/values` | `cut` takes the values out of PDFs that draw their letters as outlines or strokes, with the groups of the [catalogue](../README.md#the-catalogue-what-real-sheets-use-each-shape-labelled-once); `ask` reads each alone; `lines` writes all ink of a page, for kind B. |
| `values.py` | The judge. What a value is comes from two lists of labels for its shapes, by two readers who did not see each other's list. |
| `values_eye.py` | Draws pages of 80 values with what each is and what was read, for the eye. Needs Pillow, runs by hand. |
| `values_made.py` | 300 values of our own in free fonts, in 25 ways to write one. |
| `draftforge/` | 50 sizes cut out of free drawings ([source and licence](draftforge/README.md)). |
| `test_values.py`, `values.tsv` | The test, and what is not right today. It is red when a value does worse, and when one does better, so that the list stays true. |

Real lettering by hand, cut out of old public-domain plates, has its own test: [hand](hand/README.md).

## The words

- **right**: read as it is, and sure. **right, marked**: read as it is, with a doubt.
- **wrong, marked**: read as something else or only in part, with a doubt.
- **WRONG**: the same without a doubt. A number that comes out as two sure texts is WRONG: nothing says that they belong together.
- **nothing**: no text at all.

## Our own values, and those of DraftForge

| way | right | right, marked | wrong, marked | WRONG | nothing |
|---|---|---|---|---|---|
| whole number | 8 | 4 | 0 | 0 | 0 |
| with a point | 8 | 0 | 4 | 0 | 0 |
| diameter | 9 | 2 | 1 | 0 | 0 |
| radius | 8 | 2 | 2 | 0 | 0 |
| chamfer | 9 | 1 | 2 | 0 | 0 |
| angle | 8 | 4 | 0 | 0 | 0 |
| thread | 6 | 3 | 3 | 0 | 0 |
| count | 9 | 3 | 0 | 0 | 0 |
| depth | 8 | 3 | 1 | 0 | 0 |
| hole note of two rows | 0 | 1 | 11 | 0 | 0 |
| plus and minus | 4 | 3 | 5 | 0 | 0 |
| two limits | 0 | 2 | 12 | 0 | 0 |
| a lower limit of 0 beside the size | 0 | 6 | 4 | 2 | 0 |
| fit | 6 | 3 | 3 | 0 | 0 |
| finish, machined | 0 | 0 | 3 | 9 | 0 |
| finish, not machined | 0 | 0 | 3 | 9 | 0 |
| finish, any way | 0 | 0 | 2 | 10 | 0 |
| frame of a tolerance | 0 | 0 | 10 | 2 | 0 |
| datum letter in its box | 0 | 0 | 12 | 0 | 0 |
| basic size in its box | 0 | 0 | 12 | 0 | 0 |
| number in a ring | 0 | 0 | 12 | 0 | 0 |
| weld | 0 | 0 | 12 | 0 | 0 |
| note in Chinese | 0 | 0 | 12 | 0 | 0 |
| two letters of a section | 10 | 1 | 1 | 0 | 0 |
| a wide gap behind the point | 1 | 0 | 4 | 7 | 0 |
| sizes of DraftForge | 45 | 4 | 1 | 0 | 0 |
| all | 139 | 42 | 132 | 39 | 0 |

## Private drawings, counts only

2,495 sheets, none refused, 52,140 values. Of these 50,363 have an answer: 12,131 different ones, each judged once and counted as often as it comes.

| kind | right | right, marked | wrong, marked | WRONG | nothing | of | different |
|---|---|---|---|---|---|---|---|
| plain sizes | 21,740 | 5,475 | 1,923 | 752 | 5 | 29,895 | 4,265 |
| radii and chamfers | 757 | 255 | 89 | 29 | 0 | 1,130 | 275 |
| holes and threads | 2,091 | 1,664 | 609 | 53 | 0 | 4,417 | 2,230 |
| tolerances | 1,176 | 751 | 1,600 | 52 | 0 | 3,579 | 2,074 |
| signs | 0 | 0 | 2,513 | 61 | 183 | 2,757 | 279 |
| Chinese notes | 0 | 0 | 5,367 | 6 | 241 | 5,614 | 2,452 |
| the rest | 1,600 | 461 | 893 | 7 | 10 | 2,971 | 556 |
| all | 27,364 | 8,606 | 12,994 | 960 | 439 | 50,363 | 12,131 |

**How sure these counts are:**

- The labels were given by AI agents in two readings that did not see each other, not by a person. Where the two differ there is no answer.
- 1,352 values have a shape without a sure label, most of them shapes that come only once. 425 more are a piece of a value, or two values in one cut. None of these 1,777 is in the table.
- Agents looked at all pages of the run before the last repairs of the cutter. They found 16 faulty cells among 4,270 of the plain sizes, and about 560 in the other kinds, nearly all from the cutting and not from a label. The faults that came often were then repaired. The pages of the last run were only looked at in samples, so some faulty cuts are still in the counts.

The drawings, the cut values, the answers and the pages are private and stay outside of this repository.

## What is wrong most often

| cause | issue |
|---|---|
| a wide gap behind the decimal point: one number comes out as two sure texts (889 of the 960) | [#546](https://github.com/mkinney/pdf2sc/issues/546) |
| the limits beside a size are read into its number | [#547](https://github.com/mkinney/pdf2sc/issues/547) |
| the box, ring or frame around a text is not handed on | [#548](https://github.com/mkinney/pdf2sc/issues/548) |
| the sign of a surface finish | [#514](https://github.com/mkinney/pdf2sc/issues/514) |
| Chinese notes | [#495](https://github.com/mkinney/pdf2sc/issues/495) |
| the point or dash as a text of its own, the counterbore sign, 0 as O, ± | [#515](https://github.com/mkinney/pdf2sc/issues/515), [#516](https://github.com/mkinney/pdf2sc/issues/516), [#517](https://github.com/mkinney/pdf2sc/issues/517), [#519](https://github.com/mkinney/pdf2sc/issues/519) |

## By hand

    cargo build --release -p pdf2sc-letters --example values
    python3 -I slices/02-letters/tests/test_values.py [--write]
    target/release/examples/values cut OUT [--labels LIST] FILE.pdf ...
    python3 -I slices/02-letters/tests/values.py judge CASES ANSWERS --a A.tsv --b B.tsv
    python3 -I slices/02-letters/tests/values_eye.py sheets CASES ANSWERS OUT
