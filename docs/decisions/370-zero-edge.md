# 370: When a number in a row from a zero edge is sure

**Status: proposed.** It belongs to slices 6 and 7 of [301-slices.md](301-slices.md). The rules of what a row is are those of [#370](https://github.com/mkinney/pdf2sc/issues/370); this file says what is taken from such a row without a person's look.

## What is proposed

| What stands on the sheet | What comes out |
|---|---|
| A number at the end of a thin line, and a `0` in the same row; the distance of the two lines is what the number says, in the scale of the sheet (0.6 % or 0.6 points, as for each other size) | sure |
| The same, but the only `0` along that way stands in another row, across from it or in another view | sure. It is asked when its own row has a zero that it does not fit, or when three numbers or more of its own row agree on another place |
| Two zeros at different places fit: both in its own row, as for a number midway between two views side by side, or, when none of its own row fits, both in other rows. Or the number fits at two pieces of its line | it asks for a look |
| It fits a zero of its row, but another zero stands between, or a number that is measured from another zero | it asks for a look: it may fit by chance |
| The number fits no zero | it stays at its place, measured from the nearest zero of its row, and says that it does not fit |
| No line is found at the zero, and three numbers or more of the row, more than half of them, agree where it is | each asks for a look |
| Nothing on the sheet proves the scale | each asks for a look |
| A line shorter than a letter | it counts only when its number fits |
| A number that was set aside, as in a table | it is taken only when it fits a zero, or when two others of its row do. Else it stays where it was |

**The `0` itself is a place and no size.** It gets no parameter. The list of what was left out names it.

**A count counts places.** `2X 40` says that two features are at 40. The builder takes a count for equal lengths, so it does not get this one as a count: the reader puts "2 places from the zero" into the words of the size, for the plugin and the page alike.

**Why the scale is enough.** The line says which place is meant, and the scale checks the number against it: two witnesses that do not know of each other. A wrong zero in the same row would have to be as far away as the right one, and then the number asks. When a zero of its own row fits, those of other rows are not looked at: the row says to which one it belongs. What stays: a number that is wrong on the sheet, or was read wrongly, and fits exactly one zero with nothing in between is taken, as a wrong number is that fits its line between two arrows.

## What it hands on

A place of such a row is handed on as a length from the zero to the place, the same type as between two arrows. No type at a seam changed, and the builder needed no rule of its own.

## What it costs to change

Little: three files of the reader, and the words for the number of places in the builder and on the page.
