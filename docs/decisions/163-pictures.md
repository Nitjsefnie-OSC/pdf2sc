## #163 - A clean picture of a drawing gives the part by itself

Changes [#5, #6](5-scans.md) for one kind of picture only: a **clean** one, which a program painted, such as a screenshot. Its paper is one even light color, and most of its ink is grey, as a program paints the edges of thin lines and letters (`paperOf` in [scan-shade.js](../../web/page/scan-shade.js)): 71 percent and more in the pictures that we have. A scan of paper that somebody cleaned has an even white too, but 47 percent and less; one with nearly no specks and thick lines is taken as clean. For a scan, also a clean one inside a PDF, and for a photo all of #5 stays as it is.

**Decided.** What is accepted without a person's look, and why it is no silent guess:

1. **A size that stands there in two units, when both say the same.** `40 [1.575in]` is read twice, from other digits. 1 inch is 25.4 mm, and the two have to agree within the last digit that is shown and within 1 percent. When the size is also as long as its line and has no other doubt, it is 95 percent sure and has no `?`. It still says "not confirmed", and in the SolidCraft file "not checked yet". When one of the two cannot be read, the other one gives the size, with "check this". When they differ, the first one stands, the other is offered beside it, and the page says so. The unit of the sheet is that of the first number.
2. **Which way is up**, also without a word of a drawing: when most letters are level, and at least two level sizes say the same in two units, and none does on its head or on its side read from above. Digits alone still prove nothing, as in #5: they do not say which direction is level. Everything else is asked as before.
3. **The scale**, when the drawing names its unit, no scale stands in the title block, and at least three lengths and at least three quarters of all lengths say the same. The page says from how many. Else it is one press, as before.
4. **The lines**, for the builder: only from a clean picture that is measured in pixels, and whose lengths agree on a scale as in 3 (the unit can still be asked), so `drawing.lines` can be there now ([format.md](../format.md)). An edge is measured from how dark the pixels beside it are, to a part of a pixel. Lines are parted into outlines and thin ones by their width, and into whole, dashed and chains by their gaps.
5. **The part is offered on the first drop**, as for a PDF ([#189](189-page-saves-sc.md)), and each guess is named beside it: [the decision in #188](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8187397863). The builder still refuses what does not add up.

**How the text is freed.** Long level and upright lines are cut out before the letters are looked for; where ink goes on at both sides of a line, a stroke of a letter runs through it and stays. A single number that stands at no line, on a sheet with sizes in two units, is no size; on any other sheet a digit alone at no line, less than 30 percent sure, is none: it is a piece of a letter. A shaded picture of the part is taken off first, and is no view.

**Two readings.** A clean picture is read with its lines cut out. When its lengths do not prove that reading, it is read as a scan too: the better one stays, and takes from the other the sizes that it lacks. Without this, seven of 21 real pictures that we may not show got worse; with it none did.

**What it can do.** Three made-up parts ([tests/shots](../../tests/README.md)), each at 100, 150 and 200 dpi: nine of nine give the right part, with nothing asked. SolidCraft opens each and finds the volume of school arithmetic. Before: none. At 120, 170 and 220 dpi, sizes that the rules were not made with at first, seven of nine were right; the two that failed led to two more rules, and now all nine are.

**What it cannot do.** The same author drew these pictures and wrote the reader, with one font. Of the 21 real pictures none gives a part, before or after, also not with two answers. Of their 293 sizes 108 are read right (before: 104), 62 wrong (68) and 123 not at all (121); 37 were invented (40).

**Dropped.**
- To clear what Tesseract has learned from one row to the next: our file of it has no call for that. It learns nothing in the first reading instead.
- To take a second number whose end a line has cut off for what it could have been: only two numbers that agree prove such an end.

**Cost to change.** Each of the five is one condition: `TWICE` and `agree` in [scan.js](../../web/page/scan.js), "units" in [scan-way.js](../../web/page/scan-way.js), `workOf` in [scan-work.js](../../web/page/scan-work.js). The reading of pictures moves to Rust ([#163](https://github.com/mkinney/pdf2sc/issues/163)); the pictures are the test for both.
