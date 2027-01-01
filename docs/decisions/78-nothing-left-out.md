## #78 - Nothing of the drawing is left out in silence

**Proposed** in the pull request that adds this file. What is counted and named here gets no row in the report when it is proven to be a sign of the sheet, its frame or a line of a size ([358-quiet-report.md](358-quiet-report.md)).

**Why.** A three-cornered bar of 80 × 2 × 2 mm was built as a square one, with twice its volume and every size read right. Its end view was smaller than 20 points, and the builder took everything of that size for a mark of the sheet. Without the end view, it took the end for a square.

**What is used, named or a question.** The plugin and the test builder ask the same questions, except where it is said. Only the plugin names what it left out: the test builder has no person who would read it.

| On the drawing | What happens |
|---|---|
| A small group of lines that lines up with a view | It is a view |
| A small closed shape that lines up with none | A question |
| A small group with loose ends, such as an arrow or a letter; lines that enclose nothing | Counted and named |
| A shape as wide as the page that is not the frame | A question |
| A closed shape in other kinds of lines, in line with a view and outside of all, also with edges inside of it, and when the lines of a size touch it | A question |
| A closed shape in other kinds of lines, in line with no view, such as a table or the sign of the projection | Counted and named, with the place of the largest one |
| The frame of the sheet in another kind of line, with what stands on it, such as a title block, also when other shapes are there, which are counted by themselves. It runs along all four edges of the page, around every view and every mark of a size | From a saved file: named as the frame in a sentence of its own, which says that a view hanging on it would be missing. From a PDF: no word when each face between its lines is known ([358-quiet-report.md](358-quiet-report.md)), else counted and named as the row above. In line with a view it is a question, as above |
| Lines in other kinds beside the views that close nothing and belong to no size, such as a view whose outline has a gap | Counted and named, with the place of the largest group |
| More lines close to each other than the plugin can look through | A question (plugin only) |
| The same, when it hangs on the frame of the sheet | A question (plugin only, the test builder knows no frame) |
| A dashed line that goes on beyond its view | A question |
| A middle line where no round is | [Said, or marked where a hole can be missing](201-asked.md#a-middle-line-without-a-round); a question with "Stop and tell me", and when the part could be round about it. The plugin passes over and names [the two axes of a sheet](201-drawn-holes.md); the test builder still asks |
| A length that no other size ties to the part | A question |
| An edge that is drawn and would not be in the part, because its two ends or two places of the outline fall together: a slightly slanted side, a small step, a small chamfer, also a hidden one of a turned part | From a PDF whose lines meet exactly: it is built, or a slanted side is built straight and a row says which one. Else a question (plugin only) |
| A hole that would get the place of another hole, or of an edge, that is drawn beside its middle and not at it | A question (plugin only) |
| A depth that no hole and no bore has; a diameter off the middle of a turned part; `THRU` on a turned part without a bore from end to end | A question |
| `THRU` beside something that is no diameter; the depth of a size for reference, and the words beside it ([#90](90-what-follows.md)) | Named |

**What a closed shape is.** Each line with a loose end is taken away, again and again. What is left closes a shape. An end is not loose when it lies anywhere on another line, because a program may draw the side of a base and the edge behind a rib as one line. So the lines of a size go, and an edge that ends inside of a view hides nothing. Then each stretch that only joins two shapes is taken away as well: the dimension line between two arrows that are drawn as closed triangles is no shape as wide as its view. The lines of a size that begin at the corners of a view close a larger shape together with it. So the builder also looks at what is closed within the height or the width of each view alone: the lines of the size leave that strip, and the view stays. What goes around a view is the frame of the sheet and is not looked at in this way: two of its marks can stand in line with a view by chance. The first form of this rule wanted every end to meet another end: one edge from a corner to the middle of a side was enough to lose the whole view.

**A depth on a turned part** is right when the bore ends so far from the end where it is open. The part goes by the lengths, and the panel says that the depth changes nothing.

**A side that no view shows is a question.** Two views with straight sides are the same for a square bar, a three-cornered one and one with a round side. The third side is known only when a line of the drawing would be another one for such a part:
- a step, a slanted side or a round in one of the views, which has its edge in the other,
- the walls of a hole or a window that reach both faces.

A blind hole says nothing about the face behind it. The part is looked at piece by piece along the side that is not shown, so a hole in one step of a block says nothing about the other steps.

**An edge that is too small.** The plugin takes ends within 0.6 points as one corner, and places within 0.5 points as one place, because lines do not always meet exactly. A side that is slanted by less than that came out straight, and the part fuller than it is drawn: 1.33 times the volume for a small bar. Now the ends of an edge, the corners of an outline or a window, and the edges of a turned part are not taken as one without a question when they are drawn 0.15 points apart or more. The same counts for a hidden edge of a turned part that goes from one line to another one, and from 0.25 points on for the middle of a hole beside another one or beside an edge of the same view. That is 0.05 mm on the paper, less than a line is wide; the files of our own test sheets are off by up to 0.12 points from rounding. Two arcs that lie on one circle are not two places: a file that rounds its places draws their middles apart ([#188](https://github.com/mkinney/pdf2sc/issues/188)). Two steps of a turned part that go by one diameter are built when a mark says that one is drawn in another width; without that mark they are a question. A straight side that a file draws in short pieces is one side: where two pieces go on straight and nothing else meets them is no corner. None of 189 made-up parts of the round trip changed.

**A small side in an exact file.** In a PDF from a CAD program the ends of two lines that meet are the same to 0.004 points, so a side of 0.025 points or more is no accident of rounding. When a view has such a side, or is hardly wider than its lines, the importer looks at the sheet larger: all its places and its scale times the same number, at most 32, so that every limit of the builder is smaller on the part. The numbers stay as they are. When that gives no part and the side is slanted, it is built straight at its outer place, the sizes of that side alone are not used, and a row says: "Guess: a small slanted side was built straight", with the view, the place and those numbers. The name begins with `CHECK: `. A small step is never made straight. Files whose lines do not meet exactly, pictures, turned pages and plates of one view go the way of before, and so do files that were saved from the web page.

**What a line is, is settled on the paper.** How wide the gap between two dashes is, how flat a stroke of a round or how long the head of an arrow says something about the paper and nothing about the part. On a sheet that is looked at larger such a limit would be too small: a hidden floor in single strokes was no hidden line any more, and its hole came out through. So all of this is done at the size of the sheet, and only then the lines are made larger, each as what it is ([settled.rs](../../plugin/src/build/settled.rs)):

| What is settled | Fixed distances in |
|---|---|
| Strokes in one line are a hidden or a middle line | `dashes.rs`: MEET, GAP, SHORT, OFF |
| Strokes around a middle are a round | `strokes.rs`: MEET, OFF, GRID, FLAT, LONG |
| Pieces that touch each other in a row are one straight edge | `round_edges.rs`: MEET, OFF; LEAST, so many pieces as a row has at least, is a number and no distance |
| Curves that are half turns of a thread are no edges | `drawn_turns.rs`: LONG, OFF, BACK, LEVEL, CLOSE, with MEET of `strokes.rs`. Without a note about a thread as wide the part is marked: `noted_turns.rs`, DEEPER and WIDER, are shares |
| A line that is drawn twice is one | `twice.rs`: GRID, SAME |
| Heads of arrows, and the lines of the sizes in a file with one width of line | `heads.rs`: LONG, SAME, REACH; `of_a_size.rs`: ARROW; `frame.rs`: SMALL |
| Lines that are holes drawn beside a size; letters that are drawn as lines | `drawn_holes.rs` with TOUCH of `page.rs`; `letters.rs`: HIGH |
| Broken views and enlarged details, while the sizes are read | `broken.rs`: NEAR, BEYOND; `enlarged.rs`: ROOM |

Still counted on the larger sheet:
- The limits that take two places as one. That is what the larger sheet is for.
- Marks that are told from a view by their size or by how far they go beyond it: HEAD in `heaps.rs`, SMALL in `frame.rs`, SHORT in `over.rs`, GAP and BEHIND in `across.rs` and `diameters.rs`, BEYOND in `views.rs`, `in_line.rs` and `look_middle.rs`. By the code, a mark that is not known there is one more row or question. This was read and not measured for each.

As a second guard, the larger sheet is not used when a view does not have as many lines, whole rounds and other rounds as at the size of the sheet, seen and hidden each, or when fewer lines are left over to be named.

**"Stop and tell me"** asks when a view has a small slanted side, also where the part could be built: who wants no guess gets the view and the place in the question.

Tried with 704 made-up bars of 0.2 to 12 mm and .008 to .48 inch at four scales ([tests/bars](../../tests/bars/README.md)): 4 came out as another part without a word about it, now none; 170 ended as a question, now 8.

**What it costs.** A plain plate in two views is refused now, although most people would take it for a plate. That is the price: the same two views fit a wedge. The numbers are in [results.md](../results.md#what-the-questions-cost).

**Known gaps.**
- **A slant of less than 0.025 points on the paper is still built straight without a word**, and one of less than 0.15 points in a file whose lines do not meet exactly or that was saved from the web page. For the second kind: on a shaft drawn at 1:1 that is 0.05 mm. The largest difference found is 0.8 % of the volume, on a shaft drawn at 0.6 points for a mm. Nobody can see such a slant on the sheet.
- **Two ways to a part do not look for small sides:** some of the shapes as views, and one view as a flat plate. Such a part has a mark of its own, but no row names the side.
- **A cutting line whose arrow stands a little beside its end** may not be known as one on the larger sheet. This was found by reading; no sheet shows it yet.
- **A hidden line of a turned part** whose end or whose place is up to 0.6 points beside another edge is taken to be at that edge: dashed lines end in gaps, and a file can round its places. So a hidden floor 0.3 points behind a shoulder gets the place of the shoulder, and a small hidden chamfer whose lines do not meet is left out in silence.
- **Middles of holes that are 0.15 to 0.25 points apart** are taken as level. The middle follows from the places on the round, and is less exact than the end of a line.
- **Small hidden edges of a plate or a block**, and **places in two different views** that are up to 0.5 points apart, are still taken as one: a hole in the front view and one in the view from the right, for example.
- **A question has no answer in the page or the plugin yet.** Until then, the part needs a drawing with the view that is missing, or is drawn by hand with the parameters.
- **One question too many is known:** a block with two blind holes from opposite sides. One of them is a dashed circle, and that is not counted as a wall.
- Small marks with loose ends are counted in the panel. It does not say where they are.
- **A view in another width that lines up with nothing is named, and the part is built.** Tables and symbols look the same, so a question would stop nearly every sheet with a title block.
- **A view in another width whose outline has a gap is named, and the part is built.** From its lines alone it cannot be told from a leader or a symbol. Our own example sheets have six and seven such lines, for example in the sign of the projection.
- **A side of such a view that is one line with an extension line goes away with it** when that line ends loosely behind the dimension line. The rest of the view is then lines that close nothing: they are named, and the part is built.
- Leaders and edges that differ only in the width of the line are told apart as before: counted and said ([#7](7-build.md)).

**Dropped.**
- A smaller limit in place of 20 points. A view can be as small as an arrow; what tells them apart is the place and the closed outline.
- To build the square and warn. A warning is read once, the part is used for years. A small side is built straight all the same, but only when nothing else gives a part, and the mark stays with it: the name begins with `CHECK: `, and a row names the side.

**Cost to change.** None for others: the file format is the same.
