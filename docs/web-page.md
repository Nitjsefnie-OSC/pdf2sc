# The web page

https://labs.craftydevs.org/pdf2sc/ opens an old shop drawing in your browser. A PDF from a CAD program is read by the page itself, and you confirm each size ([how it reads](reading.md)). On a scan or a photo you mark the dimensions and type their values. Both ways the page measures whether they fit the drawing. Nothing is uploaded.

1. **Drop your drawing**: a PDF or a picture up to 32 MB. Or paste a screenshot, with Ctrl+V, Cmd+V or the button. Or try the example. The page opens PNG, JPEG, WebP, AVIF, GIF and BMP, and HEIC only in a browser that can show it; of a moving picture it shows the first one and says so.
2. **Straighten and scale.** Turn the page upright. If it lies askew, press the two ends of a line that should be level or upright. Say millimeters or inches, and, if the drawing does not name its projection and you want the part built, where the view from above stands. Then mark a long dimension and type its number: that is the scale. When the page has read the drawing, it says what it found: the scale is set when the title block and the lengths say the same, else it asks. A moved end of the scale can be put back.
3. **Look at what was read.** What does not fit or has no line stands on top. Press a size to see its place, how sure the page is, why it doubts, and what else it could be. "Yes, this is right" confirms it and opens the next one; you can correct every value. "Confirm all that fit" confirms the others after a question that lists them with count, tolerance and words; a size with a fit, a limit or the like beside it needs a look of its own. Texts that were not taken as sizes stand below the list. You can also put the readings away and mark by hand: once anything was changed or saved, the page asks first, and what you have confirmed and the scale stay.
4. **Mark the dimensions** that are missing, or all of them. Choose length, diameter, radius, angle or note, press the places on the drawing, and type what it says: `120`, `3 7/16`, `Ø9`, `R5`, `45° 30'`. A tolerance has both limits: `±0.1`, `+0.1 -0.05` or `+0.1 0`. What can mean two numbers is refused, with the ways to write it. The page says when your number and your marks do not fit. Say so when you are not sure, cannot read a number, or miss a size on the drawing. A press on a row shows its place, a press on a mark shows its row.
5. **Save.** Your work is a small file ([the format](format.md)) without the drawing in it; keep the two together. It always holds a fingerprint of the drawing (its hash), so that the page finds the right drawing again; the drawing's file name is in it only if you want that. To go on later, drop both. **The work of a picture is saved with the picture in it**, as one file that opens again by itself: who has it sees the picture. What a camera wrote into a photo, such as the place and the time, is left out; the pixels and which way is up stay. "Save only the sizes" gives the small file, which the plugin takes. You can also save a picture of the marked drawing; what has no place on the drawing is named below it. If the drawing is a PDF with lines, they are written into it too, so that the [plugin](plugin.md) can build the part: **who has the file can then see the shape of the part.** Take the tick away if you do not want that.

**A new revision of the drawing.** Drop it together with the work of the old one. The page asks first, and takes over only your list of sizes: none of them is confirmed until you have looked at it on the new drawing. Unit, scale, projection, title block and lines are those of the new drawing, or are asked again. The page says what has changed, which sizes it does not find any more, which say something else now, and which are new. The page of the new drawing must have the same size.

Nothing that you have typed is lost without a question: not when you go to another step, row or tool, press Cancel, open something else or close the tab.

| | Mouse | Fingers | Keys, when the drawing has the focus |
|---|---|---|---|
| Set a point, choose a mark | click | tap | arrows move a cross (with Shift: small steps), Enter |
| Move a point | drag it | drag it, with a magnifier | not yet: delete the dimension and mark it again |
| Zoom | wheel | two fingers | `+`, `-`, `0` shows all |
| Move the drawing | drag | one finger | the arrows, at the edge |
| Stop | Cancel | Cancel | Escape |
| One point back | not yet: Cancel, and begin again | the same | Backspace |

What the page cannot open: more than 100 pages, pictures over 64 million pixels, a PDF with a password, TIFF. A part of a PDF that is damaged or too large is left out, and the page says so.

## Build and test

Needs Python 3 and Node 22; the browser tests need Chrome and never open a window. The build downloads pdf.js and two font files once and checks each against a checksum.

```sh
sh web/build.sh                                       # makes target/web-page
node web/tests/all.mjs target/web-page target/smoke   # all tests side by side, with pictures
node web/tests/people.mjs target/web-page target/smoke google-chrome "keys only"   # one of them
```

The third argument is the Chrome to use. To see the page, serve it: `python3 -m http.server -d target/web-page`.

| Folder | What |
|---|---|
| `format/` | the format of the saved work: schema, checker, examples |
| `web/page/` | the page: plain HTML, CSS and JavaScript modules |
| `web/example.py` | draws the example |
| `tests/drawings/` | fourteen drawings with the truth about each size, and the script that draws them |
| `web/tests/` | the tests; all pictures in them are made up |
| `web/vendor.py` | brings pdf.js and the font Arimo into the build |

[Pages](../.github/workflows/pages.yml) builds and tests the page in each pull request. From `main`, labs.craftydevs.org takes the built page by itself, usually within an hour, and the old address on github.io leads there ([why](decisions/13-moved.md)). What was decided and why: [the page](decisions/2-web-page.md), [reading CAD PDFs](decisions/6-read-cad-pdf.md), [pictures](decisions/29-picture-in-the-work.md), [what a camera wrote](decisions/36-camera-data.md).
