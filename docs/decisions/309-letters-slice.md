# 309: One reader for letters that the file does not name

**Status: proposed** on the branch that adds this file. Nothing here is decided by the owner. It is slice 2 of [301-slices.md](301-slices.md), in `slices/02-letters/`; its board is [#309](https://github.com/mkinney/pdf2sc/issues/309).

## The idea

A letter can reach us in three ways: as strokes of a pen, as a filled shape, or as pixels of a picture. **All three become the same thing before anything is read:** a piece of ink with a box, in a row, painted into a small picture of 24 × 24 places together with four numbers that say how high and wide it is and where it stands in its row. One reader looks at that. So a repair is made once, and the same letter gives the same answer in a CAD file, in a font without a table and on a scan.

1. **Pieces.** Strokes that touch are one piece; a filled outline with its holes is one; in a picture, ink that hangs together is one. What is larger than a letter can be is a line of the drawing and is left alone.
2. **Rows.** Pieces of like height that stand beside each other are a row, level or upright, or aslant when three or more say so. The row gives the height of a capital and the foot line. Small marks (point, comma, degree, minus) are put to the row at which they stand, and pieces above each other are one sign (±, =, :, i).
3. **Two witnesses for each sign.** A small network says how likely each sign is. A second witness that works in another way compares the shape with kept examples. *Sure* is a sign only when both name it and the next best is clearly behind. If not, the best ones are handed on as `alts` and the claim is narrow. What neither knows is the sign `�` with a doubt. There is no percent in what is handed on ([rule 2](301-slices.md)).
4. **The row decides what a shape cannot.** 0, O and o; 1, I, l and a bare stroke; 5 and S; 2 and Z; a point and a comma are the same ink in many hands. Between digits the digit is taken and the letter stays as an `alt`; alone, both are handed on. A point is a point by where it stands in the row, not by its shape alone.
5. **What is handed on:** `Claim<Text, Doubt>` of the crate `sheet`, one for each row, and the texts that the PDF names go through unchanged. The slice reads no value and uses no line of the drawing as evidence.

## Why this is right

- The three cases differ only in how the ink is painted. After that, each rule (rows, the point, the twins, the margin) is the same, so it stands in one place ([decision 163](163-rust-first.md)).
- A wrong letter without a mark is the worst fault, and a single judge is sure also when it is wrong. Two that work differently, and a mark where they differ, is the rule of #301 for the whole way: two witnesses that agree are sure, two that differ are a mark.
- It runs where it must: no dependency but `sheet`, no network, no system library. The numbers of the network and the examples are files in the repository, far below 1 MB.
- It can be made again: the network is taught only with made-up letters (the open fonts of `tests/charts`, our own strokes of `tests/signs` and `tests/sheets`), from one seed, on a processor, by `examples/teach`.

## The trial that chooses the way

Three ways were tried on the signs of `tests/signs`, with the same pieces and rows before them: (a) counts of ink in zones, with the mean and the spread of each sign; (b) a distance map against kept examples; (c) a small network of two convolutions. The numbers and the choice are in [the folder of the slice](../../slices/02-letters/README.md). Fonts that the teaching never saw and hands are counted apart.

## What was dropped

- **Strokes and their graph** (ends, crossings, loops after thinning) as the reader: thin lines of a letter that is 8 pixels high or filled up are not stable, and each font needs its own exceptions. The count of holes may come back as a third witness.
- **One reader for each case** (as today: text recognition for scans in JavaScript, shapes of four signs in Rust, nothing for strokes): three sets of rules that drift apart.
- **A large text recognition** as a library: too large for the plugin, and it is sure when it is wrong ([decision 163](163-rust-first.md) has the count).
- **A percent in the claim**, and a network alone as the judge.
- **Teaching with real drawings:** private data never goes into numbers that are published.

## What it cannot do

- Letters that touch each other or a line of the drawing in a picture: the piece is no sign, and the row says so.
- A fraction with a level bar, and one number above another, come out as rows of their own; slice 3 puts them together.
- A row that stands on its head and reads as well that way (66 and 99) is read level; an upright one gets a doubt and both readings.
- Signs of tolerance frames, welds and surfaces are not read as what they are: they come out as `�`, never as a digit or a size sign.
- Writing that runs on (script), other alphabets, and letters under about 7 pixels.

## Cost to change

Small: new files, no user yet. The input type `Page` of this crate is what slice 1 has to hand on (strokes with their pen, filled outlines, pictures as grey pixels, named texts); today `reader::Page` drops outlines with many corners and pictures. The list of doubts is the slice's own until it moves into `sheet`.
