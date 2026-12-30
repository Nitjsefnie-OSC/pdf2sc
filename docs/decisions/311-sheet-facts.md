# 311: What the texts say about the whole sheet, and what is taken from them without a look

**Status: proposed** on the branch that adds this file. Nothing here is decided by the owner.

[Slice 4](https://github.com/mkinney/pdf2sc/issues/311) has one function now, `sheet_facts` ([docs/sheet-facts.md](../sheet-facts.md)): from the texts of a sheet to its unit, its scale and the scale of single views, its projection, its general tolerance, how many sheets and how many parts. Each fact says how sure it is and which texts say it. The steps are those of [the plan](https://github.com/mkinney/pdf2sc/issues/311#issuecomment-8207749091). The measure is the table of 259 made-up sheets in [tests/meaning/sheets](../../tests/meaning/README.md#what-the-texts-say-about-the-sheet).

| | before | now |
|---|---|---|
| right | 159 | 221 |
| marked | 22 | 23 |
| asked | 32 | 12 |
| lost | 37 | 3 |
| wrong without a mark | 9 | 0 |

"Before" is the branch of the table with the plain parts merged in; the table itself was first counted with 158, 23, 34, 37 and 7.

## What is taken without a person's look

A fact is **sure** only when words of the sheet say it and nothing on the sheet says something else. The one exception: sizes that name their own unit (`1.50"`, `25 mm`) say the unit of the sheet without a note. Everything else that has a value is **marked**: the likely answer, and a person has to look.

| Fact | Sure | Marked | A question |
|---|---|---|---|
| Unit | a note or the title block names it; METRIC as a word of its own is mm; each size names its unit | only brackets, signs or the look of the numbers say it; some lines fit only in the other unit; nothing says it: mm | two units named and no word says which is first; signs for both; a unit that is neither |
| Scale | one scale; NOT TO SCALE, NTS, SCALE: NONE alone | a ratio without the word SCALE | scales that differ; a ratio beside NOT TO SCALE; only views have one |
| Projection | a word names it | only the drawn symbol | both are named |
| General tolerance | read, and no question | | a question about a part of it |
| Sheets | SHEET 1 OF 2; a note that points to another sheet | `1 OF 2` without the word | two counts that differ |
| Parts | a list of parts, names with their counts, -1 SHOWN and -2 OPPOSITE; nothing speaks of a second part | one weak sign | |

New words, each as a general rule and none for one row: METRIC and HYBRID for the system of units; MASSSTAB, ÉCHELLE, SKALA and ESCALA for the scale; NOT TO SCALE, NTS and SCALE: NONE; the scale at the name of a view (in the same text, right below or above it, or behind it) is that of the view; 1ST and 3RD ANGLE, PROJEKTIONSMETHODE 1 and 3; SHEET, SHT, PAGE and BLATT with `n OF m`, CONTINUED ON SHEET 2 and SEE SHEET 2; for several parts WELDMENT, names with `2 REQD` right below, -1 SHOWN and -2 OPPOSITE, a short name that ends in ASSEMBLY, and the head of a list beside another sign; FRACTIONS, DECIMALS and LINEAR with a tolerance are a general tolerance without the head TOLERANCES.

## The importer: the old way stays where the two differ

The importer asks the function for the unit first (`plugin/importer/src/unit_facts.rs`). Where the statement comes to the same as the old way, it is the answer. Where it does not, the old way is what the program does, so no part of today changes by this. `examples/unit_ways.rs` counts the drawings where they differ, with "Build it, and mark each guess":

| | drawings | the same | before no mark, now a mark | before no part, now a part with a mark | before a mark, now none |
|---|---|---|---|---|---|
| drawings of this repository | 95 | 79 | 4 | 12 | 0 |
| real drawings, private | 72, 8 of them refused by the reader | 58 | 0 | 6 | 0 |

Of 1788 made-up sheets that the tests write, 1643 are the same, 109 have a mark only by the statement and 36 a part with a mark only by the statement; none goes the other way. So the statement is never less careful than the old way. The two kinds of difference are the two questions below, and the old way can go when they are answered.

## What the owner has to decide

1. **A unit that only the brackets say: with a mark or without?** [Decision 201](201-ends-and-units.md) says: no mark when the brackets say the unit that was taken and nothing says the other one. The table has rows such as `1.000 [25.40]` with "marked", and the function follows the table. The importer follows 201.
2. **A sheet that says nothing about its unit: mm with a mark, or no part?** [Decision 187](187-unit-from-the-sheet.md) says: signs for both units, or too few, give no part. The order for this work says: an unclear unit is mm, marked. There is no comment on GitHub that records this, so it is no decision yet. The function gives mm, marked, with the reason "nothing says the unit". The importer gives no part, as 187 says.
3. **Do zeros at the end lean to inches?** `4.00`, `2.50`, `1.75` and nothing else: 187 says that `4.00` says nothing, the row of the table wants inches (RULES 47). The function gives mm, marked: the mark is there, the unit is the other one. A number that begins with a point (`.250`) and a fraction do lean to inches.
4. **ANGLES ±1° alone.** The table of texts wants a question ("alone it can be of one place"), the table of sheets wants the rule. The reader asks now; before it said nothing. One of the two rows has to change.
5. **More than one sheet.** The order says: the name of the part gets `CHECK:`, and the report names the pages that were not read. There is no comment that records it, but it adds a mark and takes nothing away, which the rule "never a wrong answer without a mark" asks for in any case. So the importer does it now (`plugin/importer/src/more_sheets.rs`): for a file with more pages the row is "Check the part: page 2 of this PDF was not read", for one page whose texts count more sheets "Check the part: its drawing has more sheets than this one". Three sheets of [the hunt](../../tests/hunt/second.md) were wrong parts without a mark by this and have their mark now. To decide: whether a part is built at all then, or asked first.
6. **Said twice in two ways is a question.** The order says so, and no comment records it. The function follows it for the unit, the scale, the projection and the count of sheets.

"Not to scale" is recorded ([comment](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198681222)), and so is that finish, material and hardness only have to do no harm ([comment](https://github.com/mkinney/pdf2sc/issues/311#issuecomment-8201259932)).

## What was dropped

- **A rule for one row.** `ITEM 3` alone on a sheet stays lost: one such name is no sign of several parts ([decision 293](293-several-parts.md)), and a rule for it would mark each sheet that numbers its one part.
- **A question for a ± alone and for UNLESS OTHERWISE SPECIFIED without a value.** Both rows stay lost. A tolerance that stands alone is often that of the size beside it, and the sentence begins many notes that are about a finish. A question for each would be a question that nobody needs on most sheets.
- **HYBRID as a sign for one unit.** It says that both are there, and not which one a number is in. Beside INCH [mm] it adds nothing.
- **The thickness.** It is worked on with the plain parts ([#301](https://github.com/mkinney/pdf2sc/issues/301)).
