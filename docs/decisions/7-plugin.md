## #7 - The first plugin: sizes become parameters

**Proposed** in the pull request that adds this file.
- **What is taken without a look.** Nothing. A tick is set at the start only for a size that a person has confirmed, that is new in the design and that has no open question. Open is: doubtful, does not fit its marks, a text that is no plain number or can mean two things, a name that the design has from another mark. A size that is not confirmed cannot be ticked at all.
- **Fit.** The file does not say whether a number fits its marks (decision 3), so the plugin measures it again, with the margins of the page. What does not fit is said in the table and in the comment.
- **Text against number.** The expression keeps the text (`3 7/16 in`) only when it reads as the value. When it reads as another number, the size is not taken. When it is no plain number (`1.5 THK`) or can mean two things (`1,250`), the value can be taken after a tick, and the table says why.
- **A mark in the comment.** `[pdf2sc #5b0c9e2f7a41d836 1a2b3c4d5e6f p1: ...]` holds the key of the dimension ([format.md](../format.md)), the first 12 characters of the drawing's hash and the page. Behind the colon stands what the person should know; `[` and `]` in it become `(` and `)`. Only all three together prove that a parameter was made from this size. Text that a person writes around it stays. Later versions depend on this form.
- **A file without keys** gives a mark with the id in the place of the key (`d1`). The page uses an id again, so this proves nothing: the table shows both names, and the person ticks "the same size" or gives the new one a name.
- **Never changed:** a parameter without such a mark. One with the mark of another drawing, page or dimension is changed only after a tick, and the table says where it is from.
- **A new name leaves the tick as it was.** It is no second look at the number. A tick to change another parameter ends with it.
- **Rights.** Three commands (`parameters.list`, `parameters.add`, `parameters.change`) and no command group. The folder is read with SolidCraft's right for one run, which it does not store. Pasted text needs no right to files.
- **SolidCraft's interface.** `plugin/wit/plugin.wit` holds the parts that we call, from SolidCraft (Apache-2.0), with their source. Its guide for plugin authors says to copy it.

**Not possible in SolidCraft 0.68.0.**
- A plugin that works in the open design cannot ask for one file, only for a folder. An importer gets one file, but opens it as a new design and cannot change the open one. So the plugin may read the chosen folder for one run, opens only the named file in it, and says so. AGENTS.md has this rule.
- It cannot list the folder either, so the person types the file's name.
- A parameter has no field for a tolerance. It goes into the comment, and since #57 also onto a dimension of the part ([how](57-tolerances.md)).
- The table's cells cannot be edited, and it has no boxes to tick. So a double-click ticks, and a form changes the name.

**Dropped.**
- A folder that is approved at installation: a right that stays, for a file that is needed once.
- Keeping the sizes in the design: each tick would be a step in its undo history.
- `width_1` for a length without a name: from the file, a width cannot be told from a height.
- Id and hash alone as the mark: a deleted dimension leaves its id to the next one, and each page begins at `d1` again.
- A name for the file filled in by the form: with a second download beside it, it opened the old file.
- Updating by name alone: a parameter that a person made could be overwritten.

**Cost to change.** The form of the mark: a reader for the old one. The rest: small.
