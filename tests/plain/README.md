# Home drawings: the simplest parts that a person at home draws

A person at home draws a plate with a hole, in a drawing program or a script, and writes the sizes as people do: `1"`, `1/4`, `6mm HOLE`, no unit, no scale, no place for a hole that sits in the middle. Such a sheet has to become a part ([#301](https://github.com/mkinney/pdf2sc/issues/301)). What was decided, and why: [301-plain-parts.md](../../docs/decisions/301-plain-parts.md).

**All of it is made up:** parts, sizes and layouts. Nothing is traced or copied from a drawing.

## The seven sheets

[seven/](seven) holds one plate, 1 x 1 x 1/4 inch with a hole of 6 mm in its middle, drawn in seven ways, and two more whose hole is not in the middle. They are an example of a home drawing. A small script with a PDF library drew them; the library is not ours, so the script is not here.

| Sheet | What it says | What has to come |
|---|---|---|
| `a` | `1"`, `1"`, `1/4"`, `Ø6mm THRU`, SCALE 2:1 | the plate, marked: no size says where the hole is |
| `b` | `1.00`, `1.00`, `.25`, `Ø6 mm THRU`, DIMENSIONS IN INCHES EXCEPT AS NOTED | the same |
| `c` | `6mm HOLE` without Ø and without a scale | the same; no word says how deep the hole is |
| `d` | `1`, `1`, `1/4`, `Ø6 THRU`, SCALE 2:1 and no unit | the same; the lines say that 1 is an inch and 6 is mm |
| `e` | `1 in`, `DRILL 6MM THRU` | the same |
| `f` | `25.4`, `25.4`, `1/4"`, `Ø6 THRU`, DIMENSIONS IN MM | the same |
| `g` | `1`, `1`, `1/4`, `6mm`, no unit and no scale | the same; the hole of 6 mm gives the scale, and then 1 is an inch |
| `h`, `i` | as `a` and `b`, the hole beside the middle, and no size says where | the plate with the hole where it is drawn: its place is measured from the lines, whose scale two witnesses give, and marked. **Never the hole in the middle** |

[seven/truth.json](seven/truth.json) has the part of each: volume (3917.224 mm3), box, middle of mass and the hole, by school arithmetic. [test_plain.py](../../plugin/importer/ci/test_plain.py) opens the sheets with SolidCraft and compares the part with it, by [the judge of the made-up sheets](../sheets/judge.py). [plain_tests.rs](../../plugin/importer/src/plain_tests.rs) does the same without SolidCraft, by volume and box.

To see why a sheet stops:

```sh
PLAIN_SHEETS=tests/plain/seven cargo test -p pdf2sc-importer what_a_folder -- --ignored --nocapture
```
