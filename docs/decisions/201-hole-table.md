# 201: A table of holes, and sizes that are measured from the axes of a view

**Status:** proposed in the pull request that adds this file, for [#201](https://github.com/mkinney/pdf2sc/issues/201). It is about the Rust reader and the builder. The page's own reader does not read such a table.

| What | Taken when | Else |
|---|---|---|
| **A table of holes** | the sheet has one head with `X`, `Y` and `Ø` (or a word such as `DIA`), at least two rows, and each row has a name of its own and three plain numbers | its numbers are read like all others, as before |
| **Its origin** | one text of the sheet says `(0,0)`, and one small circle is at it | the table is not taken |
| **A row** | exactly there, as large as the row says, is a whole circle that no other row has | there is no part, and the report names the row |
| **A length to an axis of a view** | two middle lines, one level and one upright, cross the whole view, and no third one does | the length belongs to no view, as before |
| **The outline around many holes** | the lines that most sizes point at are only whole circles, and exactly one wider kind of line closes a shape around all of them | the circles are taken for views, as before |
| **A number at the edge of the sheet** | it stands beside a free dimension line, no farther than any other number, and the line is as long as the number says | it is no size, as before |

**The origin mark is no hole.** It is left out of the lines of the part, and the report says so under "Assumed". When a row has 0 and 0, there is a hole, and the circle stays.

**What a row gives.** The diameter of its circle, and one length along X and one along Y from the origin. Holes in one line share a length. The scale to find the circles comes from the longest size that is sure. A circle may be 0.6 points beside its place, plus a thousandth of its way from the origin, and its radius may be 0.4 points off.

**A table that says more is not taken at all.** With a column for a depth, a thread or a number of pieces, or with one more column of bare numbers, some of what it says about the holes would get lost. The same goes for a row that cannot be read.

**Where the axes are in the part** no table says. It is one more length each way. When the sheet does not give it, it is a question, or the person ticks "Measure what is missing", and it is marked "check this".

**The check of the built part.** The part has no edge at an axis, so a length from there cannot be found in it. Each one is compared with another one from the same axis: the two holes have to be as far apart as the two numbers say. One such length alone is not enough, and there is no part.

**A middle line without a round** is still a question, unless it is one of two axes and a length of the drawing is measured from it.

**The number at the edge** is marked "check this", as before.

**What can go wrong.** The table has a wrong number and the circle is drawn at the same wrong place: nobody sees that from the sheet. A hole that is drawn but is in no row has no size, and is a question as every hole without one.
