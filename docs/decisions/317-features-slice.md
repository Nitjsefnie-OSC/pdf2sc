# 317: Features and their depth are found by what explains the lines

**Status: accepted for the rules in the table below, which have a record; proposed for all else.** Nobody has decided yet that the two crates go into the way from the drawing to the part.

| Rule | Record |
|---|---|
| Depth is a slice of its own; a doubt is handed on and never dropped; each slice is scored alone with the true answer of those before it | [#301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8197724416) |
| A guess is built and marked | [#188](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8187397863) |
| A hole that only the view of its end shows goes through and is marked. A word about a depth or a hidden line that speaks against it makes it a question | [#201](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8157722411), its cases in [201](201-always-a-file.md#a-hole-that-only-the-view-of-its-end-shows) |
| What has no size is measured when the scale is known, and marked. The record speaks of a place; that it holds for the floor of a hole too is how this file reads it | [#301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8203088097) |
| A counterbore sign without a depth always has a mark, also when a view gives the depth | [#301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8200235127) |
| A depth with a unit sign of its own goes by it. One without a sign goes by the sheet, with a mark where the note has the other unit; it stays open when the size before it has its own sign. `3/8` is a number; without a sign on a sheet in mm it is in inches, with a mark, unless its line fits in mm | [#332](https://github.com/mkinney/pdf2sc/pull/332#issuecomment-8211159080), [301-unit-kinds](301-unit-kinds.md) |
| DRILL, REAM and BORE say nothing about the shape of a hole | [#332](https://github.com/mkinney/pdf2sc/pull/332#issuecomment-8211159080), [301-plain-parts](301-plain-parts.md) |

**"Open" and "a question" in this file are answers of the slice, and not yet "no part".** What follows from them depends on the choice of the person, "Build it" or "Stop and tell me", as [the record for slice 11](https://github.com/mkinney/pdf2sc/issues/319#issuecomment-8224434023) says for its verdict. That is for the first user of the crates.

Slices 10 ([#317](https://github.com/mkinney/pdf2sc/issues/317)) and 10b ([#318](https://github.com/mkinney/pdf2sc/issues/318)) of [the split](301-slices.md), each a crate of its own with new files only: `slices/10-features/` and `slices/10b-depth/`. Nobody uses them yet.

## The idea

**A feature is a flat shape in one view, pushed through the body along the line of sight of that view.** A circle is a round hole, two half circles with two lines are a slot, a piece that the outline lacks of its box is a step, an arc that ends on the outline is a round groove. On a turned part a step of the outline is a ring that is turned off.

Such a feature says what the other views must show: a box, as wide as the shape and as long as the feature is deep. So one rule serves three ends:

1. **Depth.** The lines of another view that lie on the sides of that box say how far the feature goes: walls with a line across are a floor, walls from face to face go through.
2. **Explaining.** Each line of each view that lies on the body, on the shape or on the box of a feature is explained. The lines that nothing explains are named, one by one, and the answer carries a doubt for them. A feature that the slice cannot read (a slanted edge, a corner round, a hole that only dashed lines show) is therefore never dropped in silence: its lines are left over.
3. **Checking.** A view that shows the walls of other features and none for this one speaks against it: a doubt.

**Numbers place, lines witness.** Each place is a coordinate along one edge of the body. Places that are drawn on one line are one coordinate. The two faces of the body are known; a size between two coordinates carries the value on, and is halved only across the middle of a shape's own two sides (a diameter seen from the side, the width of a slot), never across a middle that merely lies between. A size whose number fits level and upright serves one of the two, so that no size is used twice. A coordinate that a number reaches is exact, and the line must agree with it, or it is a doubt. A coordinate that no number reaches is taken from the drawing and marked: no silent guess. A size with a value that nothing used, or that came without a tie, is named.

**Depth has two witnesses, kept apart:** words (THRU, a depth sign, DEEP, a depth behind a thread, a note for all holes) and a view. Both agree, or one speaks alone: taken. They differ: open, a question. Neither: through and marked, as [201](201-always-a-file.md) and rule 28 of [RULES.md](../standards/RULES.md) say. It is open when a view shows hidden lines and none of this hole, or when a text that is at no feature speaks of a depth. A blind depth that only lines give is marked. A depth takes over the doubts of what it was reckoned from: its feature, its mouths, and the steps and rings that took material away on its line. `DO NOT BREAK THRU` is read before THRU (rule 79). Several depths in one note all start at the top face (rule 183). A depth and THRU in one note, or two notes with different depths, are open. As main does it ([188](188-asked-in-solidcraft.md), no record of a decision): a depth that is more than the part has there is open, and one that is just as much goes through and is marked. The one depth in the note of a thread is taken for the hole too, and marked.

**Counts.** `4X` at one circle holds for the circles that are drawn alike and have no size of their own. The number must be the number of shapes, else each of them has a doubt. Holes on one circle around a middle, or in rows, are one pattern. Counterbore, countersink, spotface and thread keep each number of their note, and each mouth hears only its own row. What is not understood in a note is a doubt, not nothing: a word, a sign, or a number that nothing takes. Of short words only the classes of fits and threads (`H7`, `2B`) pass. Two sizes at one round that differ, however little, are a doubt ([301-sanity](301-sanity.md)). A note for all holes that says more than THRU or a depth is a doubt at each hole that goes by it.

## Why it is right

- One general rule with witnesses, in place of a rule for each kind of hole: today `plugin/src/build/` has about forty files for this, and three kinds of part fail with every answer given (#317).
- What is not understood stays visible. The measure is the made-up sheets with the true answer of all slices before: wrong without a mark must be 0, also when the input is damaged on purpose.
- It needs no order of the views. A frame is laid through the views from the projection and their places; a part that stands another way is the same part.

## What was dropped

- **A search over sets of features** with a score for each set: the shapes of a view are few, and each either has its witnesses or has a doubt. A search would need a weight for each kind of evidence, which is a percent by another name.
- **Drawing the part again with hidden lines** to compare line by line: that is slice 11. Here a line is explained when it lies where a feature can have an edge, seen or hidden.
- **Reading a place from the drawing without a mark** when it "looks exact" (the middle, a round number): the middle is taken only where a drawn middle line or the axis of a turned part says it.
- **A depth from the usual length of a thread or a drill:** nothing on the sheet says it.

## What it cannot do

- Slanted edges, chamfers, corner rounds, tapers, windows with corners and pockets that are not round are not read: their lines are left over and the answer is marked.
- A hole that no view shows as a circle (only its dashed walls) is left over in the same way.
- A view that is no straight view (a detail, an auxiliary view) is not used, and the answer says so: `sheet::View` does not say of which view it is a detail. A view in line that cannot be laid on the body (a broken view) leaves the features open: the rest names it, and no part may be made without a question.
- `sheet::Span` does not say along which way a size measures. The slice takes the way in which the number is as long as its line; a size that fits two ways or none is a doubt. `sheet::Reading` has no place for a counterbore, a countersink or a left-hand thread, so the slice reads these signs from the text of the reading. Both belong into the seam, in a pull request of its own.
- `sheet::Depth` says how deep, not from which face. The depth slice adds where it begins and ends, as its own type, until the seam has it.
- It chooses no part on a sheet with several, and it reads no table of places.
- Thin full lines are the marks of the sizes and are not looked at. A whole round that is drawn thin is named; a slot, a step or an arc that is drawn thin is not.
- A place without a number stays as it is drawn, with its mark. [The record](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8203088097) also says that it is taken to the nearest usual number inside the error of the lines. That is not done: the first user of the crates has to do it, or somebody decides otherwise.
- A page with more than 10,000 lines or 1,000 rounds in its views, or more than 1,000 sizes, is not read, and says so.
- A dashed circle at the same height, a view of the other face without the circle, a step as wide as the circle, and a section through the hole that shows no wall of it on a sheet without hidden lines speak against a hole that goes through in [201](201-always-a-file.md). The slices do not look for these four yet: the hole goes through and is marked, where 201 makes it a question.
- A spotface without a depth is open. Rule 26 of [RULES.md](../standards/RULES.md) proposes a very shallow cut with a mark, which nobody has decided.

**Cost to change.** Small: two crates that nobody uses. The type `Features` becomes a seam when slice 11 reads it; from then on its change is a decision.
