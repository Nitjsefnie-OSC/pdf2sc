# Test drawings

Each drawing in this repository has a row here. No row, no drawing.

| File | What it shows | Source, figure and page | Licence |
|---|---|---|---|
| [../docs/page.png](../docs/page.png) | the web page with its example, a cover plate in two views | made up, drawn by [web/example.py](../web/example.py); no real part | Apache-2.0, as this repository |
| [../docs/step-2-before-after.png](../docs/step-2-before-after.png) | step 2 on a phone, before and after #31: drawings 01, 12 and 11, and a frame with a circle that holds no text | made up, drawn by [drawings/make.py](drawings/make.py) and [web/tests/files.mjs](../web/tests/files.mjs); no real part | Apache-2.0, as this repository |
| [../docs/without-fonts.png](../docs/without-fonts.png) | the web page with a PDF that names ten fonts and carries none | made up, drawn by [web/tests/fonts.mjs](../web/tests/fonts.mjs); no real part | Apache-2.0, as this repository |
| [../format/examples/plate-with-lines.pdf2sc.json](../format/examples/plate-with-lines.pdf2sc.json) | no drawing, but the lines and sizes of one: a plate with a hole through it and one that is 9 deep | made up, the part `plate-blind-bore` of [tools/roundtrip/own_parts.py](../tools/roundtrip/own_parts.py), drawn and read by our own programs; no real part | Apache-2.0, as this repository |
| [../web/tests/made-pictures.mjs](../web/tests/made-pictures.mjs), `AVIF` | a frame of 200 x 120 pixels as an AVIF picture, written as Base64: Chrome opens this kind and cannot write it | made up, drawn by us for [web/tests/pictures.mjs](../web/tests/pictures.mjs); no real part | Apache-2.0, as this repository |
| [drawings/01-plate.pdf](drawings/01-plate.pdf) | ISO look: words above the line and turned with it | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/02-bracket.pdf](drawings/02-bracket.pdf) | US look: inches, words in a gap, two limits above each other, half size | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/03-shaft.pdf](drawings/03-shaft.pdf) | fractions, also with a bar, slashes for arrows | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/04-tolerances.pdf](drawings/04-tolerances.pdf) | tolerance frames, basic sizes, datums, signs drawn as lines | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/05-angles.pdf](drawings/05-angles.pdf) | angles, a radius, a chamfer, open arrows | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/06-turned.pdf](drawings/06-turned.pdf) | a turned part at 2:1, diameter with limits, thread, narrow groove | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/07-printed-smaller.pdf](drawings/07-printed-smaller.pdf) | printed to 94 %, so that the scale in the title block is not true | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/08-details.pdf](drawings/08-details.pdf) | a detail with a scale of its own, chains, words after a bend | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/09-lying.pdf](drawings/09-lying.pdf) | the page lies on its side in the file, decimal commas, lines as thin boxes | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/10-two-units.pdf](drawings/10-two-units.pdf) | inches with millimeters in brackets, a size for reference, a counterbore | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/11-no-scale.pdf](drawings/11-no-scale.pdf) | no scale and no unit, one length that is not drawn true | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/12-crowded.pdf](drawings/12-crowded.pdf) | 19 sizes close together, one hole that is drawn too small | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/13-apart.pdf](drawings/13-apart.pdf) | tolerances, counts and words that stand a little away from their number | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/14-words.pdf](drawings/14-words.pdf) | words behind a number: fits, limits, bolt circle, basic, typical | made up, drawn by [drawings/make.py](drawings/make.py); no real part | Apache-2.0, as this repository |
| [drawings/15-shop-sheet.pdf](drawings/15-shop-sheet.pdf) | a whole shop sheet: a base with four ribs, a slot between them, a counterbore and four threads, in three views with a section, a frame with centering marks, a title block, sizes for reference | made up, drawn by [drawings/shop.py](drawings/shop.py); no real part | Apache-2.0, as this repository |
| [../format/examples/shop-sheet.pdf2sc.json](../format/examples/shop-sheet.pdf2sc.json) | no drawing, but the lines and sizes of that sheet | read from it by our own page | Apache-2.0, as this repository |
| [scans/clevis.png](scans/clevis.png) | a real scan: a clevis in two views, fractions with a bar, letters about 1 mm high | *Blueprint Reading and Sketching*, US Navy, NAVEDTRA 12014, May 1994, figure 3-25, page 3-9 (page 41 of [the PDF](https://archive.org/download/MManuals/UsNavyBlueprintReadingSketching1994.pdf)), painted at 300 dpi and cut out | work of the US government, in the public domain; the book says "Approved for public release; distribution is unlimited" |
| [scans/pivot.png](scans/pivot.png) | a real scan: a base pivot, decimals, limits, tolerance frames, turned by 0.4 degrees | the same book, figure 3-28, page 3-11 (page 43 of the PDF), painted at 300 dpi and cut out | the same |

[scans/truth.json](scans/truth.json) says what stands on the two scans and where, read by eye from enlarged pictures. `unclear`: that part of the size cannot be read by a person either.

[drawings/truth.json](drawings/truth.json) says for each of the fifteen what stands on it and where: kind, value, tolerance, count, and the line or circle it belongs to. The script writes it while it draws. [web/tests/reading.mjs](../web/tests/reading.mjs) counts what the page reads right, wrong, not at all and too much, and checks that the files are what the script draws.

## Drawings that are not ours

Real sheets of single parts, for all to use (#4). [public/SHA256SUMS](public/SHA256SUMS) has the sum of each file, and the test checks it.

| File | What it shows | Source, figure and page | Licence |
|---|---|---|---|
| [public/navy-step.png](public/navy-step.png) | a step block in three views, fractions | *Blueprint Reading and Sketching*, US Navy, NAVEDTRA 12014, May 1994, figure 3-8, page 3-4 (page 36 of [the PDF](https://archive.org/download/MManuals/UsNavyBlueprintReadingSketching1994.pdf)), painted at 300 dpi and cut out | work of the US government, in the public domain; its cover says "Approved for public release; distribution is unlimited" |
| [public/navy-hex.png](public/navy-hex.png) | a fitting of hexagon bar, tolerances below the line | *Blueprint Reading and Sketching*, US Navy, NAVEDTRA 12014, May 1994, figure 4-19, page 4-7 (page 51 of [the PDF](https://archive.org/download/MManuals/UsNavyBlueprintReadingSketching1994.pdf)), painted at 300 dpi and cut out, its left part | work of the US government, in the public domain; its cover says "Approved for public release; distribution is unlimited" |
| [public/navy-shank.png](public/navy-shank.png) | a turned pin with a square end, surface signs | *Blueprint Reading and Sketching*, US Navy, NAVEDTRA 12014, May 1994, figure 4-19, page 4-7 (page 51 of [the PDF](https://archive.org/download/MManuals/UsNavyBlueprintReadingSketching1994.pdf)), painted at 300 dpi and cut out, its right part | work of the US government, in the public domain; its cover says "Approved for public release; distribution is unlimited" |
| [public/nist-artifact-1.png](public/nist-artifact-1.png) | a test plate for 3D printers, five views | the engineering drawing of the [NIST additive manufacturing test artifact](https://www.nist.gov/node/438556), page 1 of [the PDF](https://www.nist.gov/document/engineeringdrawingpdf), which holds only pictures; painted at 300 dpi and cut out | work of the US government: the page says "not subject to copyright protection and are in the public domain". NIST asks to be named, which this row does |
| [public/nist-artifact-2.png](public/nist-artifact-2.png) | the same, three sections, 41 ordinates | the engineering drawing of the [NIST additive manufacturing test artifact](https://www.nist.gov/node/438556), page 2 of [the PDF](https://www.nist.gov/document/engineeringdrawingpdf), which holds only pictures; painted at 300 dpi and cut out | work of the US government: the page says "not subject to copyright protection and are in the public domain". NIST asks to be named, which this row does |
| [public/nist-ring.pdf](public/nist-ring.pdf) | a flat ring; a CAD PDF whose sizes are drawn as lines | NIST, [Fully-Toleranced Test Case 11](https://www.nist.gov/document/nist-cad-model-ftc-11), Rev B, both pages. A person's name is blanked in the two places in the data of the file where it stood (objects 13 and 14; object 14 is packed again for this), nothing else is changed; the sum before was `f15690050edb2a673b92d31733be86fac207a16a8716b21f13ccd757a002392c` | published by the US government; [the page of the test cases](https://www.nist.gov/el/systems-integration-division-73400/mbe-pmi-validation-and-conformance-testing/download-free-cad) says that they "can be used without any restrictions" |
| [public/handle.png](public/handle.png) | a turned hammer handle, ordinates, details | *Introduction to Machining*, WA Open ProfTech, [chapter 3.3](https://openwa.pressbooks.pub/intromachining1/chapter/wa3-3/), figure 3.13: "Detail views of both ends of a hammer handle" by Damon Donner, for WA Open ProfTech, © SBCTC, unchanged | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), written for this figure in the list below its chapter |
| [public/base.png](public/base.png) | a base with two stepped holes | *Introduction to Machining*, WA Open ProfTech, [chapter 3.3](https://openwa.pressbooks.pub/intromachining1/chapter/wa3-3/), figure 3.6: "Detail drawing of an object" by Damon Donner, for WA Open ProfTech, © SBCTC, unchanged | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), written for this figure in the list below its chapter |
| [public/clamp.png](public/clamp.png) | a clamp, limits, counts, a tapped hole | *Introduction to Machining*, WA Open ProfTech, [chapter 3.5](https://openwa.pressbooks.pub/intromachining1/chapter/wa3-5/), figure 3.23: "The radius of the rounded corner" by Damon Donner, for WA Open ProfTech, © SBCTC, unchanged | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), written for this figure in the list below its chapter |
| [public/v-jaw.png](public/v-jaw.png) | a jaw for a vise, three views | *Introduction to Machining*, WA Open ProfTech, [chapter 3.5](https://openwa.pressbooks.pub/intromachining1/chapter/wa3-5/), figure 3.24: "Angular dimensions" by Damon Donner, for WA Open ProfTech, © SBCTC, unchanged | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), written for this figure in the list below its chapter |
| [public/five-holes.png](public/five-holes.png) | five kinds of holes, numbered bubbles | *Introduction to Machining*, WA Open ProfTech, [chapter 3.5](https://openwa.pressbooks.pub/intromachining1/chapter/wa3-5/), figure 3.26: "Hole callouts" by Damon Donner, for WA Open ProfTech, © SBCTC, unchanged | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), written for this figure in the list below its chapter |
| [public/bench-block.png](public/bench-block.png) | a round bench block, thin and cut letters | *Introduction to Machining*, WA Open ProfTech, [chapter 6.2](https://openwa.pressbooks.pub/intromachining1/chapter/wa6-2/), figure 6.3: "Bench block general information" by T Bacon, courtesy of Bates Technical College, for WA Open ProfTech, © SBCTC, unchanged | [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), written for this figure in the list below its chapter |
| [made/clean.pdf](made/clean.pdf) | a step plate as it should be; the test makes three bad pictures of it | made up, drawn by [made/make.py](made/make.py); no real part | Apache-2.0, as this repository |
| [made/missing.pdf](made/missing.pdf) | the same without one dimension | made up, drawn by [made/make.py](made/make.py); no real part | Apache-2.0, as this repository |
| [made/not-adding-up.pdf](made/not-adding-up.pdf) | the same, a row of sizes that is longer than the part | made up, drawn by [made/make.py](made/make.py); no real part | Apache-2.0, as this repository |

[public/truth.json](public/truth.json) is the list of the 206 sizes and notes on them: what stands there, kind, value, tolerance, count, and the place in pixels of the picture or points of the PDF. `unit` and `general` hold for the whole sheet; null means that the sheet does not say it. `also`: another kind that is right too, as for a round without a Ø. Two agents read each sheet by eye, the second without the list of the first. They agreed on each value, tolerance and count. What a reader cannot decide stands in `open`. No person has checked the lists yet.

[web/tests/public.mjs](../web/tests/public.mjs) prints for each drawing: right, right in doubt, wrong but marked, wrong without a mark, missed. Only a size that is wrong or not there **and** that the page would let pass without a look makes the test fail.

**Not taken:** the pictures of *Blueprint Reading* (wtcs.pressbooks.pub/blueprintreading). The text of that book is CC BY 4.0, but its chapters say that all images are "licensed under CC BY-NC 4.0 except where otherwise noted", and not for commercial use is not free for all.

The [round trip](../tools/roundtrip/README.md) makes its drawings while it runs, too. Its parts of the [FreeCAD library](https://github.com/FreeCAD/FreeCAD-library) (CC-BY 3.0) are not here, and neither are their drawings: [sources.json](../tools/roundtrip/sources.json) names each of the 1417 with its authors and commit. [library.json](../tools/roundtrip/library.json) names the 100 of the first trial.

## Models that are not ours

STEP files of other people, for the whole way from the part to the part (#8): [tools/roundtrip/test_models.py](../tools/roundtrip/test_models.py). They come from [tangency-labs/models](https://github.com/tangency-labs/models), unchanged. [models/SHA256SUMS](models/SHA256SUMS) has the sum of each, the same as in the model's own note, and the test checks it.

**They are proposed there, not accepted yet.** On 2026-12-27 the folder `step/` of the main branch (commit `57abdd6f71c4202fcda78d19dcfdb54dde80a7a9`) held no model, only a README. All 14 STEP models stood in open pull requests; the commit in each row is the last one of its pull request. The licence was read in three places: the file `LICENSE` is CC0 1.0, the README says that who opens a pull request releases its files under CC0-1.0, and the text of each pull request here says "Released under CC0-1.0". The model's own note names no other licence.

| File | What it shows | Source: commit and path | SHA-256 | Licence |
|---|---|---|---|---|
| [models/filleted-boss-grid.step](models/filleted-boss-grid.step) | a plate with 8 x 8 round bosses, each with a fillet at its foot and round its top; 0.9 MB | [`092000093f46aa41e2c3a06cde91b1b656568477`](https://github.com/tangency-labs/models/tree/092000093f46aa41e2c3a06cde91b1b656568477/step/filleted-boss-grid), `step/filleted-boss-grid/filleted-boss-grid.step` | `842505915f16ab26d83cf85c16a58f5fdbdaf255aa859934fb739a7ac8696efa` | [CC0-1.0](https://creativecommons.org/publicdomain/zero/1.0/) |
| [models/sliver-faces.step](models/sliver-faces.step) | a block whose side has four steps of 0.001 mm and less; 17 KB | [`11eb06a0c2949cb9c6cfb747f027540801faed62`](https://github.com/tangency-labs/models/tree/11eb06a0c2949cb9c6cfb747f027540801faed62/step/sliver-faces), `step/sliver-faces/sliver-faces.step` | `366d369d959049f085c1d7954a7c4cee7b7c077df73f36d4177a4b04ed3777a3` | [CC0-1.0](https://creativecommons.org/publicdomain/zero/1.0/) |

What becomes of them today: both are refused, none is built, and none comes out as another part.

| Model | Full drawing | On a sheet with gaps |
|---|---|---|
| filleted-boss-grid | refused: "free, ball or ring faces" (#98) | not finished within a minute |
| sliver-faces | refused: "a size that no view can carry" (#99) | the builder and the plugin refuse: "dashed lines that no round and no outline explains" |

The other 12 are not here. A test needs one closed body that a drawing with a few views can describe, in a file of at most 1 MB:

| Model | Why not |
|---|---|
| large-assembly-700 | an assembly, 700 bodies |
| large-assembly-1200 | an assembly, 1200 bodies; 1.2 MB |
| component-tree-650 | an assembly, 500 bodies |
| nested-rotated-assembly | an assembly, 32 bodies |
| tessellated-brep-mix | an assembly, 3 bodies, one of them only triangles |
| closed-edge-vertex-offsets | five open surfaces, no solid body |
| untrimmed-surface-body | an open surface, no solid body |
| vertices-off-curves | an open surface of free-form faces, no solid body |
| spline-profile-prism | its outline is a free curve |
| twisted-sweep-tube | free-form surfaces: a slot that twists |
| coil-flush-cylinder | free-form surfaces: a coil; 1.6 MB |
| toothed-plate-50k-faces | 46 MB, 50,002 faces |

None of the 14 is a weapon or a part of one.

The browser tests make their other drawings while they run ([web/tests/files.mjs](../web/tests/files.mjs)), also the photos that hold a place ([web/tests/photos.mjs](../web/tests/photos.mjs)): the place is invented.
