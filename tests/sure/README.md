# Is what is offered as fitting right?

A size that is joined, as long as its line and without a doubt is offered as one that fits. A person looks at it least, so a wrong one there does the most harm. On private parts, 115 of 221,477 sizes were such ([results](../../docs/results-details.md)). **That count cannot be repeated:** the parts are private, and neither they nor the list of the 115 are in this repository. This one can: the sheets are made up by chance, and the same number gives the same sheet.

```
cargo build --release -p pdf2sc-reader --example sizes
python3 -I tests/sure/score.py target/release/examples/sizes --seeds 5000 --list
python3 -I tests/sure/score.py <program> --before <program of an older state>
```

[make.py](make.py) draws eight kinds of crowded sheets: `chain` (narrow sizes end to end), `gaps` (the same, some without a number), `rows` (sizes from one zero in close rows), `near` (places that differ by less than the reader lets pass), `rounds` (rounds of nearly one size, with leaders), `sides` (two views close to each other), `detail` (a large detail that has most of the sizes, with its scale written at it or not), `unsaid` (`rows` or `near` on a sheet that says no scale). [score.py](score.py) knows the ends of each dimension line from the pen that drew it, and shares no code with the reader.

## The result

210,000 sheets, 1,314,968 sizes: 5000 of each of the first seven kinds from each of the numbers 0, 100000, 200000, 300000, 400000 and 500000. The rules were made with the first four sets; the last one was drawn when they were finished.

| | right, offered | right, asked | wrong, asked | **wrong, offered** |
|---|---|---|---|---|
| before | 772,549 | 354,159 | 128,707 | **387** |
| now | 770,593 | 356,115 | 129,094 | **0** |

| Cause | before | now | What happens now |
|---|---|---|---|
| Two rounds of nearly one size: each number fits the round of the other, and stands nearer to its leader | 264 | 0 | both ask, and each names the other |
| The digits of the number beside it: `30.5` and `17` read as `30.517` | 80 | 0 | asks, with `30.5` as the other reading |
| A few numbers at wrong lines agree on a scale that the title block does not say | 36 | 0 | those that fit it ask, when they are five at most, no more than three quarters of the sizes, and no view has that scale |
| A place beside it is as long, and with slashes for arrows its own was not found | 7 | 0 | asks, when it stands in the middle of that place |

The kind `unsaid` came later. 35,000 sheets, 183,895 sizes: 15,000 from the number 0 and 10,000 from 500000, with which the rule was made, and 10,000 from 1000000, drawn when it was finished (3 wrong before, none now):

| | right, offered | right, asked | wrong, asked | **wrong, offered** |
|---|---|---|---|---|
| before | 74,105 | 77,569 | 25,052 | **21** |
| now | 73,774 | 77,900 | 25,073 | **0** |

The cause: the sheet says no scale, and a few numbers, each at the line of its neighbour, agree on a wrong one. Now all that fit a scale ask when no text says it, five sizes at most fit it, and they are no more than three of five. When a number found no line and a line has no number, three of four are too few as well. The price is 331 of 74,105 right sizes, 0.45 %, and none on the other seven kinds, whose sheets say their scale. On 576 ordinary made-up and free sheets 1 of 2738 offered sizes asks. Two numbers of three that agree on a wrong scale would still be offered; no sheet showed that.

- **The price** of the four rules above: 1956 of 772,549 right sizes ask for a look now, 0.25 %. No right size is lost, and none is read as another one. 1613 of them are on the sheets `detail`, 343 on `rounds`.
- **Whether these causes explain the 115 is not known.** They are what made-up sheets show; the private parts were not read again. None in 1.3 million is no proof that no other cause is left.
- The sheets are much more crowded than real ones: many sizes on them are asked or not joined.
