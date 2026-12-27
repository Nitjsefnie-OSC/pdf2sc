## #57 - Tolerances on the dimensions of the part

**Proposed** in the pull request that adds this file.

**What the plugin sets, in this order.**
1. A size for reference, when the part is made with it ([#62](62-tap-drill.md)): the role `auxiliary` in SolidCraft, no tolerance. A basic size: `exact`, no tolerance. Also when a tolerance stands beside it.
2. The size's own tolerance in numbers.
3. Its fit, when it is one for a hole (`H7`).
4. The general tolerance of the drawing, by the rules in [format.md](../format.md). The comment, the table and the result call it so, and name what gives it (`.XXX`, `ISO 2768-m`).

**An assumed general tolerance** is set too, and always called ASSUMED. The person's yes is the press on the page: nothing else writes `from: "assumed"`, and the page chooses none by itself ([decision](56-general-tolerance.md)). The panel says it again at each size before Build the part is pressed.
- *The other way:* one more question in the plugin. It would ask the same person the same thing a second time.

**The part keeps the number that is written,** never the middle of the limits. The page and the plugin say so, and at `.625 / .622` they say which one the part has.
- *The other way:* the middle. Then the part and the drawing would show different numbers, and nobody could compare them.

**How a tolerance gets a place.** SolidCraft puts a tolerance on a dimension of a sketch, and a place that is a formula has none. A dimension beside it is refused, because the place is determined already. So one corner or middle for each such size is drawn at plain numbers and held by two dimensions, whose values are the same formulas. All other places stay formulas. The part is the same, and follows its parameters as before.

**What stays a note.** A size that no dimension of a sketch carries: a thickness, a depth, a diameter of a turned part, a radius. It keeps its tolerance in the comment, and the result says how many are set and how many are only notes. The same holds for two limits that are the same, which SolidCraft refuses, and for a part that would need too many calls for one click: then first the general tolerances stay notes, then the others.

**Tried with `solidcraft-cli` 0.68.0 and 0.69.1**, the same in both:
- `{plus, minus}` are plain numbers in the unit of the design, not of the drawing. The reply is in mm. So the plugin compares each reply with what it meant, asks again in the right unit, and takes a wrong one back.
- `{upper, lower}` are the two limits themselves, not differences. A difference is taken without a word and is wrong, so the plugin never uses this form.
- The tolerance stays when a parameter is changed, and in a saved design.

**Tried with 0.68.0 only:** a command that SolidCraft refuses ends the whole run of a plugin, and the plugin cannot go on without it. So it asks only for what SolidCraft takes: a fit with a grade from 1 to 18 (tried with H1, H5, H7, H11, H13, H14 and H18 on circles from 0.3 to 9000 mm), and plus and minus when the upper limit is above the lower one. `H99` beside a hole is a word that the builder does not know, and the part is refused with that reason.

**What SolidCraft does with them.** They stand on the dimension in the sketch. Up to 0.71.0 its drawings, notes on the model and STEP files do not take them from there ([its issue 39134](https://github.com/tangency-labs/solidcraft/issues/39134)). Who sends such a file to a shop has to write the tolerances there.

**A part from before** keeps the tolerances that its dimensions got then: the plugin changes parameters, never the sketches of a part. It says so when a tolerance changes.

**The page and the plugin** each work out which general tolerance a size gets. [format/general-cases.json](../../format/general-cases.json) holds both to the same answers.

**Cost to change.** Small: no field of the file is new.
