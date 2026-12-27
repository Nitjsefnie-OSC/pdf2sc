// What is still missing for a part, said before the person saves what was marked by hand (#31): a list of sizes is no part, and
// nobody should find that out in SolidCraft. Original code.

import { canReturn } from "./flat-page.js";
import { flags, isOpen } from "./judge.js";
import { $, app } from "./work.js";

const some = (n, one, more) => `${n} ${n === 1 ? one : more}`;

// {text, back}: `back` when the page has read an outline here and can ask for the rest by itself.
export function forPart({ drawing, dimensions }, outline) {
  const sizes = dimensions.filter((d) => d.kind !== "note" && d.value !== null);
  const marked = sizes.length ? `You have confirmed ${sizes.filter((d) => d.confirmed).length} of ${some(sizes.length, "size", "sizes")}.` : "You have no size yet.";
  if (outline) return { back: true, text: `For a part this is not enough. ${marked} A part needs the outline, a size for each of its corners, and how thick it is. The page has read the outline of this drawing and its sizes: go back to its list, and it asks only for what is missing.` };
  if (drawing.kind !== "pdf") return { back: false, text: `No part can be made from this file. ${marked} A part also needs the outline, and the page could not read one in this picture. In SolidCraft the sizes can become parameters, and you draw the part with them.` };
  if (!drawing.lines) return { back: false, text: `No part can be made from this file, because the lines of the drawing are not in it. ${marked} In SolidCraft the sizes can become parameters, and you draw the part with them.` };
  const open = dimensions.filter((d) => isOpen(flags(d, drawing))).length;
  const lacks = [
    sizes.length ? null : "the sizes",
    drawing.unit ? null : "millimeters or inches (step 1)",
    open ? `an answer to ${some(open, "size that is", "sizes that are")} open, as listed above` : null,
    drawing.projection ? null : "where the view from above stands, if there is one (step 1)",
  ].filter(Boolean);
  return { back: false, text: `${lacks.length ? `Still missing for a part: ${lacks.join("; ")}.` : "For a part the page misses nothing that it knows of."} ${marked} Whether each edge has its size, the plugin says before it builds.` };
}

export function showForPart() {
  const { text, back } = forPart(app.work, canReturn());
  $("for-part").textContent = text;
  $("to-list").hidden = !back;
}
