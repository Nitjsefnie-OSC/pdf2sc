# 189: The page saves a SolidCraft file

**Status:** proposed in the pull request that adds this file, for [#189](https://github.com/mkinney/pdf2sc/issues/189).

The person drops a PDF, answers what is missing, presses **Save for SolidCraft** and opens the file. No plugin is needed.

## What is accepted without a person's look

The same as when SolidCraft opens the PDF itself ([168](168-pdf-to-part.md#what-is-accepted-without-a-persons-look)): the sizes that the page has read make the part before anybody has confirmed them. What stands in for the look:

| What | What happens |
|---|---|
| a size that nobody has confirmed | its parameter begins with "not checked yet", and the page says it beside the button |
| a size with a doubt (`judge.js`) | its parameter begins with "check this:" and the reason. The page lists it, and a press opens it |
| a hole without a word about its depth, on a part with one view | it goes through, the page says so, and its size is marked "check this:". One view cannot show more, and with two views it stays a question |
| what the drawing does not say, and what is not in the part | a list on the page, closed at first |

**What is asked, one question at a time:** the unit, when nothing on the drawing names it; the thickness of a part with one view; how the views stand, when it makes a difference; whether a hole goes through; a place that no size gives, with a line on the drawing from where to where, and what its lines measure.

**What is drawn in the middle** is asked too, with one press. [90](90-what-follows.md) says that to look centered is nothing, and that stays: only the "yes" of the person puts the word `CENTERED` beside the size.

The person's answers are ordinary sizes and words of the work. They stand in the list, can be changed there, and are in the `.json` file as well.

## One set of rules

What a part is, and which question is missing, is decided in `plugin/src/build` and `plugin/page/src/make.rs`. The page writes the answer into the work and asks again. The new crate `plugin/save` turns the plan into a file: it has no rule of its own, and a command line tool ([#138](https://github.com/mkinney/pdf2sc/issues/138)) can use it.

It uses the modules of the importer that make parameters, sketches and features out of a plan, by their path (`#[path]`), so there is one copy of them. A crate for both would be cleaner. It would have meant moving files that other pull requests change at the same time, so it is left for later.

## How the part is looked at

The plugin compares pictures of the finished part with the drawing, and the importer asks SolidCraft to build it. A web page has neither. What takes their place:

1. **The plan against the drawing**, on each save, as in the importer ([168](168-pdf-to-part.md#how-the-part-is-looked-at)): which edges each view would show, compared with the lines of the sheet. When that fails there is no file.
2. **SolidCraft against the plan**, only in CI: [test_saved.py](../../tools/roundtrip/test_saved.py) opens the files that a browser saved, and compares volume, box and holes with school arithmetic. It changes each size, and saves the design again.

So a mistake of SolidCraft on one certain part would show only when the person opens it.

## The drawing in the file

It is a picture in the design, named `Original drawing (does not change)`, **hidden from the start**, and above its frame stands that it does not follow the part. That is the maintainer's decision for both ways ([a finished part comes alone](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8142565239), [the words on the sheet](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8142473969)). Whoever gets the file can see the drawing. The page says so after the save, and the name of the drawing's file is in it.

## The format

The page writes the format of SolidCraft 0.75.0, `solidcraft/104`: a ZIP with `container.json`, `document.json` and the picture. SolidCraft raises the number with its releases and rewrites older designs when it opens them. The steps from 99 to 104 are about things that we do not write (lofts, sheet metal, split faces and the like). So a newer SolidCraft should open our file, and an older one says that it needs an update.

"Should" is not a proof, so test_saved.py opens our files with the version that CI installs. When that version is raised and cannot open them, the test fails; when it writes a newer number, the test says so.

Only the names and the meaning of the fields come from SolidCraft's source (Apache-2.0). No code of it is in here. The ZIP is written without compression by a few lines of our own: PNG is compressed already, and the rest is a few kilobytes.

## Left out

- A picture of a flat part has its own list, and still saves the `.json` file for the plugin. Scans have no lines, so no part comes from them.
- A diameter that no size gives, and the views of one part out of several, are not asked yet: the page says why there is no part.
- Tolerances stand in the comments of the parameters, as with the importer.
