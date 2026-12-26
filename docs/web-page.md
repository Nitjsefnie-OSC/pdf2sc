# The web page

https://mkinney.github.io/pdf2sc/ opens an old shop drawing in your browser. You mark its dimensions and type their values; the page measures whether they fit the drawing. It does not read the drawing by itself yet. Nothing is uploaded.

1. **Drop your drawing**: a PDF, PNG or JPEG file up to 32 MB. Or try the example.
2. **Straighten and scale.** Turn the page upright. If it lies askew, press the two ends of a line that should be level or upright. Say millimeters or inches, then mark a long dimension and type its number: that is the scale.
3. **Mark the dimensions.** Choose length, diameter, radius, angle or note, press the places on the drawing, and type what it says: `120`, `3 7/16`, `Ø9`, `R5`, `45° 30'`. The page says when your number and your marks do not fit. Say so when you are not sure, cannot read a number, or miss a size on the drawing. A press on a row shows its place, a press on a mark shows its row.
4. **Save.** Your work is a small file ([the format](format.md)) without the drawing in it; keep the two together. To go on later, drop both. You can also save a picture of the marked drawing.

| | Mouse | Fingers | Keys, when the drawing has the focus |
|---|---|---|---|
| Set a point, choose a mark | click | tap | arrows move a cross (with Shift: small steps), Enter |
| Move a point | drag it | drag it, with a magnifier | not yet: delete the dimension and mark it again |
| Zoom | wheel | two fingers | `+`, `-`, `0` shows all |
| Move the drawing | drag | one finger | the arrows, at the edge |
| Stop, or one point back | Cancel | Cancel | Escape, Backspace |

What the page cannot open: more than 100 pages, pictures over 64 million pixels, a PDF with a password, TIFF. A part of a PDF that is damaged or too large is left out, and the page says so.

## Build and test

Needs Python 3 and Node 22; the browser tests need Chrome and never open a window. The build downloads pdf.js once and checks it against a checksum.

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
| `web/vendor.py` | brings pdf.js into the build |

[Pages](../.github/workflows/pages.yml) builds and tests the page in each pull request and deploys it from `main`. What was decided and why: [decisions/2-web-page.md](decisions/2-web-page.md).
