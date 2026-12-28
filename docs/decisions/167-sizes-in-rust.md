# 167: The sizes in Rust, one part after the other

**Status:** proposed in the pull request that adds this file. It is the first part of [#167](https://github.com/mkinney/pdf2sc/issues/167), after [Rust first](163-rust-first.md).

## What the library finds now

`Page::sizes()` in `reader/` gives the plain lengths, diameters and radii of a page with the line or circle of each, the unit, the scale, and the texts that are no size, with the reason. The rules are those of `web/page/read*.js`, written again in Rust. Nothing uses them yet but the tests: the importer opens a drawing as before, and the page and the released plugin are not changed.

## What it does not read, it says

Tolerances, limits, counts, depths, threads, chamfers, angles and words such as `TYP` or `DRILL` come later. The library sees that they are there. A size that has one of them keeps its number and gets a doubt: "Its tolerance is not read yet." So a later part can only take doubts away, and what uses the library today is not told that a size is complete when it is not.

A size is `sure()` only when it has no doubt at all, a value, a line or circle, and a length that fits the scale. When the file may hide some lines of the page (a soft mask, a layer that goes by an expression), nobody knows which, so no size on that page is sure. A person confirms each size all the same.

## The comparison

`web/tests/sizes.mjs` runs the page's own reader and the library over each PDF under `tests/` and the page's example, and compares kind, value, count, line, unit, scale and doubts.

- **The library never calls a size sure that the page doubts or does not have.** No list can allow it. CI also asks this of 465 sheets that `tests/drawings/make.py` and `tests/doubts/make.py` draw.
- Each other difference stands in [`reader/tests/differences.json`](../../reader/tests/differences.json) with its reason. A new one fails, and so does one that is gone but still on the list.

**Who changes a rule of the page** can get a new difference by it. The better way is the same change in `reader/src/sizes/`. When that is too much, the difference goes on the list: run the test with `--write` behind the list, and put a reason in the place of each `?`.

## A page without end

The library counts what it looks at. After 60 million looks it stops, and the page has no sizes: "so many lines or texts lie on one place of the page that its sizes cannot be found". The largest test drawing needs 114,000. It is a count and no time, so that the same file has the same end on each computer. Made-up pages with 30,000 lines from one point or 3,000 dimensions on one place ended within about 5 seconds.

## What remains of #167

- tolerances, the two limits of a size, and the general tolerance of the sheet
- counts, depths, threads, chamfers, angles, callouts of more than one row, fits and other words
- the fields of the title block, the marks of an inspection plan, and lines without a number
- the page takes the library as WebAssembly, and its JavaScript for these rules goes

Until then each rule stands in two places, and the comparison holds them together.
