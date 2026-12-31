## #358 - A row is red only when the part may lack something

**Proposed** in the pull request that adds this file.

**Why.** A plain bushing with a title block, a stamp, a revision triangle and a finish sign was built right, and its report had three red rows about them. Who sees that on each sheet no longer reads the rows, and misses the one that counts.

**The rule.** A row is red ("Left out") when a view, an edge or a size of the part may be missing or wrong, and it says what to compare. What is **known** for something else is no row. What is **not known** stays a red row: a lost view is never silent. "It is small", "it is far away" and "it is most likely a stamp" are no proof.

**What is known for something else.** Each sign is proven by its own shape ([sheet_signs.rs](../../reader/src/sizes/sheet_signs.rs), [signs.rs](../../plugin/src/build/signs.rs)):

| Sign | Proof |
|---|---|
| A stamp, a box around a note, a datum letter | A box that stands tight around words, and no words that name a view |
| A revision mark | A triangle or a circle around a number or a letter |
| A finish sign | The two slanted legs of the sign, with their line |
| The sign of the projection | The two circles and the cone that the reader already looks for |
| A drawn sign in a size, such as Ø or the sign of a depth | It fills the gap in the text of that size |
| The frame and the title block | Around all views and along the edges of the page; or in a corner of the frame at two of its sides, or a strip along a whole side, with no view in it |
| A leader, an open arrow head, the line of a size | It runs into an arrow, or ends at the marks of the size |
| A middle line | Chain line over a whole view and beyond it |

A sign at which a size is measured is not taken for one: then it is a shape with a size. On a sheet with too many lines to look through, nothing is known, and all rows stay. The signs are taken away only after each closed shape was compared with the views.

**What still asks without need.** A logo, a line picture or strokes that stand alone have no shape that proves them. They keep their row, on purpose.

**A general tolerance** changes no size of the model, so it is a note, also when it is not clear which sizes it is for.

**When the name begins with `CHECK:`,** the first line says why, in every case: "The part is built, but check it: what the drawing does not say was assumed.", "The part is built, but check it. This drawing mixes inch and mm: 1 size was taken in mm.", or how many sizes are doubtful.

**How it is counted.** [count_rows.py](../../plugin/importer/ci/count_rows.py) opens all made-up sheets and counts the red rows on those whose part is right. The tests that hold the rule are in [quiet_tests.rs](../../plugin/importer/src/quiet_tests.rs): a sheet with one more view and one with a loose edge keep their red row, and so does each shape that is almost one of the signs.

### The place of the report

What a plugin can do about the window, from the plugin guide and the source of SolidCraft 0.78.0 (**read**), and with solidcraft-cli 0.77.0 (**tried**). The window itself was not looked at for this.

| Question | Answer | |
|---|---|---|
| Does the window stay away when the report is empty? | No. It opens after each import by a plugin, and says that nothing was lost. | read |
| Is an empty report allowed? | Yes: no summary and no rows is taken without an error. | tried |
| Does it look different with notes only? | Yes, a little: it has the tone of a warning only when a row is red. | read |
| Can the plugin choose its place or size? | No. | read |
| Can the importer have a panel at the side? | No: `plugin check` refuses it with "panels require a command plugin runtime". | tried |
| Can another plugin show the report in a panel? | A command plugin can have a panel. It would be a second plugin, the window would still open, and nothing in the guide hands the report of an import to it. | read |
| Can the person close it and see it again? | Yes: **OK**, then **Plugins > Last import report…** | read |
| Is the first line anywhere else? | Yes, in the status line of the main window. | read |

So the report is as short as it can be, and not empty: an empty one opens the same window and would no longer say that nobody has checked the part. A part without a doubt gets the first line and only the notes that there are. On such a part the first line also says how to see the hidden drawing, which has a row of its own on every other one.
