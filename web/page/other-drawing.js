// A saved work that the person uses on another drawing than the one that it was made on, such as the next revision
// (#7). Only the list of sizes goes over, and none of them is confirmed there. Everything that says something about
// the drawing itself comes from the one that is open now, or is open again. Original code.

import { onto } from "./geometry.js";
import { propose, short, turnOf } from "./proposals.js";
import { app, newWork } from "./work.js";

export const QUESTION = "This is another drawing than the one that your work was made on: perhaps a new revision, or the same drawing saved again. You can use your sizes on it, but the marks may stand in wrong places, and no size stays confirmed until you have looked at it on this drawing. The unit, the scale, the projection, the title block and the lines of the old drawing are not taken over. Use it anyway?";

const UNITS = { mm: "millimeters", inch: "inches" };
const ABOVE = { third: "above the front view (third-angle projection)", first: "below the front view (first-angle projection)" };
const BLOCK = { part_name: "name of the part", drawing_number: "number of the drawing", revision: "revision", material: "material", scale: "scale" };
const GONE = "From your saved work. The page does not find it on this drawing: is it still there?";
const UNREAD = "It was read on another drawing. Is it on this one too, and at this place?";
const BY_HAND = "You marked it on another drawing. Is it on this one too, and at this place?";

// What has changed, one sentence for each: nothing is taken away in silence.
function changes(old, now, read) {
  const out = [];
  if (old.projection !== now.projection) {
    const before = old.projection ? `In your work the view from above stood ${ABOVE[old.projection]}.` : "Your work did not say where the view from above stands.";
    out.push(`${before} ${now.projection ? `This drawing says: ${ABOVE[now.projection]}.` : "This drawing does not say it: choose it below, if you want the part built."}`);
  }
  if (old.unit && old.unit !== now.unit) {
    out.push(now.unit ? `Your work was in ${UNITS[old.unit]}, and this drawing is in ${UNITS[now.unit]}. Your numbers stay as they are, and now count as ${UNITS[now.unit]}.`
      : `Your work was in ${UNITS[old.unit]}. The page finds no unit on this drawing: choose the unit below.`);
  }
  if (old.scale && !now.scale) out.push("The scale of your work was that of the other drawing: set the scale again below.");
  if (Math.abs(old.turn - now.turn) > 0.05) out.push(`Your work was turned by ${old.turn} degrees, and this drawing is turned by ${now.turn}. Look whether it is upright.`);
  const block = Object.entries(BLOCK).filter(([key]) => old.title_block[key] && old.title_block[key] !== now.title_block[key]).map(([key, name]) => `${name} ${old.title_block[key]}`);
  if (block.length) out.push(`Your work had this from the title block of the other drawing: ${block.join(", ")}. It is taken out: type in step 2 what this one says.`);
  if (!old.lines && read.lines) out.push("Your work held no lines of the drawing, so those of this one are not written into the file either. You can change that in step 3.");
  return out;
}

// The work on the drawing that is open now: a new object, the saved one stays as it is. `info`, `page`: what the worker
// says of the drawing, `result`: what was read from it. It becomes app.reading, with what has changed in `moved`.
export function onOther(saved, info, page, result) {
  const old = saved.drawing;
  const work = structuredClone(saved);
  const { drawing } = newWork(info, old.page.number, page);
  const read = result.state === "read";
  const said = read ? result.scale.said : null;
  Object.assign(drawing, {
    turn: read ? turnOf(result) : 0,
    unit: (read && result.unit) || null,
    projection: result.projection ?? null,
    lines: old.lines ? (result.lines ?? null) : null, // who had taken them out keeps them out
    title_block: { ...drawing.title_block, scale: said ? short(said.text) : null },
    // Their names go on; where they stand is another matter.
    views: work.drawing.views.map((v) => ({ ...v, box: null, lines_up_with: [] })),
  });
  work.drawing = drawing;
  for (const d of work.dimensions) {
    d.confirmed = false;
    d.points = d.points.map((p) => (p[0] > drawing.page.width || p[1] > drawing.page.height ? onto(p, drawing.page) : p)); // it may be up to one point smaller
    if (["length", "diameter", "radius"].includes(d.kind)) d.unit = drawing.unit;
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
  const n = work.dimensions.length;
  if (n) moved.push(`This is another drawing than the one that your work was made on. None of the ${n} sizes and notes in your list is confirmed for it: look at each of them in step 2.`);
  if (read && gone) moved.push(`${gone} of them ${gone === 1 ? "is" : "are"} not found on this drawing.${2 * gone > n ? " When most of them have moved, it is quicker to open this drawing without your saved work." : ""}`);
  moved.push(...changes(old, drawing, result));
  return work;
}
