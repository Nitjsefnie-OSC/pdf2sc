# 109: A sheet with one width of line for everything

**Status:** proposed in the pull request that adds this file, for [#109](https://github.com/mkinney/pdf2sc/issues/109).

**Why.** Some programs write every line in one width, often 0. The builder finds the edges by their width, so on such a sheet the lines of the sizes were edges too: the views did not line up, and the reason did not say what was wrong.

| What | Taken when | Else |
|---|---|---|
| **The width says nothing** | all whole lines of a page have the same one, and one of them belongs to a marked length and closes no shape | nothing changes: a sheet without its size lines and the outline from a picture are read as before |
| **An edge** | a piece of it closes a shape, as [#78](78-nothing-left-out.md) finds one: each line with a loose end is taken away, again and again | it is a line in another width, as the thin ones of other sheets are |
| **The round line of a marked angle** runs from edge to edge and would close a shape | its middle is the corner of the angle, and it goes through the marks: it is no edge | |
| **A small closed shape** of 20 points or less, such as the sign of the projection | it is in line with a larger shape: then it is a view | it is counted and named |
| **A dashed line** in the same width | always thinner than the edges | |

After that the sheet is one with two widths, and all other rules stay as they are: a closed shape in line with a view is a question, and a line inside of a view that belongs to no size is named, with the sentence that this is not the whole part if it is an edge.

**When the views are still not clear,** or a line in them is an edge that nothing explains, the reason says first that all lines of the sheet are equally wide. It says so too when each line of a size closes a shape with others.

**What can go wrong.**
- An edge with a gap at its end closes nothing. It is named as a line inside of its view. An outline with a gap is no outline, and there is no part.
- Extension lines that begin at the corners of a view and end exactly at the dimension line close a shape with it. The view is too large then, and there is no part, with the reason above.
- The hatching of a section runs from edge to edge, so its lines are edges too. There is no part, with the reason above.
- An edge that is itself the round line of a marked angle is not found. Its outline is open then, and there is no part.
- An arrow that is drawn as a closed triangle at the edge of a view belongs to the view.

**Dropped.** To take only the lines at the marks of the sizes away: a size can be marked at the edge itself, and the leader of a note has no mark.
