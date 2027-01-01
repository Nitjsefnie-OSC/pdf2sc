# Thin bars

704 made-up bars whose end view is small on the paper ([#78](https://github.com/mkinney/pdf2sc/issues/78)). Only the end view shows what their long sides look like, so a side that is lost there makes another part.

- **Ends:** triangle, trapezoid, L, square with one cut corner (a tenth of the width), hexagon, round, square.
- **Widths:** 0.2, 0.4, 0.6, 1, 2, 3, 6 and 12 mm; .008, .016, .024, .04, .08, .12, .24 and .48 inch.
- **Scales:** 1:2, 1:1, 2:1 and 5:1.
- **Sizes:** `lean` has only the outer ones, `full` one for each corner as well.

```
python3 tests/bars/test_make.py
sh plugin/importer/package.sh target/pdf2sc-open
python3 -I tests/bars/run.py target/pdf2sc-open <empty folder>
```

`run.py` opens each bar with the importer in SolidCraft without a window and compares volume and box with school arithmetic. It is red when a bar is wrong and no row guesses or asks anything, and when a square bar is not right or gets a needless question. `--small` runs some of them, as each pull request does; all run once a day, and in a pull request that changes this folder. `--stop` runs them with the choice "Stop and tell me".

| | right | marked | question | wrong, marked | wrong |
|---|---|---|---|---|---|
| before | 48 | 419 | 170 | 63 | **4** |
| now | 48 | 583 | 8 | 65 | **0** |

- The four were bars with a cut corner of 0.085 points: they came out square, and no row said a word about the corner.
- **Marked** is nearly each bar without a dashed line: that nothing is hidden is said about all of them.
- **Wrong, marked:** in 43 a place without a number was measured and rounded to another number; each such size says "check this". In 22 a small slanted side was built straight, and a row says which one.
- **The 8 questions** are hexagons and an L of 0.2 and 0.4 mm (and their twins in inch) with a size at each corner. One of these numbers finds no line, and a hexagon with straight sides would be no fair guess.

With "Stop and tell me", all 704:

| | right | marked | question | wrong, marked | wrong |
|---|---|---|---|---|---|
| before | 48 | 435 | 180 | 39 | **2** |
| now | 48 | 427 | 190 | 39 | **0** |

The two were the bars with a cut corner of 0.085 points. **The price:** eight bars whose slanted side is 0.57 points wide came out right, and are a question now. That choice asks about each small slanted side, also about one that can be built.

## A small side beside a hidden floor

`run.py ... --floors 100` draws 200 blocks by chance ([floors.py](floors.py)): a corner that is cut off by 0.05 to 0.5 points, a hole without a depth, and hidden lines that are single strokes in the file. In `blind-<seed>` the hole has a floor, in `through-<seed>` it goes through; each third block has a round in strokes as well. It is red when a part is wrong, with a mark or without: the floor is drawn.

| | blind: question | blind: comes out through | through: right, with its mark |
|---|---|---|---|
| before, 40 seeds | 0 | **40** | 40 |
| now, 100 seeds | 100 | **0** | 100 |
