## #30 - The unit is filled in, and one press changes it

**Decided** on 2026-12-26: the page chooses a unit itself instead of asking first. This changes one sentence of [decision 2](2-web-page.md): "The unit has no default."

- **The first answer**, in this order: the unit that the drawing names; the unit that the person chose last time in this browser; millimeters. "Names" includes the unit at the sizes themselves (`2"`, `50.8 mm`, `25.4 [1.00]`) when most of them say it, and a title block and lengths that fit each other in one of the two units only: they say the same as the word would. On a scan that names no unit it is inches when more than half of its sizes, and at least two, are fractions in 2nds to 64ths ([#83](https://github.com/mkinney/pdf2sc/issues/83)): the page says so and asks for a look. When words and sizes differ, the drawing names both, and the page asks for a look. A single `1/2"` does not decide ([how it is read](../reading.md#the-unit)).
- **It is no silent guess.** Under the unit stands why it is this one, in bold when nobody has said it for this drawing. Beside it stands the largest size in both units, "50 mm wide (1.97 in)": a unit that is 25.4 times wrong is seen there. The same stands above the button that saves, and in the plugin before anything is made.
- **One press changes it, without a question.** No number changes, and a second press takes it back. When the drawing says the other unit, or its lengths fit the scale only in the other one, the page keeps saying so, also above the button that saves. The same holds for a drawing in centimeters, meters or feet, whichever unit is chosen: the page has none of these. A press on the unit that is filled in already is a choice too. A scale that was worked out from the title block ("1:2") is no number of the drawing and is worked out again.
- **The file says who said the unit:** the optional field `drawing.unit_from` within version 1, as `key` was added ([decision 3](3-dimension-file.md)). A file without it stays right: then nobody knows, and the page and the plugin say nothing about it. In such a file only a person could choose the unit, so it also stays on the next page of the drawing.
- **The scale is filled in too** when nothing speaks against it: from lengths that agree with each other, or from the title block when no length can check it. The page says which. When title block and lengths say two different things, it still asks. The scale only decides when the page speaks up; it never changes a size.
- **What the browser keeps:** the word `mm` or `inch`, under `pdf2sc.unit`, only after the person has chosen it. It is never sent, and says nothing about a drawing. Where the browser keeps nothing, the page works without it.

**Not filled in:** a number of the part. A missing thickness, a number that cannot be read and an unconfirmed size stay questions.

**Dropped.**
- The largest size as "the size of the part": the page knows only the sizes that were read or typed. So it is called the largest size. A length that lies level on the drawing is called wide, all others long: a height cannot be told from a depth.
- Remembering a unit that a drawing named: the next drawing can be of somebody else.
- A question at the change of the unit: it stopped the person, and the change loses nothing.

**Cost to change.** The order and the words: small. The field: other programs can depend on it.
