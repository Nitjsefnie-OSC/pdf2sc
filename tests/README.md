# Test drawings

Each drawing in this repository has a row here. No row, no drawing.

| File | What it shows | Source, figure and page | Licence |
|---|---|---|---|
| [../docs/page.png](../docs/page.png) | the web page with its example, a cover plate in two views | made up, drawn by [web/example.py](../web/example.py); no real part | Apache-2.0, as this repository |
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
| [scans/clevis.png](scans/clevis.png) | a real scan: a clevis in two views, fractions with a bar, letters about 1 mm high | *Blueprint Reading and Sketching*, US Navy, NAVEDTRA 12014, May 1994, figure 3-25, page 3-9 (page 41 of [the PDF](https://archive.org/download/MManuals/UsNavyBlueprintReadingSketching1994.pdf)), painted at 300 dpi and cut out | work of the US government, in the public domain; the book says "Approved for public release; distribution is unlimited" |
| [scans/pivot.png](scans/pivot.png) | a real scan: a base pivot, decimals, limits, tolerance frames, turned by 0.4 degrees | the same book, figure 3-28, page 3-11 (page 43 of the PDF), painted at 300 dpi and cut out | the same |

[scans/truth.json](scans/truth.json) says what stands on the two scans and where, read by eye from enlarged pictures. `unclear`: that part of the size cannot be read by a person either.

[drawings/truth.json](drawings/truth.json) says for each of the fourteen what stands on it and where: kind, value, tolerance, count, and the line or circle it belongs to. The script writes it while it draws. [web/tests/reading.mjs](../web/tests/reading.mjs) counts what the page reads right, wrong, not at all and too much, and checks that the files are what the script draws.

The [round trip](../tools/roundtrip/README.md) makes its drawings while it runs, too. Its parts of the [FreeCAD library](https://github.com/FreeCAD/FreeCAD-library) (CC-BY 3.0) are not here, and neither are their drawings: [sources.json](../tools/roundtrip/sources.json) names each of the 1417 with its authors and commit. [library.json](../tools/roundtrip/library.json) names the 100 of the first trial.

The browser tests make their other drawings while they run ([web/tests/files.mjs](../web/tests/files.mjs)), also the photos that hold a place ([web/tests/photos.mjs](../web/tests/photos.mjs)): the place is invented.
