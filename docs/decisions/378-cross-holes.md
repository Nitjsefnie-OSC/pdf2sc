# Round holes across the axis of a turned part

*Proposed* for [#378](https://github.com/mkinney/pdf2sc/issues/378), not decided. It says what is accepted without a person's look.

**What is taken.** A view from the side with whole circles whose middles are on its axis. The part is turned without them, and then each hole is cut along its own axis ([cross_holes.rs](../../plugin/src/build/cross_holes.rs) finds them, [cross_sizes.rs](../../plugin/src/build/cross_sizes.rs) has their sizes, [cross_build.rs](../../plugin/src/build/cross_build.rs) cuts them). This is tried only when no other way gives a part. There is one exception: where a view shows that a hole goes through one wall of a tube, that part takes the place of one with the hole in both walls.

**What says that the body is round.** The view of an end, or a diameter with its sign from edge to edge across the view from the side. Without both it can be a flat bar, and it stays a question.

**A dashed circle** around such a hole is the sign of its thread. The hole of a thread is as wide as its drill.

**How deep.**

- THRU in a solid body: through.
- A depth: from the outside of the round body.
- THRU in a hollow body: as the walls in another view show it, one wall or both. When it is one, this is marked. When no view shows it, both are cut, and this is marked.
- No word, and another view shows the walls: as far as they go, marked.
- No word, no bore, and no hidden line in any view: through, marked, as at a hole in a plate ([201-assumed.md](201-assumed.md)).
- All else is a question.

**Where it is.** A size along the axis. Without one, its place is measured from the lines under the rules of [201-assumed.md](201-assumed.md), marked "check this".

**The mouth of the hole** in a second view from the side can be a curve, a straight line or a gap. The comparison knows all three ([#373](https://github.com/mkinney/pdf2sc/issues/373)).

**What stays a question.** A hole beside the axis, over a shoulder or the end of a bore, as wide as the body or its bore; a counterbore or a countersink; a section; a slot, a keyway and a saw cut.
