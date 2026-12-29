// The words of a tolerance frame, cell by cell (#6, #111). The first cell is one of the 14 symbols (symbols.js) or a "?": what
// the page does not know there is never left out and never shown as another sign. The form of a frame: ASME Y14.5 and
// ISO 1101. Original code.

import { distance } from "./geometry.js";
import { boxOf } from "./read-near.js";
import { middle, signOf } from "./read-texts.js";
import { SYMBOLS, symbolLike, symbolOf } from "./symbols.js";

const MOST = 400; // strokes in one cell

const pointsOf = (arc, r) => {
  const n = Math.max(6, Math.ceil(arc.sweep / 0.15));
  return Array.from({ length: n + 1 }, (_, i) => arc.from + (arc.sweep * i) / n).map((t) => r.local([arc.centre[0] + arc.radius * Math.cos(t), arc.centre[1] + arc.radius * Math.sin(t)]));
};

// The symbol that is drawn in a cell, "?" for something else, "" for nothing.
function symbolIn(near, r, [u0, u1, low, high]) {
  const e = 0.03 * (high - low);
  const inside = ([x, y]) => x > u0 + e && x < u1 - e && y > low + e && y < high - e;
  const strokes = [];
  const box = boxOf([r.corner(u0, low), r.corner(u1, low), r.corner(u1, high), r.corner(u0, high)]);
  for (const { line, arc } of near.in(box)) {
    if (line) {
      const [a, b] = [r.local(line[0]), r.local(line[1])];
      if (inside(a) && inside(b)) strokes.push([a, b]);
      // A line of the drawing that runs through the cell can hide what stands there.
      else if (Array.from({ length: 41 }, (_, i) => i / 40).filter((t) => inside([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t])).length * distance(a, b) > 40 * 0.12 * (high - low)) return "?";
    } else {
      const points = pointsOf(arc, r);
      if (points.every(inside)) strokes.push(points);
      else if (points.some(inside)) return "?";
    }
    if (strokes.length > MOST) return "?";
  }
  for (const f of near.fills.in(box)) {
    const points = f.map(r.local);
    if (points.every(inside)) strokes.push([...points, points[0]]);
  }
  const sign = symbolLike(strokes);
  if (sign !== "⏤") return sign;
  // One level line is a symbol only in the middle of its cell and as long as one: else it can be a dash or a rest.
  const xs = strokes.flat().map((p) => p[0]);
  const y = strokes[0][0][1];
  return Math.max(...xs) - Math.min(...xs) > 0.4 * (high - low) && Math.abs(y - (low + high) / 2) < 0.2 * (high - low) ? sign : "?";
}

// Does something stand beside the texts of a cell that is in none of them, as a letter in a circle that is drawn as lines?
function more(near, r, own, [u0, u1, low, high]) {
  const e = 0.03 * (high - low);
  const small = []; // corners of short strokes: many of them can be a circle
  const loose = (points) => {
    const [a, b, c, d] = boxOf(points);
    const mid = (a + c) / 2;
    if (!(a > u0 + e && c < u1 - e && b > low + e && d < high - e) || own.some((o) => mid > o.x0 - 0.1 * r.size && mid < o.x1 + 0.1 * r.size)) return false;
    small.push([a, b], [c, d]);
    return Math.max(c - a, d - b) > 0.2 * r.size;
  };
  const box = boxOf([r.corner(u0, low), r.corner(u1, low), r.corner(u1, high), r.corner(u0, high)]);
  if (near.in(box).some(({ line, arc }) => !near.aside?.has(line ?? arc) && loose(line ? [r.local(line[0]), r.local(line[1])] : pointsOf(arc, r))) || near.fills.in(box).some((f) => loose(f.map(r.local)))) return true;
  const [a, b, c, d] = boxOf(small);
  return Math.max(c - a, d - b) > 0.4 * r.size;
}

// The higher cell on the left that two or more rows of a frame share, as [u0, u1, low, high], or null.
function sharedCell(near, r, { posts: [x], low, high }) {
  const h = high - low;
  const lines = near.in(boxOf([r.corner(x - 3.5 * h, low - 3 * h), r.corner(x + 0.3 * h, high + 3 * h)])).filter((s) => s.line).map(({ line }) => [r.local(line[0]), r.local(line[1])]);
  const steep = lines.filter(([a, b]) => Math.abs(a[0] - b[0]) < 0.3).map(([a, b]) => ({ x: a[0], y0: Math.min(a[1], b[1]), y1: Math.max(a[1], b[1]) }));
  const flat = (y, u0) => lines.some(([a, b]) => Math.abs(a[1] - y) < 0.3 && Math.abs(b[1] - y) < 0.3 && Math.min(a[0], b[0]) < u0 + 1 && Math.max(a[0], b[0]) > x - 1);
  const left = steep.filter((s) => s.x < x - 0.6 * h && s.y0 < low + 0.6 && s.y1 > high - 0.6 && s.y1 - s.y0 > 1.7 * h && flat(s.y0, s.x) && flat(s.y1, s.x)).sort((a, b) => b.x - a.x)[0];
  return left ? [left.x, x, left.y0, left.y1] : null;
}

// Is the frame around this run surely one of a tolerance: a known symbol in the first cell, and a number in the second one?
export function isTolerance(near, r, runs) {
  const { cells = 0, posts, low, high } = r.frame ?? {};
  if (cells < 2) return false;
  const said = (i) => runs.filter((o) => o.frame && Math.abs(o.frame.low - low) < 1 && Math.abs(o.frame.high - high) < 1 && o.along[0] === r.along[0]).filter((o) => {
    const [u, v] = r.local(middle(o));
    return u > posts[i] && u < posts[i + 1] && v > low && v < high;
  }).map((o) => o.text).join(" ");
  if (!/^S?Ø? ?(?:\d|[.,]\d)/.test(said(1))) return false;
  const own = said(0);
  return own ? symbolOf(own) !== null : Object.hasOwn(SYMBOLS, symbolIn(near, r, [posts[0], posts[1], low, high]));
}

// The runs in one tolerance frame as its words: [{r, text, corners}]. "?" stands for each sign that is not known.
export function frames(runs, others, near) {
  const groups = new Map();
  for (const r of runs) {
    if (others.get(r) !== "frame") continue;
    const { posts, low } = r.frame;
    const key = [r.corner(posts[0], low), r.corner(posts.at(-1), low)].flat().map((v) => Math.round(v / 2)).join();
    if (!groups.has(key)) groups.set(key, []);
    groups.get(key).push(r);
  }
  return [...groups.values()].map((list) => {
    const [r] = list;
    const { posts, low, high } = r.frame;
    const cells = posts.slice(1).map((x, i) => {
      const said = list.map((o) => ({ o, u: r.local(middle(o))[0] })).filter(({ u }) => u > posts[i] && u < x).sort((a, b) => a.u - b.u).map(({ o }) => o);
      const own = said.map((o) => o.text).join(" ");
      if (own && i) return more(near, r, said, [posts[i], x, low, high]) ? `${own} ?` : own;
      if (own) return symbolOf(own) ?? first(near, r, own);
      return (i ? signOf(near, r, posts[i], x) : symbolIn(near, r, [posts[0], x, low, high])) || "?";
    });
    // On a scan (scan-frames.js) a frame that was not read cell by cell can have lost one in silence.
    // Nor is one sure that has no number for its tolerance, or more cells than a symbol, a tolerance and three datums.
    const all = cells.join(" | ").split(" | "); // with the symbol that two rows share
    const odd = list.some((o) => o.cell === false) || !/\d/.test(all[1]) || all.length > 5;
    if (odd && !cells.some((c) => /[?\ufffd]/.test(c))) cells.push("?");
    const text = cells.join(" | ");
    return { r, text: /[?\ufffd]/.test(text) ? `${text} (tolerance, not read)` : text, corners: [r.corner(posts[0], low), r.corner(posts.at(-1), low), r.corner(posts.at(-1), high), r.corner(posts[0], high)] };
  });
}

// The first cell holds letters that are no symbol. Rows of one frame can share the symbol before them; else it is not known.
function first(near, r, own) {
  const cell = sharedCell(near, r, r.frame);
  const sign = (cell && symbolIn(near, r, cell)) || "?";
  return /^[?\ufffd]$/.test(own) ? sign : `${sign} | ${own}`;
}
