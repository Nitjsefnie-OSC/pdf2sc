# 572: A size to the edge of a hole

**Status:** proposed in the pull request that adds this file, for [#572](https://github.com/mkinney/pdf2sc/issues/572). It belongs to slice 7 of [301-slices.md](301-slices.md).

One plate can have its sizes from one edge, from hole to hole, to the edges of its holes, or mixed. A size to the edge of a hole was not used: the place of the hole was measured from the lines and marked, or there was no part.

**The rule** ([hole_edges.rs](../../plugin/src/build/hole_edges.rs)). Where the extension line stands says what is meant. The distances are on paper, in points (0.35 mm), also when a sheet with very small sides is looked at larger ([78-nothing-left-out.md](78-nothing-left-out.md)).

| Where the end of the length stands | What is taken |
|---|---|
| within 0.4 points of the outermost point of a round hole with a size, and by 0.25 points or more nearer to it than to its middle | the edge: the middle is half the diameter farther, as a formula, so it follows a changed diameter |
| by 0.25 points or more nearer to the middle | the middle, as before |
| neither is so much nearer | the middle, **with a mark that has both values** |
| at the edge of a hole whose radius on paper is below 0.8 points | the edge, **with a mark that has both values** |
| something else stands there too, within 0.8 points: an edge of the part, also of a flat plate in one view, a hidden line, a middle line that is not its own, the middle or the edge of another hole, the mouth of its chamfer or the dashed sign of its thread | nothing is added; the place is asked or measured and marked, as before |
| both ends at one hole | not this rule: it can be the size of that hole |

Two equal holes in line have their edges together, and the size is for both. Each end of a length goes by this table alone, so a size may go from edge to edge, from the near edge to the far one, or from a middle to an edge. An outermost point of a slot was a place before already ([301-slots.md](301-slots.md)).

The two values of a mark are in the unit of the sheet. With "Stop and tell me" a mark of this table is a question and no part.

**Why no mark when it is clear.** The line and the number are two witnesses. A number that is meant for the middle and stands at the edge makes another shape than the drawing shows, by half a diameter, and the check of the finished part against the lines refuses it: the sheets `says-middle` and `says-edge` try that. On a hole so small that this check cannot see the difference, the mark stands.

**Left out.** A tapped hole: its thread and its drill are two rounds, and the sheet does not say at which the line stands. A circle in another width than the outline ([201-drawn-holes.md](201-drawn-holes.md)). Both are as before.

**Dropped.** The number as the first witness, with the line as the second: on a small hole both numbers fit within the scale, and it would choose by chance.

**Cost to change.** Small: one file and its two callers, no file format.
