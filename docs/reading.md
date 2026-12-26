# How the page reads a CAD PDF

A PDF from a CAD program holds its text with places and its lines as lines. The page takes both with pdf.js and joins them by geometry. There is no AI in it, nothing is learned, and nothing leaves the browser. A scan holds only a picture: the page says so, and you mark the sizes by hand.

Everything that is read is a **proposal**. Only a person confirms.

## What it looks for

| On the drawing | Read as |
|---|---|
| `120`, `12,5`, `.375`, `3 7/16`, a fraction with its bar | length |
| `Ø9`, `9 DIA`, a drawn Ø | diameter |
| `R5` | radius |
| `45°`, `36° 52'` | angle |
| `4X Ø9`, `4 x 9` | the same size four times |
| `±0.1`, `+0.1` over `-0.05` | tolerance |
| `25.00` over `24.98` | the upper limit, and the lower one as its tolerance; the page says so |
| `(40)`, `40 REF` | only for reference; never confirmed together with others |
| `5.00 [127.0]` | the size in the drawing's unit; the other one is told beside it |
| `M20 x 1.5`, `2 x 45°`, a depth | a note |

Numbers in the title block, tolerance frames, notes, tables, item circles, zone letters and scales are no sizes. They stand in a list of their own, "Not taken as sizes"; one press makes a size of them.

## How a number finds its line

Arrows (filled, open, slashes) make dimension lines, leaders to circles, and the round lines of angles. A number belongs to the line that it stands on, above, or behind. When two lines are equally near, the length that fits the scale wins, and the page says that there was another one. A number without a line is "not joined".

## The scale

| Title block and lengths | What the page does |
|---|---|
| both say the same | sets the scale, and says why |
| both say the same if the unit is, say, inches, but no unit is written | asks |
| they differ, as when a page was printed smaller | asks which one is right |
| only one of them says something | asks whether to use it |
| nothing is known | you mark a known length |

## How sure it is

The percentage is no measured chance. It begins high and gets lower for each doubt: not joined, does not fit its line, another line as near, a sign that cannot be read, other words beside it. The form shows the reasons and other readings. "Confirm all that fit" takes only sizes with 80 % or more that fit their lines and have nothing else open.

## How well it works

[tests/drawings](../tests/drawings) has twelve drawings of ours with every size written down, and a program counts: right, wrong, missed, invented. The same twelve are drawn again in 15 other styles.

```sh
node web/tests/reading.mjs target/web-page target/smoke/drawings -v
```

These drawings and the reader have the same author, so a good count here shows that nothing got worse, not that each drawing of the world is read well.

## What it does not read

- Scans, and PDFs whose letters are drawn as lines.
- The meaning of tolerance frames, fits (`H7`), surface signs and welding signs.
- Ordinate dimensions, and tables of holes.
- Which view a size belongs to. A detail with a scale of its own is shown as not fitting, with a hint.
- A depth or a thread as a size: they stay notes.
- Pages with more than 6000 texts or 60 000 lines.
