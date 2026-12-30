## #301 - Round or flat: a number without a diameter sign

**Status:** accepted, with the points and the limit of 3, in [this comment of pull request #342](https://github.com/mkinney/pdf2sc/pull/342#issuecomment-8224462620), for [#301](https://github.com/mkinney/pdf2sc/issues/301). What it adds is worked in below: the page's question, the square end on one centre line, and the count of needless questions.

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

- **3 points or more: a diameter.** The size says why, on the page and in Parameters of SolidCraft. Its sign is missing all the same, so it keeps the question, and the part is marked: that is the rule for each length that is taken as a diameter ([188](188-turned-readings.md)).
- **1 or 2 points, or steps that are even about one middle: a question.** The number stays a length, the diameter is offered as the other reading, and the size asks "is it a length or a diameter?".
- **A dimension beside a round,** between two extension lines that begin at it: a question. It stays a length, because the builder has a rule for it, which knows whether the round has another size (`plugin/src/build/over_round.rs`).
- **None of these: a length,** as before.

| It says flat | Then |
|---|---|
| the centre line runs along the dimension | a length: this is how long a round part is |
| the view of the end has two flat sides that far apart | a length; a question when a round just as wide is there too, with 3 points |
| the same two sides on the same centre line as the piece: they are its end, or another piece of a view that is drawn broken | a question at most, never a diameter |
| a slot: two full edges within an outline, with no hatching beside them | the same |
| a round drawn around the piece: a slot in the view of an end, or the circle of an enlarged detail; edges along the piece within its outline, as of a hexagon; two thin lines from corner to corner; a hole beside the middle; another view that shows the piece less wide; a word such as `PLATE`, `THK`, `FLAT BAR` | a length; a question at 3 points |

A size that says itself what it is (`HEX`, `SQ`, `WIDE`, `LONG`, `THK`, `KEYWAY`) is left alone.

**Why a centre line and one more small fact only ask.** A shaft can end in a square or a hexagon. That end has the same centre line, the same diameter beside it and the same word `TURN` on the sheet. Only a round just as wide shows the very piece, so it counts twice, and without it at least three other facts have to agree.
- *The other way:* a diameter at 2 points. A square end becomes a round one, and only the question at the size says so.

**One guess, one question.** The builder can take a length across a round part as a diameter by itself (188), and now the reader can say it first. The person sees the same in both cases: `CHECK:` before the name, the count in the first line, "is it a diameter?" once at the size, and with "Stop and tell me" no part (`plugin/importer/src/no_sign.rs`).

**A length that asks** never stops a part with "Build it": the length is the likelier reading, it is built and marked, and the name begins with `CHECK:`. With "Stop and tell me" there is no part, and the report names the size.

**The web page** asks "Is this one round part?" before a part can be saved, as [188](188-turned-readings.md) says, also when it was the reader that took the diameters. A yes builds it. A no makes them lengths again, with the number as it stands on the sheet (`web/page/no-sign.js`). A diameter that the person has confirmed stays one, and when each of them is confirmed nothing is asked.

**Counted** with the example program `sizes` of the library, `main` (61c42be7) against this rule, same sheets:

| Sheets | A diameter without a sign that was a length without a question, before | After | Right before and not now |
|---|---|---|---|
| 230 small ones made for this ([tests/round-or-flat](../../tests/round-or-flat)): 24 cases with round parts, 22 with flat ones, in five looks | 209 of 210 | 0: 60 are diameters that ask, 150 are lengths that ask | 10 of 664: right lengths that ask now |
| [tests/sheets](../../tests/sheets), 1389 of them, 5 seeds of each part and style | 210 of 660; 12 had another question, 438 are not found | 0: 212 diameters that ask, 10 lengths that ask, 438 not found | 0 of 6871 |
| the same, the sign taken out where the size stands at an edge | 965 of 1651; 158 had another question, 528 are not found | 0: 1070 diameters that ask, 53 lengths that ask, 528 not found | 0 of 6135 |

**The price is counted, and may not grow.** 10 right lengths of the small sheets ask whether they are diameters: a square flange with a boss just as wide on one centre line, and the distance of two holes on a bolt circle, each in five looks. On `tests/sheets` none does. CI has both numbers (`score.py --asked`) and is red with another one. It is red too when a length is read as a diameter, with a mark or without.

On the 99 PDFs in `tests/` two sizes of 786 have a new question, and none changes its kind: `.567` in [old-us-sheets/50-double-gear](../../tests/old-us-sheets), the round of a hatched section, and `9` in `looks/two-tones`, the size of a hole.

Of the 2166 [chart cases](../../tests/charts) one that was wrong in silence asks now, a bare `32` across a circle. One that was right asks too: `20` across a body with a centre line on which two round bodies meet. That body is round, so the question is fair.

**In SolidCraft** the first 220 of the small sheets give the same 109 parts as before, each with its mark: the builder's own rule found them already. So the gain is in what the reader hands on: a size that asks, also where no part is built.

The first set was made by the same hand as the rule. The last 7 cases of it were added when the rule was done, and passed at once. The second set was made by others for another purpose. One of its first six parts showed a fault of the rule, which was repaired. Most of its parts and styles came to main only after that: the rule had not seen them. The chart cases showed one more fault, the piece within a round, which was repaired too. None of them says how often real sheets have the fault: the private ones are counted apart.

**What can still go wrong**
- **Silent in the reader, as before:** a plain cylinder in one view without a centre line, a second view or a word. No fact tells it from a plate.
- **Silent in the reader, as before:** a round piece with 1 or 2 points on a sheet that also says `PLATE` or `THK`, or that has one of the other flat signs. Asking there would bring questions to flat parts, which are right today.
- A square block with a centre line and a round boss just as wide in line with it, drawn without any flat sign, becomes a diameter, with the question. The view of its end nearly always shows the square. Then it stays a length, or it asks when one centre line runs through both views.
- A round part that is drawn broken, its pieces on one centre line, only asks now, also with a round just as wide in line with it.
- More questions, and not only where the kind was wrong. On 200 private PDFs with 1930 sizes 20 sizes ask now, 15 when copies of a page count once. Looked at by eye, 6 of the 15 are diameters, 7 are right lengths (for example the distance of two holes on a bolt circle), and 2 cannot be told from the cut-out. One fact is enough for a question: that is the price of the rule.

**Where it stands.** In the Rust library, so in the plugin and, for a PDF, on the web page ([#303](https://github.com/mkinney/pdf2sc/issues/303)). Scans and photos on the page are still read in JavaScript, which does not have the rule. What differs from the page's reader before #303 on our drawings is in [differences.json](../../reader/tests/differences.json).

**A hostile page.** What the rule looks at is counted with the page's one limit of work. When that is too much, the page keeps its sizes, and each length across a view asks: the rule only adds questions, and it never costs a page its sizes. Of dimension lines in more than 12 directions the rest are asked about.

**Dropped**
- *A diameter whenever there is a centre line.* Plates and blocks have centre lines through their holes and slots.
- *Only a question, never a diameter.* Then the person does not hear which of the two the sheet shows, nor why.
- *A diameter without a question at 3 points.* It was so before the merge with the builder's rule. Eight of the 109 parts lost their mark by it.
- *A learned weight for each fact.* There are too few free drawings with their truth, and nobody could say why a number was read so.

**Cost to change.** Small: the points and the limit of 3 stand in one place, `reader/src/sizes/round_or_flat/mod.rs`. The doubts `LengthOrDiameter` and `AsDiameter` are two more codes in what the library gives. No file format changes.
