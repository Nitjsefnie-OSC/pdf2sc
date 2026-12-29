## #301 - Round or flat: a number without a diameter sign

**Status:** proposed in the pull request that adds this file, for [#301](https://github.com/mkinney/pdf2sc/issues/301). Each number below is proposed too.

**The fault.** A round part that is seen from its side looks like a plate: two edges, a dimension across, a number. Many real sheets leave the sign Ø out, because a second view or a centre line says that the part is round. The reader took each such number for a length, and was sure of it. The [newest score](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8199452236) names this as its most harmful fault: a wrong kind without a mark.

**The rule.** For each length across a view, the reader looks for the piece of the view that it measures, and then for facts that say round or flat.

| It says round | Points |
|---|---|
| a full round, just as wide, in line with the piece | 2 |
| a round view in line with it, when none of its rounds is as wide | 1 |
| a centre line through the middle of the piece, along the view | 1 |
| the step beside it, on the same middle, is a diameter: it has its sign, or the first row shows it | 1 |
| a thread on the same middle | 1 |
| a word such as `TURN`, `ROUND BAR`, `BAR`, only with another fact or with even steps | 1 |
| a hole on the centre line, seen from above: it can be the reason for that line | -1 |

- **3 points or more: a diameter.** The size says why under what was worked out. It has no question of its own.
- **1 or 2 points, or steps that are even about one middle: a question.** The number stays a length, the diameter is offered as the other reading, and the size asks "is it a length or a diameter?".
- **A dimension beside a round,** between two extension lines that begin at it: a diameter, with the question that a missing sign already has at a leader.
- **None of these: a length,** as before.

| It says flat | Then |
|---|---|
| the centre line runs along the dimension | a length: this is how long a round part is |
| the view of the end has two flat sides that far apart | a length; a question when a round just as wide is there too, with 3 points |
| a slot: two full edges within an outline, with no hatching beside them | the same |
| edges along the piece within its outline, as of a hexagon; two thin lines from corner to corner; a hole beside the middle; another view that shows the piece less wide; a word such as `PLATE`, `THK`, `FLAT BAR` | a length; a question at 3 points |

A size that says itself what it is (`HEX`, `SQ`, `WIDE`, `LONG`, `THK`, `KEYWAY`) is left alone.

**Why a centre line and one more small fact only ask.** A shaft can end in a square or a hexagon. That end has the same centre line, the same diameter beside it and the same word `TURN` on the sheet. Only a round just as wide shows the very piece, so it counts twice, and without it at least three other facts have to agree.
- *The other way:* sure at 2 points. Fewer questions on turned parts in one view, and a square end becomes a round one in silence.

**Counted** with the example program `sizes` of the library before and after, same sheets:

| Sheets | A diameter without a sign that was a length without a question, before | After | Right before and not now |
|---|---|---|---|
| 220 small ones made for this ([tests/round-or-flat](../../tests/round-or-flat)): 24 cases with round parts, 20 with flat ones, in five looks | 209 of 210 | 0: 65 right (6 of them with another question), 145 ask | 0 |
| [tests/sheets](../../tests/sheets), 1015 of them, 5 seeds of each part and style, their sign taken out where the size stands at an edge | 646 of 881; 134 had another question, 101 are not found | 0: 764 right (133 of them with another question), 16 ask, 101 not found | 0 of 5206 |
| the same as they are, with their signs | none | none | 0 of 5828 |

On the 70 PDFs of the repository one size of 549 changes: `.567` in [old-us-sheets/50-double-gear](../../tests/old-us-sheets) is the round of a hatched section, was a length, and is now a diameter that asks about its sign. No right size there has a new question.

The first set was made by the same hand as the rule. The last 7 cases of it were added when the rule was done, and passed at once. The second set was made by others for another purpose. One of its first six parts showed a fault of the rule, which was repaired. Most of its parts and styles came to main only after that: the rule had not seen them and was not changed for them. Neither says how often real sheets have the fault: the private ones are counted apart.

**What can still go wrong**
- **Silent, as before:** a plain cylinder in one view without a centre line, a second view or a word. No fact tells it from a plate.
- **Silent, as before:** a round piece with 1 or 2 points on a sheet that also says `PLATE` or `THK`, or that has one of the other flat signs. Asking there would bring questions to flat parts, which are right today.
- A square block with a centre line and a round boss just as wide in line with it, drawn without any flat sign, becomes a diameter. The view of its end nearly always shows the square, and then it stays a length.
- More questions on turned parts whose sheet shows little. There each one is at a number whose kind was wrong.

**Where it stands.** In the Rust library only, so in the plugin. The web page's own reader does not have the rule: a whole new rule goes to Rust ([163](163-rust-first.md)), and the page gets it when it takes its sizes from there ([#167](https://github.com/mkinney/pdf2sc/issues/167)). Until then the page still reads such a number as a length. What differs on our drawings is in [differences.json](../../reader/tests/differences.json). CI also lets the library be sure of nothing that the page reads in another way. No drawing there breaks that today. A new one with a turned part and no signs would, and has to wait for #167.

**A hostile page.** What the rule looks at counts for the page's one limit of work, and too much is the same refusal as before. Of dimension lines in more than 12 directions the rest are asked about.

**Dropped**
- *A diameter whenever there is a centre line.* Plates and blocks have centre lines through their holes and slots.
- *Only a question, never a diameter.* Then a sheet with a plain end view asks at each step, although it shows the answer.
- *A learned weight for each fact.* There are too few free drawings with their truth, and nobody could say why a number was read so.

**Cost to change.** Small: the points and the limit of 3 stand in one place, `reader/src/sizes/round_or_flat/mod.rs`. The doubt `LengthOrDiameter` is one more code in what the library gives. No file format changes.
