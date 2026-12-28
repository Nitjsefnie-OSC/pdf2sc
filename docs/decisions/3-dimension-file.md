## #3 - The file between reading and building

**Decided.**
- **One JSON file, version 1**, for the page, the readers and the builder: [format.md](../format.md), a schema, a checker and three examples. Other programs will depend on it.
- **Strict.** An unknown field is an error, and a new field means a new version with a new schema. A misspelled field must not pass in silence: it could be a doubt that nobody sees.
- **Places before turning**, in the units of the drawing's own page. They stay right when somebody turns the page again, and any program can find them without our page.
- **`confirmed` is a field of its own**, apart from `doubtful` and `confidence`. A program can be sure and wrong; only a person confirms.
- **The text beside the value.** A value without the text that it was read from is refused.
- **The hash is always in the file, because the page finds the right drawing again by it; the file name only when the person wants it.** The page says so beside the button that saves. The hash does not show what is on the drawing. But who already has the same drawing can recognize it by the hash.
- **The saved file itself is called after the drawing** ([#188](https://github.com/mkinney/pdf2sc/issues/188)): `plate.pdf` gives `plate.pdf2sc.json`. When each file was called `drawing`, nobody could tell two of them apart. So the name can be seen by whoever gets the file, also when it is not written into it. The page says so there, and a file can be given another name. A name of more than 120 bytes is cut: with one that is too long for the system the browser saves nothing.
- **No names of people** in it.

**Why.** Reading and building are separate steps, so that a mistake in one can be told from a mistake in the other, and a person stands between them.

**Dropped.**
- What the marks measure and whether it fits: both follow from the places and the scale. Stored, they could contradict them.
- A library for JSON Schema in the page: the checker knows only the words that our schema uses, and stops at any other.

**Proposed with #7: the optional field `key` within version 1**, an exception to "a new field means a new version". The SolidCraft plugin took a new dimension for a deleted one, because the page uses an `id` again. The key is random and says nothing about the drawing or the person. A version 2 would have made every saved work ask for a newer reader, and no other program reads version 1 yet.

**Cost to change.** Before the first reader exists: small. After that, each version needs a reader for the older ones.
