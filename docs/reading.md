# How the page reads a drawing

A PDF from a CAD program holds its text with places and its lines as lines. The page takes both with pdf.js and joins them by geometry. There is no AI in it, nothing is learned, and nothing leaves the browser. A scan holds only a picture: [another part of the page](#scans-photos-and-screenshots) finds its lines and letters first, and then the same rules join them.

Everything that is read is a **proposal**. Only a person confirms.

## What it looks for

| On the drawing | Read as |
|---|---|
| `120`, `12,5`, `.375`, `3 7/16`, a fraction with its bar | length |
| `Ø9`, `9 DIA`, a drawn Ø | diameter |
| `R5` | radius |
| `45°`, `36° 52'` | angle |
| `4X Ø9`, `4 x 9` | the same size four times |
| `±0.1`, `+0.1` over `-0.05`, `+0.021 0` | tolerance |
| `25.00` over `24.98` | the upper limit, and the lower one as its tolerance; the page says so |
| `(40)`, `40 REF` | only for reference; never confirmed together with others |
| `±0.1` or `4X` a little away from a number | the tolerance or the count of the only size near it, and the page says that it stood apart |
| `Ø20 h7`, `60 MAX`, `60 TYP`, `Ø40 B.C.`, `4X Ø9 EQ SP`, `60 BSC`, `Ø20 THRU` | the size, with the words as they stand on the drawing |
| `10 x 60` | ten times 60, in doubt: it can also be 10 by 60 |
| `5.00 [127.0]` | the size in the drawing's unit; the other one is told beside it |
| `M20 x 1.5`, `2 x 45°`, a depth | a note |
| `3/8-16 threads 5x`, `4X 1/4-20 UNC`, `1/4 NPT 2X` | a thread, as a note with its count. A count that is not clear, as in `4X 3/8-16 UNC 2 PLACES`, `2X 4X M6` or `3/8-16 THREADS, 5 REQD`, asks for a look |
| `10-32 THREADS`, `20 - 25 THREADED` | a thread that can also be a range, so it asks for a look; with spaces around the line it is a length of 20, in doubt |
| `0.8` over `.03` on a drawing in mm | 0.8, with its rounded inches; it asks for a look |
| `1.25 THREAD LENGTH`, `5/16 TAP DRILL` | the size, in doubt: without a pitch it is no thread |
| `1.` `2.` `3.` below each other, each with words behind it | a list of notes: no number in it is a size. What stands at a dimension line, a circle or a leader of its own stays a size, and the list ends there |

A size whose leader has no arrow, near a list of notes, stays a size and asks for a look.

Numbers in the title block, tolerance frames, notes, tables, item circles, zone letters and scales are no sizes. They stand in a list of their own, "Not taken as sizes"; one press makes a size of them.

The same list also names what the page could not place: tolerances that belong to no size, dimension lines without a number, and comments, stamps and form fields of the PDF. Then it is open from the start.

What lies farther outside of the page than the page is large is left out. Step 1 says how many texts were left out like this, or because they are invisible, cut away by a clip path, very small or very large.

## No text is lost in silence

The page does not need to know a text to be careful with it. **Every** text near a size that it did not take in full, with or without digits and in any direction, makes that size doubtful and is shown beside it: `±0.1 TYP`, `H7/g6`, `SEE NOTE 3`, `AFTER PLATING`. The same holds for a number near it that is no certain size itself. "Near" is up to 3 letter heights beside the size, or 1.5 above or below it. A tolerance frame counts as such a text, and so does a comment, a stamp or a form field of the PDF that lies on the size or near it: it can be a correction. At most six are named at one size, and then how many more there are; those that belong to no size stand in the list.

At the end the page goes through all texts of the drawing once more: each one is in a size, is told beside one, or is in the list "Not taken as sizes". How many are in that list stands in sight in each of the three steps, also while the list is closed. `web/tests/made-up.mjs` tries this with 400 made-up texts at 4400 places.

## Hidden texts

A PDF can hold texts that nobody sees: on a layer that is off, as for the other unit or another language, or invisible ones. They are not read, and neither is a text outside of its clip path. For a clip path the page takes the box around it, so a text in a corner that a round path cuts away is still read. A text of which only a part is inside is doubtful. A visible text at the same place stays: the page finds each letter again in the order in which the file draws it, not by its place.

In a few files that is not certain, for example when an equal text stands outside of the page, or when a part of one text is hidden. Then the text stays, step 1 names it, and its size is doubtful and needs a look of its own. `web/tests/layers.mjs` tries this.

## How a number finds its line

Arrows (filled, open, slashes) make dimension lines, leaders to circles, and the round lines of angles. A number belongs to the line that it stands on, above, or behind. When two lines are equally near, the length that fits the scale wins, and the page says that there was another one. A number without a line is "not joined". Arrows between two narrow places side by side can belong to them or to the place between them: the number takes the one that fits the scale. In a chain, a number at one end never belongs to a place beyond the next arrow, also when it does not fit the nearest one. When a number fits one line but stands as near, or nearer, to another one that it does not fit, the page asks for a look: the length alone does not say which line it belongs to. It does not ask when that other line has a number of its own that fits. A number that was pushed out to another line asks for a look too. A line or a narrow place in a chain that has no number is listed, also a line with a gap in which the page finds no text: there the number is missing, or is drawn as lines. Not listed are a line with more than one gap, and a narrow place between two wide ones that shares both of its arrows with them: it may have no size at all. A number that stands there is joined to it. When a number has no line because another one took it, and that one could stand at a free line, both ask for a look. A line with a gap is left out only when all that stands in the gap is the number of a narrow place beside it, without a doubt. A line may also run over its arrow to the number, as from the middle of a round. Two numbers in rows, each at a dimension line of its own, are two sizes, not two limits, also when the line is drawn in pieces. A bar without arrows between two limits is no dimension line, and limits may also stand above and below their line. The order in which a program wrote the lines does not change the result. A fraction whose bar is crossed by an upright line, as a centre line, stays one and asks for a look. Two units above each other are one size; when their tolerances do not say the same, the page asks which one is right.

Two limits stay together also when the rows of other dimensions are close by: a line at which another number stands never splits them. Two limits stand equally far above and below their line, and on one drawing the numbers stand equally far over their lines: that tells limits from two sizes, and when the two signs do not agree, the page asks. When a number could be a limit of two sizes, the page takes the more likely one, and asks for a look at both.

## The scale

The number of the sheet is no scale: `1/1` or `1/2` in the sheet's own cell, which has lines on all sides and holds the word SHEET and no other word of a title block. Everywhere else such a pair counts as a scale, and when it does not agree with the others, the page says so and takes none.

| Title block and lengths | What the page does |
|---|---|
| both say the same | sets the scale, and says why |
| both say the same if the unit is, say, inches, but no unit is written | asks |
| they differ, as when a page was printed smaller | asks which one is right |
| only one of them says something | asks whether to use it |
| nothing is known | you mark a known length |

## How sure it is

The percentage is no measured chance. It begins high and gets lower for each doubt: not joined, does not fit its line, another line as near, a sign that cannot be read, other words beside it. The row and the form show the reasons, the form also other readings. "Confirm all that fit" takes only sizes with 80 % or more that fit their lines and have nothing else open.

A size needs **a look of its own**, however sure it is, when something beside it can change what it means: a fit, a limit, `TYP`, a bolt circle, a tolerance that stood apart, any text near it that was not taken in full. Only `THRU`, counterbore and countersink do not ask for it. The words go into the name of the size, as far as they have room there and it is clear whose they are, so they are in the saved file.

When a saved work is opened again and an open proposal in it says something else than the drawing, the page shows both and asks for a look.

## How well it works

[tests/drawings](../tests/drawings) has fourteen drawings of ours with every size written down, and a program counts: right, wrong, missed, invented. The same fourteen are drawn again in 15 other styles.

```sh
node web/tests/reading.mjs target/web-page target/smoke/drawings -v
```

`web/tests/random.mjs` makes random pages: rows close together with and without limits, and chains whose numbers are right, changed, copied or missing. No wrong size may be without a mark there. With a second page it reads the same pages with both, for a table before and after a change.

These drawings and the reader have the same author, so a good count here shows that nothing got worse, not that each drawing of the world is read well.

## Scans, photos and screenshots

A page without text that a program can read is read as a picture, on your computer:

1. The paper is made even and the sheet is turned straight.
2. What has the size of letters goes to the text recognition (Tesseract), row by row. Points, `Ø`, `±` and `°` are known by their shape. Each digit is compared a second time.
3. The rest becomes lines, circles and arrow heads.
4. The rules above join each number to its line.

**A scan can be misread, so each size from it has a mark and needs a look of its own.** Its piece of the scan stands beside the number. A digit that can be another one is shown both ways, and so is a number that would fit its line better. The scale and the unit are asked. "Confirm all that fit" never takes a size from a scan.

What it cannot do:

- handwriting and old hand lettering, and letters under about 2 mm at 300 dpi;
- tolerance frames and surface signs;
- straighten a photo that was not taken from straight above;
- read a letter that touches a line. It says that something stands close to the number.

Look over the whole drawing for sizes that are not in the list. How many it reads right, wrong and not at all: [the table](decisions/5-scans.md). `node web/tests/scans.mjs target/web-page target/smoke google-chrome 0 -v` measures the first row of it and lists what is not right.

### A clean picture of one flat outline

Such a screenshot has a reader of its own (`web/page/flat*.js`), before the one above:

1. The thick dark lines are the outline. It has to be one closed way of straight edges.
2. The thin lines with arrows are dimension lines. The place of their ends says which edge, or which two corners, each one measures.
3. The numbers and the lengths of their lines agree on one scale. Nobody sets it.
4. The corners are worked out from the sizes. What follows from others is filled in, with the reason. What does not fit, is missing, or can be read in two ways is asked.

What counts as read, and what is asked: [the decision](decisions/31-outline-to-part.md). `node web/tests/flat.mjs target/web-page` takes away, blurs and changes one size after the other of a plate of ours: the same part has to come out, or a question. When something else is on the picture, such as a hole or a round corner, this reader leaves it to the one above.

## What it does not read

- Handwriting, and small or hand-made letters on a scan.
- The meaning of tolerance frames, fits (`H7`), surface signs and welding signs. The page shows a fit, but not its limits.
- General tolerances, as in a title block: step 1 shows them, but the page does not put them on the sizes.
- Ordinate dimensions, and tables of holes.
- Which view a size belongs to. A detail with a scale of its own is shown as not fitting, with a hint.
- A depth or a thread as a size: they stay notes.
- Pages with more than 6000 texts or 60 000 lines.
