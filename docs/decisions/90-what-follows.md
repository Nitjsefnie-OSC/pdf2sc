## #90 - What follows from the sheet without a number of its own

**Proposed** in the pull request that adds this file.

**Why.** An ordinary shop sheet leaves out what a reader of drawings can work out. The builder asked for each of these numbers, and the person could not find them on the sheet, because they are not there. So the builder works them out where the sheet itself proves them, and asks as before where it does not.

| On the sheet | What is taken | When it is a question |
|---|---|---|
| A small round in several paths ([#90](https://github.com/mkinney/pdf2sc/issues/90)) | One whole circle: the pieces go on from end to end and lie on one circle | A piece is missing. If a thread note points there, the question names the thread |
| `2X` at one of two equal places ([#91](https://github.com/mkinney/pdf2sc/issues/91)) | The other one has the same length | Not exactly as many equal places as the count says |
| `CENTERED` beside a length ([#92](https://github.com/mkinney/pdf2sc/issues/92)) | Both of its sides lie evenly about the middle of the view | They are not drawn so, or other sizes give another place |
| A round that touches the outer end ([#93](https://github.com/mkinney/pdf2sc/issues/93)) | Its middle lies one radius from that end | A straight piece at the same height, or no size for the end |
| A depth at its own dimension line in a section ([#74](https://github.com/mkinney/pdf2sc/issues/74)) | The depth of the hole whose two walls end at that line | No such line or more than one, or another hole that can be the one in the section |
| A section cut beside the middle of a hole | Where the cut is follows from how close its two walls stand | One wall alone, or walls that are not evenly about the middle |
| No hidden line in any view | What no view shows is not there | The built part has a hidden line at a place that no other view shows |

- **Said before and after.** The count, `CENTERED`, the middle of a round and a sheet without hidden lines stand under "Assumed". A depth from the section is called so in the line of its hole.
- **The paper gives no size.** How close two lines are on the page says only which place is meant. Each number of the part comes from a size on the sheet.
- **That something looks centered or equal is nothing.** Without the word or the count it is a question, as before.
- **The look at the built part stays.** Each view is drawn again and compared, also the section, which is cut where the sheet cuts it.

**No hidden lines.** Before, a part with a hole was refused when its sheet had no hidden lines. Now each hidden line of the built part has to lie where another view shows an edge or the side of a round. A hole that is seen from above has its walls there; the floor of a blind hole has to stand in a section. When only some of the views lack hidden lines, one that is missing still means that the part is another one, and nothing is built.

**What can still go wrong.** A sheet without hidden lines can leave out a thing that no view shows, and nobody can see that from the sheet. So the line under "Assumed" says it.

**Dropped.**
- To take the depth of a hole from the distance on the paper. It would be a guess with the precision of the page.
- To take a missing size when the part looks even. Many parts are nearly even.

**Known gaps.** The [test builder](../../tools/roundtrip/README.md#rules-of-the-builder) does not have these rules: the drawings that it is measured with have a number and hidden lines for each of these. The tests of the rules are [follows.rs](../../plugin/tests/follows.rs) and, in SolidCraft, [test_follows.py](../../tools/roundtrip/test_follows.py), all on one made-up sheet.

**Added later:** what follows from hidden walls, chamfer notes and extension lines is in [#102](102-one-part-of-a-sheet.md).

**Cost to change.** None for others: the file format is the same.
