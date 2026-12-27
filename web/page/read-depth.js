// A depth with a dimension line of its own, as in a section (#94): ↧.12 beside two arrows is the length between them, with its
// value and its limits. A depth in the callout of a hole stays a note of that hole. Which of the two it is follows from the
// places alone: no callout above or before it, and a line that no other number has. Original code.

import { above, assign, candidates, lengthOf } from "./read-join.js";
import { readRun } from "./read-words.js";

const SIGN = /^↧ ?/;
const CLOSE = 0.6; // so near it stands at the line; farther away the length has to fit too, as for the title block (read.js)
const SAID = "A depth (↧) with a dimension line of its own: it is read as the length of that line.";

// Does a callout go on in this text: does another one stand right above it, or before it in its row?
const goesOn = (r, runs, up) => up.has(r) || runs.some((o) => o !== r && o.along[0] * r.along[0] + o.along[1] * r.along[1] > 0.999
  && Math.min(o.high, r.high) > Math.max(o.low, r.low) && r.x0 - o.x1 > -0.3 * r.size && r.x0 - o.x1 < 4 * r.size);

// Changes those of the `items` that are such a depth into lengths, and gives each its line in `done`. `free`: the pairs of
// arrows without a number; `perPoint`: null while the scale is not known.
export function depthsAtLines(items, unit, drawn, done, free, perPoint) {
  // ↧12 ±0.1 in one text is no note that the reader knows: it has no value yet.
  const deep = items.filter(({ r, reads }) => reads.length === 1 && (reads[0].about === "depth" || reads[0].value === null) && SIGN.test(r.text));
  if (!deep.length) return;
  const runs = items.map(({ r }) => r);
  const up = above(runs);
  const tries = deep.filter(({ r }) => !goesOn(r, runs, up)).map((item) => ({ item, r: item.r, reads: readRun({ ...item.r, text: item.r.text.replace(SIGN, "") }, unit) }))
    .filter(({ reads }) => reads?.length === 1 && reads[0].kind === "length" && reads[0].value && !reads[0].loose).map((t) => ({ ...t, main: t.reads[0] }));
  const fits = ({ main }, place) => perPoint && Math.abs(lengthOf("length", place) * perPoint - main.value) < Math.max(0.02 * main.value, 1.5 * perPoint);
  // What was not read can have its line already, with a worse mark because it was not read: that line is free for it.
  const others = new Map([...done].filter(([item]) => !tries.some((t) => t.item === item)));
  const own = tries.flatMap(({ item }) => (done.get(item)?.place.pair ? [done.get(item).place.pair] : []));
  const { list } = candidates(tries, tries.map(({ r }) => r), { ...drawn, pairs: [...free, ...own], leaders: [], fans: [] });
  for (const [{ item, main }, got] of assign(list.filter((c) => !c.place.circle && (c.score < CLOSE || (c.score < 1 && fits(c.item, c.place)))), perPoint, others)) {
    main.hints.push(SAID);
    Object.assign(item, { reads: [main], main });
    done.set(item, got);
  }
}
