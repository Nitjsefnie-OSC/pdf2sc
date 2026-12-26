## #3 - The file between reading and building

**Decided.**
- **One JSON file, version 1**, for the page, the readers and the builder: [format.md](../format.md), a schema, a checker and three examples. Other programs will depend on it.
- **Strict.** An unknown field is an error, and a new field means a new version with a new schema. A misspelled field must not pass in silence: it could be a doubt that nobody sees.
- **Places before turning**, in the units of the drawing's own page. They stay right when somebody turns the page again, and any program can find them without our page.
- **`confirmed` is a field of its own**, apart from `doubtful` and `confidence`. A program can be sure and wrong; only a person confirms.
- **The text beside the value.** A value without the text that it was read from is refused.
- **The hash is always in the file, the file name only when the person wants it.** Issue #3 can also be read so that both are a choice. The hash is needed to say that a work and a drawing belong together, and does not show what is on the drawing. But who already has the same drawing can recognize it by the hash.
- **No names of people** in it.

**Why.** Reading and building are separate steps, so that a mistake in one can be told from a mistake in the other, and a person stands between them.

**Dropped.**
- What the marks measure and whether it fits: both follow from the places and the scale. Stored, they could contradict them.
- A library for JSON Schema in the page: the checker knows only the words that our schema uses, and stops at any other.

**Cost to change.** Before the first reader exists: small. After that, each version needs a reader for the older ones.
