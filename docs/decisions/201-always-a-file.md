# 201: A SolidCraft file also without a part

**Status:** proposed in the pull request that adds this file, for [#201](https://github.com/mkinney/pdf2sc/issues/201).

Most drawings of strangers give no part. Until now the importer then showed the sheet with all its lines at the size of the paper, and the web page saved nothing. Now both give what was read, for the person to go on with:

| What | How |
|---|---|
| the outline of each view | one sketch for each, in true size, on its place of the sheet. The lines are real ones and share their corners, so most outlines can be extruded as they are. Dashed lines inside a view are for construction |
| the sizes | parameters, as with "Review first" |
| the drawing | the picture, as large as the sketches, visible under them. In the importer all its lines are a hidden sketch too |

**It is no finished part, and says so** in the name of the design ("NOT A FINISHED PART, only sketches and sizes"), in the name of each sketch, in the first line of the report, and on the page also in the name of the file. There is never a body in it.

## How large the sketches are

`plugin/src/sketches.rs` decides it, for the importer and the page alike:

1. **The sizes say it:** two or more agree with their lines, and they are more than half. Then a view is sure when most of its own sizes agree too, or when it has none and lines up with a view that is sure.
2. **Else** the known length of the file, then the scale in the title block, then the paper at 1:1. No view is sure then.

A view that is not sure is called "check this: size of view 3". That is so for a detail in another scale and for a picture seen aslant.

## What is taken here, and never for a part

- **The unit,** when the drawing does not name one for sure. A part [stops there](187-unit-from-the-sheet.md). For the sketches the one is taken that fits the scale of the title block, or that has more signs. Each size says "check this:", and the report has a row that names the unit. A drawing in cm, m or feet gets its sketches by the scale of the title block, and no sizes.
- **More lines than a file of sizes can hold.** The importer has them all, and sketches need no such limit. A view of more than 4000 lines is no sketch.

## What is left out

- When the page asks a question (the thickness, a missing place), the button waits for the answer, as before.
- A scan, or a sheet without a shape that goes around something, has no sketches. A sheet whose frame is drawn like the part and does not lie at the edge of the page can be one sketch with its frame; its scale is then marked.
- "Review first" is as it was: the sheet and the sizes.
