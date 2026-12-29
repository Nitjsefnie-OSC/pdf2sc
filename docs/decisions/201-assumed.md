# 201: What is assumed when the drawing leaves a size out

**Status:** the three assumptions and their limits are [decided by the owner](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8163603472). How they are built, and each number below, is proposed in the pull requests that add this file and its parts.

| Missing | What is taken | Marked "check this:" with |
|---|---|---|
| The place of a hole | the middle of its view, when it is drawn there both ways | "is it in the middle?" |
| The size of some of several equal rounds | the one size that stands at one of them | "is it for all 4 equal rounds?" |

**The third assumption,** a length that is measured from the lines when their scale is sure, comes with a pull request of its own. Until then such a length is a question, as before.

One rule, in Rust, for the importer and the page: [lack.rs](../../plugin/src/build/lack.rs) says what can be taken, [assume.rs](../../plugin/src/assume.rs) takes it. Nothing is taken as long as the drawing itself gives a part. When there is no part all the same, nothing of it stays, and the person reads the question with the reason why it was not taken.

## What speaks against it

Each of these makes it a question again:

- **A text** anywhere on the sheet that says that it is not to scale, or that nobody shall measure on it: `NOT TO SCALE`, `NOT TO BE SCALED`, `DO NOT MEASURE`, `N.T.S.`, `SCALE: NONE`, and the same in the other languages of the sheets that were seen. Also when the label `SCALE` and its `NONE` are two texts, or when the scale in the title block is `NONE`.
- **A size that does not fit its lines** in that view. In a view that is stretched, or that has a piece broken out, what looks even or equal proves nothing.
- **Another size.** A size of the drawing always wins, also one for reference. A round with a size of its own keeps it.
- **Another width of line:** one of the equal rounds is drawn in another width than the others. It [can be only a mark](201-drawn-holes.md).
- **A count at the size:** `1X Ø6` is not for all of them. The reader says that it read a count, also when that is 1.
- **A dimension line whose number could not be read,** to the middle of the view or across one of the equal rounds. The drawing gives the size there, and only the program does not know it.
- **A size that was seen and could not be used,** when it can be about what is missing. One at another place is not. One without a line can be about anything of its kind, but a number that is surely larger than the whole view is no place and no round in it. An angle never is.
- **A file of sizes without its drawing.** It does not say what else stands on the sheet, so nothing is assumed from it.

## When a size does not fit its lines

Each size of a view, also one for reference, is compared with the lines that it stands at; a diameter or a radius with its round. The longest one is the measure for the others, and one that disagrees is enough, also one that was read with doubt. The scale of another view, or the one in the title block, proves nothing here: a detail often has a scale of its own. In a view without a size to compare, nothing speaks against what is drawn in the middle.

**The limit is 0.2 points of the paper** (0.07 mm), and in proportion more for a length beside the longest one. It was chosen from 141 comparisons of a size with its lines on real drawings: 120 were within 0.12 points, one was at 0.25, one at 0.7, and 19 were off by more than 15. So 0.2 lies in the gap between how exactly CAD programs draw and what is not drawn to scale. A limit in per cent would let a long size be off by more than a small step is long.

## Not assumed

- **Flat parts from a picture, and outlines that go by angles** ([31](31-outline-to-part.md)): there a person answers each question on the page.
- **The panel for a part in an open design:** it goes by the file of sizes.
- **Rounds that their view shows only dashed** (#110): what speaks against it is looked for at the full lines.
- **More than one hole about the middle,** such as a row or a circle of holes: the importer and the page ask for these as before.

**What can go wrong.** A hole that is meant to be a little beside the middle, by less than 0.2 points of the paper, is put into it. A break in a view that no size spans looks like a shorter part, with another middle. That is why each is marked, and the finished part is compared with all lines of the drawing as before.

**Cost to change.** Small. No file format changes; the numbers above stand as constants with a name.
