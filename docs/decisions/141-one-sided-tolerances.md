## #141 - When a tolerance with only one limit is taken without a look

**Proposed** in the pull request that adds this file.

Old US drawings write `1.21-.02` for 1.21 with +0 and -.02, as [the issue](https://github.com/mkinney/pdf2sc/issues/141) says. The page now fills in the 0 that is not written. This is a value that the drawing does not show, so the size always says it: "Only one limit is written: 1.21-.02. The page takes 0 for the other one."

| What | The page |
|---|---|
| `1.21-.02`, `Ø.750+.001` on a sheet in inches: the limit has as many digits behind the point as the size, no space behind its sign, and is at most as large as the size, for a minus at most half of it | takes it, and asks for no look because of it |
| the same in millimeters, with no known unit, at an angle, with another number of digits, or with a space behind the sign | takes it and asks for a look |
| a minus between half and three quarters of the size, as `.07-.04` | takes it, says that it can be a range, and asks |
| a minus of three quarters of the size or more, as `1.01-1.03` and `1.03-1.01`; a limit of zero; a whole number, as `60-32` | does not take it, as before |
| the limit stands apart from the number | takes it and asks |
| a second tolerance stands near | takes neither, names both, and asks |

All other rules stay: a size that has no line, does not fit it, or stands on a scan needs a look as before. The person can change the tolerance, and that wins.

**Why only inches.** Of the ten old US sheets on which this was measured all are in inches. No sheet has shown yet that one limit alone is meant this way in millimeters.

**The two shares of the size**, a half and three quarters, are our choice and come from no standard. They keep `.34-.04` apart from `1.01-1.03`; the sheets have nothing close to either border.

**What can go wrong.** A range such as `2.50-1.00` on a sheet in inches, at a line that is 2.50 long, is read as 2.50 with -1.00 and no mark. The same goes for a limit whose partner stands so far away that the page does not see that it belongs there.

**The other way:** ask at every such size. That is safer, and one word changes it: `sure` in `web/page/read-one-side.js`. On old US sheets it would ask at nearly each size, and marks at each size are pressed away without a look.

**Cost to change.** Small: the rule stands in one file with a test of its own, and the format of the file does not change.
