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
const restOf = (d, hole = d.belongs_to) => JSON.stringify([d.kind, d.about, d.points, d.view, hole, d.role ?? null, beside(d)]);

// What is new at it, in words.
function changeOf(old, d) {
  if (inFull(old) !== inFull(d) || old.kind !== d.kind) return `${nameOf(old)}, now ${old.kind === d.kind ? inFull(d) : nameOf(d)}`;
  if (String(old.points) !== String(d.points)) return `${nameOf(d)}, with its mark in another place`;
  return `${nameOf(d)}${d.doubtful && !old.doubtful ? ", which you are not sure of" : ""}`;
}

// Whether the person has said anything about it.
export const isTouched = (d) => d.confirmed || Boolean(d.corrected_from) || d.read_by.who === "person";

// Which size each one was: Map(size -> the old one). A drawing that was turned and read again gives its sizes other ids (#150), so
// the place of the number says it first. Without a place, an id can also be used again for a mark of the person.
function pairsOf(before, now, was, is) {
  const [pairs, free] = [new Map(), new Set(before)];
  const at = (places, d) => (places?.has(d.id) ? String(boxOf(places.get(d.id))) : null);
  for (const d of now) {
    const place = at(is, d);
    const there = [...free].filter((old) => (place ? at(was, old) === place : old.id === d.id && old.read_by.who === d.read_by.who));
    const old = there.find((o) => o.kind === d.kind) ?? there.find((o) => o.id === d.id);
    if (old) pairs.set(d, old);
    free.delete(old);
  }
  return pairs;
}

// `before`: the sizes by hand as they were when the list was left, `now`: as they are; `was`, `is`: the corners of the numbers that
// were read, by id, then and now; `is` is nothing when the person has taken the proposals away. Gives {state, taken, again, left}, the last three as words: `taken` is in the list now, `again` is asked there
// once more, because the person has said two things, and `left` is only in the steps by hand.
export function takeOver(state, before, now, was, is) {
  const [taken, again, left] = [[], [], []];
  const pairs = pairsOf(before, now, was, is);
  const holeOf = ({ belongs_to: id }) => pairs.get(now.find((d) => d.id === id))?.id ?? id;
  for (const d of now) {
    const old = pairs.get(d);
    if (!old) {
      left.push(`added: ${nameOf(d)}`);
      continue;
    }
    const same = numberOf(old) === numberOf(d);
    const more = restOf(old) !== restOf(d, holeOf(d)) || (d.doubtful && !old.doubtful);
    if (same && !more && (old.confirmed || !d.confirmed)) continue;
    const words = changeOf(old, d);
    const place = was.get(old.id);
    const size = place && state.sizes.find((s) => s.kind === d.kind && String(s.box) === String(boxOf(place)));
    if (more || d.value === null || !size) {
      // A note that was only looked at changes no size; the list asks about such texts by itself.
      if (d.kind !== "note" || !same || more) left.push(words);
      continue;
    }
    // A correction is newer than what the list says, so it wins, but only for what it has changed: the list can have another
    // tolerance or count. A number that was only looked at, or that got its tolerance by hand, takes no correction back.
    const number = old.text !== d.text || old.value !== d.value;
    const has = {
      tolerance: same || tolerance(old.tolerance) !== tolerance(d.tolerance) ? d.tolerance : size.tolerance,
      count: same || old.count !== d.count ? d.count : size.count,
    };
    if (size.person && String([size.value, tolerance(size.tolerance), size.count]) === String([d.value, tolerance(has.tolerance), has.count])) continue;
    if (size.person && (same || (!number && size.value !== d.value))) {
      state = forget(state, size.id, same ? {} : { tolerance: d.tolerance, count: d.count, changed: true });
      again.push(words);
      continue;
    }
    const text = same ? size.readings.find((r) => r.value === d.value)?.text ?? d.text : d.text;
    state = answer(state, { id: size.id, size }, d.value, text, same ? {} : has);
    taken.push(changeOf(old, { ...d, ...has }));
  }
  const kept = new Set(pairs.values());
  for (const d of before) if (!kept.has(d)) left.push(`deleted: ${nameOf(d)}`);
  return { state, taken, again, left };
}
