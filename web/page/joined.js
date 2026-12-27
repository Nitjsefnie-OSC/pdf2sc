// Whether a saved work and the drawing that is opened with it belong together (#2, #7). Original code.

import { QUESTION } from "./other-drawing.js";
import { ask } from "./work.js";

// A work and a drawing belong together when the drawing's hash is the same. Otherwise the person decides. Returns
// "same", "other" (the person wants it on this one), or null. The work itself stays as it is.
export async function join(work, info, page, { inside, sum }) {
  const { drawing } = work;
  const { width, height, unit, of } = drawing.page;
  // The picture in a saved work is not the person's file byte by byte, and has a hash of its own (#36).
  const same = (sum ?? drawing.sha256) === info.sha256;
  if (!same && inside) throw new Error("Your saved work is damaged: the picture in it is not the one that its marks were made on.");
  if (unit !== page.unit || Math.abs(width - page.width) > 1 || Math.abs(height - page.height) > 1 || (same && (of !== info.pages || drawing.kind !== info.kind))) {
    throw new Error(same ? "Your saved work is damaged: it names this drawing, but another page size, unit or number of pages. Its marks cannot be trusted."
      : "This is not the drawing that your work was made on: its page has another size. Drop the right drawing.");
  }
  if (same) return "same";
  return (await ask(QUESTION, "Use it anyway")) ? "other" : null;
}
