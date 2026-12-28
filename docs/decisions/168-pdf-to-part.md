# 168: From the PDF to the part

**Status:** proposed in the pull request that adds this file. It goes the way that [166](166-open-a-pdf.md#which-way-168-should-go) recommends: the importer builds the part itself, and one drop gives one design.

## What is accepted without a person's look

[Rust first](163-rust-first.md) and [#168](https://github.com/mkinney/pdf2sc/issues/168) ask for the part right after the drop. So nobody has confirmed a size when the part is built. What stands in for that:

| What | What happens |
|---|---|
| a size with a doubt | the likelier value is used. Its parameter begins with "check this:" and the reason, and the report says how many there are |
| a size that can be read in more than one way | the reading that fits the length of its line within 1 %. Without one, the size is not used |
| a size that is not used (an angle, one without a line, one that cannot be read) | it is named in the report. When a place of the part needs it, there is no part |
| what stands on the sheet and is in no size: an open general tolerance with its reason, tolerances that belong to no size for sure, a dimension line without a number, texts that nobody sees, notes, signs | the part is built without it. The report names each of them, also after "Review first" |
| a text of the title block | it is named, unless this very text was taken as a field, the scale or the general tolerance, or it can say nothing about the shape: one or two words without a number, a date with its whole year, the number of the sheet such as 1 OF 2 |
| a report with any point, also a mild one such as a picture on the page | its first line sends the person there |
| the drill of a thread, when the note does not say it | the usual one, as in [62](62-tap-drill.md), and "check this:" |
| the unit is not named | the likely one, by [the signs of the sheet](187-unit-from-the-sheet.md), and "check this:" at each size. When the signs disagree or are too few, there is no part |
| the shape, the unit or a needed size is not found | no part. The sheet is shown, and one line says why |

The report always says that nobody has checked the part yet.

**Never a wrong part without a word** is not the same as never a wrong part: a number that is read wrong, fits its line and has no doubt is built. The sheet lies beside the part for that reason. A number that does not fit its line is found by the look at the drawing, and then there is no part: tried with one wrong number at each of 32 places on five sheets.

## The rules are those of the released plugin

What to build is decided in `plugin/src/build`, and only there. The importer takes that crate without its glue to SolidCraft (`default-features = false`), so no rule stands in two places. Its plan becomes sketches and features with formulas of the parameters, so the part follows when one is changed. The importer brings one more crate along, serde, which the released plugin has too.

What judges a size or the sheet stands in `reader/`: which reading of a number is the likelier one, which way the views stand, and what is in no size. The importer only writes this as a file of dimensions (`sizes.rs`, `sheet.rs`), as the page does in `proposals.js`, `linework.js` and `filled-in.js`. So until the page uses the Rust reader, the way that the views stand, the kinds of lines and the known length stand in both languages. That JavaScript goes with "The web page uses the same Rust reader" in [#163](https://github.com/mkinney/pdf2sc/issues/163).

## How the part is looked at

The released plugin compares pictures of the built part with the drawing. `evaluate@0.2` gives an importer no pictures, only `inspect.measure`, `model.edges`, `model.faces`, `document.inspect` and `timeline.roll_to`. So there are two looks:

1. **The plan against the drawing.** The importer works out from its own plan which edges and outlines each view would show, and which of them are hidden. The rules of the released plugin (`look.rs`, `flat.rs`) compare them with the lines of the sheet.
2. **SolidCraft against the plan.** SolidCraft builds the design aside. It has to be one body with the same box, each edge at a place where the plan has one, the same length of all edges, and about the same volume.

If one of the two fails, there is no part, only the sheet and the reason. A shape whose edges are neither lines nor circles, such as two rounds that run across each other, cannot be worked out and is refused.

## Where "Review first" is

It is an option of the importer, **Create the model** (default) or **Review first**. The second gives the sheet and all sizes as parameters, and no part. SolidCraft shows the options when the importer is started from the **Plugins** menu. A drop or **File > Open** starts at once with the default, until a person ticks **Remember these options** there; from then on SolidCraft asks each time, with the last choice filled in ([plugins.md of 0.75.0](https://github.com/tangency-labs/solidcraft/blob/v0.75.0/docs/plugins.md), "Importers"). An importer cannot change that.

A design from "Review first" does not turn into a part by itself: the person opens the drawing again with **Create the model**. An importer cannot come back to a design.

## Left out

- Tolerances stand in the comments of the parameters. The released plugin can also write them as dimensions of a sketch; the importer does not yet.
- The number of sizes to check stands in the report after the import and is not shown beside the part later. An importer has no panel ([#163](https://github.com/mkinney/pdf2sc/issues/163) has this as a point of its own).
- Only the first page is read.

The question of [how it is released](166-open-a-pdf.md#open-how-it-is-released) is still open.
