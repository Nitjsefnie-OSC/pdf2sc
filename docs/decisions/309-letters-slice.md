# 309: One reader for letters that the file does not name

**Status: proposed** on the branch that adds this file. Nothing here is decided by the owner. It is slice 2 of [301-slices.md](301-slices.md), in `slices/02-letters/`; its board is [#309](https://github.com/mkinney/pdf2sc/issues/309).

## The idea

A letter can reach us in three ways: as strokes of a pen, as a filled shape, or as pixels of a picture. **All three become the same thing before anything is read:** a piece of ink with a box, in a row, painted into a small picture of 24 × 24 places together with five numbers that say how high and wide it is and where it stands in its row. One reader looks at that. So a repair is made once, and the same letter gives the same answer in a CAD file, in a font without a table and on a scan.

1. **Pieces.** Strokes that touch are one piece; a filled outline with its holes is one; in a picture, ink that hangs together is one. What is larger than a letter can be is a line of the drawing and is left alone.
2. **Rows.** Pieces of like height that stand beside each other are a row, level or upright, or aslant when three or more say so. The row gives the height of a capital and the foot line. Small marks (point, comma, degree, minus) are put to the row at which they stand, and pieces above each other are one sign (±, =, :, i). A row that says nothing gives its marks back, so that digits beside lines of the drawing are not lost among them.
3. **Two witnesses for each sign.** A small network says how likely each sign is. A second witness that works in another way compares the shape with kept examples. *Sure* is a sign only when both name it and the next best is clearly behind. If not, the best ones are handed on as `alts` and the claim is narrow. What neither knows is the sign `�` with a doubt. There is no percent in what is handed on ([rule 2](301-slices.md)).
4. **The row decides what a shape cannot.** 0, O and o; 1, I, l and a bare stroke; a large and a small letter of the same shape are the same ink in many hands. The signs of the word that have no such twin are the witnesses: between digits the digit is taken and the letter stays as an `alt`; one witness against a clear shape leaves the sign unsure; alone, both are handed on.
5. **Nothing beside a text is dropped in silence.** A sign with a ring around it, a row from which a line was left out, a text beside ink that could not be read, a gap in a coarse picture where a point can be lost: each is a doubt of its own. What stands alone is handed on, marked, when it is as high as the letters of the page.
6. **What is handed on:** `Claim<Text, Doubt>` of the crate `sheet`, one for each row, and the texts that the PDF names go through unchanged. The slice reads no value and uses no line of the drawing as evidence.

## Why this is right

- The three cases differ only in how the ink is painted. After that, each rule (rows, the point, the twins, the margin) is the same, so it stands in one place ([decision 163](163-rust-first.md)).
- A wrong letter without a mark is the worst fault, and a single judge is sure also when it is wrong. Two that work differently, and a mark where they differ, is the rule of #301 for the whole way: two witnesses that agree are sure, two that differ are a mark.
- It runs where it must: no dependency but `sheet`, no network, no system library. The numbers of the network and the examples are files in the repository, far below 1 MB.
- It can be made again: the network is taught only with made-up letters (the open fonts of `tests/charts`, our own strokes of `tests/signs` and `tests/sheets`), from one seed, on a processor, by `examples/teach`. **Checked on 2026-12-29, and it holds only in part:** the kept examples come out byte for byte, the network does not (see "What it cannot do").

## The trial that chose the way

Three ways were tried on the 1,581 signs of `tests/signs`, with the same pieces and rows before them. Ink in zones against kept examples: 109 right, 1 wrong without a mark. A distance map against kept examples: 104 right, 0 wrong. A small network alone: 592 right, 3 wrong. **The network and the distance map together: 581 right, 0 wrong**, and that is the way. Main today: 584 right and 211 wrong of the 1,231 that it can be asked. Fonts and hands are counted apart in [the folder of the slice](../../slices/02-letters/README.md), with the made-up sheets: 21 texts wrong without a mark of 8,741, where main has 967 of 7,493.

## What was dropped

- **Strokes and their graph** (ends, crossings, loops after thinning) as the reader: thin lines of a letter that is 8 pixels high or filled up are not stable, and each font needs its own exceptions. The count of holes may come back as a third witness.
- **One reader for each case** (as today: text recognition for scans in JavaScript, shapes of four signs in Rust, nothing for strokes): three sets of rules that drift apart.
- **A large text recognition** as a library: too large for the plugin, and it is sure when it is wrong ([decision 163](163-rust-first.md) has the count).
- **A percent in the claim**, and a network alone as the judge.
- **Teaching with real drawings:** private data never goes into numbers that are published.

## What it cannot do

- **Not solved:** a text whose ink hangs together with a line of the drawing is taken for a line, and where all of it is so, nothing marks it. That is most of the 21 above, and 49 of 860 texts that were damaged on purpose (a line or a blot through a text in a picture). It needs a rule of its own before this slice is switched on. **Second round:** lines and arcs are taken out of a picture before its ink is cut into pieces, a long straight stroke of a vector page is not joined with a sign, and a row that a line cut is marked `Crossed`: 3 of 8,741 and 9 of 860 are left, each named in the README of the slice.
- Letters that touch each other come out as `�`.
- A fraction with a level bar, and one number above another, come out as rows of their own; slice 3 puts them together.
- A row that stands on its head and reads as well that way (66 and 99) is read level; an upright one gets a doubt and both readings.
- Signs of tolerance frames, welds and surfaces are not read as what they are: they come out as `�` or marked.
- **Real scans (round for real files):** an example program opens a PDF page, a PNG or a JPEG, sets it upright and hands the slice its page; uneven light, grain, a blueprint and a second, lighter ink are dealt with before ink is told from paper. On made-up sheets that are worn on purpose the wrong answers without a mark fell for each kind (uneven light 672 to 1, faint ink 609 to 21, thick strokes 106 to 46 of 2,496 texts) and are 0 for none. On the made-up sheets as made 2 of 8,741 are left, on damaged texts 10 of 860, on the doors 0 of 1,581. On 181 private real files, counted only: about one text in four is sure in a PDF and one in eight in a picture; what is right there is not known, as they have no labels.
- **Not solved:** lettering by hand is as in the first round. A teaching with our own pen strokes, signs that touch and wear was tried twice and read fewer made-up sheets right, so the numbers of the first round stay. `examples/teach` is again the program of the first round (commit 3f25a160); the teaching that was tried is kept beside it as `examples/teach_tried`, with its numbers in the README of the slice.
- **Not solved: the published network cannot be made again as written.** The program of the first round, with the same shapes (SHA-256 begins 88723f49), seed 1 and 40,000 steps, gives the kept examples byte for byte and another network: 133,120 of its 165,664 bytes differ, and it is wrong for 232 of 20,000 made-up letters where the published one is wrong for 200. The whole tree of commit 3f25a160 gives the same result, and 30,000 steps give a third network. What made the published file (other settings, a state of the program that was never committed, another computer or compiler) is not known. A published network has to be one that anyone can make again: either that is found, or the network that the program makes takes its place and the tables are measured again.
- Writing that runs on (script), other alphabets, and letters under about 7 pixels.

## Cost to change

Small: new files, no user yet. The input type `Page` of this crate is what slice 1 has to hand on (strokes with their pen, filled outlines, pictures as grey pixels, named texts); today `reader::Page` drops outlines with many corners and pictures. The list of doubts is the slice's own until it moves into `sheet`.
