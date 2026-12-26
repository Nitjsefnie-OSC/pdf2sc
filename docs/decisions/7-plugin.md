## #7 - The first plugin: sizes become parameters

**Proposed** in the pull request that adds this file.
- **What is taken without a look.** Nothing. A tick is set at the start only for a size that a person has confirmed, that is not doubtful and that is new in the design. A size that is not confirmed cannot be ticked at all.
- **Text against number.** The expression keeps the text (`3 7/16 in`) only when it reads as the value. When it reads as another number, the size is not taken. When it is no plain number (`1.5 THK`), the value is taken and the table says so.
- **A mark in the comment.** `[pdf2sc d1 1a2b3c4d5e6f: ...]` holds the id of the dimension and the first 12 characters of the drawing's hash. By it a second run finds the parameter. Text that a person writes around it stays. Later versions depend on this form.
- **Never changed:** a parameter without such a mark. One with the mark of another drawing is changed only after a tick.
- **Rights.** Three commands (`parameters.list`, `parameters.add`, `parameters.change`) and no command group. The folder is read with SolidCraft's right for one run, which it does not store. Pasted text needs no right to files.
- **SolidCraft's interface.** `plugin/wit/plugin.wit` holds the parts that we call, from SolidCraft (Apache-2.0), with their source. Its guide for plugin authors says to copy it.

**Not possible in SolidCraft 0.68.0.**
- A plugin that works in the open design cannot ask for one file, only for a folder. An importer gets one file, but opens it as a new design and cannot change the open one. So AGENTS.md, "sees only the file that is opened", holds for what the plugin opens, not for what SolidCraft would let it read in that run.
- It cannot list the folder either, so the person types the file's name.
- A parameter has no field for a tolerance. It goes into the comment.
- The table's cells cannot be edited, and it has no boxes to tick. So a double-click ticks, and a form changes the name.

**Dropped.**
- A folder that is approved at installation: a right that stays, for a file that is needed once.
- Keeping the sizes in the design: each tick would be a step in its undo history.
- `width_1` for a length without a name: from the file, a width cannot be told from a height.
- Updating by name alone: a parameter that a person made could be overwritten.

**Cost to change.** The form of the mark: a reader for the old one. The rest: small.
