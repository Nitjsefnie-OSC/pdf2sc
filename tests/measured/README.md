# The trial "sizes from the lines" (#143)

Can the sizes of a part be measured from its lines, when the sheet has no sizes or when a text is damaged? The finder is the crate [`measured`](../../measured); the decision is [docs/decisions/143-measured.md](../../docs/decisions/143-measured.md). This folder makes the cases and judges the answers. The judge shares no code with the finder: it speaks with it through the command line tool only.

```
cargo build --release --manifest-path measured/Cargo.toml
python3 -I tests/measured/make.py --seed 143 target/measured     # cases.txt, texts.txt, truth.json
python3 -I tests/measured/judge.py target/measured               # target/measured/tables.md, and one line
```

The tables of seed 143 are in [RESULTS.md](RESULTS.md).

## What a case is

50 made-up parts ([parts.py](parts.py): turned, plates, brackets; 17 in mm, 11 in decimal inches, 9 in fractions, 4 not round, 4 converted from the other unit, 5 with two or three lengths) x 6 factors (as drawn, to fit the page 0.90 to 1.10, a paper step, two random ones 0.5 to 2, across and up apart) x 4 sheets (vector, scans of 300, 200 and 100 dots per inch) x 5 title blocks (scale and unit, scale only, unit only, none, a WRONG scale) = 6000 cases, all from one seed.

A case begins where the lines are known: the places of the edges on the paper in mm, the circles, the frame and the page, with the error of the sheet. No PDF and no picture is made.

## What is easier here than in life

- The frames of 60 of 100 sheets have the margins that the finder knows. 15 of 100 have other margins and 25 have none.
- An edge is off by a bell curve: 0.002 to 0.004 mm on a vector sheet, 0.05 to 0.12, 0.08 to 0.20 and 0.15 to 0.30 mm on the scans. The finder is told 0.01 mm and one dot.
- A scan is not turned. A turn of one degree makes a length 0.015 in 100 shorter, which is far below the errors above; what a turn does to finding the edges belongs to the slices before this one.
- Each edge is found and none is too many. No hatching, no centre line, no thread line is taken for an edge.
- The texts of a vector sheet are exact, as a PDF gives them; those of a scan count as read from a picture. They are damaged by a simple rule of this folder (of 100 texts 0, 4, 8 and 18 on the four sheets: a digit taken for another, a lost point, a sign taken for a letter, a blot, a lost digit). The damage of pictures on the branch `issue-311-all-signs` was not used: it needs painted sheets and the reader of the page, and this trial has neither.

## What counts

- **Factor right**: the finder asked nothing, and its factor and its stretch are within 1 in 100 of the true ones.
- **Asked**: the finder has a doubt. A person would get the sizes by its first guess, each marked, and the offer "Type one size that you know."
- **WRONG AND SURE**: it asked nothing and the factor or the stretch is off by more than 1 in 100.

## The numbers

The rules were worked out on the seeds 143 and 7. The seeds 1 and 2 were run first when the rules stood; what they showed led to one more rule (a page as it was drawn needs round lengths too), so they are no longer fresh either. The seed 20261230 was fresh when the rules of the decision went in; one bound on rounding was added after it. The seed 4711 was run once after that. The rules of the [decisions on #344](https://github.com/mkinney/pdf2sc/pull/344#issuecomment-8225937429) came later; they change what a typed size and a text do, and not one number of the first four columns. **The seed 20261231 was run once, last, and no rule was changed after it.**

| seed | cases | right | asked | wrong and sure | of these with a true or silent title block | sizes right: text / lines / both |
|--:|--:|--:|--:|--:|--:|--:|
| 143 | 6000 | 6.5 % | 91.9 % | 96 | 0 | 92.5 % / 6.1 % / 96.2 % |
| 7 | 6000 | 6.7 % | 91.7 % | 100 | 0 | 92.6 % / 6.2 % / 96.1 % |
| 1 | 6000 | 6.4 % | 92.2 % | 81 | 1 | 92.6 % / 6.1 % / 96.1 % |
| 2 | 6000 | 6.5 % | 91.9 % | 95 | 0 | 92.5 % / 6.4 % / 96.1 % |
| 20261230 | 6000 | 6.9 % | 91.5 % | 98 | 0 | 92.7 % / 6.6 % / 96.2 % |
| 4711 | 6000 | 6.2 % | 92.4 % | 84 | 1 | 92.4 % / 6.0 % / 96.0 % |
| 20261231 | 6000 | 6.2 % | 92.3 % | 93 | 0 | 92.5 % / 5.8 % / 96.1 % |

What they say:

- **A title block that states a wrong scale is followed** on about 8 of 100 such sheets (96 of 1200): when the wrong scale leaves the numbers as round as the true one (80 for 40), no reader of lines can see it. Each such answer has the mark "measured, check this" and the row that names the scale it went by.
- **With a true or silent title block: 2 wrong and sure in 33 600.** Both are scans, of 200 and 300 dots per inch, that are 1.4 and 1.7 in 100 longer one way, with a frame of unusual margins that looks like a level one. It is not 0.
- **Most sheets are not sure.** Without a stated scale the factor is never sure: the double of each round length is round too. With a true scale, a unit and a usual frame the factor is found on 34 of 100 sheets as drawn, 33 printed to fit and 30 from another paper (seed 143).
- **Their sizes by the first guess are mostly wrong, and each is marked:** 23 of 100 lengths on such sheets are within 1 in 100 of the true one (seed 143). Where nothing names a scale the guess is 1:1, as decided. The likeliest factor instead was right a little more often: 29 against 27 of 100 sheets.
- **One typed size** settles 30 of 100 asked sheets when it is the longest one across, and is then wrong on 8 of 5514; the longest one up settles 22, and is wrong on 4. On the 959 stretched pages among them a height settles as many as a width (116 and 118); before it was levelled it settled none. The others stay asked, most because nothing shows whether the page is as high as it is wide: one size says how long the lines across are, not those up. A second size, the other way, is not built.
- **Text and lines together** read more sizes right than the text alone (96.2 against 92.5 of 100) and leave 0.7 of 100 wrong without a mark, against 4.4. Another 1.9 of 100 are wrong with the mark "check this", and 1.2 are asked. A number that does not fit its line stays now, with a mark, where it was a question before (then 94.8 right, 0.7 wrong with a mark, 3.9 asked).
- **Exact texts are never spoiled: 0 on all seven seeds.** Of the texts from a picture the line spoils 106 to 152 on a seed, each marked, and repairs 990 to 1063 that were read wrong.

- **A true typed size beside a wrong title block** gets the row that says so on 94 of 100 sheets with a frame. Beside a true title block and a usual frame it came 3 times in 1061. With a frame of unusual margins it comes on 49 of 100, because such a frame looks like the usual one of another print.

## The files

| file | what it does |
|---|---|
| [parts.py](parts.py) | the made-up parts |
| [make.py](make.py) | the cases, the texts and the truth, from one seed |
| [run.py](run.py) | gives the cases to the command line tool, four at a time, and reads its answers |
| [judge.py](judge.py) | the tables of the factor, the lengths, the unit and the stretch |
| [judge_text.py](judge_text.py) | text alone, lines alone, both |
| [book.py](book.py) | books of samples to look at: one part on many sheets, with what a person would read below each |
