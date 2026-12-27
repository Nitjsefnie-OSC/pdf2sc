## #6 - The page reads CAD PDFs by itself

**Decided.**
- **Text and lines, no AI.** The page takes the texts and lines that pdf.js finds in the file, in the worker that already draws the page, under the same security policy: no request. What it reads and how: [reading.md](../reading.md).
- **Proposals only.** What is read is saved with `read_by: reader`, its confidence and `confirmed: false` ([format](../format.md), unchanged). The program never sets `confirmed`.
- **"Confirm all that fit".** One press can confirm many sizes, but only after a question that lists their values, and only sizes that are joined to a line, fit its length, are 80 percent sure or more, are not for reference, and have nothing else open. The question lists count, tolerance and words too. A number can fit and still be wrong, and the question says so.
- **A look of its own.** A size with something beside it that can change its meaning (a fit, `MAX`, `TYP`, a tolerance that stood apart, any text near it that was not taken in full) is never confirmed together with others, however well it fits.
- **Nothing goes in silence.** This is a rule about places, not a list of known words: a text near a size that was not taken in full makes the size doubtful, whatever it says. The price is that more sizes need a look of their own. A check over the whole page then accounts for each text, and the number of those not taken is always in sight. Words beside a number are kept in `name`, in the letters of the drawing. What belongs to no size is listed: loose tolerances, lines without a number, comments in the PDF.
- **The scale** is set without a question only when the title block and at least two lengths say the same within 2 percent, and the unit is written on the drawing. In every other case the person is asked.
- **A narrow margin.** Lines of a CAD program are exact, so a size that was read counts as fitting only within 1 percent or 1.2 points of the page, whichever is more. The wider margin of [#2](2-web-page.md) is for marks that a hand sets.
- **Hidden text is not read**: a layer that is off, and the invisible text that scanners put under a picture, which is a guess of another program. Only the hidden text itself is left out, never a visible one at its place. When the page cannot tell the two apart, it keeps the text, says so, and makes the size doubtful.
- **Caps.** 6000 texts, 60 000 lines, 20 seconds. Beyond that the page says that it did not read the drawing, and all works by hand.
- **A saved work gets nothing added** when it is opened again: a size that the person deleted stays deleted.

The 80 percent, the lowering of the confidence for each doubt, and all margins are choices of ours, not from a standard, and no measured chance.

**Why.** For such a PDF, reading the file is exact where recognizing a picture is a guess. It is small, runs in each browser, and can be tested by numbers.

**Dropped.**
- Setting the scale from the title block alone: many pages are printed "to fit", and then each length is wrong.
- Leaving out numbers that belong to no line: a missed size is worse than one more look.
- New fields in the format for hints and places of texts: they are found again when the drawing is opened.

**Known gaps.** Our test drawings and the reader have one author. A drawing in a style that nobody tried can be read wrong; the measure against the line then catches a wrong length, but not a wrong tolerance or count. A tolerance that stands farther from its size than 3 letter heights is only in the list and its number, not at the size.

**Cost to change.** The reader is twelve modules without a tie to the page: `readPage(content, page)` in `web/page/read.js` gives plain data. Another reader, also one for scans, can give the same.
