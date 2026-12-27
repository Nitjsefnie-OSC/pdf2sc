// Two limits above each other whose size stands on the line of one of them (#61): .500 -.001 with +.002 right above its
// end. Such a row comes out of the file as one text. Here it is cut, so that read-limits.js finds the size and both limits.
// It is cut only when a limit without a size of its own stands right above or below that end. The widths of the letters are
// Helvetica's, which every PDF program knows; the distances were chosen on our own drawings. Original code.

import { boxOf, Near } from "./read-near.js";

const NUMBER = String.raw`(?:\d+[.,]\d+|[.,]\d+|\d+)`;
const NIL = String.raw`(?:0?[.,]0+|0)`;
// A limit in a text: with its sign, or a 0 that stands alone.
const PART = new RegExp(String.raw`(?:[+-] ?${NUMBER}|(?<=^| )${NIL})(?=$| )`, "g");
export const SIGNED = new RegExp(`^(?:[+-] ?${NUMBER}|${NIL})$`);
const ZERO = new RegExp(`^${NIL}$`);
const SIZE = /\d ?(?:["”°]|MM|IN\.?)?$/i; // what has a number at its end can have limits behind it

// 60-32 is a range, and 60 -40 no tolerance: a limit has a blank or a point, and is much smaller than its size.
const amount = (s) => Number((s.match(/[\d.,]+/g)?.at(-1) ?? "").replace(",", "."));
const likely = (before, limit) => !before || ((/[.,]/.test(limit) || / $/.test(before)) && amount(limit) < 0.5 * amount(before));

const WIDTHS = { " ": 0.278, ".": 0.278, ",": 0.278, "/": 0.278, "-": 0.333, "(": 0.333, ")": 0.333, "+": 0.584, "°": 0.4, Ø: 0.778 };
const long = (text) => [...text].reduce((n, c) => n + (WIDTHS[c] ?? (/\d/.test(c) ? 0.556 : 0.667)), 0);

const box = (r) => boxOf([r.corner(r.x0, r.y), r.corner(r.x1, r.y), r.corner(r.x1, r.y + 0.7 * r.size), r.corner(r.x0, r.y + 0.7 * r.size)]);
const along = (a, b) => a.along[0] * b.along[0] + a.along[1] * b.along[1] > 0.999;
const over = (a, b) => Math.min(a.x1, b.x1) - Math.max(a.x0, b.x0);

// Where the letters `from` to `to` of a run stand: {x0, x1, size, from: its texts}. Its pieces are known (read-texts.js),
// inside of one piece the place follows from the widths of the letters. A file can hold the sign and the digits of a limit
// as two pieces (#94), also with the size and the sign in one: then the limit begins in one piece and ends in a later one.
function placeOf(r, from, to) {
  const pieces = r.pieces ?? [r];
  const own = [];
  let [at, last] = [r.text.length, null];
  // From the end on: a sign that is drawn was put before the first letter.
  for (const p of [...pieces].reverse()) {
    const first = r.text.lastIndexOf(p.text, at - p.text.length);
    if (first < 0) return null;
    const x = (i) => p.x0 + ((p.x1 - p.x0) / long(p.text)) * long(p.text.slice(0, i - first));
    if (to > first && to <= first + p.text.length) last = { x1: x(to), size: p.size };
    if (last) own.unshift(...p.from);
    if (from >= first) return last && from < first + p.text.length ? { x0: x(from), ...last, from: [...new Set(own)] } : null;
    at = first;
  }
  return null;
}

// Does the limit q stand right above or below the place t, beginning or ending where t does?
const beside = (q, t, y) => Math.abs(q.y - y) > 0.6 * q.size && Math.abs(q.y - y) < 2 * q.size && Math.abs(q.size - t.size) <= 0.2 * Math.max(q.size, t.size)
  && over(q, t) > 0.5 * Math.min(q.x1 - q.x0, t.x1 - t.x0) && Math.min(Math.abs(q.x0 - t.x0), Math.abs(q.x1 - t.x1)) < 0.6 * q.size;

// The runs, with each row of a size and one of its limits cut in two, or in three when more stands behind the limit. The
// size can also be a text of its own already, and only the limit and what is behind it are one.
export function cut(runs) {
  const places = new Near();
  for (const r of runs) places.add(r, box(r));
  const around = (r, e) => places.in(box(r).map((v, i) => v + (i < 2 ? -e : e))).filter((o) => o !== r && along(o, r));
  // A limit that has a size before it, or another limit on its other side, is not free.
  const free = (q, r) => !around(q, 2 * q.size).some((o) => o !== r && ((Math.abs(o.y - q.y) < 0.12 * q.size && SIZE.test(o.text) && q.x0 - o.x1 > -0.3 * q.size && q.x0 - o.x1 < 1.2 * q.size)
    || (SIGNED.test(o.text) && beside(o, q, q.y))));
  // Rows close together: a limit that is clearly nearer to the limit of another row belongs there.
  const limits = (o) => [...o.text.matchAll(PART)].map((m) => placeOf(o, m.index, m.index + m[0].length)).filter(Boolean);
  const elsewhere = (q, r) => around(q, 2 * q.size).some((o) => o !== r && Math.abs(o.y - q.y) < 0.8 * Math.abs(r.y - q.y) && limits(o).some((t) => beside(q, t, o.y)));
  return runs.flatMap((r) => {
    const parts = [...r.text.matchAll(PART)].map((m) => ({ text: m[0], from: m.index, to: m.index + m[0].length })).filter(({ from, to }) => (from ? SIZE.test(r.text.slice(0, from).trim()) : to < r.text.length));
    // Two limits in one row are a whole tolerance.
    const alone = parts.filter((p) => !parts.some((o) => o !== p && /^[ /]*$/.test(r.text.slice(Math.min(o.to, p.to), Math.max(o.from, p.from)))));
    for (const p of alone) {
      const before = r.text.slice(0, p.from).trim();
      const place = likely(r.text.slice(0, p.from), p.text) && placeOf(r, p.from, p.to);
      if (!place) continue;
      const near = around(r, 2 * r.size).filter((q) => SIGNED.test(q.text) && beside(q, place, r.y) && !elsewhere(q, r));
      if (near.length !== 1 || !/[+-]/.test(p.text + near[0].text) || !free(near[0], r)) continue;
      const end = before && (placeOf(r, 0, before.length)?.x1 ?? endOf(r, before, place));
      if (before && near[0].x0 < end - 0.3 * r.size) continue;
      const rest = r.text.slice(p.to).trim();
      const limit = { ...r, pieces: undefined, text: p.text, ...place, from: [...place.from], signs: 0, odd: false };
      Object.assign(limit, { low: r.y - 0.1 * limit.size, high: r.y + 0.8 * limit.size });
      const more = rest && placeOf(r, r.text.length - rest.length, r.text.length);
      const behind = rest ? [{ ...limit, text: rest, size: r.size, x0: place.x1 + 0.3 * r.size, x1: r.x1, ...more, from: [...r.from] }] : [];
      return [...(before ? [{ ...r, pieces: undefined, text: before, x1: end, whole: r.text }] : []), limit, ...behind];
    }
    return [r];
  });
}

// The end of what stands before a limit, when it is made of more than one piece: that of its last one.
function endOf(r, before, limit) {
  const last = (r.pieces ?? []).filter((p) => p.x1 <= limit.x0 + 0.1 * r.size).at(-1);
  return last && before.endsWith(last.text) ? last.x1 : limit.x0 - 0.278 * r.size;
}

// A 0 right above or below a limit is a limit too and never a size, also when the page cannot tell whose it is.
export function zeros(runs) {
  const some = runs.filter((r) => ZERO.test(r.text) && !r.stack);
  for (const r of some) r.nil = runs.some((o) => o !== r && along(o, r) && (o.limits || /[+-] ?[\d.,]/.test(o.text)) && Math.abs(o.y - r.y) > 0.5 * r.size && Math.abs(o.y - r.y) < 2.2 * r.size && over(o, r) > 0);
}
