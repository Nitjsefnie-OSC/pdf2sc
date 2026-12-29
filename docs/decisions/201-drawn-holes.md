# 201: Holes in another line, corners like holes, and the axes of a sheet

**Status:** proposed in the pull request that adds this file, for [#201](https://github.com/mkinney/pdf2sc/issues/201).

| What | Taken when | Else |
|---|---|---|
| **A circle in another width than the outline is a hole** | all of the rows below are so | it is named as a line that is not built, as before |
| **A ring of short strokes is one circle** | it is closed, has 11 strokes or more, none much longer than the others, and each corner is within 0.11 points of the best circle, or 3 % of its radius | it stays strokes |
| **A size at a hole is not for a corner of the same radius**, nor the other way round | the size counts for exactly the equal rounds of its own kind, or the other kind has a size too | all equal rounds are counted together, as before |
| **The two middle lines across a view** are passed over, and the panel and the report name them | one is level and one upright, and both go on beyond the view at both ends | a middle line without a round is a question, as before |

**When a circle in another width is a hole**

- Its line is 0.6 to 1.7 times as wide as the outline. Thin lines are about half as wide: they stay lines of the sheet.
- It lies in the material of a view that has a length, and no edge of the view ends in it.
- No other circle has its middle in it or on it. So the round of a thread, a countersink, the line through the middles of some holes, and a circle around a detail are not taken.
- No line leads to it, or a diameter or a radius stands at it. A number in a circle has a leader.

Such a hole needs a size like every other one. Without one there is no part, and the circle is named. Before, the part was built without the hole, and only a line in the report said so.

**Why one middle line is still a question.** In a view from the side it can be all that is seen of a hole. Two that cross a whole view are what a sheet measures from. If a hole does belong there, the row "where no round is" says that this is not the whole part.

**What can go wrong.** A circle that is only a mark, in a line almost as wide as the outline and without a leader, stops the part until somebody looks. No hole is made from it without a size.
