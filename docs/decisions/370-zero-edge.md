# 370: When a number in a row from a zero edge is sure

**Status: proposed.** It belongs to slices 6 and 7 of [301-slices.md](301-slices.md). The rules of what a row is are those of [#370](https://github.com/mkinney/pdf2sc/issues/370); this file says what is taken from such a row without a person's look.

## What is proposed

| What stands on the sheet | What comes out |
|---|---|
| A number at the end of a thin line, and a `0` in the same row; the distance of the two lines is what the number says, in the scale of the sheet (0.6 % or 0.6 points, as for each other size) | sure |
| The same, but the only `0` along that way stands in another row, across from it or in another view | sure. It is asked when two such zeros fit, or when its own row has a zero that it does not fit |
| The number fits no zero | it stays at its place, measured from the nearest zero of its row, and says that it does not fit |
| No line is found at the zero, and three numbers or more of the row, more than half of them, agree where it is | each asks for a look |
| Nothing on the sheet proves the scale | each asks for a look |
| A line shorter than a letter | it counts only when its number fits |
| A number that was set aside, as in a table | it is taken only when it fits a zero, or when two others of its row do. Else it stays where it was |

**The `0` itself is a place and no size.** It gets no parameter. The list of what was left out names it.

**A count counts places.** `2X 40` says that two features are at 40. The builder takes a count for equal lengths, so it does not get this one as a count: the size has "2 places" in its words.

**Why the scale is enough.** The line says which place is meant, and the scale checks the number against it: two witnesses that do not know of each other. A wrong zero in the same row would have to be as far away as the right one.

## What it hands on

A place of such a row is handed on as a length from the zero to the place, the same type as between two arrows. No type at a seam changed, and the builder needed no rule of its own.

## What it costs to change

Little: three files of the reader and a line in the importer.
