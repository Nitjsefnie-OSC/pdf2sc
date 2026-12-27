## #4 - Which drawings of others are in the tests, and what makes the count fail

**Proposed with the pull request that brings them; its review decides.**
- **Works of the US government** and sheets that a US office publishes for use without restrictions.
- **CC BY 4.0, when the licence is written for that very picture**, not only for its book. The row in [tests/README.md](../../tests/README.md) names the author, the title, the source, the licence and what was changed. CC BY asks for the author's name, so it stands there. The drawings keep their own licence; Apache-2.0 does not cover them.
- **Not** CC BY-NC, and not a picture without a licence: this repository may be used for everything.
- **Bytes as they were published**, so that the sum can be compared with the source. A page of a book is painted and cut out. Names of persons in the data of a file are blanked, and the row says so.
- **The truth is read twice**, by two readers who do not see each other's list. What stays unclear is written into `open`, never settled by a guess.
- **One thing fails the test**: a size that is wrong or not on the drawing, and that the page would let pass without a look. Right, marked and missed sizes are only printed. The page may miss much on a sheet that it does not know; it may not be wrong in silence.

**Why.** Our own drawings and the reader have the same author. Only sheets of others show what the reader does not know.

**Dropped.**
- A lowest number of right sizes for each sheet: a reader would soon be tuned to these few sheets.
- The pictures of *Blueprint Reading* (CC BY-NC) and the slanted views of most NIST test cases, which are no shop drawings.

**Cost to change.** Small: a drawing is a file, a row, a sum and a list.
