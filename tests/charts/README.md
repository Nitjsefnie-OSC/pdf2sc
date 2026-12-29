# Charts: one skill of the reader at a time

A real drawing asks for many skills at once, so a fault does not show where it comes from. A chart asks for one: the same words in ten kinds of letters, or one simple shape with one way of giving its size ([#266](https://github.com/mkinney/pdf2sc/issues/266)).

```sh
python3 -I tests/charts/make.py --list               # the kinds of letters and the families
python3 -I tests/charts/make.py text                 # target/charts/A text, <letters>.pdf
python3 -I tests/charts/make.py dimensions           # target/charts/B<n> <family>.pdf, with their labels
cargo build --release --package pdf2sc-reader --example read --example sizes
python3 -I tests/charts/run.py                       # the small set, against known.json
python3 -I tests/charts/run.py --all                 # all of it
```

It needs Python and nothing else, and the reader for `run.py`. The charts are not kept in the repository; the same chart has the same bytes each time. **All parts, sizes, names and numbers are made up.** Nothing is traced or copied from a drawing.

## The two kinds

**Text, A.** 104 rows in eleven groups: digits and letters that are mixed up, decimals, fractions, angles, signs, threads, tolerances, counts, tolerance frames, words of a title block, and general notes whose numbers are no sizes. There are ten kinds of letters, each 2, 2.5 and 3.5 mm high, level, slanted by 30 degrees and upright, and in six forms: text, text in a font that names no letter, strokes, filled shapes, a clean picture and a rough scan. One small bar with its length stands beside the title block: on a page without any dimension line the reader takes no plain number for a size, and rightly so.

**Dimensions, B.** Nine sheets with 12 to 20 numbered boxes: lengths, chains, rounds, holes, angles and chamfers, tolerances, slots and sheet metal, arrows and habits, and traps that are no size. The boxes of a row stand a little higher or lower than each other, because the reader takes two dimension lines at one height for one line.

## What the runner says

For each size: **right**; **marked**, which is right with a "check this"; **missed**; **wrong**; or **invented**, a size where none is. It also says whether the size is **tied** to the right two places, or to the right round.

What is not right today stands in [known.json](known.json) with its reason, in two parts: the small set of each pull request, and all. The runner fails when a chart does worse than its row, and also when it does better: then run it with `--write`, and give each new row its reason. A mark is not always a fault. "Of a ball" or "typical, how many is not said" is what a person should be told.

## The labels

The format is `pdf2sc chart, 1`: that of [the made-up sheets](../sheets/README.md#the-three-files), with these differences. `views` are the boxes, with their `number`. The kinds of a size are also `angle`, `thread` (`says`: its words), `chamfer`, `taper`, `slope`, and `none` for words that are no size. A size may have a `tolerance` `[upper, lower]`, `reference`, `basic`, `also` (another reading that is as right) and `drawn` (how long it is drawn, when it is not to scale). `points_per_unit` is the scale of the sheet.

## Where the ways of dimensioning come from

Looked at in published sheets that are in this repository; [tests/README.md](../README.md) has the title, the figure, the page and the licence of each:

| Way | Seen in |
|---|---|
| sizes from a zero without arrows, details | `public/handle.png` |
| notes at holes in one and more rows, numbered bubbles | `public/five-holes.png` |
| limits one over the other, counts, a tapped hole | `public/clamp.png` |
| angles with their round line | `public/v-jaw.png` |
| a turned part from its side, surface signs | `public/navy-shank.png` |

**Without a source that was read:** all other ways, among them the four boxes "habit: ANSI, ISO, JIS, DIN". They are usual ways of drawing as the makers of these charts know them. No standard was at hand, so no chart says that a standard asks for it.

## The files

| File | What it does |
|---|---|
| [alphabet.py](alphabet.py) | ten kinds of letters, all strokes of our own, so there is no licence to ask for |
| [ink.py](ink.py) | the paper: fractions, limits, frames, the title block, and the PDF |
| [texts.py](texts.py) | the rows of the text charts and what each of them means |
| [hand.py](hand.py) | draws in a box: shapes, dimension lines, leaders, angles |
| [families.py](families.py), [rounds.py](rounds.py), [holes.py](holes.py), [limits.py](limits.py), [habits.py](habits.py) | the nine families |
| [compare.py](compare.py), [tables.py](tables.py), [run.py](run.py) | the comparison, which shares no code with the reader; the tables; the runner |
| [test_charts.py](test_charts.py) | checks the labels against the sheets, and the comparison with wrong examples |

What was decided, and why: [266-charts.md](../../docs/decisions/266-charts.md).
