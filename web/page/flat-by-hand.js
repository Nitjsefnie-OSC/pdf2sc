// From the steps by hand back to the list of a flat outline (#31): what the person said there since the list was left goes into
// the list, and what the list cannot hold is named, so that it is asked about before it is left behind. Original code.

import { beside, inFull } from "./beside.js";
import { answer, forget } from "./flat-state.js";
import { KINDS } from "./judge.js";
import { boxOf } from "./read-near.js";
import { showTolerance } from "./values.js";

const nameOf = (d) => `${KINDS[d.kind]} ${d.kind === "note" ? d.text : inFull(d)}`;
const tolerance = (t) => showTolerance(t ?? null);
// The number of a size with what the list can hold of it, and all the rest. The unit is one for the whole drawing.
const numberOf = (d) => JSON.stringify([d.text, d.value, tolerance(d.tolerance), d.count]);
const restOf = (d) => JSON.stringify([d.kind, d.about, d.points, d.view, d.belongs_to, d.role ?? null, beside(d)]);

// What is new at it, in words.
function changeOf(old, d) {
  if (inFull(old) !== inFull(d) || old.kind !== d.kind) return `${nameOf(old)}, now ${old.kind === d.kind ? inFull(d) : nameOf(d)}`;
  if (String(old.points) !== String(d.points)) return `${nameOf(d)}, with its mark in another place`;
  return `${nameOf(d)}${d.doubtful && !old.doubtful ? ", which you are not sure of" : ""}`;
}

// Whether the person has said anything about it.
export const isTouched = (d) => d.confirmed || Boolean(d.corrected_from) || d.read_by.who === "person";

// `before`: the sizes by hand as they were when the list was left, `now`: as they are; `placeOf(id)`: the corners of the number
// that was read. Gives {state, taken, again, left}, the last three as words: `taken` is in the list now, `again` is asked there
// once more, because the person has said two things, and `left` is only in the steps by hand.
export function takeOver(state, before, now, placeOf) {
  const [taken, again, left] = [[], [], []];
  const was = new Map(before.map((d) => [d.id, d]));
  for (const d of now) {
    const old = was.get(d.id);
    was.delete(d.id);
    if (!old) {
      left.push(`added: ${nameOf(d)}`);
      continue;
    }
    const same = numberOf(old) === numberOf(d);
    const more = restOf(old) !== restOf(d) || (d.doubtful && !old.doubtful);
    if (same && !more && (old.confirmed || !d.confirmed)) continue;
    const words = changeOf(old, d);
    const place = placeOf(d.id);
    const size = place && state.sizes.find((s) => s.kind === d.kind && String(s.box) === String(boxOf(place)));
    if (more || d.value === null || !size) {
      // A note that was only looked at changes no size; the list asks about such texts by itself.
      if (d.kind !== "note" || !same || more) left.push(words);
      continue;
    }
    const there = [size.value, tolerance(size.tolerance), size.count];
    if (size.person && String(there) === String([d.value, tolerance(d.tolerance), d.count])) continue;
    // A correction is newer than what the list says, so it wins. A look at the number that was read takes no correction back.
    if (size.person && same) {
      state = forget(state, size.id);
      again.push(words);
      continue;
    }
    const text = same ? size.readings.find((r) => r.value === d.value)?.text ?? d.text : d.text;
    state = answer(state, { id: size.id, size }, d.value, text, same ? {} : { tolerance: d.tolerance, count: d.count });
    taken.push(words);
  }
  for (const d of was.values()) left.push(`deleted: ${nameOf(d)}`);
  return { state, taken, again, left };
}
