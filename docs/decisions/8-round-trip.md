## #8 - The round trip: parts, private data, languages

**Proposed** with the pull request that adds [tools/roundtrip](../../tools/roundtrip/README.md). What is already decided has a link.

- **Main source.** The FreeCAD parts library is the main source ([decided on #8](https://github.com/mkinney/pdf2sc/issues/8#issuecomment-8102063329)). Its README puts all parts under CC-BY 3.0.
- **A list, not the files.** `sources.json` names each part that is used, with the GitHub accounts of its authors, its commits and the licence. `library.py fetch` gets all files at one commit with git, which checks their sums. Files that speak of a licence of their own are not taken. No part, and no drawing made from one, is in this repository. `library.json` is the list of the 100 parts of the first trial; the rule below needs it.
- **The fifth that is set aside.** The rule is in [family.py](../../tools/roundtrip/family.py) (`aside`) and was committed before the first run over all parts. Of a family with more than 25 parts, one part in five, by the checksum of its file: known shapes in other sizes. Of the smaller families one in five, whole: shapes that nobody has worked on. Parts that were measured before the rule stood are never set aside, nor is a file with the same shape in the same size. Of the fifth only totals are printed; nobody looks at a single result.
- **Families.** Two parts are of one family when their faces meet in the same way, whatever their sizes. A family counts as right only when all of its parts are.
- **Private parts.** Only counts may leave the machine: no name, picture or size of a part. The program that chose them, split files into bodies and made the private tables is **not in this repository**, so nobody else can check those tables or that program.
- **What counts as the same part.** The box within 0.002 mm, the same holes at the same places, and at most 0.001 % of the volume outside of the other body when both lie on each other. To each comes what the rounding of the numbers on this sheet can make: four times the largest rounding, along the length or over the whole surface. These limits are choices of ours. The first trial allowed 0.1 % of the volume, which would have passed a small notch in a large plate. Volume, box and holes alone would pass a mirrored part.
- **Gaps.** A sheet of a library part has to fix the part, or the part is left out. A sheet of a private part gets the sizes that can be given, and says in the list what is missing; such a part is not built.
- **What is not accepted.** The built part is drawn again, turned parts too. It is not given out when a line of the sheet is left over or a line of the part is missing on the sheet, seen or hidden, or when a size that was read is not there. A middle line is a reason only for the round that it belongs to. A window has to be shown to go through by lines of its own. Two outlines that are no plain boxes need a view of the third direction. The one exception: the sheet of a turned part has no hidden lines, so there only the seen ones are compared. Two parts with the same lines and sizes in every view cannot be told apart by this. A part whose difference SolidCraft cannot measure is "not compared", never "the same".
- **Old results.** A journal holds a checksum of the programs, the reader and SolidCraft's version. With others it is refused.
- **Languages.** Python without packages, and Node for the page's own reader, which is JavaScript. This is a measuring tool. It does not settle the language of a helper for people, which AGENTS.md leaves until after the trial.

**Why.** Everybody can repeat the numbers of the own and the library parts. The private ones only check that the library is not too kind.

**Dropped.**
- The drawings in the repository: they are made in a minute, and each would need its row with a licence.
- The scale of the paper as a help for a missing size: it would hide a fault of the reader.

**Known gaps.** There is one style of drawing only.

**Cost to change.** Another reader or another source of parts is an argument of `roundtrip.py`.
