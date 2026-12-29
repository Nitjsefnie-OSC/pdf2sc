# 188: A shaded picture of the part is no view

**Status:** proposed in the pull request that adds this file.

Many sheets show the part once more in a corner, shaded and seen aslant. CAD programs write the shading as a picture and draw the edges over it as lines. These lines were taken for a view that lines up with no other one, and there was no part.

When a PDF is opened in SolidCraft, the edges over such a picture are left out before the views are looked for ([on_picture.rs](../../reader/src/on_picture.rs)). The report says so in a row of its own, with a part and without: "The edges over a shaded picture of the part (1)".

| All of this has to hold | Why |
|---|---|
| The picture is more than 40 points wide and high, and covers less than 35 % of the page | a smaller one is a logo, a larger one is a scan |
| Edges that meet at their ends are one piece, and 90 % of the length of a piece lies on the picture | the edges stick out a little; a view beside it does not count |
| The piece lies inside of no other piece but the frame | it can be a window in a view with something shaded behind it |
| More than 40 % of the straight edges run neither level nor upright | a shaded ordinary view has nearly all of them level or upright |
| No size has all of its marks in the area of these edges | a view with a size is a view of the part |

Lines that are thinner than the edges stay, because they can belong to a size that only runs across.

**What can go wrong.** A shaded view without any size, of a part with mostly slanted edges, is left out. The row in the report says that something was. A picture that shows the part straight from the front is not known as such, and its edges stay a view, as before.

**Dropped.** To judge each line by itself: a few edges always stick out, and what is left of the picture is then a view again.

**Cost to change.** Small: five numbers with a name, in one file. The file that the web page saves has no pictures, so there nothing changes.
