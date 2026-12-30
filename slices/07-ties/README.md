# Slices 6, 7 and 8: places, ties, settle

One crate, `pdf2sc-ties`, holds three slices of [#301](https://github.com/mkinney/pdf2sc/issues/301), because their tables are tried side by side ([decided](https://github.com/mkinney/pdf2sc/pull/346#issuecomment-8227962528)). Each has its own part here, its own files and its own tests, and comes out in a type of its own. How they work together: [docs/decisions/314-ties-slice.md](../../docs/decisions/314-ties-slice.md). How they are measured: [sheets/README.md](sheets/README.md). Nobody uses the crate yet.

`solve(&Sheet, steps)` gives a `Solved`: `places` (6), `ties` (7), `scales` (8). A doubt that comes in goes out again ([tests/handed_on.rs](tests/handed_on.rs)).

## Slice 6, places ([#313](https://github.com/mkinney/pdf2sc/issues/313))

**Which arrows and thin lines mark which two places?** From the marks alone; no number is looked at.

- **Files:** `ends.rs` (arrows, slashes, dots), `places.rs` (two marks on one line), `leads.rs` (leaders and shelves), `looks.rs` (the limit: a page with too many marks is refused).
- **Comes out:** each place as a `Span`, and those with marks of their own that no number has (`bare`).
- **Tests:** [tests/slice_6_places.rs](tests/slice_6_places.rs), and those in `ends.rs`.
- **Its number:** the place of a number that was taken away is reported on 693 of 833 made-up sheets and on 53 of 61 charts.
- **Not yet:** arrows by hand, size lines as thick as edges, angles, half arrows, sizes from a zero.

## Slice 7, ties ([#314](https://github.com/mkinney/pdf2sc/issues/314))

**Which number belongs to which place?** For the whole sheet at once, with the second best of each.

- **Files:** `stands.rs` (where a number can stand), `notes.rs` (which numbers are one note, and where a depth, a thread or an angle goes), `assign.rs` (the assignment), `whole.rs` and `solve.rs` (the sheet, and the margin of each tie).
- **Comes out:** a `Tied` for each number, with the other place when it fits two ways.
- **Tests:** [tests/slice_7_ties.rs](tests/slice_7_ties.rs), [tests/slice_7_notes.rs](tests/slice_7_notes.rs) (two notes close together, on every side), and those in `assign.rs`.
- **Its number:** 5231 of 6632 sizes of the made-up sheets right and sure, 0 wrong without a mark.
- **Two numbers may change places** only when all that hangs on them is the same: words, limits, and the other numbers of their notes.
- **Two notes close together** can look like one. When lines to two places end at such a note, a depth or a thread takes the place of the row that it stands in or is read after, with a mark and both places. Only a depth right behind a diameter that fits its round, in a row that no second leader touches, is sure there.
- **An angle** has a place only at a round, or with a diameter. All others are asked.

## Slice 8, settle ([#315](https://github.com/mkinney/pdf2sc/issues/315))

**Which scale makes the most ties fit?** Here lives the part of slice 8 that is about the scale. The unit and the projection are not chosen here.

- **Files:** `scales.rs` (the scales that the numbers propose), `tried.rs` (the few readings side by side), `rows.rs` (sizes that disagree with each other).
- **Comes out:** for each view its scale, or none, with the others that fit as well.
- **Tests:** [tests/slice_8_settle.rs](tests/slice_8_settle.rs), and those in `scales.rs`.
- **Its number:** 1599 views of the made-up sheets right, 358 asked, 0 wrong.
- **A row is added up**, however long. When there are too many ways to do it, the size over it says that it was not checked. The rows and the pairs of a sheet share one limit.
- **Two numbers for the same two edges** have a mark, in one view and in two that stand in line. Edges less than a point apart cannot be told from the same ones, so four right sizes of one chart have it too.
