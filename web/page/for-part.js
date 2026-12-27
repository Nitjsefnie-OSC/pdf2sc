// What is still missing for a part, said before the person saves what was marked by hand (#31): a list of sizes is no part, and
// nobody should find that out in SolidCraft. Original code.

import { isFlatFile } from "./flat-file.js";
import { canReturn, isKept, returnFlat } from "./flat-page.js";
import { flags, isOpen } from "./judge.js";
import { showSave } from "./save.js";
import { $, app, ask, stopTask } from "./work.js";

// Why the picture gives no outline (flat.js), as far as a person can do something about it.
const WHY = {
  open: "it has a gap, or its edges are not drawn heavier than the other lines",
  alike: "its edges are not drawn heavier than the other lines",
  round: "it has a round edge or a round corner, or a circle that is not closed",
  rings: "a hole has another circle around it, such as a counterbore",
  inside: "edges are drawn inside of it",
  more: "there is more than one outline, so the part has another view",
  askew: "an edge is a little askew, and nobody can say whether it is meant to be level",
  turned: "the picture does not lie straight",
  "no scale": "the sizes do not agree about the scale",
};

const some = (n, one, more) => `${n} ${n === 1 ? one : more}`;

// {text, back}: `back` when the page has read an outline here and can ask for the rest by itself.
export function forPart({ drawing, dimensions }, outline, why = null) {
  const sizes = dimensions.filter((d) => d.kind !== "note" && d.value !== null);
  const marked = sizes.length ? `You have confirmed ${sizes.filter((d) => d.confirmed).length} of ${some(sizes.length, "size", "sizes")}.` : "You have no size yet.";
  if (isFlatFile({ drawing, dimensions })) {
    const all = sizes.every((d) => d.confirmed) ? "This work is a flat part, with its outline and its thickness: save it, and the plugin builds the part from the small file, when its sizes still add up." : `This work is a flat part, but the plugin builds it only when each size is confirmed. ${marked}`;
    return { back: outline, text: `${all} To change a size, press it in step 2.${outline ? " The list of the page would start again from the picture, without the answers that you saved." : ""}` };
  }
  if (outline) return { back: true, text: `For a part this is not enough. ${marked} A part needs the outline, a size for each of its corners, and how thick it is. The page has read the outline of this drawing and its sizes: go back to its list, and it asks only for what is missing.` };
  if (drawing.kind !== "pdf") return { back: false, text: `No part can be made from this file. ${marked} A part also needs the outline, and the page could not read one in this picture${WHY[why] ? `: ${WHY[why]}` : ""}. In SolidCraft the sizes can become parameters, and you draw the part with them.` };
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

function showForPart() {
  const { text, back } = forPart(app.work, canReturn(), app.result?.flat?.why);
  $("for-part").textContent = text;
  $("to-list").hidden = !back;
  $("to-list").classList.toggle("main", !isFlatFile(app.work));
}

export function showLast() {
  showSave();
  showForPart();
}

export function startForPart() {
  $("to-list").onclick = async () => {
    // Saved answers are not put into a new list: that is said before, and the person decides.
    if (isFlatFile(app.work) && !isKept() && !(await ask("The list starts again from the picture. Sizes that you corrected and the thickness are not taken over from your saved work: you look at each size again. Your file stays as it is.", "Start a new list"))) return;
    stopTask();
    returnFlat();
  };
  // The tick for the lines decides whether there can be a part.
  $("keep-lines").addEventListener("change", showForPart);
}
