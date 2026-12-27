# pdf2sc: from an old shop drawing to a SolidCraft part

You have a drawing on paper or as a scan, and you want the part in [SolidCraft](https://solidcraft.io) with sizes that you can change. pdf2sc is meant to read the drawing, show you every dimension that it found, let you correct them, and then build the part.

**[Try the web page](https://labs.craftydevs.org/pdf2sc/)**: drop a drawing. The page reads the sizes of a PDF from a CAD program by itself, and you confirm each one ([how](docs/reading.md)). On a scan it finds printed sizes too, but it can misread them: you compare each one with its piece of the picture and mark what is missing. Nothing is uploaded ([more](docs/web-page.md)).

[![The page with a drawing of a plate: seven sizes are read and marked, none is confirmed yet](docs/page.png)](https://labs.craftydevs.org/pdf2sc/)

**This is the start. There is no program to download.** On scans that we made from our own clean drawings, about nine of ten sizes are read right, and each wrong one was marked. On two real sheets from a US Navy book, with small letters made by hand, it is poor: 6 of 32 sizes were right ([all numbers](docs/decisions/5-scans.md)). It cannot read handwriting.

How well the page reads clean CAD drawings is [measured](docs/results.md), on one style of drawing and simple parts: nearly every size is read right there. Whether a part can be built again from those sizes is measured too, with a builder that rather refuses than guesses. It refuses most shapes that are more than a profile, a plate or a shaft.

The [plugin for SolidCraft](docs/plugin.md) makes the sizes that you confirmed on the page named parameters of your design, and builds simple plates, brackets and turned parts from them. It says before what it will build, and refuses what it does not understand. It has no release yet: [how to try it](docs/plugin.md#install-update-remove).

## What it should do

1. Take a scan or a PDF of a drawing of **one part** with two or three views.
2. Show **what it read**: each dimension, marked on the drawing, how sure it is, and what is missing or does not add up.
3. **You** confirm or correct. Nothing is built from a guess that you did not see.
4. Write a SolidCraft design with plain names for the sizes, so that you can change them later.

It starts with plates, brackets and turned parts. Whole machines, free curves and hand sketches are not the goal.

## Where it was tested

By programs, without a window, on 2026-12-27 and again with each change:

| | Tested with | How |
|---|---|---|
| Plugin | SolidCraft 0.68.0 and 0.74.0 on Linux (Ubuntu 26.04) | all tests |
| Plugin | SolidCraft 0.74.0 on Windows (Server 2025) and macOS 26 (Apple silicon) | installed, used, removed; one part is built and is the same as on Linux |
| Page | Chrome 159 | all tests |
| Page | Firefox 162 and WebKit 27.2, the engine of Safari, on Linux, as large as a desktop and as a phone | a drawing is opened, read, confirmed, saved and opened again; one scan, as large as a desktop only |

Not tested: the window of SolidCraft, Safari itself, a real phone, Windows 11, a Mac with an Intel processor.

## Is your PDF from a CAD program?

Then its lines and texts are still in the file, and the page can read the sizes. If you only need the lines, you may not need this: the free plugin [PDF to DXF for SolidCraft](https://github.com/NorthwestNosmo/solidcraft-pdf-to-dxf) opens such a drawing as a sketch in true size. It is not ours, and pdf2sc does not repeat it.

## Rules

Built clean room: no code, files or output of other CAD programs, and only drawings that may be shared ([AGENTS.md](AGENTS.md)). Independent of Tangency Labs, the makers of SolidCraft. Licence: Apache-2.0.

Ideas, or a drawing in the public domain that would make a good test? [Open an issue](https://github.com/mkinney/pdf2sc/issues). Please attach only drawings that you may share.
