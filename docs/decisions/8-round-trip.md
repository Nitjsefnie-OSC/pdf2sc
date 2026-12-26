## #8 - The round trip: parts, private data, languages

**Proposed** with the pull request that adds [tools/roundtrip](../../tools/roundtrip/README.md). What is already decided has a link.

- **Main source.** The FreeCAD parts library is the main source ([decided on #8](https://github.com/mkinney/pdf2sc/issues/8#issuecomment-8102063329)). Its README puts all parts under CC-BY 3.0.
- **A list, not the files.** `library.json` holds the path, the GitHub account of the author, the commit and the checksum of 100 parts. Files that speak of a licence of their own are not taken. No part, and no drawing made from one, is in this repository.
- **The fifth that is set aside.** The rule is in [family.py](../../tools/roundtrip/family.py) (`aside`) and was committed before the first run over all parts. Of a family with more than 25 parts, one part in five, by the checksum of its file: known shapes in other sizes. Of the smaller families one in five, whole: shapes that nobody has worked on. Parts that were measured before the rule stood are never set aside. Of the fifth only totals are printed; nobody looks at a single result.
- **Families.** Two parts are of one family when their faces meet in the same way, whatever their sizes. A family counts as right only when all of its parts are.
- **Private parts.** Only counts may leave the machine: no name, picture or size of a part. The program that chooses them refuses to write into the repository, and prints only counts.
- **What counts as the same part.** Volume within 0.1 %, box within 0.02 mm, the same holes, and at most 0.1 % of the volume outside of the other body when both lie on each other. The first three alone would pass a mirrored part. These limits are choices of ours; they leave room for sizes rounded to three decimals.
- **Languages.** Python without packages, and Node for the page's own reader, which is JavaScript. This is a measuring tool. It does not settle the language of a helper for people, which AGENTS.md leaves until after the trial.

**Why.** Everybody can repeat the numbers of the own and the library parts. The private ones only check that the library is not too kind.

**Dropped.**
- The drawings in the repository: they are made in a minute, and each would need its row with a licence.
- The scale of the paper as a help for a missing size: it would hide a fault of the reader.

**Known gaps.** The comment linked above asks for all simple parts of the library, a fifth set aside, and families counted. This is a list of 100 with none aside, at most 6 from one folder. There is one style of drawing only.

**Cost to change.** Another reader or another source of parts is an argument of `roundtrip.py`.
