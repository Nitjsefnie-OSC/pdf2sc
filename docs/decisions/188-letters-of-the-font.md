# 188: Letters that the PDF does not name

**Status:** proposed, for [#188](https://github.com/mkinney/pdf2sc/issues/188). It is about the Rust reader, which opens a PDF in SolidCraft. The web page reads these letters as before; it takes the rule over with [#167](https://github.com/mkinney/pdf2sc/issues/167).

A PDF can write its texts with the numbers of the shapes in a font, and leave out the table that says which letter each shape is. A person sees `Ø12`, and a copy of the text is nonsense. What such a letter is, the reader takes from the first of these that says it:

| Source | Taken when | Without a mark because |
|---|---|---|
| **The shape that the font paints**: Ø ⌴ ⌵ ↧ | the whole form is there: the round with its line that goes on outside of it, the level line with an upright one at each end, the two slanted lines from one foot, the arrow down from a level line | the form is what a person reads too; no letter has it |
| **The font's own table of letters** (`cmap`), when it is one of Unicode | the shape stands for one letter, or for a few that read the same | the same table is what other programs write their texts with |
| **The order of the shapes** in fonts of Windows | two words of a drawing come out with it, as before | |

Everything else stays unknown: the text has a `�`, is in no size, and the report lists it.

**A font of signs is never read by its table.** It calls its Ø an `n`, or by any other letter, and nobody promises which. So the shape comes before the table, and a table of symbols is not used at all. No list of letters for such fonts stands in the code: no public source that could be read here gives one.

**A shape for a digit and for something else**, such as one for `0` and `O`, stays unknown. A shape for a small and a large letter is the large one.

**Other signs**, such as those of tolerance frames, stay unknown. They are no sizes.

**What can go wrong.** A program that cuts a font down could write a table of Unicode with letters that are not true. None of the drawings at hand had one. A V that is as wide as a countersink would be read as one; the letters V of common fonts are narrower than they are high.
