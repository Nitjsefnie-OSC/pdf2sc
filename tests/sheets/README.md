# Made-up test sheets that are as untidy as real ones

One command makes one sheet ([#266](https://github.com/mkinney/pdf2sc/issues/266)):

```sh
python3 -I tests/sheets/make.py --list                     # the parts and the styles
python3 -I tests/sheets/make.py block tidy                 # block-tidy-0.pdf and its two files, in target/sheets
python3 -I tests/sheets/make.py block tidy --seed 7        # the same part in another look of the same style
```

It needs Python and nothing else. The same part, style and seed give the same bytes. The sheets are not kept in the repository: whoever needs one makes it.

**All of it is made up:** parts, sizes, names, numbers and layouts. Nothing is traced, copied or resized from a drawing. Do not make real parts from these sheets.

## The three files

| File | What it holds |
|---|---|
| `block-tidy-7.pdf` | the sheet |
| `block-tidy-7.truth.json` | the part: its unit, and in mm its volume, box (wide, deep, high as the front view stands), middle of mass and holes, from the lower left front corner |
| `block-tidy-7.labels.json` | what stands where on the sheet |

In the labels, places are points of 1/72 inch from the top left corner of the page, y down. A box is `[left, top, right, bottom]`.

| In the labels | For each |
|---|---|
| `views` | its name, from where it is seen, and the box around its outline |
| `sizes` | its words, value, kind (`length`, `diameter`, `depth`), how many it counts for, its view (the number in `views`, from 0), the box and the turn of its words, the ends of its dimension line, and what it measures: two `points` or a `circle` `[x, y, radius]` of the view |
| `others` | what is no view and no size, with its kind and box: the frame, the title block, notes, a symbol |

## How it is built

| File | What it does |
|---|---|
| [parts.py](parts.py) | the parts as data: bodies that are added and cut away, and the sizes that a sheet has to show |
| [solid.py](solid.py) | how a part looks from a side: which edge is seen and which is hidden follows from the bodies |
| [styles.py](styles.py) | the styles as data: `BASE` is what is usual, a style is what it changes of it. A pair is a range, a list is a choice, and the seed takes one |
| [drawn.py](drawn.py), [title.py](title.py), [paper.py](paper.py) | a view with its sizes; the frame, title block and notes; the pen and the labels |
| [test_make.py](test_make.py) | checks the truth against arithmetic by hand, and the labels against the sheet |

What was decided, and why: [266-made-up-sheets.md](../../docs/decisions/266-made-up-sheets.md).
