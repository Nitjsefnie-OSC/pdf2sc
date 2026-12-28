// A saved work that the person uses on another drawing than the one that it was made on, such as the next revision
// (#7). Only the list of sizes goes over, and none of them is confirmed there. Everything that says something about
// the drawing itself comes from the one that is open now, or is open again. Original code.

import { giveScale, giveUnit } from "./filled-in.js";
import { fillGeneral } from "./general.js";
import { onto } from "./geometry.js";
import { propose, short, turnOf } from "./proposals.js";
import { fillTitle } from "./title-block.js";
import { WORDS } from "./unit.js";
import { app, newWork } from "./work.js";

export const QUESTION = "This is another drawing than the one that your work was made on: perhaps a new revision, or the same drawing saved again. You can use your sizes on it, but the marks may stand in wrong places, and no size stays confirmed until you have looked at it on this drawing. The unit, the scale, the projection, the title block and the lines of the old drawing are not taken over. Use it anyway?";

const ABOVE = { third: "above the front view (third-angle projection)", first: "below the front view (first-angle projection)" };
const BLOCK = { part_name: "name of the part", drawing_number: "number of the drawing", revision: "revision", material: "material", scale: "scale" };
const GONE = "From your saved work. The page does not find it on this drawing: is it still there?";
const UNREAD = "It was read on another drawing. Is it on this one too, and at this place?";
const BY_HAND = "You marked it on another drawing. Is it on this one too, and at this place?";

// What has changed, one sentence for each: nothing is taken away in silence. `kept`: of a typed thickness (setUnit).
function changes(old, now, read, kept) {
  const out = [];
  if (old.projection !== now.projection) {
    const before = old.projection ? `In your work the view from above stood ${ABOVE[old.projection]}.` : "Your work did not say where the view from above stands.";
    out.push(`${before} ${now.projection ? `This drawing says: ${ABOVE[now.projection]}.` : "This drawing does not say it: choose it below, if you want the part built."}`);
  }
  if (old.unit && (old.unit !== now.unit || now.unit_from !== "drawing")) {
    const unit = WORDS[now.unit];
    const rest = old.unit === now.unit ? "" : ` Your numbers stay as they are, and now count as ${unit}.${kept}`;
    out.push(now.unit_from === "drawing" ? `Your work was in ${WORDS[old.unit]}, and this drawing is in ${unit}.${rest}`
      : `Your work was in ${WORDS[old.unit]}. This drawing does not settle its unit: ${unit} are filled in, please check that below.${rest}`);
  }
  if (old.scale && !now.scale) out.push("The scale of your work was that of the other drawing: set the scale again below.");
  if (Math.abs(old.turn - now.turn) > 0.05) out.push(`Your work was turned by ${old.turn} degrees, and this drawing is turned by ${now.turn}. Look whether it is upright.`);
  const block = Object.entries(BLOCK).filter(([key]) => old.title_block[key] && old.title_block[key] !== now.title_block[key]).map(([key, name]) => `${name} ${old.title_block[key]}`);
  if (block.length) out.push(`Your work had this from the title block of the other drawing: ${block.join(", ")}. It is taken out: look in step 2 at what this one says.`);
  const { general_tolerance: before } = old;
  if (before && before.text !== now.general_tolerance?.text) out.push(`Your work had the general tolerance ${before.text}. It is taken out: look in step 2 at what this drawing says.`);
  if (!old.lines && read.lines) out.push("Your work held no lines of the drawing, so those of this one are not written into the file either. You can change that in step 3.");
  return out;
}

// The work on the drawing that is open now: a new object, the saved one stays as it is. `info`, `page`: what the worker
// says of the drawing, `result`: what was read from it. It becomes app.reading, with what has changed in `moved`.
export function onOther(saved, info, page, result) {
  const old = saved.drawing;
  const work = structuredClone(saved);
  const { drawing } = newWork(info, old.page.number, page);
  const read = result.state === "read" && !result.none;
  const said = read && !result.scan ? result.scale.said : null; // that of a scan only when the person takes it
  Object.assign(drawing, {
    turn: read ? turnOf(result) : 0,
    projection: result.projection ?? null,
    lines: old.lines ? (result.lines ?? null) : null, // who had taken them out keeps them out
    title_block: { ...drawing.title_block, scale: said ? short(said.text) : null },
    // Their names go on; where they stand is another matter.
    views: work.drawing.views.map((v) => ({ ...v, box: null, lines_up_with: [] })),
  });
  work.drawing = drawing;
  if (read) fillTitle(work, result);
  const kept = giveUnit(work, result); // with its reason, as for a new drawing: what the old one said does not count
  if (read) fillGeneral(work, result);
  for (const d of work.dimensions) {
    d.confirmed = false;
    d.points = d.points.map((p) => (p[0] > drawing.page.width || p[1] > drawing.page.height ? onto(p, drawing.page) : p)); // it may be up to one point smaller
  }
  const moved = [];
  propose(work, result, false, moved);
  const { hints, looks, differ } = app.reading;
  let gone = 0;
  for (const d of work.dimensions) {
    if (hints.has(d.id)) continue;
    const reader = d.read_by.who === "reader";
    if (reader) gone += 1;
    hints.set(d.id, [!reader ? BY_HAND : read ? GONE : UNREAD]);
    looks.add(d.id);
    differ.add(d.id);
  }
  giveScale(work, result); // now that `differ` is complete: never from a size that only the old drawing had
  const n = work.dimensions.length;
  if (n) moved.push(`This is another drawing than the one that your work was made on. None of the ${n} sizes and notes in your list is confirmed for it: look at each of them in step 2.`);
  if (read && gone) moved.push(`${gone} of them ${gone === 1 ? "is" : "are"} not found on this drawing.${2 * gone > n ? " When most of them have moved, it is quicker to open this drawing without your saved work." : ""}`);
  moved.push(...changes(old, drawing, result, kept));
  return work;
}
