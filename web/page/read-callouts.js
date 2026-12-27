// Puts the pieces of one callout at a hole together (#6): the word REAMED over .375, TAPPED over 8-32, or a fraction
// in small letters with its pitch behind it. Only what then reads as a hole or a thread is joined, and only when no other
// number is as near. Common practice of callouts; the distances were chosen on our own drawings. Original code.

import { split } from "./read-limits.js";
import { boxOf, Near } from "./read-near.js";
import { corners } from "./read-texts.js";
import { CUTTING, HARMLESS, readRun } from "./read-words.js";

const same = (a, b) => a.along[0] * b.along[0] + a.along[1] * b.along[1] > 0.999;
const over = (a, b) => Math.min(a.x1, b.x1) - Math.max(a.x0, b.x0);
const beside = (a, b, most) => Math.abs(a.y - b.y) < 0.25 * Math.max(a.size, b.size) && b.x0 - a.x1 > -0.3 * b.size && b.x0 - a.x1 < most * b.size;

// Is `low` the next row of a text that begins with `up`?
const below = (up, low, near) => up.y - low.y > 0.8 * up.size && up.y - low.y < 1.7 * up.size && over(up, low) > 0.3 * Math.min(up.x1 - up.x0, low.x1 - low.x0) && !split(near, up, low);

// Two runs as one, with the words in the order in which a person reads them.
function put(first, next, gap) {
  const text = `${first.text}${gap}${next.text}`;
  return { text, from: [...first.from, ...next.from], x0: Math.min(first.x0, next.x0), x1: Math.max(first.x1, next.x1), low: Math.min(first.low, next.low), high: Math.max(first.high, next.high) };
}

const holds = (reads, what) => Boolean(reads?.[0]) && what(reads[0]) && !reads[0].loose;

// Changes `runs`: what was joined is one run then. `others`: the runs that are no sizes, as those of the title block.
export function callouts(runs, others, near, unit) {
  const free = (r) => !others.has(r) && !r.frame;
  const gone = new Set();
  const places = new Near();
  for (const r of runs) places.add(r, boxOf(corners(r)));
  const around = (r) => places.in(boxOf(corners(r, 2 * r.size))).filter((o) => o !== r && !gone.has(o) && free(o) && same(o, r));
  const join = (host, more, merged) => {
    Object.assign(host, merged);
    gone.add(more);
  };
  // 3/8 in small letters, and -16 right behind it.
  for (const r of runs) {
    if (!/^-\d{1,2}(?!\d|[.,/])/.test(r.text) || !free(r)) continue;
    const host = around(r).find((o) => /(?:^|[ -])\d+[/\u2044]\d+$/.test(o.text) && beside(o, r, 0.4));
    const merged = host && put(host, r, "");
    if (merged && holds(readRun({ ...host, ...merged }, unit), (m) => m.about === "thread")) join(host, r, { ...merged, size: r.size });
  }
  for (const word of runs) {
    if (gone.has(word) || !free(word) || !CUTTING.test(word.text)) continue;
    const close = around(word).filter((r) => /\d/.test(r.text) && Math.abs(r.size - word.size) < 0.15 * word.size
      && (below(word, r, near) || beside(word, r, 1.5) || beside(r, word, 1.5)));
    if (close.length !== 1) continue;
    const [r] = close;
    const alone = readRun(r, unit)?.[0];
    // What says by itself that it is something else is not changed, nor is 1. before the words of a list. A pair such as
    // 8-32 can be a range alone, so there the word TAPPED says something (#45).
    if ((alone && !alone.range && (alone.kind !== "length" || (alone.words && !HARMLESS.test(alone.words))) && !alone.loose) || /^\d+\.$/.test(r.text)) continue;
    const merged = beside(r, word, 1.5) ? put(r, word, " ") : put(word, r, " ");
    if (holds(readRun({ ...r, ...merged }, unit), (m) => m.kind === "diameter" || m.about === "thread")) join(r, word, merged);
  }
  runs.splice(0, runs.length, ...runs.filter((r) => !gone.has(r)));
}
