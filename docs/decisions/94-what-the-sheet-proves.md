## #94, #95, #96 - When the page asks for no look because the sheet itself says it

**Proposed** in the pull request that adds this file.

A person looks at each size that the page marks. Marks that a machinist would never have make a person press without looking. So a mark goes away, but only where the sheet itself shows the answer. [How each is read](../reading.md).

| What | No mark when | Still a mark when |
|---|---|---|
| `2X 60` before a length (#95) | at least four sizes, all with the same number of digits behind the point, one of them ending in a 0: a 2 would be written `2.000` | a slot, pocket or rectangle of just these two sides is drawn |
| a note and a title block that both give a general tolerance (#96) | they say the same for each size on the sheet that needs one | they differ for one size, or the decimals of one are not clear |
| a line about surface roughness beside a general tolerance (#96) | the whole line is about it | any other word stands in it |
| a depth at a dimension line of its own (#94) | nothing stands before or above it, no other number has the line, and it fits the length | it does not fit, or its line is not near |
| the letters and numbers of the zones beside a size (#64) | the whole row stands at both edges, from A or 1 on, each letter across from its twin | one is missing or stands elsewhere |

**What can go wrong.** A sheet with `2X 0.500` that means 2 by 0.500, whose zeros are written everywhere and whose slot is seen only from the side, is read as two times 0.500 without a mark. The length is right, the count is wrong. The same was possible before on a sheet with `4.00`.

**The other way:** ask at each of them, as before. Nothing is assumed then. But on 24 made-up plates the page asked 20 times about a count that nobody would doubt; now it asks 2 times.

**Cost to change.** Small: each rule stands in one place and has its own test, and no file format depends on it.
