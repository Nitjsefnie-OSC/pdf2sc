# 143: Sizes from the lines themselves

**Status:** proposed. Nothing here is decided by the owner, and nothing is connected to the plugin or the page. The finder is the crate [measured](../../measured); its trial with the numbers is in [tests/measured](../../tests/measured/README.md). Issue: [#143](https://github.com/mkinney/pdf2sc/issues/143).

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

The margins of the usual frames (10 mm; 20 mm at the left; 5 mm; half and a quarter of an inch) are *proposed* and from no standard yet. So are the weights of the round numbers and of the kinds of print.

## What makes it sure

All of these, or it is a question:

1. A witness names the factor: the stated scale with a frame that is the usual one of a paper, or a typed size.
2. The lengths are round there: they stand out by two standard deviations against 64 factors beside it. A typed size does not need this.
3. No other paper fits the frame with lengths about as likely; at the double, the half and the like, with numbers about as plain. Letter with a quarter inch free is half of ANSI C with half an inch free: that is asked.
4. No other factor in the unit of the sheet has lengths that are clearly rounder (then the scale is against the lines).
5. The page is level, or its stretch is seen by circles. A frame says so only when its sides are known to 0.7 in 100: A4 at 100 dots per inch is too coarse.

Without a stated scale it is **always** a question. Without a named unit the unit is sure only when the other one is 100 times less likely.

## What it can never know

- A tolerance, a thread, a finish, a fit, a material: what only a text says.
- A depth that no view shows.
- A title block that states a wrong scale which leaves the numbers round (1:2 for 1:1). In the trial 8 of 100 such sheets are followed. This is why each size keeps its mark.
- Whether a line is an edge at all. The trial begins where the edges are known.
- Which two edges the designer gave a size between. It gives one size for each edge, to the edge that makes the plainest number.

## The numbers

Seed 143, 6000 made-up sheets ([all tables](../../tests/measured/RESULTS.md), [four seeds and what is easier than in life](../../tests/measured/README.md)):

| | right | asked | WRONG AND SURE |
|---|--:|--:|--:|
| all | 6.5 % | 91.9 % | 96 |
| title block true or silent (4800) | 8 % | 92 % | 0 (four seeds: 1 in 19 200) |
| title block with a wrong scale (1200) | 0 | 92 % | 96 |
| true scale, a unit, a usual frame, page as drawn (121) | 34 % | 66 % | 0 |

A size, three ways (46 800 sizes): right from the text alone 92.5 %, from the lines alone 6.1 %, from both 94.8 %. Wrong without any mark: 4.4 %, 0, 0.7 %. With both, a text that does not fit its line and has exactly one near reading that does is taken as that reading and marked: `80` where the line says 30.0, `V40` beside 40.0, `125` beside 12.5.

"Right" means within 1 in 100 for the factor and the stretch. Private real drawings were **not** tried: the job that wrote this could not read their folder.

## What a person would get (proposed)

- The name of the design begins with `CHECK: `. There is always a file, as in [201](201-always-a-file.md), and it says of each size that it was measured.
- One row first: "Measured from the lines: the sheet has no sizes. Factor 0.97: it was printed smaller. Scale 1:1 from the title block."
- Each size has the note "measured, check this: 50 mm (the lines measure 50 ± 0.01 mm)", or "measured, check this: 23.37 ± 0.01 mm, and no round number is near".
- When it is not sure, no size is given, the row says why in one sentence ("… the frame fits two papers."), and the question is "Type one size that you know." The typed size then names the factor.
- When a text was read too: only a size whose text did not fit its line gets a mark.

## Open, for the owner

- Whether sizes that are only measured may make a part at all, or only a sketch to check.
- Whether a stated scale that the lines cannot contradict is enough to be sure. Here it is, and 96 of 1200 lying title blocks are followed.
- Whether the bound of 1 in 100 for "right" is the wanted one.
- The second typed size (the other way) for a page that may be stretched: with one size, 30 of 100 asked sheets are settled.
