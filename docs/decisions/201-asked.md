# 201: Three questions, when the sizes alone make no part

**Status:** that a part is built although one line does not fit is [decided by the owner](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8168419797). The other two questions, and each number below, are proposed in the pull requests that add this file and its parts.

| Question | When | What a yes does |
|---|---|---|
| "Is this one flat plate, cut right through? How thick is it?" | one view would make such a plate | the part is made from that view |
| "The page found no numbers for 50 sizes, and the lines of the drawing show them. Take them all?" | with these sizes there is a part, and there are more than 40, or a round is among them | each of them is taken from the lines and says "check this:" |
| "One line does not fit the others: ... Build the part all the same?" | without this one line the part looks like the whole drawing | the part is built, and the sizes that lead to the line say "check this:" |

Nothing of it happens without the yes. One rule for the page and the importer: [plate.rs](../../plugin/src/plate.rs), [measured.rs](../../plugin/src/measured.rs), [look_odd.rs](../../plugin/src/build/look_odd.rs).

- **The page asks,** at most three questions in a row, then whether to go on. "Back" shows the question before, with the answer that was given.
- **The importer cannot ask:** SolidCraft shows its form before the drawing is open. The report says what to tick, and the person opens the PDF again.
- **The panel for a part in an open design** does not ask. It goes by the file of sizes, and none of the three answers is ever in that file.

## One flat plate

The part is made from one view. What the other views show and the plate does not have is named: these views, and their sizes. A thickness that stands at the edge of the plate in another view is offered, not taken.

It is not asked when the sheet says something else:

- Another view in line with this one shows a round, or a slot whose side ends inside the thickness.
- A smaller round lies inside a hole. Of it nothing would be left.
- A size goes beyond the view on both sides and belongs to nothing that was seen: there is more of the part.
- A text speaks of a depth, such as `BORE DEPTH 5` or `BLIND`.
- The view is smaller than half of the largest one.

**What can go wrong:** a person says yes to a part that has a step which no view and no word shows. The report says "because you said that it is one flat plate".

## What the lines show

Up to 40 missing lengths are [measured without a question](201-assumed.md), each with its mark. The list is for what goes beyond that: more than 40 things, and rounds without a size. It is the same measuring, with the same rules for when the scale is sure, the same numbers, and the same things that speak against it. A size of the view proves the scale for a round, whichever way it runs.

The list has all sizes that the part needs from the lines, also those that would be taken without it: the person sees them all before the yes. When measured sizes do not add up, even by a hundredth of a mm, there is no part.

## One line that does not fit

Only a line that is there and should not be: when it is taken away, and nothing else, each view looks like the part. The question names the view, how long the line is and how far from its end, and the page lights it up. A yes is for that line only. When another line does not fit after a change, it is asked again.

The importer is told yes before it knows the line. So its report names the line after the part is built, and there is a row for it.

Not asked: a line that is missing, or one at another place than its size says. The builder refuses these before it compares, and that stays.

**Cost to change.** Small. No file format changes.
