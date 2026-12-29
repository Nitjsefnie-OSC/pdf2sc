# 266: Charts that try one skill of the reader each

**Status:** proposed on the branch that adds this file, for [#266](https://github.com/mkinney/pdf2sc/issues/266).

[tests/charts](../../tests/charts/README.md) makes two kinds of sheets: rows of text in ten kinds of letters, and boxes with one simple shape and one way of giving its size. A runner compares what the importer's reader says with what each chart says.

## What is chosen

- **No whole parts.** The made-up sheets ask for all skills at once. A chart shows which font, which sign or which way of dimensioning fails.
- **Letters of our own** in all ten kinds, from the strokes of [the made-up sheets](266-made-up-sheets.md). No font of others, so no licence.
- **The format of the labels** is `pdf2sc chart, 1`, close to that of the made-up sheets. A change of what a field means gets the next number.
- **The comparison is in Python and shares no code with the reader.** It uses the reader's two example programs, `read` and `sizes`, and only their output.
- **What is not right yet stands in one list** with its reason. The runner fails when a chart gets worse and when it gets better.
- **A small set with each pull request, all once a day.** A daily run that fails opens no issue by itself; it is red in the list of runs.
- **The layout stays out of the way.** Where the reader took two boxes for one line, or the lowest row for the title block, the layout was changed, because that is not what the chart tries.

## Dropped

- **Fonts with an open licence:** each needs its licence text and its file in the repository, and shows little that strokes of our own do not. What real fonts do otherwise is not tried here.
- **Charts kept as files:** many files that nobody reads.
- **Each box on a sheet of its own:** the reader learns the scale from the other sizes of a sheet, as on a real drawing.
