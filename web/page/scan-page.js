// What the page says and shows about a scan that it has read (#6): the piece of the picture beside each number, that each
// one needs a look, what the page cannot do, and the scale as a question. It confirms nothing. Original code.

import * as engine from "./engine.js";
import { app, say } from "./work.js";

export const SCAN_READER = "pdf2sc scan reader";
export const fromScan = (d) => d.read_by.who === "reader" && Boolean(d.read_by.name?.startsWith(SCAN_READER));

// Reads the page as a picture when it holds no text of its own. It never stops the person: without it all works by hand.
export async function orScan(result, going = () => true) {
  if (!["scan", "picture", "no text"].includes(result.state) && !result.picture) return result;
  if (going()) say("This is a scan or a picture. The page reads it now, on your computer. That can take a minute.");
  const read = await engine.readScan().catch((e) => ({ state: "failed", why: e.message, sizes: [], others: [], tell: [] }));
  if (read.state === "read" && read.sizes.length) return read;
  return { ...result, state: "read", sizes: [], others: read.others, tell: [], unit: null, turn: 0, scale: { state: "none" }, scan: true, flat: read.flat ?? null, none: read.state, why: read.why };
}

const NONE = {
  "no letters": "found no letters in it that it can read",
  read: "found no size in it",
  "too much": "found far more in it than a drawing of one part, so it was not read",
};
const LIMIT = "What the page cannot do on a scan: read handwriting, letters under about 2 mm at 300 dpi, tolerance frames and surface signs, or straighten a photo that was not taken from straight above. In a small screenshot more numbers are missing or wrong. A letter that touches a line is often lost. So look over the whole drawing for sizes that are not in the list.";

const WORDS = { mm: "millimeters", inch: "inches" };

// The words over step 1 and its answers, as in proposals.js: [text, [[which, words]]].
export function askScan({ result }, begin, paper) {
  if (!result.sizes.length) return [`This is a scan or a picture. The page ${NONE[result.none] ?? "could not read it"}.${result.why ? ` ${result.why}` : ""} Mark the sizes by hand, as below.`, []];
  const { said, fit, of, state, perPoint } = result.scale;
  const unit = result.scale.unit ?? result.unit;
  const start = `${begin} A scan can be misread: compare each number with its piece of the picture.`;
  if (app.work.drawing.scale) return [`${start} The scale is set.`, []];
  const title = said ? `The title block seems to say ${said.text}. ` : "";
  const inUnit = unit ? ` The unit seems to be ${WORDS[unit]}.` : "";
  const words = ["words", `Use ${said?.text}${unit ? `, in ${WORDS[unit]}` : ""}`];
  if (perPoint && state !== "words") {
    const known = state === "differ" ? [words] : [];
    return [`${start} ${title}${fit} of ${of} lengths agree with each other${state === "differ" ? `, but not with that${paper}` : paper}.${inUnit} Is that right?`, [["lines", `Set the scale from the lengths${unit ? `, in ${WORDS[unit]}` : ""}`], ...known]];
  }
  if (state === "words") return [`${start} ${title}No line could check it.${inUnit} Use it?`, [words]];
  return [`${start} No scale was found: mark a known length below.${inUnit}`, []];
}

export const limits = (result) => (result.scan && result.sizes.length ? [LIMIT] : []);

// The piece of the scan where a size was read, or null. `large`: in the form.
export function pieceOf(id, large = false) {
  const piece = app.reading?.pieces.get(id);
  return piece ? canvasOf(piece, large) : null;
}

export function canvasOf(piece, large = false) {
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [piece.w, piece.h];
  canvas.className = large ? "piece large" : "piece";
  canvas.setAttribute("role", "img");
  canvas.setAttribute("aria-label", "The piece of the scan where this was read");
  const image = new ImageData(piece.w, piece.h);
  piece.g.forEach((v, i) => image.data.set([v, v, v, 255], 4 * i));
  canvas.getContext("2d").putImageData(image, 0, 0);
  return canvas;
}

export const doubtOf = (d) => `Read from a scan: ${d.text ?? "nothing that is a number"}. Compare each digit, the decimal point and what stands beside it with the picture.`;
