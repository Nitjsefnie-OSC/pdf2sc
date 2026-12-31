# One part with several views, or several parts?

Small made-up test sheets for one question of [#360](https://github.com/mkinney/pdf2sc/issues/360): does a drawing show one part with several views, several parts, or is it not sure?

## Layout

- **42 made-up sheets in 21 pairs**, each pair differing in one clue so tests show which clue decides:
  - `one part` (22 sheets): two and three views in first and third angle, slight alignment slip, very different view sizes, broken view across a gap, split section view, disconnected boss in a view, round part with aligned or off-axis end view, section view, enlarged detail, slanted wireframe pictures, and clean single-part counterparts to every trap.
  - `several parts` (17 sheets): two plates of the same width each with all sizes (the trap), two plates of the same width and height with different holes, pin and bush, three parts in a row that line up by chance, numbers in circles, a three-row parts list, `ITEM 1` and `ITEM 2`, two two-view parts whose fronts line up, and extra dimensioned parts beside a view.
  - `not sure` (3 sheets): two aligned shapes without sizes that settle it, an aligned hole-plate and plain square without hidden lines or thickness, and a view moved far out of line without a label.
- **Each sheet is stored as PDF**, and **14 of them (one third)** also as 150 dpi grayscale PNG rendered from the PDF.
- **`truth.json`** was written by hand before running the program. Each row gives `verdict` (`one part`, `several parts`, `not sure`), `parts`, `views`, `part_views` (views numbered left-to-right, top-to-bottom), and a one-sentence machinist `reason`.
- **`known.json`** lists the sheets (PDF and PNG) that fail today, split between `wrong` and `wrong and silent` (one part built without a mark when the truth is `several parts` or `not sure`). A sheet that turns right or changes fault turns the test red until the list is updated.

## Run

```bash
cargo test -p pdf2sc-importer --test one_or_several -- --nocapture
```

To regenerate the PDFs and PNGs from the scripts:

```bash
python3 -I tests/one-or-several/make.py
```
