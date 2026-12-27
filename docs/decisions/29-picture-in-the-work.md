## #29 - Pictures of every kind, and a saved work that holds its picture

**Decided.**
- **What the browser can show, the page opens**: PNG, JPEG, WebP, AVIF, GIF and BMP, and HEIC where the browser has it. The page brings no decoder of its own. It looks at the first bytes, not at the name. It reads the size from the file's header, so that a picture that is too large is refused before it is unpacked, and it measures again afterwards.
- **The work of a picture is saved with the picture in it**, as one file `.pdf2sc-work.json`. A pasted screenshot is in no other file, and would be lost. It is a wrapper: the file of dimensions as it is, and the picture's own bytes beside it ([format.md](../format.md)), since #36 without [what a camera wrote](36-camera-data.md).
- **The file of dimensions stays without the drawing** (#3). "Save only the sizes" gives it, for the plugin and for everybody who should not get the picture. After it, the page still asks before a pasted picture is lost.
- **The page says beside the button that the picture is in the file**, and that who has the file sees it.
- **`drawing.kind` has five more words within version 1**: `webp`, `gif`, `bmp`, `avif`, `heic`. All files from before stay right. A checker from before refuses the new words; the page and the plugin of this repository get them together.
- **The clipboard is read only when the person pastes**, with the keys or the button. Nothing is written to it.

**Why.** The first real use was a WebP file from a web page, and most drawings that people meet are pictures on a screen.

**Dropped.**
- The picture as a field in the file of dimensions: the plugin would have to read up to 43 MB for sizes that need a few kilobytes, and #3 says that the drawing is never in there.
- Turning each picture into a PNG and saving that: each browser writes other bytes, so the hash would no longer find the person's own file.
- The PDF in the saved work: it is a file on the person's computer already. The wrapper could hold it later.

**Cost to change.** Small: the wrapper has a version of its own, and one module reads and writes it.
