# 361: Lines of sizes are no edges, also when no number is known

**Status:** proposed in the pull request that adds this file. Nobody has decided it yet.

A picture in thin lines of one width came in with its dimension lines, extension lines and leaders as real lines of the sketch, because most of their numbers were not read. The rule of [#109](109-one-width.md) asks for sizes, and the one of [#312](312-one-pen.md) was used only for the second look at a PDF. A person sees at once that a line with an arrow at its end is no edge, in color or in black.

**The form comes first** ([size_lines.rs](../../reader/src/size_lines.rs)). The rule of #312 is asked for every sheet, and for pictures too. New in it: a line or an arc with a loose end at a text is a leader or a dimension line, an arc with an arrow head is one of an angle, and each line is an edge, of a size, or doubtful. The pen of the edges is the widest one that has the arrow heads near its lines: a frame and the sign in a title block can have a wider one.

**The color is one more witness** ([line_colors.rs](../../reader/src/line_colors.rs)). Each line of a picture gets its color from the picture ([tint.rs](../../reader/src/scan/tint.rs), [colored.rs](../../reader/src/scan/colored.rs)). It is heard only when it is plain: nearly all lines that the form is sure of have one color, and nearly all that close an outline have another.

| The form says | The color says | The line is |
|---|---|---|
| of a size | of a size, or nothing | of a size |
| of a size | an edge | doubtful |
| edge, with a loose end | of a size | of a size |
| edge that closes something | of a size | doubtful |
| edge | a third color, on a picture: a stamp | doubtful |

A picture gives an edge and its extension line as one line when no gap shows between them. Such a line is cut at the last corner of the outline ([runs_on.rs](../../reader/src/runs_on.rs)): the edge stays, and the end behind it, where the arrow points, is of the size. Short loose lines in a row are the dashes of a middle line that nobody put together, and are doubtful ([in_rows.rs](../../reader/src/in_rows.rs)). Both are asked for the sketches only.

**A number that only the second reader saw** ([#309](309-letters-slice.md)) says nothing here. To that reader two edges can look like an 11, and its numbers take no line out of the drawing. So a line that ends at such a number is judged as if no text stood there.

**What happens to them** ([size_lines.rs](../../plugin/src/size_lines.rs) of the plugin). In the sketches of a drawing without a part, a line of a size is left out, and a doubtful one goes in for construction. The report counts both. "Original drawing" keeps them all. A view that only a doubtful line closes stays a view.

**Parts from a picture.** The rule for a sheet in one width whose sizes have a color ([#188](../../reader/src/by_color.rs), [#277](https://github.com/mkinney/pdf2sc/pull/277)) knew colors only from a PDF. It hears those of a picture now, as strictly as before. The digits are read from the grey picture as before.

**What is small is named.** A hole of half a millimeter can be drawn in another pen or color than the edges. So each line and round that its pen or color leaves out of a view stands in the report, however short it is, and the row marks the part ([small_lines.rs](../../plugin/src/build/small_lines.rs)). That holds for a sheet in one width and for one with two real pens, for a PDF and for a picture. It is left out of the report only when it is proven to be something else: the same edge once more, a piece of an arrow head, of a dimension line, of a leader, of a middle line or of hatching. On a picture in color the reader also lists the ink that no line, round, arrow, dot or letter explains ([leftover.rs](../../reader/src/scan/leftover.rs)). A line explains only as much ink as it has on most of its way: where it is darker, something small stands on it, such as a cut corner ([on_lines.rs](../../reader/src/scan/on_lines.rs)). The report says how many such marks lie in or at a view. Small open shapes that touch a view have a row too; they were counted as marks of the sheet before, and those are not shown.

**The limit.** On a clean picture in color of 100, 150, 200 or 300 dots to the inch, a cut corner, a V in an edge, a notch in a round hole or a square hole on a leader had a row from two pixels on at each place of our own tests, and some up to 1.75 pixels were lost. That is no promise: at other places a few of 2 to 2.5 pixels at a line were lost too, and on an arrow head a square of 5 pixels. A V whose tip lies on the end of a line of a size looks like an arrow head and can be taken for one. **A picture in black alone has no such list:** there shapes of up to 5 pixels, the largest that were tried, were lost without a row, also a hole of 4 pixels far from every line ([#606](https://github.com/mkinney/pdf2sc/issues/606)). The report of each picture says that a small shape can be missing without a row, and names the picture in black.

**A second look without the colors.** A hue that was seen wrong can take an edge away, and then there is no part. What was read is looked at once more by form and width alone; the picture is not read again. A part from that has a row that says so, and its name begins with `CHECK:`.

**What can go wrong.** An edge with a loose end that an arrow points at is left out. The row in the report says how many lines went and where they are.

**Not covered.** A picture does not get the second look of a PDF by its arrows (#312): tried on the made-up pictures in color, it gave no part more, and each picture without a part took longer.

**Cost to change.** Small: no file format.
