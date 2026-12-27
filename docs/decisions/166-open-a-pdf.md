# 166: A PDF opens in SolidCraft

**Status:** proposed in the pull request that adds this file.

## Where it stands

| Folder | What it is |
|---|---|
| `reader/` | the library that [Rust first](163-rust-first.md) asks for. It reads one page of a PDF: texts, lines, arcs, filled shapes. It knows nothing of SolidCraft. The rules for the sizes ([#167](https://github.com/mkinney/pdf2sc/issues/167)) go into it |
| `plugin/importer/` | a second SolidCraft plugin, `pdf2sc-open`: it writes a new design with the sheet as a picture and its lines as a sketch |

Both are in one Cargo workspace. `plugin/`, the plugin that is released, keeps its own lock file, so nothing in it changes.

**A second plugin, because SolidCraft asks for it:** "A runtime's entries are all commands, all importers or all exporters" ([plugins.md of 0.75.0](https://github.com/tangency-labs/solidcraft/blob/v0.75.0/docs/plugins.md), "One kind per plugin").

## What a person does not see is not read

The rule is that of `web/page/in-sight.js`: a text on a layer that is off, without paint, clipped away or beside the page is left out, and a text that is drawn twice is read once. When only a part of a text can be seen, or a layer goes by an expression, the text is marked `unsure`, and #167 must not call its size sure.

**Not covered:** white text on white paper, and text under a filled shape. The page does not see these either.

Until the page uses this library, the rule stands in two places. `web/tests/readers.mjs` compares the two on the test drawings in CI, and #167 is where the JavaScript goes.

## hayro, and its licences

[hayro](https://github.com/LaurenzV/hayro) reads and paints the PDF. It is all Rust, so it runs inside a plugin, and it is under MIT or Apache-2.0. What comes along with it asks for more than those two:

| Licence | For what |
|---|---|
| BSD-3-Clause | brotli's helpers; the fonts that stand in for missing ones (PDFium); the character maps (Adobe) |
| Zlib | foldhash |
| Unicode-3.0 | tables of characters |
| CC0-1.0 | color profiles |

None of them is copyleft. The first three ask that their notice comes along: it is in `plugin/importer/THIRD-PARTY.txt`, and `plugin/ci/notices.py` checks the crates in CI. The fonts, maps and profiles are not crates, so a person has to look at them again at each new version of hayro.

## Which way #168 should go

**Recommended: the importer itself builds the part.** One drop gives one design with the sheet, the parameters and the part.

- An importer has no commands, but it does not need them: it writes the whole design file, so sketches, features and parameters can stand in it.
- What to build is decided in `plugin/src/build`, which gives a plan and calls no command. Only the last step, which makes the features, needs a second form that writes them into the file. For that, the exports of the present plugin have to go behind a Cargo feature.
- The present plugin measures the part that it built. An importer can do so with `evaluate@0.2`: SolidCraft opens the file in a private session, and the importer measures there before it hands the design over. If the part does not fit the drawing, the design has only the sheet, and one sentence says why.
- "Never in a design that already holds something" holds by itself: an import is always a new design.

**What is not known yet:** whether `evaluate@0.2` can do each measurement that `plugin/src` makes today. #168 has to try that first. "Review first" also has no place in an importer that was found so far.

**Dropped:** the importer leaves the sizes in the design, and the present plugin builds from them. A person would need both plugins and one more click, and two versions would have to fit each other.

## Open: how it is released

"Install from URL" takes a repository only when its release has **exactly one** plugin `.zip` (same page, "Installing"). With two in one release, the installation that works today would stop. **So this pull request releases nothing.** The owner has to choose before the next release:

1. The importer gets a repository of its own for its releases. Both plugins can be installed and updated.
2. The importer becomes the one plugin of this repository. Who has `pdf2sc` 0.1.0 gets no update, because the id is another one, and the way over the web page's file ends or needs a new place.

The first one breaks nothing for anybody, so it is the recommendation.
