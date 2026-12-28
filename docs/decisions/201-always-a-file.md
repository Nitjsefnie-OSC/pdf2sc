# 201: A SolidCraft file also without a part

**Status:** proposed in the pull request that adds this file, for [#201](https://github.com/mkinney/pdf2sc/issues/201).

Most drawings of strangers give no part. Until now the importer then showed the sheet with all its lines at the size of the paper, and the web page saved nothing. Now both give what was read, for the person to go on with:

| What | How |
|---|---|
| the outline of each view | one sketch for each, in true size, on its place of the sheet. The lines are real ones and share their corners, so most outlines can be extruded as they are. Dashed lines inside a view are for construction |
| the sizes | parameters, as with "Review first" |
| the drawing | the picture, as large as the sketches, visible under them. In the importer all its lines are a hidden sketch too |

**It is no finished part, and says so** in the name of the design ("NOT A FINISHED PART, only sketches and sizes"), in the name of each sketch, in the first line of the report, and on the page also in the name of the file. There is never a body in it. SolidCraft calls a design after its file once it is saved; the sketches keep "(no part)" in their names.

## How large the sketches are

`plugin/src/sketches.rs` decides it, for the importer and the page alike:

1. **The sizes say it:** two or more agree with their lines, and they are more than half. Then a view is sure when most of its own sizes agree too, or when it has none and lines up with a view that is sure.
2. **Else** the known length of the file, then the scale in the title block, then the paper at 1:1. No view is sure then.

**No view is sure while the unit is not known,** also when it is only likely by its signs or was filled in as last time: in a wrong unit the sizes agree with each other just as well, and all is 25.4 times too large or too small. The report has a row about the unit then. A unit that a person chose against the drawing counts as not known here, in the importer and on the page: the drawing names the other one, both, or one that is not read, such as centimeters. That is so too when the choice was made on another page of the same PDF.

A size speaks for the scale of a view only when its ends are at places of that view. Any other size near it can only speak against it.

A view that is not sure is called "check this: size of view 3". That is so for a detail in another scale and for a picture seen aslant.

## What is taken here, and never for a part

- **The unit,** when the drawing does not name one for sure. A part [stops there](187-unit-from-the-sheet.md). For the sketches the one is taken that fits the scale of the title block, or that has more signs. Each size says "check this:", and the report has a row that names the unit. A drawing in cm, m or feet gets its sketches by the scale of the title block, and no sizes.
- **More lines than a file of sizes can hold.** The importer has them all, and sketches need no such limit. A view of more than 4000 lines, with its dashed ones, is no sketch.

## Turned parts as strangers draw them

- **Which end a view shows,** on a sheet that does not name its projection. The solid is the same either way, as far as the side view shows it: on a sheet without hidden lines, a recess in one end that is as wide as a step is not seen, and the result then only says "Assumed: nothing is hidden". When both ways give the same steps, and the circles of each end view are exactly those that are seen from that end, the part is built and nothing is asked (`plugin/src/build/which_end.rs`). When the circles fit no end, it stays a question.
- **A diameter beside the end view,** with a straight dimension line above, below or beside it, counts for the circle that is as wide there.
- **A bore that only the end view shows,** on a sheet without any hidden line: its depth is nowhere, so it is a question, as [189](189-page-saves-sc.md) has it for two views. With `THRU` it is a bore from end to end (`plugin/src/build/unseen.rs`). On the page that is one press; the importer gives the sketches and the sizes, and says what is missing.

**Open, for the maintainer:** may such a bore go through and be marked "check this:", as with one view? Until somebody decides it, it is asked.

## What is left out

- When the page asks a question (the thickness, a missing place), the button waits for the answer, as before.
- A scan, or a sheet without a shape that goes around something, has no sketches. A sheet whose frame is drawn like the part and does not lie at the edge of the page can be one sketch with its frame; its scale is then marked.
- "Review first" is as it was: the sheet and the sizes.
