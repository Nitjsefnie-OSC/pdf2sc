# 370: When a number in a row from a zero edge is sure

**Status: accepted** ([comment](https://github.com/mkinney/pdf2sc/pull/400#issuecomment-8252239697)). It belongs to slices 6 and 7 of [301-slices.md](301-slices.md). The rules of what a row is are those of [#370](https://github.com/mkinney/pdf2sc/issues/370); this file says what is taken from such a row without a person's look.

## What is taken

| What stands on the sheet | What comes out |
|---|---|
| A number at the end of a thin line that fits a `0`: the distance of the two lines is what the number says, in the scale of the sheet (0.6 % or 0.6 points, as for each other size). Nothing of the next three rows holds | sure. The `0` can stand in its own row or in another one, as across from it or in another view; one of its own row goes first, then the nearest |
| It fits another place as well: a `0` of any row at another place, or a place without a line of a `0` that two other numbers of its row point to, which fit no `0` themselves | it asks for a look |
| Another place is likelier: most numbers of its row, three or more, say that their zero is elsewhere, and no `0` of the row stands there; or it fits only a `0` of another row, though its own row has one; or another `0` stands on the way to the one that it fits, or a number of its row that is measured from another `0`: it fits that one and not this one, and no other `0` of the row of that one stands between them | it asks for a look |
| Its line steps aside, and it fits at more than one piece | it asks for a look |
| Its line steps aside, and it fits only at a piece before the last one | as if the line ended there: sure when the first row of this table holds. The last piece can be a line of the part |
| It also stands at a line with arrows, and fits the length of that one | it stays there, as if there were no row, and nothing says that it fits a zero too |
| The number fits no zero | it stays at its place, measured from the nearest zero of its row, and says that it does not fit. When its row has none, the next row of this table counts, or else it is not joined to a line and says so |
| No `0` of the row is found, the number fits none of another row, and three numbers or more of the row, more than half of them, agree where it is | each asks for a look |
| Nothing on the sheet proves the scale | each asks for a look |
| A line shorter than a letter | it counts only when its number fits |
| A number that was set aside, as in a table | it is taken only when it fits a zero, or when two others of its row do, or when it has a minus and a zero. Else it stays where it was |

**One rule says which zero is meant,** and it is asked in the same way whether the `0` stands in the number's own row or in another one, and whether one `0` was found or several (`zero_meant.rs`). One thing differs, and it has a reason: a number that fits a `0` of its own row does not ask because a `0` of *another* row stands on the way. Views above each other have their zeros anywhere, and on real sheets only right numbers would ask for that. When its own row has no `0` that it fits, every `0` on the way counts.

**A place that most numbers say is the same as a `0`** when it is within 0.6 points of it, or when each number that says the place fits that `0` too. A long number that is rounded may be off by more than a line is wide, and such numbers do not tell the two places apart.

**The `0` itself is a place and no size.** It gets no parameter. The list of what was left out names it.

**A count counts places.** `2X 40` says that two features are at 40. The builder takes a count for equal lengths, so it does not get this one as a count: the reader puts "2 places from the zero" into the words of the size, for the plugin and the page alike.

**Why the scale is enough.** The line says which place is meant, and the scale checks the number against it: two witnesses that do not know of each other. A wrong zero would have to be as far away as the right one, and when the right one is found, or two other numbers point to it, the number asks.

**What stays, and is taken without a mark:**

- A number that is wrong on the sheet, or was read wrongly, and fits exactly one zero, with nothing of the table against it. A wrong number that fits its line between two arrows is taken in the same way.
- A number that is right, but whose own zero was not found, when it fits another zero by chance and fewer than two other numbers of its row point to its own.
- In a row of more than 60 numbers nobody asks what most of them say. The other questions are asked there too.

## What it hands on

A place of such a row is handed on as a length from the zero to the place, the same type as between two arrows. No type at a seam changed, and the builder needed no rule of its own.

## What it costs to change

Little: four files of the reader, and the words for the number of places in the builder and on the page.
