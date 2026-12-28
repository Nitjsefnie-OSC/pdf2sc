// Numbered notes on a sheet (#17): which texts are one list of notes, so that no number in it becomes a size. What
// stands at a line, a circle or a leader of its own is a size and never a note: a list ends there. Original code.

import { distance } from "./geometry.js";
import { assign, candidates } from "./read-join.js";
import { boxOf, Near } from "./read-near.js";
import { corners } from "./read-texts.js";

const START = /^(\d{1,2})[.)](?: |$)/;
const TITLE = /^(?:GENERAL )?NOTES?:?(?:[ ,(-]+UNLESS OTHERWISE\b.*)?$/i;
const same = (a, b) => a.along[0] * b.along[0] + a.along[1] * b.along[1] > 0.999 && Math.abs(a.size - b.size) < 0.15 * a.size;
const lettered = (r) => /[A-Z]{2}/i.test(r.text);

// The numbers with words behind them: {r, words, n, left}. `next(r)`: the text behind r on its line.
function headsOf(runs, next) {
  const heads = [];
  for (const r of runs) {
    const m = r.text.match(START);
    if (!m) continue;
    const words = m[0].length < r.text.length ? r : next(r);
    // Where the words begin; in one text with their number that is a guess from the count of its letters.
    if (words && lettered(words)) heads.push({ r, words, n: Number(m[1]), left: words === r ? r.x0 + ((r.x1 - r.x0) * m[0].length) / r.text.length : words.x0 });
  }
  return heads;
}

// The runs of all lists. A list has the numbers 1, 2 and so on in one column, down or up, each with words behind it; or
// one number below the word NOTES. `own`: runs with a line of their own; `plain`: runs that read as a whole size.
function lists(runs, own, plain) {
  const out = new Set();
  const next = (r) => {
    const [o] = runs.filter((x) => x !== r && Math.abs(x.y - r.y) < 0.2 * r.size && x.x0 > r.x1 && x.x0 - r.x1 < 4 * r.size && same(x, r)).sort((a, b) => a.x0 - b.x0);
    return o && !own.has(o) ? o : undefined;
  };
  const heads = headsOf(runs.filter((r) => !own.has(r)), next);
  const column = (a, b) => same(a.r, b.r) && Math.min(Math.abs(a.r.x0 - b.r.x0), Math.abs(a.words.x0 - b.words.x0)) < 0.8 * a.r.size;
  const titled = ({ r }) => runs.some((o) => TITLE.test(o.text) && same(o, r) && o.y > r.y && o.y - r.y < 3.5 * r.size && Math.abs(o.x0 - r.x0) < 6 * r.size);
  const numbered = heads.filter((h) => heads.some((o) => Math.abs(o.n - h.n) === 1 && Math.abs(h.r.y - o.r.y) < 16 * h.r.size && column(h, o)) || titled(h));
  for (const { r, words, left } of numbered) {
    out.add(r);
    // The whole line, also when it is in pieces; then line by line down. A line that goes on below has words, or begins
    // where the words began. A size that stands apart from the words, or below the number, is none of them.
    let line = words;
    for (let i = 0; i < 12 && line; i += 1) {
      const first = line;
      out.add(line);
      let last = line;
      for (let piece = next(last); piece && !out.has(piece) && !(plain.has(piece) && piece.x0 - last.x1 > 1.5 * r.size); piece = next(last)) {
        out.add(piece);
        last = piece;
      }
      const [below] = runs.filter((o) => o.y < first.y - 0.8 * r.size && first.y - o.y < 2 * r.size && o.x0 > r.x0 - 0.3 * r.size && o.x0 < left + 2 * r.size && same(o, r)).sort((a, b) => b.y - a.y);
      const goes = below && !own.has(below) && !out.has(below) && !START.test(below.text) && (Math.abs(below.x0 - left) < 0.8 * r.size || (words === r && lettered(below) && !plain.has(below)));
      line = goes ? below : null;
    }
  }
  return out;
}

// Does a line with an arrow at its far end, straight or with one bend, lead to this run? What it points at does not matter.
// A line without an arrow counts when it ends right before or behind the run, level with it. The sides of a box around the
// list and a line under a word do not end there.
function led(r, near, { ends }, tips) {
  const tipped = (p) => tips.in([p[0] - 40, p[1] - 40, p[0] + 40, p[1] + 40]).some((a) => distance(a.tip, p) < a.long + 1);
  const box = boxOf(corners(r, 1.1 * r.size));
  const inside = ([x, y]) => x > box[0] && x < box[2] && y > box[1] && y < box[3];
  const other = (l, p) => (distance(l[0], p) < distance(l[1], p) ? l[1] : l[0]);
  const beside = (p, q) => {
    const [[x, y], [u]] = [r.local(p), r.local(q)];
    return y > r.low && y < r.high && (x <= r.x0 + 0.3 * r.size ? u < x - r.size : x >= r.x1 - 0.3 * r.size && u > x + r.size);
  };
  return near.in(box).some(({ line }) => line && [[line[0], line[1]], [line[1], line[0]]].some(([here, far]) => inside(here) && !inside(far)
    && (beside(here, far) || tipped(far) || ends.in([far[0] - 0.6, far[1] - 0.6, far[0] + 0.6, far[1] + 0.6]).some((l) => l !== line && tipped(other(l, far))))));
}

// The items (read.js) that belong to a list of notes, and are no sizes.
export function inLists(items, runs, near, drawn) {
  const plain = new Set(items.filter(({ main }) => main.kind !== "note" && !main.loose).map(({ r }) => r));
  // A thread, a chamfer or a depth has no size to put at a line, but it can have a leader of its own.
  const called = new Set(items.filter(({ main }) => main.kind === "note").map(({ r }) => r));
  // Only a page with a list needs to know what stands at a line.
  const first = lists(runs, new Set(), plain);
  if (!items.some(({ r }) => first.has(r))) return [];
  // Each text by itself: the lines of a list right below each other are no callout that shares a leader.
  const own = new Set([...assign(items.flatMap((item) => candidates([item], [item.r], drawn).list), null).keys()].map(({ r }) => r));
  const tips = new Near();
  for (const a of drawn.arrows) tips.add(a, [...a.tip, ...a.tip]);
  for (const r of first) if ((plain.has(r) || called.has(r)) && !START.test(r.text) && led(r, near, drawn, tips)) own.add(r);
  const all = lists(runs, own, plain);
  return items.filter(({ r }) => all.has(r) && !own.has(r));
}
