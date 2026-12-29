# 201: Other ends of a dimension line, and the unit from more words

**Status:** proposed in the pull request that adds this file, for [#201](https://github.com/mkinney/pdf2sc/issues/201). It is about the Rust reader, which opens a PDF in SolidCraft. The page's own reader does not change.

| What | Taken when | Else |
|---|---|---|
| **An outlined arrow**: three strokes that close a triangle | the line runs into its back, and another line passes its tip | it is no arrow |
| **A V that opens away from its line**, and **a dot** | another line passes its tip or middle; a dot is a small filled round | it is no arrow |
| **The unit behind a word in other languages**, such as `Einheit: mm` or `单位 mm` | the unit stands right behind the word, and the word stands alone | the sheet names no unit, as before |
| **One size in two units above each other**, each with its unit, on a sheet that names none | one is the other one converted, to the last digit of the inches | they stay two sizes, and the sheet names both units |
| **1, 2, 3, 4 in equal steps** along the edge of a sheet | four or more in one row, not in circles | they are numbers like any other |

**The ends of a V and a dot do not say their direction.** They are only taken in pairs, as slashes are.

**Which of two units.** The one that more sizes of the sheet name. In the other one, a size that has only the first would have no number. When both are named as often, it is the unit of the upper one.

**When two units do not say the same.** From 1 % on, the size asks for a look, because its inches are rounded too far.

**The numbers of the zones** along the frame are listed under "not taken", and do not take the line of a size.

**What can go wrong.** A sheet says `mm` behind one of these words and means only a table. The word `UNITS` could be as wrong before.
