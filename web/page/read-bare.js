// Dimension lines that got no number (#23): it is missing there, or could not be read. The person is told of each. Which
// lines these are follows from the arrows and from the places of the texts alone. Original code.

import { distance } from "./geometry.js";
import { leadersOf } from "./read-lines.js";

const dot = (a, b) => a[0] * b[0] + a[1] * b[1];

// Pairs of arrows that have no number yet, and are not only another way to see arrows that have one.
export function freeOf(pairs, done) {
  const used = new Set([...done.values()].map(({ place }) => place.pair));
  return pairs.filter((d) => !used.has(d) && ![...(d.not ?? []), ...(d.beside ?? [])].some((o) => used.has(o)));
}

// Is a line with a gap, in which the page found no text, a dimension line without its number? Two arrows that point away
// from each other can also be two leaders, or stand beside two narrow places. An arrow that leads to a text, or has a
// number, says nothing. When both do, only a gap as large as a number in the middle of the line counts, without a number
// over the line.
function isEmpty({ p, long, way, open, of }, { taken, ends, near, runs }, done) {
  const beside = (r, [x, y], more) => x > r.x0 - more && x < r.x1 + more && y > r.low - more && y < r.high + more;
  const says = (arrow) => taken.has(arrow) || leadersOf(arrow, ends, near).some((path) => runs.some((r) => beside(r, r.local(path.at(-1)), 1.1 * r.size)));
  if (!of.every(says)) return true;
  const em = runs.map((r) => r.size).sort((a, b) => a - b)[runs.length >> 1];
  const [from, to] = open.map((e) => dot(way, [e[0] - p[0], e[1] - p[1]]));
  const over = [...done.keys()].some(({ r }) => [0.25, 0.5, 0.75].some((s) => beside(r, r.local([p[0] + way[0] * long * s, p[1] + way[1] * long * s]), r.size)));
  return Math.abs(from + to - long) < em && to - from < 7 * em && !over;
}

// Dimension lines that got no number: a number there is missing, or could not be read. As a thin box around each.
// A line between two sizes of a chain is one too. It is left out only when all that stands in its gap is the number of a
// narrow place beside it (`not`), without a doubt: then the gap is no gap.
export function bareLines({ pairs, open, ends, near, runs }, done) {
  const used = new Set([...done.values()].map(({ place }) => place.pair));
  const clear = new Map([...done].filter(([, got]) => got.place.pair && !got.moved).map(([item, { place }]) => [item.r, place.pair]));
  const explained = (d) => d.gap && d.not && d.texts.every((r) => clear.has(r) && d.not.includes(clear.get(r)));
  const taken = new Set([...done.values()].flatMap(({ place }) => [place.leader?.arrow, ...(place.pair?.of ?? [])]));
  const empty = open.filter((o) => isEmpty(o, { taken, ends, near, runs }, done));
  return [...pairs.filter((d) => (d.inside || d.alone) && !used.has(d) && !explained(d)), ...empty].map(({ p, q, way }) => {
    const across = ([x, y], s) => [x - s * way[1], y + s * way[0]].map((v) => Math.round(v * 100) / 100);
    return { why: "line", text: `a line of ${Math.round(distance(p, q))} points`, box: [across(p, -4), across(q, -4), across(q, 4), across(p, 4)] };
  });
}
