# Which ways the tests have

Read in the test files of three branches: `issue-266-charts`, `issue-301-tolerances` and `issue-301-units`. "Yes" means that a sheet or a text with this way exists there. It does **not** mean that the importer reads it right: the files `known.json` say that. No test was run for this list.

Names used here: "A text" and B1 to B9 are the charts of `issue-266-charts`; "tolerance sheets" those of `issue-301-tolerances`; "unit sheets" those of `issue-301-units`; "sheets" the made-up parts in `tests/sheets`; "old US sheets", "public sheets" and "scans" the other folders in `tests`.

**Of the 25 ways of HARM.md, 20 have no test, 2 are there in part, 3 are there.** The next tests should come from the top of the first table.

Other branches have some of them already, outside of these three: `issue-301-meaning` has texts with LH, with a unit of its own at one size, with a blank between thousands and with a counterbore sign without a depth; `issue-301-views` has tests for views. They are not counted here. Three things need a look:

- By its own notes, `issue-301-meaning` still loses the left hand at inch threads without a mark (number 3 in the table).
- `issue-301-meaning` wants a question at `20 -0.1` on an mm sheet, but the tolerance sheets want `50 -0.5` read as a one-sided tolerance (number 22). The proposal in `docs/decisions/141-one-sided-tolerances.md` (status: proposed) takes such a size without a look on inch sheets only. The tests should say the same thing.
- `issue-301-meaning` takes a counterbore sign with a Ø and no depth without a mark. That fits no edition: up to 1994 it is a spotface, later a depth is missing (number 21).

## 1. The 25 of HARM.md, in its order

| No. | What | Ways | In the tests | Where, or what is missing |
|---|---|---|---|---|
| 1 | View order without a sign | way-280, way-281 | **yes** | sheets, style `angle`: first angle by its sign only, or by nothing; marked or a question; sheets, style `angle` and all others |
| 2 | One part shown, the other opposite | way-273 | **no** | no sheet has it |
| 3 | Left-hand thread | way-184 | **no** | no sheet has it |
| 4 | The unit stands only in a note | way-010 | **partly** | the title blocks name the unit, but the numbers look the same way; no sheet where the note must win |
| 5 | One size in the other unit | way-009, way-008 | **no** | no sheet has it |
| 6 | Half view with two short strokes | way-271 | **no** | no sheet has it |
| 7 | Half view without strokes | way-302 | **no** | no sheet has it |
| 8 | Do not break through | way-346 | **no** | no sheet has it |
| 9 | Two depths in one ISO hole note | way-401 | **no** | no sheet has it |
| 10 | Thread depth and hole depth behind a stroke | way-192 | **no** | no sheet has it |
| 11 | Decimal point at half height | way-020 | **no** | no sheet has it |
| 12 | Thread, then the drill | way-185 | **no** | no sheet has it |
| 13 | The other side | way-144, way-145 | **no** | no sheet has it |
| 14 | Hole turned into the cut | way-298 | **no** | no sheet has it |
| 15 | Counterbore by what is left | way-130 | **no** | no sheet has it |
| 16 | Short stroke beside thin sheet | way-418 | **no** | no sheet has it |
| 17 | Thread size as a decimal | way-338 | **partly** | tolerance sheet h1 has a fraction size as a decimal; no number size such as .164 |
| 18 | Count with blanks round the cross | way-404 | **no** | no sheet has it |
| 19 | Spaces, not holes | way-061 | **yes** | B2 4X 10 (=40) |
| 20 | Count on a half view | way-407 | **no** | no sheet has it |
| 21 | Counterbore sign without a depth | way-345 | **no** | no sheet has it |
| 22 | One-sided tolerance in the row | way-204 | **yes** | tolerance sheets b1 (inch), B6 (mm), old US sheets |
| 23 | Blank between thousands | way-006 | **no** | no sheet has it |
| 24 | Plain sizes are exact targets | way-221 | **no** | no sheet has it |
| 25 | Datum sign on the edge of a round | way-375 | **no** | no sheet has it |

## 2. All ways

Of 445 ways the tests have 111, 46 partly, and 288 not.

### Partly

| Way | How it is written | What there is |
|---|---|---|
| way-010 | Note that gives the unit of the whole sheet: ALL DIMENSIONS ARE IN MILLIMETERS | the title blocks name the unit, but the numbers look the same way; no sheet where the note must win |
| way-012 | Fraction as a trade size: 3/8 pipe | A text has fractions, not as a trade name |
| way-016 | Small angle with a leading 0° or 0°0': 0°20' ; 0°0'50" | tolerance sheets f1 ±0°30' only as a tolerance |
| way-038 | Middle line or outline used as helper line: 22 from the middle line | B1 between two hole middles |
| way-040 | Size inside the outline: 14 inside the part | B3 radius inside, B8 between part edges |
| way-056 | Polar place: radius and angle: R1.9, 35° | B4 EQ SP on a circle only |
| way-063 | Equal angles: count X angle (= whole): 4X 15° (=60°) | B4 EQ SP, no angle count |
| way-065 | Holes: count X size inside a chain: 5 x Ø7 | B4 4X with leader |
| way-066 | Two parallel chains, one skipped size: 10, _, 12, whole 40 | B2 chain + whole |
| way-085 | One note for all small rounds: ALL FILLETS R.06 | B3 R TYP |
| way-086 | Rounded corners, whole sizes to the outside: 60 x 40, R8 | B3, no case with overall sizes |
| way-087 | R with MAX: R.03 MAX | tolerance sheets g1 MAX |
| way-088 | R with MIN: R.09 MIN | tolerance sheets g1 MIN |
| way-091 | Angle of an arc: 48° in the arc | B5 arc inside, not on a curved part |
| way-103 | Knurl with pitch, kind, Ø before and least Ø after: 0.8 PITCH DIAMOND, Ø20 before, Ø20.4 MIN after | B7 knurl words, no before/after Ø |
| way-105 | Sheet by thickness, gauge in brackets: .060 (16 GA) | B7 16 GA alone |
| way-110 | Sheet part: sizes in bent form: bent view has sizes | B7 bend legs |
| way-114 | Bar: sign of its section, sizes, hyphen, length: □ 40 - 300 | B7 square sign on a view, no length behind a hyphen |
| way-116 | Plate as three numbers: 8 x 200 x 450 ; 200 × 8 over 450 | B9 PL .25 X 4 X 6 as a trap |
| way-122 | Fall of a pipe: triangle with percent, ratio or degrees: 0.7 % ; 1:150 ; 2° | B5 slope sign with a ratio only |
| way-127 | Hole with no depth in its note: Ø9 at a leader | B4 side view |
| way-131 | Two or more counterbores in one note: ⌴ Ø16 ↧ 8, ⌴ Ø22 ↧ 3 | B4 four-row note |
| way-136 | Spotface sign with SF inside: [SF] Ø22 | B4 SPOTFACE in words |
| way-137 | Spotface only in a note, not drawn: SF Ø.9 | B4 words |
| way-138 | Hole letters on the view, one note for all: 4X Ø6.4 INDICATED K | B4 letters and table |
| way-139 | Hole letters on the view with a key, with or without a count in the key: K = 4 x Ø6 ; K = Ø6 | B4 letters and table |
| way-143 | Local note without a count: Ø.19 at one of 4 | B4 leader |
| way-150 | Hole circle by PCD: 6 x Ø9 PCD 75 | B4 circle of bolts says B.C. |
| way-157 | No angle written where lines are square: (nothing) | B5 right angle is written |
| way-161 | Chamfer in a hole by Ø and angle: Ø14 X 90° | B5 csk angle |
| way-171 | Taper as percent, stroke or number to one: 25 % | B5 taper sign with 1:5 only |
| way-180 | Trapezoid, pipe and other letters: Tr 32 x 6; G 1/2 | A text G1/4, no Tr |
| way-191 | Spring drawn as one line, with a table: WIRE Ø1.2, 9 COILS | old US sheets, a torsion spring with a table |
| way-228 | Class of the general tolerance as a word: MEDIUM IS 2102 | tolerance sheet e has ISO 2768 with a letter, no word |
| way-232 | Count above a frame: 5X over the frame | old US sheets, a count beside a hole with a frame |
| way-282 | Arrow and letter views: B with an arrow | B9 section letters as traps |
| way-285 | Scale with a stroke or a colon: 1/4 ; 1:4 | B9 scale as trap |
| way-306 | Thin line across a flat blank: thin line on sheet | B7 bend note, not a blank with a bend line |
| way-308 | Item number in large digits, no circle: a tall 7 | B9 part numbers in circles |
| way-317 | Coating thickness: .0004 +.0001 THK PLATE | old US sheets, in a note |
| way-320 | Rz, Rp and other letters: Rz 12 | B9 Ra 1.6 only |
| way-328 | a or z before the weld triangle: a4 ; z6 | B9 a weld as a trap, inch form without a letter |
| way-330 | Broken weld: count x length (gap): 4 x 30 (50) | B9 weld 2-6 is the American form |
| way-338 | Inch thread size written as a decimal: .164-32 UNC-2A ; .4375-14 UNC-2B | tolerance sheet h1 has a fraction size as a decimal; no number size such as .164 |
| way-339 | Thread in decimal inches on a metric sheet: 0.375-24 UNF-2A, PD 8.7-8.8 | unit sheets `both` |
| way-398 | Number in a circle or other small frame beside each size: 14 in a circle | unit sheets |

### Yes

| Way | How it is written | Where |
|---|---|---|
| way-001 | Inch size below one, no zero before the point: .38 | A text .5 .500 |
| way-002 | mm size below one, zero before the point: 0.7 | A text 0.5 |
| way-003 | mm whole number without point: 34 | B2, B8 |
| way-004 | Inch size with zeros added to match its tolerance: 1.250 ±.004 | tolerance sheets a1, e01 |
| way-005 | Decimal comma: 7,25 | A text 12,7; B8 DIN comma |
| way-007 | Comma between thousands: 1,480.5 | A text 1,234.5 |
| way-013 | Fraction as a real size on building sheets: 7 5/8 | A text, tolerance sheets a1 |
| way-014 | Degrees with decimals: 17.4° | A text 7.5° |
| way-015 | Degrees, minutes, seconds: 12°15'30" | B5 32°30'; A text |
| way-018 | Two units together, second in brackets or below: 1.500 [38.1] | B6 two units, tolerance sheets i1 i2 |
| way-022 | Number in a gap of the line: <- 2.40 -> | B1 text in gap |
| way-023 | Number above an unbroken line: 46 over the line | B1 text over line |
| way-024 | Number turned, read from the right: 28 turned 90° | B1 upright turned |
| way-025 | Number on a slanted line, turned with it: 33 on a slope | B1 along a slope |
| way-026 | All numbers level: 33 level on an upright line | B1 upright level |
| way-027 | Arrows outside, number between or beside: ->.09<- | B1 arrows outside |
| way-028 | Dot or slash in place of arrows in a row of narrow places: 5 . 4 . 5 | B1, B8 |
| way-029 | Oblique stroke at both ends: /-- 120 --/ | B8 slashes |
| way-030 | Open, closed or filled arrowhead: -> | B8 |
| way-031 | Text on the extension of the line: <-> 6.5 on the tail | B1 text on a shoulder |
| way-033 | Only part of a dimension line is drawn, number near one arrow: Ø84 beside one arrow | B1 half a dimension; B3 one arrow |
| way-034 | Slanted extension lines: .31 with leaning lines | B1 slanted extension lines |
| way-035 | Helper line starts with a gap from the part: gap | B8 wide gap |
| way-039 | Broken view, unbroken dimension line: 640 over a broken shaft | sheets, style `broken`; gives a question |
| way-041 | Zero circle at one end: o-> 18.2 ±0.1 | B2 running sizes, B8 circle at zero |
| way-042 | Leader arrow on an edge: arrow | B4 leaders |
| way-048 | Chain of sizes: 12, 9, 15 | B2 chain |
| way-049 | All sizes from one base line: 12, 21, 36 | B2 base line |
| way-050 | Running sizes on one line from a zero circle: 0 . 12 . 21 . 36 | B2 running sizes |
| way-052 | Ordinates without dimension lines: 0, .75, 1.60 | B2 ordinates |
| way-060 | Table of variants (same view, letters for sizes): A = 2.2 for -3 | sheets, style `table`; no single right part |
| way-061 | Equal steps: count, cross, step, and the whole in brackets, with or without the equals sign, or only behind an equals sign: 5X 14 (=70) ; 5 × 14 (70) ; 5x14 = 70 | B2 4X 10 (=40) |
| way-070 | Ø before the number: Ø1.40 | B3 |
| way-072 | DIA after the number: 1.12 DIA | B3 1.00 DIA |
| way-073 | SØ before the number, or a word for ball before Ø or R: SØ18 ; Cầu Ø18 | B3 |
| way-074 | R before the number: R6 | B3 |
| way-075 | SR: SR9 | B3 |
| way-077 | Radius line bent like a Z: R140 with bend | B3 far middle |
| way-079 | Small cross at the middle of a radius: cross + sizes | B3 radius from middle |
| way-080 | Radius with no middle shown: R5 | B3 radius without middle |
| way-082 | R alone, no number: 2X R | B3 full radius |
| way-089 | Arc length: arc sign over the number or before it: 34 under an arc sign ; ⌒34 | B3 arc length |
| way-092 | Several Ø on a side view, stacked: Ø20 Ø28 Ø35 | B3 on side view |
| way-095 | Slot: width, middle to middle, 2X R: .32, 1.10, 2X R | B7 middles + 2X R |
| way-096 | Slot: width X whole length at a leader: 9 X 31, 2X R | B7 .40 X 1.00 SLOT |
| way-097 | Slot: width and whole length as sizes: 9 and 31 | B7 slot length + width |
| way-099 | Square sign before the number: □18 | B7 |
| way-101 | Across flats by words: .75 ACR FLT / WAF | B7 hexagon flats |
| way-102 | Key slot depth measured from the far side or from the axis: 21.4 from below ; 28.3 in a bore of 25 | B7 keyway rest |
| way-106 | Stock size: Ø12 STOCK | B7 stock size |
| way-124 | THRU: Ø.28 THRU | B4 THRU |
| way-125 | Depth sign: Ø6 ↧ 14 | B4 blind |
| way-128 | Counterbore sign: Ø7 THRU ⌴ Ø12 ↧ 5 | B4 |
| way-132 | Countersink sign: ⌵ Ø11 X 82° ; ⌵Ø11 × 90° | B4 |
| way-140 | Count before the size, glued to its cross: 6X Ø.19 ; 6× Ø9 | B4 4X |
| way-141 | Count in words after the size: Ø.19 6 PLACES / 7 PL | A text 4 PLCS |
| way-146 | Drill number or letter in place of a size: #7 DRILL | B4, a drill number |
| way-147 | Size only, no process: Ø.250 +.002 | B4 DRILL/REAM has both |
| way-156 | Angle in an arc: 38° | B5 |
| way-158 | Chamfer length X 45°: 2 X 45° | B5 .25 X 45° |
| way-159 | Chamfer leg X leg in a note: 1.5 X 1.5 | B5 .25 X .25 |
| way-160 | Chamfer length and other angle with lines: 3, 30° | B5 |
| way-163 | Edge break note: EDGES BROKEN .006 + .010 | old US sheets |
| way-164 | Taper sign: ▷ 0.15:1 | B5 taper sign |
| way-168 | Slope sign: ◺ 0.12:1 | B5 slope sign |
| way-175 | Unified thread: 3/8-16 UNC-2B | B4, tolerance sheets h1 |
| way-178 | Metric thread with x in small letters: M12 x 1,25 | B4 M10x1.5 |
| way-181 | Pipe thread words NPT, NPTF, NPSC: 3/8-18 NPT | A text 1/8 NPT |
| way-190 | Gear or spline table: TEETH 32, D.P. 16, 20° | old US sheets, two gears |
| way-198 | LH at a spring: LH | old US sheets, LEFT HAND in the table of a spring |
| way-200 | Plus-minus: 40 ±0.2 | B6, tolerance sheets a1 a2 |
| way-201 | Unequal plus and minus, stacked or on one line with a stroke: 30 +0.3/-0.1 | B6, tolerance sheets b1-b3 |
| way-202 | One side zero, mm: 30 +0.2/0 | B6 one is 0 |
| way-203 | One side zero, inch: .750 +.004/-.000 | tolerance sheets b1 |
| way-204 | One deviation only behind the size: .640-.008 ; .312 +.005 ; 60-0,3 | tolerance sheets b1 (inch), B6 (mm), old US sheets |
| way-205 | Limits, one over the other: 25.4/25.1 | B6, tolerance sheets c1 c2 |
| way-206 | Limits in one row: 25.1-25.4 | B6, tolerance sheets c1 |
| way-207 | MAX alone: 5 MAX | B6, tolerance sheets g1 |
| way-208 | MIN alone: 5 MIN | B6, tolerance sheets g1 |
| way-210 | Fit letters after the size: 18 H8 ; 18 f7 | B6, tolerance sheets d1 |
| way-211 | Fit letters with limits in brackets: 18 f7 (17.98/17.96) | B6 H7 (+0.021/0) |
| way-213 | Fit of two parts, stroke or stacked: 18 H8/f7 | B6 H7/g6, tolerance sheets d1 |
| way-215 | General tolerance by number of decimals: .XX ±.02 .XXX ±.005 | tolerance sheets e01 |
| way-216 | General tolerance by standard name: ISO 2768-m ; ISO 2768-m-K | tolerance sheets e ISO 2768 |
| way-218 | Angle tolerance: 25° ±0°15' | tolerance sheets f1 |
| way-219 | Boxed size: [35] | B6 basic, tolerance sheets g2 |
| way-220 | BSC or BASIC: 1.40 BSC | tolerance sheets g1 |
| way-222 | Sizes hold before or after plating: DIMENSIONS APPLY AFTER PLATING | old US sheets |
| way-231 | Tolerance frame: [⌖ Ø.012 Ⓜ A B] | A text, B6, B9 |
| way-240 | Datum letter with dashes: [-B-] | old US sheets |
| way-241 | Datum triangle, filled or open: [B]-▲ | A text datum A, B9 datum |
| way-243 | Two letters with a dash in one box: A-B | A text runout A-B |
| way-261 | Brackets round a size: (3.25) | B1, B6, tolerance sheets g1 |
| way-262 | REF after or under a size: 3.25 REF | B1 REF, tolerance sheets g1 |
| way-263 | Line under a size: 85 underlined | B1 not to scale |
| way-265 | NTS in words: NTS | B1 NTS |
| way-268 | TYP: R.05 TYP | B3, B5 TYP |
| way-269 | Both sides, each end, each face: R3 BOTH SIDES ; EF | old US sheets |
| way-270 | Equal length on both sides of a middle line: 50 across the middle | B2 same on both sides |
| way-272 | Half view, dimension line stops past the middle: Ø60 on a half | B1, B3 half shown |
| way-275 | Number in a flag, six-sided or three-sided frame at a size: 18 and a framed 4 | B9 note hexagon |
| way-276 | Change letter or triangle at a size: R.12 (was R.20) | B9 change triangle |
| way-277 | Boxed or cornered numbers next to a size: zone names: SH 2, C4 | B9 frame zones |
| way-280 | First-angle sheet: cone at the left, rings at the right | sheets, style `angle`: first angle by its sign only, or by nothing; marked or a question |
| way-281 | Third-angle sheet: rings at the left, cone at the right | sheets, style `angle` and all others |
| way-284 | Detail with its own scale: DETAIL C, SCALE 5/1 | sheets, style `detail`; gives a question |
| way-309 | Roughness sign with a value: 3,2 ; 63 ; √ 1,25 | B9 roughness |
| way-315 | Hardness with limits: RH C 45 TO 50 | B9 hardness |
| way-341 | AVG after a diameter: Ø640 ±1 AVG | public sheets |
| way-370 | +x and -y both on the plus side: 18 +0.4/+0.1 | tolerance sheets b |
| way-419 | t= at a leader with a dot: t=4 | B7 |

### No

In the order of WAYS.tsv; those of HARM.md have a star.

| Way | How it is written |
|---|---|
| way-006 * | Space between thousands: 2 350 |
| way-008 * | Unit written after one odd size: IN on a mm sheet: 1.375 IN |
| way-009 * | Unit written after one odd size: mm on an inch sheet: 8 mm |
| way-011 | Title block word for the unit system (METRIC, HYBRID): METRIC / HYBRID |
| way-017 | Angle below one degree with decimals: 0.4° |
| way-019 | Conversion rounded inward: .512/.508 -> 13.00/12.91 |
| way-020 * | Decimal point at half height: 41·7 |
| way-021 | Angle in radians: 0.4 rad |
| way-032 | Number at a leader that ends on the dimension line: 3 with a line to the size |
| way-036 | Helper line broken where it crosses an arrow: broken line |
| way-037 | Point fixed by two crossing helper lines: 41 to the crossing |
| way-043 | Leader dot inside a face: dot + 6 THK |
| way-044 | Leader ending in a wavy line: wavy end + note |
| way-045 | One leader through several layers, one row of text for each: 3 dots on one line, 3 rows |
| way-046 | Several leaders that start at one note: one note, 3 arrows |
| way-047 | Arrow to a short stroke beside a thick pipe line: 310 to a short stroke |
| way-051 | Running sizes in two directions from one zero: 15 . 0 . 22 |
| way-053 | Table of holes with X, Y (and Z): B2: X 1.1 Y .6 Z .4 |
| way-054 | Table with columns +X -X +Y -Y: col -X: 1.35 |
| way-055 | X and Y written beside each point: X=14 Y=8 |
| way-057 | Station table for a curved outline: ST 3: 9.4 |
| way-058 | Offsets along a curve: 6 steps of 8 |
| way-059 | Grid over an outline: grid 10 mm |
| way-062 | One single step sized beside the equal-steps note: (14) or 14 beside 5X 14 (=70) |
| way-064 | Holes on a full circle with no angles: 8 holes, only Ø circle |
| way-067 | Chain of angles round a circle: 50°, 70°, 50°, 70° |
| way-068 | Equal steps along a curve: count X arc length: 3 x 70 with an arc sign |
| way-069 | Length written on a thick line of a frame, no dimension line: 2 640 on a bar |
| way-071 | Number without Ø on a plain circle or half view: 32 on a circle |
| way-076 | CR: CR4 |
| way-078 | Size to a moved middle, with a zigzag in its line: 96 with zigzag |
| way-081 | TRUE before or after a size: TRUE R1.5 ; 6X TRUE 14 |
| way-083 | FULL RADIUS in words: FULL RADIUS |
| way-084 | R TO TWO R OF n MIN: R TO TWO R OF .09 MIN |
| way-090 | Chord: 31 straight line |
| way-093 | Two arrows where one end is a datum triangle: Ø16 with a triangle |
| way-094 | Arc length with a radius in brackets: 740 with an arc sign (R 1 250) |
| way-098 | Slot with partly round ends: 12 wide, R9 |
| way-100 | Thin crossed lines on a face: X in thin lines |
| way-104 | FULL KNURL with a length: .50 FULL KNURL |
| way-107 | Bent rod or tube by crossing points: 90, 60, R15 |
| way-108 | Tube bend table: pt 2: 40, 90°, 45° |
| way-109 | Tube as OD X WALL: .50 OD X .049 WALL |
| way-111 | First outline before bending: thin outline |
| way-112 | Profile: letter or small sign, sizes, hyphen, length: L 60 x 40 x 5 - 750 |
| way-113 | Profile by trade name and length: IPE 120 - 900 |
| way-115 | Tube or hollow bar without words: Ø 48 x 3 ; □ 40 x 3 |
| way-117 | DN and a number: DN 80 |
| way-118 | Two DN with a stroke: DN 150/DN 80 |
| way-119 | Pipe drawn as one thick line: thick line, Ø 48 x 3 |
| way-120 | Sharp corner of a one-line pipe with R and an angle: R25, 40° |
| way-121 | Hatched triangle or thin box beside a pipe in a 3D view: triangle with 90 and 120 |
| way-123 | Height of a pipe with an arrow: +2 700 |
| way-126 | Depth sign after two limits in one row: Ø8.1 - 8.4 ↧ 17 |
| way-129 | Counterbore with corner radius: ⌴ Ø.60 ↧ .25 R.03 |
| way-130 * | Counterbore by what is left: ⌴ Ø18, 6 left in the side view |
| way-133 | Countersink by depth and angle: 3 deep, 90° |
| way-134 | Countersink on a curved face: ⌵ on a round bar |
| way-135 | Counterdrill: Ø.25, CDRILL Ø.50 ↧ .30 |
| way-142 | Count in words of another language: 8 agujeros Ø 6 |
| way-144 * | Other side: CBOREO, CSKO, SFO: CSK O |
| way-145 * | Near side, far side: NS / FS |
| way-148 | Centre hole mark: ISO 6411 - A 3,15/6,7 |
| way-149 | Distance between middles by CRS: 45 CRS |
| way-151 | Count alone at a leader, the size stands beside: 6x |
| way-152 | Bare cross in steelwork: thick cross, Ø15 |
| way-153 | V strokes on the hole cross: cross with a V |
| way-154 | Small flag at a hole cross, or a flag beside a bolt: cross with a flag |
| way-155 | Bolt or rivet with its length: M10 x 35 ; Ø10 x 35 |
| way-162 | Chamfer between faces that are not square: 4 along each face |
| way-165 | Taper by two Ø and a length: Ø20, Ø15, 40 |
| way-166 | Taper by basic taper and basic Ø at a place: [Ø18] at [12] |
| way-167 | Taper by name: MORSE TAPER 2 |
| way-169 | Limited stretch beside a face, thick dash-dot line: 25 beside a thick chain line |
| way-170 | Hatched area in a chain outline: patch 10 x 15 |
| way-172 | Cone by one Ø, a length and the taper or the whole angle: Ø30, 45, 12° |
| way-173 | Shaft chamfer by the end Ø and an angle: Ø17, 30° |
| way-174 | Corner sign with one or two numbers: ∟ -0.3 ; ∟ -0,1/-0,3 |
| way-176 | Older series names NC, NF, NEF, NS: 1/4-28 NF-3 |
| way-177 | Threads with a rounded root: UNJ, MJ, and UNR on outer threads only: .190-32 UNJF-3A |
| way-179 | Metric thread with more starts, ISO form: M16 X L4 - P2 |
| way-182 | Letter after the thread class: M9 x 1 - 6H - S |
| way-183 | Fit of two threads with a stroke: 6H/6g |
| way-184 * | LH or RH at a thread: M10 LH ; 5/16-18 UNC-2B-LH |
| way-185 * | Thread length X, then drill Ø X depth: M8 x 14/Ø6,8 x 19 |
| way-186 | Thread length but no drill depth: M8 x 16 |
| way-187 | Thread one end, both ends: TOE / TBE |
| way-188 | 3/4 thin circle round a circle: thin 3/4 ring |
| way-189 | Gear drawn as a plain disc with a chain line: chain-line circle |
| way-192 * | Thread length / hole depth, no drill Ø: M8 x 14/19 |
| way-193 | Threaded hole as a crossing of middle lines only: cross, M4 x 9 |
| way-194 | Two pairs of dashed lines, or two dashed circles: dashed thread |
| way-195 | Thin slanted lines at the end of a thread: 18 + run-out 3 |
| way-196 | Bolt and nut drawn together: stud in a hole |
| way-197 | Least thread length in words: M10 x 1.5, 18 min. LENGTH |
| way-199 | Three short thin lines on a gear: 3 slanted lines |
| way-209 | min., máx. in other languages: 14,5 máx. |
| way-212 | Limits first, fit letters in brackets: 17.98/17.96 (18 f7) |
| way-214 | Fit with words or item numbers before each: item 2: 18 +0.03/0 |
| way-217 | General tolerance struck out and changed: ±.010 struck, ±.005 |
| way-221 * | Note: untoleranced sizes are basic: UNTOLERANCED DIMENSIONS ARE BASIC |
| way-223 | ST in a six-sided sign: 12 ±0.2 <ST> |
| way-224 | CF in a six-sided sign: Ø20 <CF> |
| way-225 | Ⓘ after a size: Ø14 Ⓘ |
| way-226 | Ⓔ after a size: Ø14 Ⓔ |
| way-227 | Tolerance in a table with a TOL letter: [⌖ TOL K] |
| way-229 | Own general tolerance for cast and for machined sizes: CAST ±2, MACHINED ±0.3 |
| way-230 | Fit of two parts with a dash: 20 H8-f7 |
| way-233 | Two frames stacked: two boxes |
| way-234 | One sign, two rows: [⌖ two rows] |
| way-235 | Value / length or value / patch in a frame: 0,02/50 ; 0.03/30 X 30 |
| way-236 | Second value below for a short length: 0,08 over 0,03/100 |
| way-237 | Old frame: datum before the value: [⌖ A Ⓜ .010 DIA] |
| way-238 | Old frame: DIA, TOTAL, TIR or R after the value: .010 DIA ; .008 TOTAL |
| way-239 | Ⓢ in a frame: [⌖ Ø.010 Ⓢ A] |
| way-242 | Datum sign on the dimension line: ▲ in line with Ø |
| way-244 | Datum target circle: Ø4 / A1 |
| way-245 | Datum target point, line, area: X |
| way-246 | Ⓟ with a height: Ⓟ 20 |
| way-247 | All around circle on a leader: o at the bend |
| way-248 | Double circle on a leader: two circles |
| way-249 | Between sign: K <-> L |
| way-250 | CZ behind the value, or "common zone" in words over the frame: 0,1 CZ |
| way-251 | MAJOR DIA, MINOR DIA, LD, MD, PD: MINOR DIA |
| way-252 | FIM, TIR, TIM in words: .003 TIR |
| way-253 | Letter at arrows and a count with the letter above the frame: 4 x B over the frame |
| way-254 | Words beside a frame: not convex |
| way-255 | Frame joined to a datum triangle by a line, no letter: [// 0,03] with a triangle |
| way-256 | Two datum letters in one box without a dash: [⌖ 0,03 AB] |
| way-257 | Two frames at one hole, arrows in two directions: 0,05 level and 0,15 upright |
| way-258 | Angle drawn at the arrow of a frame: 70° at the arrow |
| way-259 | Triangle or frame arrow straight on a middle line: ▲ on the middle line |
| way-260 | Thick chain line with a datum triangle: 25 long, ▲ |
| way-264 | Line under a boxed size: [85] with a line below |
| way-266 | SCALE NONE: SCALE: NONE |
| way-267 | Not mandatory (MFG DATA): Ø8 stock (NONMANDATORY) |
| way-271 * | Two short strokes across the ends of a middle line: = on the line |
| way-273 * | Shown and opposite: -1 SHOWN, -2 OPPOSITE |
| way-274 | Note that the 3D model rules the missing sizes: SEE MODEL |
| way-278 | Height mark on building sheets: +12,400 ; +1 200 |
| way-279 | Half-filled arrow at a level line: half-black arrow, 0,000 |
| way-283 | Turned view: ROTATED 25° CCW |
| way-286 | Half section: half hatched |
| way-287 | Revolved section on the view: thin oval in an arm |
| way-288 | Ribs, shafts, bolts not hatched in a cut: plain rib |
| way-289 | Thin parts all black: black line |
| way-290 | Hatch stopped round a number: 24 in hatch |
| way-291 | Thin two-dash line: next part or other position: double-dash outline |
| way-292 | Repeated detail drawn once or twice: 2 teeth drawn of 40 |
| way-293 | Thin line that stops before the outline: open thin line |
| way-294 | Sizes on a 3D view: 40 along the slope of the view |
| way-295 | Small letter at the arrow, big letter at the view: b at the arrow, B over the view |
| way-296 | Cone over rings with a filled arrow: (E) under the front view |
| way-297 | Cut along a stepped or bent line: A-A with two steps |
| way-298 * | Hole turned into the cut: flange with 4 holes |
| way-299 | Cut shape beside the view, tied by a thin middle line: cut of an arm |
| way-300 | Small cut inside a wavy or zigzag line: open patch |
| way-301 | Small view of one slot, tied by a middle line: slot over a shaft |
| way-302 * | Half view without strokes, lines run a little over the middle: open lines past the middle |
| way-303 | Straight line where two round bodies meet: cross bore in a bar |
| way-304 | Thin two-dash line in a cut view: outline over the cut |
| way-305 | Finished part in a thin two-dash line inside a raw part: outline in outline |
| way-307 | Slanted 3D view with short depth: 60 deep, drawn 30 |
| way-310 | Roughness class N: N8 |
| way-311 | Two roughness values stacked: 6,3 over 1,6 |
| way-312 | Extra stock on the roughness sign: 2 at the left of the sign |
| way-313 | Roughness set on a size: Ø14 H8 + sign |
| way-314 | FAO, F1S, F2S: FAO |
| way-316 | Case depth: CASE .010 MIN |
| way-318 | Roughness sign with a second sign in brackets: Ra 3.2 (√) |
| way-319 | Roughness sign = roughness sign with a value: √ = Ra 1.6 |
| way-321 | Numbers and a stroke before the roughness letters: 0.008-2.5 / Ra 1.6 |
| way-322 | U and L before roughness: U Ra 3.2, L Ra 0.8 |
| way-323 | Letter or sign at the right of the roughness sign: √ ⊥ |
| way-324 | Roughness sign on a helper line or on a frame: sign on a frame |
| way-325 | Coating code at the roughness sign: Fe/Zn 8 c |
| way-326 | AS CAST EXCEPT WHERE SPECIFIED: AS CAST EXCEPT WHERE SPECIFIED |
| way-327 | Thick dashed, dash-dot or dotted line beside a face: thick line beside a shaft |
| way-329 | Number behind the weld sign: a4 (triangle) 120 |
| way-331 | s before a butt weld: s5 |
| way-332 | Weld sign on the dashed line: sign at the dashed line |
| way-333 | Circle at the bend of a weld leader: o at the bend |
| way-334 | Flag at the bend of a weld leader: flag |
| way-335 | Number in a fork at the end of a weld line: <141 |
| way-336 | Spot, plug and slot welds: 6 ○ 5 (40) |
| way-337 | Angle with an arrow at one end and a small circle at the other: o-> 40° ±1° |
| way-340 | UNM thread: 0.70 UNM |
| way-342 | Countersink by gauge diameter: ⌵ 82°, Ø.40 at .06 deep |
| way-343 | Counterbore sign with a radius and no depth, depth in the side view: ⌴ Ø15 R0.5, and 4 beside the cut |
| way-344 | Counterdrill as a second row without a sign: Ø5 ↧ 22 / Ø9 ↧ 7 |
| way-345 * | Spotface sign of the counterbore without a depth: ⌴ Ø.80 |
| way-346 * | Note with DO NOT BREAK THRU: DO NOT BREAK THRU |
| way-347 | THRU BOTH SIDES: 2X Ø7 THRU BOTH SIDES |
| way-348 | One frame under a note with hole and counterbore: Ø6 THRU, ⌴ Ø11 ↧ 4, one frame below |
| way-349 | nX INDIVIDUALLY beside a datum sign and beside a frame: 4X INDIVIDUALLY |
| way-350 | Metric thread with more starts, American form: M20xL5P2.5(2 STARTS)-6g |
| way-351 | Inch thread with more starts: .500-.05P-.1L(2 STARTS)UNF-2A |
| way-352 | EXT or INT after a metric class: M8X1.25-6H INT |
| way-353 | Two class signs in a metric thread: M10x1.5-5g6g |
| way-354 | (21), (22) or (23) after a thread: 3/8-16 UNC-2A (21) |
| way-355 | MOD, SE, SPL, LE in a thread note: .625-11 UNC-2A MOD |
| way-356 | Thread size a little off a normal size, with SE: 0.4350-14 UNS-SE2A |
| way-357 | NGO thread: .900-14 NGO-RH |
| way-358 | Rows PD, MAJOR DIA, MINOR DIA, ROOT RAD under a thread: M6x1-6H / MINOR DIA 4.93-5.15 |
| way-359 | Drill size before the thread is cut: Ø .312-.319 BEFORE THD |
| way-360 | BEFORE COATING / AFTER COATING behind a thread: 1/2-13 UNC-2A, SPL PD .4400-.4460 BEFORE COATING |
| way-361 | INCOMPLETE THD with MAX: 4 MAX INCOMPLETE THD |
| way-362 | NO THD with a length: .40 NO THD |
| way-363 | Acme thread with class: 1.25-5 ACME-2G-LH |
| way-364 | Stub Acme without a class: .75-6 STUB ACME |
| way-365 | Buttress thread: 3.000-6 BUTT-2A |
| way-366 | ANPT, NPSF, NPSI, NPSL, NPSM, NPTR, PTF: 3/4-14 NPSM |
| way-367 | STI after a thread: 1/4-20 UNC-2B STI |
| way-368 | Thread as staggered lines: staggered strokes |
| way-369 | B.A. thread: 3 B.A. |
| way-371 | One size with two tolerances, one with <ST>: 20 ±0.2 <ST> / 20 ±0.08 |
| way-372 | PERFECT FORM AT MMC NOT REQD: Ø9 and the note |
| way-373 | PERFECT COAXIALITY (or ORIENTATION, LOCATION) AT MMC REQUIRED: note beside a stepped shaft |
| way-374 | Profile frame in the title block or a note: UOS [⌓ 0.4 A B C] |
| way-375 * | Datum sign on the outline of a round, away from the size: ▲ on the edge of a hole |
| way-376 | Datum sign hung under a frame: [⌖ Ø0.2 A] with [B] below |
| way-377 | Datum sign with 2X on faces in one plane: 2X [⌓ 0.05] with [A] |
| way-378 | Ⓤ and a second number in a profile frame: [⌓ 0.6 Ⓤ 0.2 A] |
| way-379 | Thin two-dash line beside a profile with a frame: line 0.3 outside the outline |
| way-380 | NON-UNIFORM or NONUNIFORM in place of the value: [⌓ NON-UNIFORM A] |
| way-381 | Two values with an arrow in a profile frame, or K → L below it: 0.2 → 0.5, K → L |
| way-382 | Small open triangle Δ after a profile value: [⌓ 0.3 Δ] |
| way-383 | Sideways triangle ▷ after a datum letter: [⌖ Ø0.3 A B▷] |
| way-384 | Letters in square brackets after a datum letter: A[z,u,v] |
| way-385 | Number or BSC in square brackets after a datum letter: B[Ø12.3] ; C[BSC] |
| way-386 | Datum target circle with a side triangle: triangle beside C1 |
| way-387 | Dashed leader at a datum target: dashed line to A2 |
| way-388 | X, Y, Z axes with [A,B,C]: X[A,B,C] |
| way-389 | SEP REQT / SIM REQT beside a frame: SEP REQT |
| way-390 | BOUNDARY under a position frame: 2X BOUNDARY |
| way-391 | EACH ELEMENT under a frame: EACH ELEMENT |
| way-392 | Ⓟ in its own box under the frame: .500 Ⓟ |
| way-393 | Ⓕ after a tolerance or a size: Ø90 ±0.5 Ⓕ |
| way-394 | Clamping note: torque, force, number of screws: 8 SCREWS TORQUED TO 5 N·m |
| way-395 | Ⓣ after a tolerance: [∥ 0.05 Ⓣ A] |
| way-396 | Note that relates all sizes to datum letters: DIMENSIONS ARE RELATED TO DATUM A (PRIMARY) ... |
| way-397 | Several leaders or "2X INDICATED K" at one profile frame: 2X INDICATED K |
| way-399 | W before a number at the surface sign: W 0.02 |
| way-400 | Process words at the surface sign: TURN/GRIND |
| way-401 * | Two depths in one ISO hole note: Ø6↧14 over ⌴Ø11↧4: the small hole ends 14 below the top |
| way-402 | LH between the thread size and the depths: M8 – LH × 20/26 |
| way-403 | Counterbore on a round face, floor sized from the far side: 31 to the floor of a bore in a shaft |
| way-404 * | Count with a blank on both sides of the cross (ISO 2004, some prints of ISO 1985): 4 × Ø9 ; 7 × 12 (=84) |
| way-405 | Two counts with a stroke before the step: 2× / 5× 120 (=600) |
| way-406 | One size, no count, on several equal features: one Ø9 beside four equal holes |
| way-407 * | Count on a half view: 2× Ø7 with one hole on the view |
| way-408 | 2× before a distance that starts at the middle line: 2× 1 420 |
| way-409 | Count in brackets after a letter in a size table: r1 (2×) |
| way-410 | Several Ø in one row at one leader with several arrows: Ø40, Ø70, Ø95 |
| way-411 | Running sizes and single sizes on neighbouring lines: 150, 350, 700 over 80, 210 |
| way-412 | Second zero point inside a coordinate table: 1.4 (X 60 Y 25) ; 2.1 (X 8 Y 5) |
| way-413 | Ø line with one arrow through the middle: Ø52 with one arrow |
| way-414 | One leader with two arrows to two corners: R4 with two arrows |
| way-415 | Arc length between two marked points: ⌒128 A↔B |
| way-416 | Size with a between sign: Ø24 ±0,1 A↔B |
| way-417 | Developed length sign: small circle with an arrow: sign, then 212 |
| way-418 * | Short stroke beside a thin sheet drawn as one thick line: sheet 2: 304 outside, 302 middle, 300 inside |
| way-420 | Chamfer with a word and a count in words: 2x45° / 2 mép vát |
| way-421 | Tapered hub keyway: which depth is given: 3,4 and 1:100 |
| way-422 | Ring groove sized to the working side: 80 to the side, width 1,6 |
| way-423 | Note 'Tolerancing ISO 8015' at the title block: Tolerancing ISO 8015 |
| way-424 | ISO 10579-NR at the title block: ISO 10579-NR |
| way-425 | ISO/TR 16570 at the title block: ISO/TR 16570 |
| way-426 | max glued to a roughness letter: Rzmax 8 |
| way-427 | SZ in the box of the value: Ø0,3 SZ |
| way-428 | CZR in the box of the value: 0,2 CZR |
| way-429 | SIM with or without a number beside frames: SIM1 |
| way-430 | Two of CZ, SZ, CZR in one box: Ø0,2 SZ CZ |
| way-431 | Two counts with a stroke over a frame: 3x / 4x |
| way-432 | Position frame for a group with no CZ and no SZ: 4x, Ø0,2, no letter |
| way-433 | NC beside a frame: 0,05 NC |
| way-434 | UZ with a number: 0,4 UZ+0,1 |
| way-435 | LE or ACS beside a frame: ACS |
| way-436 | Boxes with a sign and a letter behind the frame: // B behind the frame |
| way-437 | Datum letter twice with a dash; x and a count at the datum sign: D-D and D x4 |
| way-438 | [PL], [SL] or [PT] after a datum letter: A[PL] |
| way-439 | Dot at the end of the frame leader: full or open: open dot |
| way-440 | Underlined level: +6,250 underlined |
| way-441 | FIX before a level: FIX +0,000 |
| way-442 | Roman number at a circled part of a view: I and TL 2:1 |
| way-443 | Bolt size over the line, hole Ø under it: 4× M16 over Ø18 |
| way-444 | Letter C before a profile: C L 60 × 40 × 3 – 900 |
| way-445 | Diamonds at bolt places: full diamond |
