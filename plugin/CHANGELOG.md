# Changes of the SolidCraft plugin

The part of a version is also the text of its release. Before a version is tagged, its date takes the place of "not released".

## 0.1.0 - not released

The first version. It takes the file that the [web page](https://labs.craftydevs.org/pdf2sc/) saved from your drawing, and works in the open design of SolidCraft 0.68.0 or later.

**What it does**

- Shows the sizes of the file in a table, with what is doubtful or does not fit. Nothing in the design is changed yet.
- Makes the sizes that you confirmed and ticked named parameters. Open a changed file later, and it finds them again and changes only what you tick.
- Builds the part as one new body: plates, brackets, stepped blocks, blocks with ribs, and turned parts. It says before what it will build and what it assumes, such as the drill of a thread. Then it measures the part and compares it with the drawing.
- Builds a flat part from a picture too: one outline of straight edges with round holes that go through, when the page has read the outline and you have looked at each size and typed the thickness.
- Puts the tolerances onto the dimensions in the sketches, where there are such dimensions.
- One Undo takes all of it back.

**What it refuses, and says why**

- A size that nobody confirmed.
- Building from any other scan or picture: it needs the lines of a PDF from a CAD program. The sizes of a scan can become parameters.
- A place or a diameter without a size, sizes that do not add up, a hole without `THRU` or a depth, views from which the shape is not clear, a projection that nobody has named.
- Pockets, threads that do not go through, angles that are needed, a plate with one view only and no thickness.
- More than 200 dimensions in one file.

**What to know**

- **Sizes from a scan need a look at each one.** The page can misread them. Compare every size with its piece of the picture before you confirm it.
- Threads are not cut: the hole has the size of the drill. Notes on the drawing are not built.
- SolidCraft gives the plugin the right to read the whole folder that you choose, for that one run. The plugin opens only the file that you name. Or paste the text, then it can read no file.
- It was tested with SolidCraft's command line, not yet in its window.
- Its texts are in English.
