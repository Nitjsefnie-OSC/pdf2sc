// Whether this becomes a part, said before the person saves (#31, #152): nobody should find that out in SolidCraft. What can be
// built is only for the rules of the plugin to say (rules.js); here stands what the page knows about its own steps. Original code.

import { isFlatFile } from "./thickness.js";
import { canReturn, returnFlat } from "./flat-page.js";
import { askRules, inWords } from "./rules.js";
import { savable } from "./savable.js";
import { lacksFor, openSize, showSave } from "./save.js";
import schemas from "./schema.js";
import { $, app } from "./work.js";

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

const NOT_YET = " The plugin 0.1.0 cannot build a part from a picture yet, only the version after it, which is not released."; // as in index.html
const NO_LINES = "no lines of the drawing in the file"; // as the plugin names it
const some = (n, one, more) => `${n} ${n === 1 ? one : more}`;

// {text, back}, or null when the rules of the plugin have the answer. `back`: the page has read an outline here and can ask for
// the rest by itself.
export function forPart({ drawing, dimensions }, outline, why = null) {
  if (drawing.lines) return null; // also a flat part that was saved before
  const sizes = dimensions.filter((d) => d.kind !== "note" && d.value !== null);
  const marked = sizes.length ? `You have confirmed ${sizes.filter((d) => d.confirmed).length} of ${some(sizes.length, "size", "sizes")}.` : "You have no size yet.";
  if (outline) return { back: true, text: `For a part this is not enough. ${marked} A part needs the outline, a size for each of its corners, and how thick it is. The page has read the outline of this drawing and its sizes: go back to its list, and it asks only for what is missing.` };
  if (drawing.kind === "pdf") return null;
  return { back: false, text: `No part can be made from this file. ${marked} A part also needs the outline, and the page could not read one in this picture${WHY[why] ? `: ${WHY[why]}` : ""}. In SolidCraft the sizes can become parameters, and you draw the part with them.` };
}

let turn = 0; // an answer to an older question changes nothing

function put({ text, good = false, known = false, size, back = false }) {
  $("for-part").textContent = text;
  $("for-part").classList.toggle("good", good);
  $("for-part-note").hidden = !known;
  $("to-list").hidden = !back;
  $("to-list").classList.toggle("main", !isFlatFile(app.work));
  $("to-size").hidden = size === undefined;
  $("to-size").textContent = `Go to size ${size + 1}`;
  $("to-size").onclick = () => openSize(app.work.dimensions[size].id);
}

async function showForPart() {
  turn += 1;
  const mine = turn;
  const outline = canReturn();
  const own = forPart(app.work, outline, app.result?.flat?.why);
  if (own) return put(own);
  const flat = isFlatFile(app.work);
  put({ text: "Looking whether the SolidCraft plugin can build this part...", back: flat && outline });
  const answer = await askRules(savable(app.work, schemas).text);
  if (mine !== turn || answer === undefined) return undefined;
  if (answer?.rule === NO_LINES && $("keep-lines").disabled) answer.advice = "The page found none that it can use.";
  const said = inWords(answer);
  lacksFor(answer?.state === "cannot" && !answer.open);
  const more = flat ? ` To change a size, press it in step 2.${outline ? " The list of the page would start again from the picture, without the answers that you saved." : ""}` : "";
  return put({ ...said, text: said.text + (flat && said.known ? NOT_YET : "") + more, back: flat && outline });
}

export function showLast() {
  showSave();
  showForPart();
}

export function startForPart() {
  $("to-list").onclick = returnFlat;
  // The tick for the lines decides whether there can be a part.
  $("keep-lines").addEventListener("change", showForPart);
}
