// What stays when a scan is read again (#6): the unit, the scale and each size that the person has confirmed or marked never
// change by a new reading. It only adds sizes at other places; what it reads differently is said here, as a question, and
// the person answers it. Original code.

import { inFull } from "./beside.js";
import { distance } from "./geometry.js";
import { perPage } from "./judge.js";
import { ownOf, WORDS } from "./unit.js";
import { app } from "./work.js";

const centre = (points) => [0, 1].map((i) => points.reduce((n, p) => n + p[i], 0) / points.length);
const within = ([x, y], box) => [[x, 0], [y, 1]].every(([v, i]) => v >= Math.min(...box.map((p) => p[i])) && v <= Math.max(...box.map((p) => p[i])));

// Has the person marked this size already: the same number at the same place? Another one like it is still proposed.
const marked = (d, s, page) => d.kind === s.kind && d.value === s.value && d.points.length > 0 && s.points.length > 0 && distance(centre(d.points), centre(s.points)) < 0.02 * Math.max(page.width, page.height);
// Does it have the same ends, whichever comes first?
const joined = (d, s) => d.points.length > 0 && d.points.length === s.points.length && [s.points, [...s.points].reverse()].some((points) => d.points.every((p, i) => distance(p, points[i]) < 0.5));

// The size of the list that stands where `s` was read, or undefined. `stays`: [{d, box}], box: where its number was read. A
// hole and the note about its depth can stand in one box.
export const keptAt = (stays, s, page) => stays.find(({ d, box }) => (d.kind === "note") === (s.kind === "note") && (box ? within(centre(s.box), box) : marked(d, s, page) || joined(d, s)))?.d;

// What the new reading says at the place of a size that stays, as a question; null when it says the same.
export function unlikeKept(d, s) {
  const part = (x) => JSON.stringify([x.kind, x.kind === "note" ? x.text : x.value, x.value !== null && x.tolerance ? [x.tolerance.upper, x.tolerance.lower] : null, x.count, x.words || null]);
  // Misread in the same way as before the person has corrected it: that is no news.
  if (part(d) === part(s) || (d.corrected_from && d.corrected_from.value === s.value && d.corrected_from.text === s.text)) return null;
  return `It stays ${inFull(d)}, but the page now reads ${s.text ? inFull({ ...s, unit: null, name: null }) : "no number"} here. Which one is right?`;
}

// Everything that the page now reads differently, one sentence for each, as long as the person has not answered.
export function changes({ drawing, dimensions }) {
  const { result, asks } = app.reading;
  const out = [];
  const own = ownOf(result);
  if (own && own !== drawing.unit) out.push(`It now reads ${WORDS[own]} on the drawing. The unit stays ${WORDS[drawing.unit]} until you change it in step 1.`);
  if (otherScale(drawing, result)) out.push("The lengths now say another scale than the one that is set. That one stays until you change it in step 1.");
  const n = dimensions.filter((d) => asks.has(d)).length;
  if (n) out.push(`At ${n} of the sizes that stayed it now reads something else: look at the top of the list in step 2.`);
  return out;
}

// Do the lengths that were read say another scale than the one that is set?
export const otherScale = (drawing, { scale: { perPoint, state } }) => Boolean(drawing.scale && perPoint && state !== "words") && Math.abs(perPage(drawing) / perPoint - 1) > 0.02;
