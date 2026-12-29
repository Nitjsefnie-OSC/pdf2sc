// Round brackets around a size that are drawn as curves and not written as letters (#60): the size is only for reference.
// A bracket is known by its shape alone: a bow about as high as the letters, bent away from the number, that touches
// nothing else. The distances were chosen on our own drawings. Original code.

import { distance } from "./geometry.js";
import { boxOf } from "./read-near.js";

const MOST = 200; // strokes near one number: a place with more holds no brackets that could be told apart
const USUAL = 2.8; // letters: the height of the highest bracket around one number
const HIGHEST = 6; // and of one that is told all the same
const ONE = "On one side of this number a bracket is drawn, or a curve like one. With brackets it is only for reference.";
const HIGH = "Two brackets are drawn around this number, much higher than it. When they belong to it, it is only for reference.";
const FAR = "Two brackets are drawn a little away from this number. When they belong to it, it is only for reference.";

// What is drawn at this place as rows of points, in the axes of the run: {own: the line, arc or fill, points}.
function strokesIn(near, r, box, most) {
  const em = r.size;
  const more = most / USUAL;
  const out = [];
  const spots = (a, b) => {
    const n = Math.max(1, Math.ceil(distance(a, b) / (0.05 * em)));
    return Array.from({ length: n + 1 }, (_, i) => [a[0] + ((b[0] - a[0]) * i) / n, a[1] + ((b[1] - a[1]) * i) / n]);
  };
  for (const { line, arc } of near.in(box)) {
    if (line && distance(line[0], line[1]) < 2.6 * more * em) out.push({ own: line, points: spots(r.local(line[0]), r.local(line[1])) });
    else if (arc && arc.sweep < 2.6 && arc.radius * arc.sweep < 4 * more * em) {
      const n = 24;
      out.push({ own: arc, points: Array.from({ length: n + 1 }, (_, i) => arc.from + (arc.sweep * i) / n).map((t) => r.local([arc.centre[0] + arc.radius * Math.cos(t), arc.centre[1] + arc.radius * Math.sin(t)])) });
    }
    if (out.length > MOST) return [];
  }
  // A bracket can also be a filled shape, as the outline of a letter. A larger shape is none, and is not cut into points.
  for (const f of near.fills.in(box)) if (f.length > 4 && around(f, 9 * more * em)) out.push({ own: f, full: true, points: f.flatMap((p, i) => spots(r.local(p), r.local(f[(i + 1) % f.length]))) });
  return out.length > MOST ? [] : out;
}

// Is the way around this shape shorter than `most`? A bracket of `h` has a little more than 2 `h`.
function around(f, most) {
  let way = distance(f.at(-1), f[0]);
  for (let i = 1; i < f.length && way < most; i += 1) way += distance(f[i - 1], f[i]);
  return way < most;
}

// The strokes whose ends touch, as one shape each.
function joined(strokes, em) {
  const shapes = [];
  const left = new Set(strokes);
  const touch = (a, b) => !a.full && !b.full && [a.points[0], a.points.at(-1)].some((p) => [b.points[0], b.points.at(-1)].some((q) => distance(p, q) < 0.06 * em));
  for (const s of strokes) {
    if (!left.delete(s)) continue;
    const shape = [s];
    for (const a of shape) for (const b of left) if (touch(a, b)) {
      left.delete(b);
      shape.push(b);
    }
    shapes.push(shape);
  }
  return shapes;
}

// Is this shape a bracket? {side: -1 for "(" and 1 for ")", x0, x1, y0, y1, own}, or null.
function bow(shape, em, most) {
  const points = shape.flatMap((s) => s.points);
  const [x0, y0, x1, y1] = boxOf(points);
  const [w, h] = [x1 - x0, y1 - y0];
  if (h < 0.6 * em || h > most * em || w < 0.05 * h || w > 0.45 * h) return null;
  // Where it is at each height, from its foot to its head. A gap makes it something else.
  const rows = Array.from({ length: 11 }, () => []);
  for (const [x, y] of points) rows[Math.min(10, Math.floor((11 * (y - y0)) / h))].push(x);
  if (rows.some((list) => !list.length)) return null;
  const at = rows.map((list) => list.reduce((n, x) => n + x, 0) / list.length);
  // The level ends of a square bracket: that one holds a second unit.
  const level = [y0, y1].some((y) => {
    const xs = points.filter((p) => Math.abs(p[1] - y) < 0.02 * h).map((p) => p[0]);
    return Math.max(...xs) - Math.min(...xs) > 0.12 * h;
  });
  if (level || Math.abs(at[0] - at[10]) > 0.12 * h) return null;
  const bend = (i) => (at[0] + at[10]) / 2 - at[i];
  const [deep, quarters] = [bend(5), [bend(2), bend(8)]];
  // The bend of a round, not the corner of an arrow or of a V.
  if (Math.abs(deep) < 0.05 * h || Math.abs(deep) > 0.4 * h || quarters.some((q) => q / deep < 0.5 || q / deep > 1.15)) return null;
  return { side: deep > 0 ? -1 : 1, x0, x1, y0, y1, own: shape.map((s) => s.own) };
}

// Do its two ends lie free? The round corner of a part goes on into its edges.
function free(near, r, { own, x0, x1, y0, y1, side }) {
  const x = side < 0 ? x1 : x0;
  return [y0, y1].every((y) => {
    const p = r.corner(x, y);
    const e = 0.08 * r.size;
    return !near.in([p[0] - e, p[1] - e, p[0] + e, p[1] + e]).some(({ line, arc }) => {
      if (own.includes(line ?? arc)) return false;
      if (line) return [line[0], line[1]].some((q) => distance(q, p) < 2 * e);
      return arc.ends.some((q) => distance(q, p) < 2 * e);
    });
  });
}

// The brackets between two places on the row of a run, or on both rows of its limits, up to `most` letters high.
function bowsIn(near, r, u0, u1, most = USUAL) {
  const em = r.size;
  const rise = Math.max(0.5, (most - 1.8) / 2) * em;
  const [v0, v1] = [Math.min(r.y, r.low ?? r.y) - rise, Math.max(r.y + 0.8 * em, r.high ?? r.y) + rise];
  const strokes = strokesIn(near, r, boxOf([[u0, v0], [u1, v0], [u1, v1], [u0, v1]].map(([u, v]) => r.corner(u, v))), most);
  return joined(strokes, em).map((shape) => bow(shape, em, most)).filter((b) => b && b.x1 > u0 && b.x0 < u1 && free(near, r, b));
}

// Finds the brackets around the numbers before their signs are read: a line of a bracket is no part of a sign.
export function setAside(runs, near) {
  near.aside = new Set();
  for (const r of runs) if (/\d/.test(r.text)) for (const b of bowsIn(near, r, r.x0 - 2.8 * r.size, r.x1 + 2.8 * r.size)) for (const o of b.own) near.aside.add(o);
}

// Do two brackets of the same height, higher than those of one number, stand around this one (#88)?
function isInHigh(near, r) {
  const em = r.size;
  const all = bowsIn(near, r, r.x0 - 2.8 * em, r.x1 + 2.8 * em, HIGHEST).filter((b) => b.y0 < r.y + 0.4 * em && b.y1 > r.y + 0.4 * em);
  return all.some((a) => a.side < 0 && a.x1 < r.x0 + 0.5 * em && all.some((b) => b.side > 0 && b.x0 > r.x1 - 0.5 * em && Math.abs(a.y0 - b.y0) < 0.2 * em && Math.abs(a.y1 - b.y1) < 0.2 * em));
}

// Gives a run `ringed` when it stands between two brackets that are drawn, and `half`, the words for it, when only one is found or both stand a little away.
export function ring(r, near) {
  if (!/\d/.test(r.text)) return;
  const em = r.size;
  // As high as the number with both its limits, or as the row of the number alone (#61). At another row it is not clear.
  const at = (b, { low, high }) => Math.abs((b.y0 + b.y1) / 2 - (low + high) / 2) < 0.35 * em;
  const inIt = (b) => (b.y0 + b.y1) / 2 > r.low && (b.y0 + b.y1) / 2 < r.high;
  const all = bowsIn(near, r, r.x0 - 1.2 * em, r.x1 + 1.2 * em).filter((b) => at(b, r) || (r.stack && inIt(b)));
  // The width of a letter is only roughly known, and a sign that is drawn has room around it.
  const left = all.filter((b) => b.side < 0 && b.x1 < r.x0 + 0.5 * em && r.x0 - b.x1 < 0.8 * em).sort((a, b) => b.x1 - a.x1)[0];
  const right = all.filter((b) => b.side > 0 && b.x0 > r.x1 - 0.5 * em && b.x0 - r.x1 < 0.8 * em).sort((a, b) => a.x0 - b.x0)[0];
  const inside = all.some((b) => b !== left && b !== right && (b.x0 + b.x1) / 2 > r.x0 && (b.x0 + b.x1) / 2 < r.x1);
  const pair = left && right && (at(left, r) || (r.row && at(left, r.row))) && Math.abs(left.y0 - right.y0) < 0.2 * em && Math.abs(left.y1 - right.y1) < 0.2 * em;
  if (pair && !inside) r.ringed = true;
  else if (left || right || inside) r.half = ONE;
  else {
    // Two of the same height that stand farther away, one on each side.
    const wide = bowsIn(near, r, r.x0 - 2.8 * em, r.x1 + 2.8 * em).filter((b) => at(b, r));
    const a = wide.filter((b) => b.x1 < r.x0).sort((b, c) => c.x1 - b.x1)[0];
    const b = wide.filter((c) => c.x0 > r.x1).sort((c, d) => c.x0 - d.x0)[0];
    if (a?.side === -1 && b?.side === 1 && Math.abs(a.y0 - b.y0) < 0.2 * em && Math.abs(a.y1 - b.y1) < 0.2 * em) r.half = FAR;
    else if (isInHigh(near, r)) r.half = HIGH;
  }
}

// What the brackets around a run say about its readings.
export function bracketed(r, reads) {
  for (const read of (r.ringed || r.half) && reads ? reads : []) {
    if (r.ringed && read.kind !== "note") read.reference = true;
    else Object.assign(read, { look: true, sure: read.sure * 0.8, hints: [...read.hints, r.ringed ? "In brackets: only for reference." : r.half] });
  }
  return reads;
}
