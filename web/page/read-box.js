// Boxes and rounds that are drawn around a text or stand for a sign: a circle made of many strokes, and the frame around a run
// with its cells (#6, #39, #111). What they look like: common practice, measured on drawings. Original code.

import { circle, distance } from "./geometry.js";
import { boxOf } from "./read-near.js";

// A round that a program drew as many separate strokes, whole or open where a slash crosses it: {c, r, own: its strokes},
// or null. The circle goes through three of its corners; nearly all of the way around has to be drawn.
export function ringOf(strokes, em) {
  const short = strokes.filter(([a, b]) => distance(a, b) < 0.32 * em);
  if (short.length < 7) return null;
  const parts = 36;
  let best = null;
  // From a few strokes that lie apart. More than these are not tried, so that no page can make this slow.
  const some = short.filter((_, i) => i % Math.ceil(short.length / 12) === 0).map(([a]) => a);
  for (const [i, p] of some.entries()) for (const [k, q] of some.entries()) for (const t of k > i ? some.slice(k + 1) : []) {
    const c = circle(p, q, t);
    if (!c || c.radius < 0.06 * em || c.radius > 0.7 * em) continue;
    const on = (x) => Math.abs(distance(x, c.centre) - c.radius) < 0.06 * c.radius + 0.01 * em;
    const own = short.filter(([a, b]) => on(a) && on(b));
    if (own.length < 7 || (best && own.length <= best.own.length)) continue;
    const drawn = new Set();
    for (const [a, b] of own) {
      const [from, to] = [a, b].map((x) => Math.atan2(x[1] - c.centre[1], x[0] - c.centre[0]));
      const turn = Math.atan2(Math.sin(to - from), Math.cos(to - from));
      const steps = Math.max(1, Math.ceil((Math.abs(turn) * parts) / Math.PI));
      for (let s = 0; s <= steps; s += 1) drawn.add(((Math.floor(((from + (turn * s) / steps) * parts) / (2 * Math.PI)) % parts) + parts) % parts);
    }
    // The strokes themselves have to be as long as the round, or it is one of dots.
    const long = own.reduce((n, [a, b]) => n + distance(a, b), 0);
    if (drawn.size >= 0.78 * parts && long > 0.75 * 2 * Math.PI * c.radius) best = { c: c.centre, r: c.radius, own: new Set(own) };
  }
  return best;
}

// The box that is drawn around a run: {cells, x0, x1, low, high}, or null. One cell: a basic size or a datum.
export function frame(near, r) {
  const em = r.size;
  const v = r.y + 0.35 * em;
  const lines = near.in(boxOf([r.corner(r.x0 - 1.5 * em, r.y - 1.2 * em), r.corner(r.x1 + 1.5 * em, r.y + 2 * em)])).filter((s) => s.line).map(({ line }) => [r.local(line[0]), r.local(line[1])]);
  const flat = lines.filter(([a, b]) => Math.abs(a[1] - b[1]) < 0.3 && Math.min(a[0], b[0]) < r.x0 + 0.1 * em && Math.max(a[0], b[0]) > r.x1 - 0.1 * em);
  const above = flat.map(([a]) => a[1]).filter((y) => y > v + 0.3 * em && y < r.y + 1.9 * em).sort((a, b) => a - b)[0];
  const below = flat.map(([a]) => a[1]).filter((y) => y < r.y + 0.05 * em && y > r.y - 1.1 * em).sort((a, b) => b - a)[0];
  if (above === undefined || below === undefined) return null;
  // The posts end at both lines. From the cell of this text to both sides, as far as both lines go on: a wider part of the page
  // is looked at until it has no more of them.
  let found = null;
  for (let reach = 12 * em, more = true; more; reach *= 2) {
    const next = postsOf(near, r, below, above, reach);
    more = next !== null && next.length > (found?.length ?? 0);
    found = next ?? found;
  }
  return found && { cells: found.length - 1, posts: found, x0: found[0], x1: found.at(-1), low: below, high: above };
}

// The upright lines between two level ones that belong to the cell of this text and to those beside it, or null.
function postsOf(near, r, below, above, reach) {
  const em = r.size;
  const wide = near.in(boxOf([r.corner(r.x0 - reach, below), r.corner(r.x1 + reach, above)])).filter((s) => s.line).map(({ line }) => [r.local(line[0]), r.local(line[1])]);
  const steep = wide.filter(([a, b]) => Math.abs(a[0] - b[0]) < 0.3 && Math.abs(Math.min(a[1], b[1]) - below) < 0.6 && Math.abs(Math.max(a[1], b[1]) - above) < 0.6).map(([a]) => a[0]).sort((a, b) => a - b);
  const all = steep.filter((x, i) => i === 0 || x - steep[i - 1] > 1);
  const drawn = (y, u0, u1) => wide.some(([a, b]) => Math.abs(a[1] - y) < 0.3 && Math.abs(b[1] - y) < 0.3 && Math.min(a[0], b[0]) < u0 + 1 && Math.max(a[0], b[0]) > u1 - 1);
  const joined = (u0, u1) => drawn(above, u0, u1) && drawn(below, u0, u1);
  let [i, k] = [all.findLastIndex((x) => x < r.x0 + 0.3 * em), all.findIndex((x) => x > r.x1 - 0.3 * em)];
  if (i < 0 || k < 0 || k <= i || !joined(all[i], all[k])) return null;
  while (i > 0 && joined(all[i - 1], all[i])) i -= 1;
  while (k < all.length - 1 && joined(all[k], all[k + 1])) k += 1;
  return all.slice(i, k + 1);
}
