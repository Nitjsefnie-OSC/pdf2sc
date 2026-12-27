# Ten old drawings, each as a scan, as data and drawn new

Each folder holds one drawing sheet ([two more](#two-more-scans-that-nobody-can-read-for-certain) hold only the scan):

- `scan.png`: the sheet, cut from the page of the source.
- `truth.json`: every text on the sheet with its place in pixels of `scan.png`, typed by hand from the scan.
- `clean.svg`, `clean.pdf`: the same sheet drawn new.

| Sheet | Source | Entries | Not certain | Own values |
|---|---|---|---|---|
| [16-sleeve-bolt](16-sleeve-bolt/) | MS3357(AS) rev B, page 1 | 64 | 11 | 11 |
| [21-chassis-front-panel](21-chassis-front-panel/) | ARL-TN-0727 (AD1000590), PDF page 12 | 95 | 0 | 0 |
| [31-arm-with-gdt](31-arm-with-gdt/) | DOD-STD-00100D(AR), page 200-2 | 121 | 4 | 4 |
| [41-changed-bolt](41-changed-bolt/) | DOD-STD-00100D(AR), page 200-27 | 83 | 0 | 0 |
| [44-spring](44-spring/) | DOD-STD-00100D(AR), page D-4 | 68 | 5 | 8 |
| [45-torsion-spring](45-torsion-spring/) | DOD-STD-00100D(AR), page D-5 | 96 | 4 | 4 |
| [46-changed-set-screw](46-changed-set-screw/) | DOD-STD-00100D(AR), page D-11 | 72 | 2 | 2 |
| [47-terminal](47-terminal/) | DOD-STD-00100D(AR), page D-18 | 111 | 3 | 3 |
| [49-spur-gear](49-spur-gear/) | DOD-STD-00100D(AR), page D-22 | 150 | 18 | 18 |
| [50-double-gear](50-double-gear/) | DOD-STD-00100D(AR), page D-23 | 149 | 12 | 13 |

**Do not make parts from these sheets.** They are for testing programs that read drawings. Some values are our own.

## Two more scans that nobody can read for certain

| Sheet | Source | What it shows |
|---|---|---|
| [32-box-exploded](32-box-exploded/) | DOD-STD-00100D(AR), figure 200-2, page 200-3 | a wooden box, exploded, with notes |
| [33-box-the-views](33-box-the-views/) | DOD-STD-00100D(AR), figure 200-2, page 200-4 | the views of the same box, with its sizes |

These two folders hold only `scan.png`. There is no `truth.json` and no clean copy, on purpose: the figures of nearly all fractions are solid blots, so a list would be a guess. They test one thing: a program that reads them must not call any size sure.

## How to read truth.json

- `text` is what can be seen on the scan. `drawn` is what the clean copy shows, where that differs.
- `sure: "yes"`: read with certainty. `"both read it"`: two readers read the same; only a point or a small form letter cannot be seen. `"no"`: not certain; `possible` lists the readings.
- `ours: true`: the print cannot be read with certainty, so the clean copy shows a value that we set (`our_values`). It is chosen so that the part closes. It is not a reading. It can happen to be the printed one. The line at the foot of each clean copy counts them: "<n> values are our own, where the print cannot be read."
- To test reading on a scan, leave out the entries with `sure: "no"`. To test on a clean copy, use `drawn` where it is there, else `text`.

## Sources and their words of release

| Source | Date | Words of release | Link |
|---|---|---|---|
| DOD-STD-00100D(AR), Engineering Drawing Practices | 3 April 1987 | "DISTRIBUTION STATEMENT A. APPROVED FOR PUBLIC RELEASE; DISTRIBUTION IS UNLIMITED." (cover) | https://ibiblio.org/apollo/Documents/assist.dla.mil/MIL_STD_100D.pdf |
| MS3357(AS) rev B, Sleeve Bolt | 15 October 1992 | "DISTRIBUTION STATEMENT A APPROVED FOR PUBLIC RELEASE DISTRIBUTION IS UNLIMITED" (page 1, foot) | https://quicksearch.dla.mil/WMX/Default.aspx?token=26279 |
| ARL-TN-0727 (AD1000590), US Army Research Laboratory | December 2015 | "Approved for public release; distribution unlimited." (PDF page 1) | https://archive.org/download/DTIC_AD1000590/DTIC_AD1000590.pdf |

## Copyright

The sources are, by all signs in them, works of the United States government. Such works have no copyright in the United States (17 U.S.C. 105). Other countries may differ. The words of release above say who may receive a document; they are not a license. None of the sources prints a license. This is not legal advice.

No agency of the United States government has checked or approved these copies.

On sheet 21 the name of a person, the initials in the revision table and the name of a company in note 1 are covered on the scan and written `[NAME]`, `[INITIALS]` and `[COMPANY]` in the other files.

## Font

The clean copies use **Sheet Drafting Narrow**, a changed version of Relief SingleLine CAD (single lines made into filled narrow letters). The letters that a sheet uses are inside its SVG and PDF. The font stays under the SIL Open Font License 1.1, which does not reach the drawings made with it:

```text
Copyright 2022 The Relief SingleLine Project Authors (https://github.com/isdat-type/Relief-SingleLine)

This Font Software is licensed under the SIL Open Font License, Version 1.1.
This license is copied below, and is also available with a FAQ at:
https://scripts.sil.org/OFL

-----------------------------------------------------------
SIL OPEN FONT LICENSE Version 1.1 - 26 February 2007
-----------------------------------------------------------

PREAMBLE
The goals of the Open Font License (OFL) are to stimulate worldwide development of collaborative font projects, to support the font creation efforts of academic and linguistic communities, and to provide a free and open framework in which fonts may be shared and improved in partnership with others.

The OFL allows the licensed fonts to be used, studied, modified and redistributed freely as long as they are not sold by themselves. The fonts, including any derivative works, can be bundled, embedded, redistributed and/or sold with any software provided that any reserved names are not used by derivative works. The fonts and derivatives, however, cannot be released under any other type of license. The requirement for fonts to remain under this license does not apply to any document created using the fonts or their derivatives.

DEFINITIONS
"Font Software" refers to the set of files released by the Copyright Holder(s) under this license and clearly marked as such. This may include source files, build scripts and documentation.

"Reserved Font Name" refers to any names specified as such after the copyright statement(s).

"Original Version" refers to the collection of Font Software components as distributed by the Copyright Holder(s).

"Modified Version" refers to any derivative made by adding to, deleting, or substituting -- in part or in whole -- any of the components of the Original Version, by changing formats or by porting the Font Software to a new environment.

"Author" refers to any designer, engineer, programmer, technical writer or other person who contributed to the Font Software.

PERMISSION & CONDITIONS
Permission is hereby granted, free of charge, to any person obtaining a copy of the Font Software, to use, study, copy, merge, embed, modify, redistribute, and sell modified and unmodified copies of the Font Software, subject to the following conditions:

1) Neither the Font Software nor any of its individual components, in Original or Modified Versions, may be sold by itself.

2) Original or Modified Versions of the Font Software may be bundled, redistributed and/or sold with any software, provided that each copy contains the above copyright notice and this license. These can be included either as stand-alone text files, human-readable headers or in the appropriate machine-readable metadata fields within text or binary files as long as those fields can be easily viewed by the user.

3) No Modified Version of the Font Software may use the Reserved Font Name(s) unless explicit written permission is granted by the corresponding Copyright Holder. This restriction only applies to the primary font name as presented to the users.

4) The name(s) of the Copyright Holder(s) or the Author(s) of the Font Software shall not be used to promote, endorse or advertise any Modified Version, except to acknowledge the contribution(s) of the Copyright Holder(s) and the Author(s) or with their explicit written permission.

5) The Font Software, modified or unmodified, in part or in whole, must be distributed entirely under this license, and must not be distributed under any other license. The requirement for fonts to remain under this license does not apply to any document created using the Font Software.

TERMINATION
This license becomes null and void if any of the above conditions are not met.

DISCLAIMER
THE FONT SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO ANY WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT OF COPYRIGHT, PATENT, TRADEMARK, OR OTHER RIGHT. IN NO EVENT SHALL THE COPYRIGHT HOLDER BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, INCLUDING ANY GENERAL, SPECIAL, INDIRECT, INCIDENTAL, OR CONSEQUENTIAL DAMAGES, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF THE USE OR INABILITY TO USE THE FONT SOFTWARE OR FROM OTHER DEALINGS IN THE FONT SOFTWARE.
```
