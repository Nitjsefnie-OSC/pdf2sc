# 143: Sizes from the lines themselves

**Status:** accepted, with the rules of [this comment of #143](https://github.com/mkinney/pdf2sc/issues/143#issuecomment-8204596262). They follow from two decisions of the owner: [lines without a scale and without sizes still give a model](https://github.com/mkinney/pdf2sc/issues/143#issuecomment-8201358757), and [a scale is certain when two witnesses agree](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8203088097). Nothing is connected to the plugin or the page yet. The finder is the crate [measured](../../measured); its trial with the numbers is in [tests/measured](../../tests/measured/README.md). Issue: [#143](https://github.com/mkinney/pdf2sc/issues/143).

## The rules

1. **A part, no mere sketch.** Lines give a model also without a scale and without sizes. `CHECK: ` stands before its name, the scale is a parameter (`drawing_scale`, 1:1 where nothing names one), and each size is marked. "Not sure" is a mark and an offer to type one size, no refusal.
2. **A stated scale that the lines cannot contradict is taken,** always with the mark, and the first row of the report names it. It is one witness of the two that a certain scale needs.
3. **1 in 100 is the bound of the trial only.** In the part the measured number has its own error beside it, and it is made round only inside that error.
4. **A second typed size** is offered only when the page looks stretched.

What the crate does of them today: it takes a factor on each sheet with two edges or more, gives each size with its mark, and names in the first row what it went by. Whose turn it is comes in this order: the typed size, the stated scale when the lines do not speak against it, the factor at which the lengths are round when it is only one, 1:1 in mm. **Not built:** the parameter `drawing_scale`, which is the plugin's to make, and the second typed size: it is never offered, because the finder cannot take it yet.

## The idea

A designer uses round numbers. So the true factor between paper and part is the one at which most lengths are round at once, and how unlikely that is by chance is the score. The lines of a vector PDF are exact to a hundredth of a mm, so a sheet with no sizes, or with a text that was read wrong, can still give its sizes.

**It is not enough alone.** The double of each round length is round too, and so is the half, the fivefold and the tenth. And an even number of mm is a sixteenth of an inch at 1.5875 times the factor. Round numbers say "one of these factors"; a witness has to say which.

## The witnesses

| Witness | What it says | Built |
|---|---|---|
| The stated scale | the factor of the drawing, before printing | yes |
| The frame, against the usual frames of A4 to A0, Letter, Tabloid, ANSI C to E, ARCH A to D | how the page was printed: as drawn, to fit (0.90 to 1.10), from paper to paper (0.5, 0.707, 1.414, 2, A4 on Letter and back, Tabloid on Letter), or otherwise | yes |
| The page itself | that it has the shape of a paper, so it is not stretched | yes |
| The named unit | in which unit the lengths have to be round | yes |
| Round numbers in mm, decimal inches and fractions | that the lengths stand out at this factor against the factors beside it | yes |
| A circle that is as high as it is wide, a length in two views | that the page is not longer one way; else by how much | yes |
| One size that a person types | the factor. It wins over the title block | yes |
| Usual sizes: stock, drills, bearings, threads, heights of text | the factor, without a title block | no: each needs a table from a standard that is named with its page. None is written from memory |

The margins of the usual frames (10 mm; 20 mm at the left; 5 mm; half and a quarter of an inch) are from no standard yet: they are our choice. So are the weights of the round numbers and of the kinds of print.

## What makes the factor sure

All of these. Else a factor is taken all the same, the first row says why it is not sure, and a person can type one size:

1. A witness names the factor: the stated scale with a frame that is the usual one of a paper, or a typed size.
2. The lengths are round there: they stand out by two standard deviations against 64 factors beside it. A typed size does not need this.
3. No other paper fits the frame with lengths about as likely; at the double, the half and the like, with numbers about as plain. Letter with a quarter inch free is half of ANSI C with half an inch free: that is not sure.
4. No other factor in the unit of the sheet has lengths that are clearly rounder (then the scale is against the lines).
5. The page is level, or its stretch is seen by circles. A frame says so only when its sides are known to 0.7 in 100: A4 at 100 dots per inch is too coarse.

Without a stated scale and without a typed size it is **never** sure. Without a named unit the unit is sure only when the other one is 100 times less likely.

## What it can never know

- A tolerance, a thread, a finish, a fit, a material: what only a text says.
- A depth that no view shows.
- Whether the paper is 1:1. Without a named scale that is only the assumption that a person can check most easily.
- A title block that states a wrong scale which leaves the numbers round (1:2 for 1:1). In the trial 8 of 100 such sheets are followed. This is why each size keeps its mark.
- Whether a line is an edge at all. The trial begins where the edges are known.
- Which two edges the designer gave a size between. It gives one size for each edge, to the edge that makes the plainest number.

## The numbers

Seed 143, 6000 made-up sheets ([all tables](../../tests/measured/RESULTS.md), [six seeds and what is easier than in life](../../tests/measured/README.md)):

| | sure and right | not sure | WRONG AND SURE |
|---|--:|--:|--:|
| all | 6.5 % | 91.9 % | 96 |
| title block true or silent (4800) | 8 % | 92 % | 0 (six seeds: 2 in 28 800) |
| title block with a wrong scale (1200) | 0 | 92 % | 96 |
| true scale, a unit, a usual frame, page as drawn (121) | 34 % | 66 % | 0 |

**The sizes of a sheet that is not sure are mostly wrong, and each is marked.** Of 42 811 lengths on such sheets 23 % are within 1 in 100 of the true one. The shape is right, and its size is a guess until a person types one size. One typed size makes 30 of 100 of these sheets sure.

A size, three ways (46 800 sizes, the lines used only where the factor is sure or the texts give it): right from the text alone 92.5 %, from the lines alone 6.1 %, from both 94.8 %. Wrong without any mark: 4.4 %, 0, 0.7 %. With both, a text that does not fit its line and has exactly one near reading that does is taken as that reading and marked: `80` where the line says 30.0, `V40` beside 40.0, `125` beside 12.5.

"Right" means within 1 in 100 for the factor and the stretch. Real drawings were **not** tried: the crate begins where the edges are known, and nothing hands it the edges of a page yet.

## What a person will get

- The name of the design begins with `CHECK: `. There is always a file, as in [201](201-always-a-file.md), and it says of each size that it was measured.
- One row first: "Measured from the lines: the sheet has no sizes. Factor 0.97: it was printed smaller. Scale 1:1 from the title block."
- Each size has the note "measured, check this: 50 mm (the lines measure 50 ± 0.04 mm)", or "measured, check this: 23.37 ± 0.04 mm, and no round number is near".
- When the factor is not sure, the row says why and what was taken: "… it names no scale, and the double of each length is as round. The scale 1:1 was taken." The offer is "Type one size that you know." The typed size then names the factor for all sizes. Who has typed one is asked again only when that size is the trouble.
- When a text was read too: a size gets a mark when its text did not fit its line, or when no number was read and the line gave it.

## Still to do

- A count on real drawings, when slices 5 and 6 hand on the edges.
- Its place in slices 7 and 8, and its first user.
- A second typed size, the other way, for a page that looks stretched.
- A sheet that says NOT TO SCALE gets a warning about its proportions too: the caller has to read that, the crate sees no text.
