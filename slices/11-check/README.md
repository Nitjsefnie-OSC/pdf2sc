# Slice 11: does the part, drawn again, show the sheet?

The check of [#301](https://github.com/mkinney/pdf2sc/issues/301): [#319](https://github.com/mkinney/pdf2sc/issues/319) and [#323](https://github.com/mkinney/pdf2sc/issues/323). The design and what it cannot do: [docs/decisions/319-check-slice.md](../../docs/decisions/319-check-slice.md) (proposed). A crate of its own, `pdf2sc-check`; its one dependency is the crate [`sheet`](../../sheet). Nobody uses it yet.

## What it does

`check::check(&Given, &Fine) -> Verdict`. `Given` is the answer of all slices before it: the part, the views, the sizes at their places, the strokes of the sheet. The verdict is a list of findings, each one plain sentence (`check::words`), and its state is **fits** (nothing to say), **marked** (the part, with "check this" at a size or a place) or **asked** (no part without an answer).

| It asks | A finding sounds like |
|---|---|
| Is each seen line of the part a thick line of the view, and the other way round? The same for hidden lines and dashes. | "The front view has a circle or an arc that the part does not have." |
| Does the part go by each size, measured where the size stands? | "The part does not go by the size 2.875: it is 3 there." |
| Do sizes that say one thing in two ways agree? | "The sizes 14, 40, 24 do not agree: they are 2 apart." |
| Does a size fix each number of the part? | "No size on the sheet says where the hole of 0.406 is from front to back. It was taken as drawn: check it." |
| When a size is moved a little, does its own measure move, and nothing else? | "The size Ø1.250 changes nothing of the part: it may belong to another place." |
| Is each number as long as its line, as far as the sheet is exact? | "The size 24 does not fit its line, which is 26 long: check the number." |
| Has each number a second witness, its line or other sizes? | "Nothing but its number says the size 3.000: no line of the sheet shows it to scale. Compare it with the sheet." |

It repairs nothing. `seam::close` closes a doubt about a size with the right of `Slice::Check` and a reason, and only where the size has a second witness and nothing is marked; every other doubt goes on.

## The files

| File | What |
|---|---|
| `part.rs`, `outline.rs`, `solid.rs` | The part: an outline pushed along an axis, or a round along an axis, added or cut. Each number is a formula of the sizes. |
| `curves.rs`, `meets.rs`, `draw.rs`, `flat.rs`, `geo.rs` | The projector: the lines of the part from one side, seen and hidden. |
| `ink.rs`, `compare.rs` | The strokes of a view by their pen, and the four questions between them and the part. |
| `model.rs`, `ties.rs`, `count.rs`, `exact.rs` | What the sizes fix, what a moved size moves, and each number against its line. |
| `check.rs`, `verdict.rs`, `seam.rs` | All of it together, the sentences, and the doubts. |
| `given.rs`, `told.rs` | What the check is given, and the file of a case. |
| `trial.rs`, `damage.rs`, `same.rs`, `tally.rs` | Parts and input broken on purpose, and the table: to measure the check. |
| `tools/truth.py` | Writes the true input of each made-up sheet (`tests/sheets`) as a case. Python: it shares no code with the check. |
| `before/` | A package of its own: what main does today with the same input. |

## How it is measured

The slice alone. Its input is the true answer of all slices before it, taken from the objects that make a made-up sheet and not from a reader.

```sh
python3 -I slices/11-check/tools/truth.py --sheets tests/sheets --out target/check-cases --seeds 3
cd slices/11-check
cargo run --release --example measure -- ../../target/check-cases            # the table; ends with 1 when a part is wrong without a mark
cargo run --release --example measure -- ../../target/check-cases --scan     # each stroke and place up to 0.4 points beside
cargo run --release --example say -- ../../target/check-cases                # what the check says to each sheet
cargo run --release --manifest-path before/Cargo.toml -- ../../target/check-cases   # main's comparison, the same cases
```

`measure` takes each sheet as it is, and then breaks it on purpose, one fault at a time. `same.rs` says whether the part is still the right one: a part that is its own mirror image is not wrong when it is mirrored, and a hole that is made deeper inside of a wider hole is the same part.

### The numbers

672 sheets: the 12 parts and 21 styles of the made-up sheets of the branch `issue-266-steps`, 3 seeds each, without the 9 sheets that show several parts. 108 of them must not give a part in silence (sizes that contradict, a size that is missing, a table).

**The sheet as it is, true input**

| | sheets | right | right, marked | right, asked | wrong, asked | wrong, marked | WRONG WITHOUT A MARK |
|---|---|---|---|---|---|---|---|
| before: a right sheet | 564 | 444 | 0 | 120 | 0 | 0 | 0 |
| **after: a right sheet** | 564 | **543** | 21 | 0 | 0 | 0 | **0** |
| before: a sheet that must ask | 108 | 0 | 0 | 36 | 0 | 0 | 72 |
| **after: a sheet that must ask** | 108 | 0 | 0 | **108** | 0 | 0 | **0** |

The 21 that are right and marked are the sheets with a broken view: the length that is broken has no line that is as long, and no other size says it. That mark is meant.

**The check as a detector: one fault in each, 52 009 sheets**

| after | cases | right | right, marked | right, asked | wrong, asked | wrong, marked | WRONG WITHOUT A MARK |
|---|---|---|---|---|---|---|---|
| a hole moved | 8154 | 0 | 0 | 0 | 6805 | 1349 | 0 |
| a body missing | 1860 | 0 | 0 | 0 | 1860 | 0 | 0 |
| a wrong depth | 2400 | 423 | 927 | 0 | 1023 | 27 | 0 |
| mirrored | 1692 | 582 | 204 | 0 | 906 | 0 | 0 |
| one size wrong | 27525 | 0 | 0 | 0 | 21603 | 5922 | 0 |
| one size missing | 4641 | 0 | 4641 | 0 | 0 | 0 | 0 |
| a view too many | 895 | 171 | 9 | 715 | 0 | 0 | 0 |
| a size that drives nothing | 4641 | 0 | 4641 | 0 | 0 | 0 | 0 |
| two equal sizes at each other's place | 201 | 0 | 201 | 0 | 0 | 0 | 0 |

"One size wrong", "one size missing" and "a view too many" are the damaged input: the check asks or marks each. "Right" in a row of faults: the fault left the part as it was (a wrong depth inside of a wider hole, a mirror image that is the same, a view twice that looks the same from the other side). A size that is one of its last digit off moves a line by less than the sheet can show: there the number, and not the line, is the witness (the part must go by each size exactly), and where a number has no second witness it is marked.

| before (main's comparison) | cases | right | right, asked | wrong, asked | WRONG WITHOUT A MARK |
|---|---|---|---|---|---|
| a hole moved | 8154 | 0 | 0 | 7106 | 1048 |
| a body missing | 1860 | 0 | 0 | 1860 | 0 |
| a wrong depth | 2400 | 1026 | 324 | 951 | 99 |
| mirrored | 1692 | 630 | 156 | 906 | 0 |
| one size wrong | 26847 | 0 | 0 | 22347 | 4500 |
| one size missing | 4641 | 3642 | 999 | 0 | 0 |
| a view too many | 444 | 144 | 300 | 0 | 0 |
| a size that drives nothing | 4641 | 3642 | 999 | 0 | 0 |
| two equal sizes at each other's place | 201 | 156 | 45 | 0 | 0 |

Before, 5719 of 50 880 are wrong without a mark (72 of them are the sheets that must ask); after, 0 of 52 009.

**What "before" is, and is not.** It is main's rule of comparing a built part with the sheet, `plugin/src/build/look.rs`, given the same sheets and the same broken parts. It has two answers and no mark. It is not all of main: the projector of this slice stands in for SolidCraft's drawing; main's rule is not told the centre lines, the threads and which view is the side view of a turned part, because the true input has no word for them, and some of the 120 right sheets that it refuses are refused for that; other parts of main, which are not measured here, catch some sizes that contradict. 1129 cases are not counted before: the projector cannot draw their part, or a view of them has no outline, so main's form of them could not be made. Where main has no mark, "a size missing" counts as right for it: the part is right, and nobody is told that a size was taken as drawn.

**As after a scan** (each end of a stroke and each place up to 0.4 points beside, lines compared to 1.5 points): of 564 right sheets 127 fit, 401 are marked and 36 are asked without need; of the 52 009 broken ones none is wrong without a mark. The marks say that the drawing is too coarse to show a last digit, which is true of a scan; most of the 36 are told of a hidden line that differs. So the check is safe on a scan and not yet quiet on one.

**The sheets of this branch** (`tests/sheets` here: 6 parts, 108 sheets with 2 seeds): 108 of 108 right without a mark, and of 8990 broken ones none wrong without a mark, tidy and as after a scan. The workflow `check-slice.yml` runs this as its gate.

`tests/charts` has no part, so it is no input of this slice.

**Real sheets.** Looked at, in private, for what they do; counts only. Of 150 real PDF files, 97 are drawn with strokes; 92 of those have more than one width of line and 5 have one; 38 use dashes of the pen. So the one rule that tells an edge from a line of a size, by the pen, has its ground on most of them, and on the few with one width the check says that it compares less.

## A case file

Plain lines; `told.rs` reads it, with caps and a sentence for a broken file. Places are points of 1/72 inch from the top left of the page, y down. A number of the part is a formula: `rest|size:times|size:times`.

```
pdf2sc check case 1
name block/tidy/0
unit inch
must_ask <why>                      only where no part may come without a question
view <name> <plain|section|broken|detail> <scale> <left top right bottom> <right x y z> <up x y z> <more>
size <kind> <value|-> <step> <count> <view> <flags> points x1 y1 x2 y2 lx1 ly1 lx2 ly2 | <as written>
size <kind> <value|-> <step> <count> <view> <flags> circle x y r | <as written>
body <add|cut> pushed <axis> <from> <to> <n> <x z round> ...
body <add|cut> round <axis> <c1> <c2> <d0> <d1> <from> <to>
stroke line x1 y1 x2 y2 <width> <dash|->
stroke arc x y r <from> <sweep> <width> <dash|->
```

## What the seams lack for it

- `sheet::Span` has the two places of a size and not the way of its dimension line. A size between two places that are not level is measured along that line, so `Size::of` can only take sizes whose places are level or upright.
- `sheet::View` says where a view is and at what scale, and not from which side it looks, whether it is a section and where it cuts, or what a broken view leaves out. `given::Look` has these.
- `sheet::Body` is the outside of a part, in values, and `sheet` has no type yet for a hole or a step at its place. The count needs each number of the part as a formula of the sizes (`part::Num`), or the tie of each size to what it fixes: without it "a size that moves nothing" cannot be asked.
- `sheet::Settled` gives a scale as units for one point; `given::Look` has points for one unit. One of them is to turn.
