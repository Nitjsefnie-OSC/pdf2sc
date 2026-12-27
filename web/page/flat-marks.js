// Finds the dimension lines around a flat outline (#31): pairs of arrows that point away from each other or at each other,
// and pairs on an arc for angles. The outline is taken out of the picture before, and the lines and arrows that were found
// are taken out after, so that only the letters are left. Plane geometry. Original code.

import { distance } from "./geometry.js";
import { arrowsOn, arrowsOnArcs, cornersOf } from "./scan-arrows.js";
import { linesOf } from "./scan-lines.js";
import { inkOf } from "./scan-picture.js";
import { chainsOf, thinned } from "./scan-thin.js";

const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
const cross = (a, b) => a[0] * b[1] - a[1] * b[0];
const minus = (a, b) => [a[0] - b[0], a[1] - b[1]];
const along = (p, way, by) => [p[0] + way[0] * by, p[1] + way[1] * by];
const unit = (a, b) => {
  const long = distance(a, b) || 1;
  return [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
};

export const sidesOf = (corners) => corners.map((a, i) => ({ a, b: corners[(i + 1) % corners.length] }));

// Makes a line of the picture paper, so wide to both sides.
function wipe(pic, a, b, half) {
  const long = distance(a, b);
  const way = unit(a, b);
  for (let s = 0; s <= long + 0.25; s += 0.5) for (let t = -half; t <= half; t += 0.5) {
    const x = Math.round(a[0] + way[0] * s - way[1] * t);
    const y = Math.round(a[1] + way[1] * s + way[0] * t);
    if (x >= 0 && y >= 0 && x < pic.w && y < pic.h) pic.g[y * pic.w + x] = 255;
  }
}

export function withoutOutline(pic, { corners, half }) {
  const out = { ...pic, g: pic.g.slice() };
  for (const { a, b } of sidesOf(corners)) wipe(out, along(a, unit(b, a), 1), along(b, unit(a, b), 1), half + 1);
  return out;
}

// An arrow at an edge has lost the line that it touches: its tip is where it meets the edge.
function onEdge(arrow, corners, cap) {
  if (arrow.stop) return arrow;
  const back = along(arrow.tip, arrow.way, -arrow.long);
  let best = null;
  for (const { a, b } of sidesOf(corners)) {
    const side = unit(a, b);
    const d = cross(arrow.way, side);
    if (Math.abs(d) < 0.2) continue;
    const s = cross(minus(a, back), side) / d;
    const at = along(back, arrow.way, s);
    const on = dot(minus(at, a), side);
    if (on < -2 || on > distance(a, b) + 2 || s < 0.45 * cap || s > arrow.long + 0.6 * cap) continue;
    if (!best || s < best.s) best = { s, at };
  }
  return best ? { ...arrow, tip: best.at, long: best.s, stop: true, edge: true } : arrow;
}

// All arrows, looked for at several depths of grey: a pale line is lost at one, and two lines grow together at another.
function arrowsIn(thin, below, corners, cap) {
  const found = [];
  let kept = null;
  for (let k = 0; k < 4; k += 1) {
    const ink = inkOf(thin, Math.round(below + ((238 - below) * k) / 3));
    const { lines, rounds } = linesOf(chainsOf(thinned(ink, () => true)), ink, cap);
    if (k === 1) kept = { ink, lines };
    for (const a of [...arrowsOn(ink, lines, rounds, cap), ...arrowsOnArcs(ink, rounds, cap)]) if (a.wide > 0.2 * cap && a.wide < 0.8 * cap) found.push(onEdge(a, corners, cap));
  }
  found.sort((p, q) => Boolean(q.stop) - Boolean(p.stop) || q.fit - p.fit);
  const arrows = [];
  for (const a of found) {
    // On an arc the way of an arrow is only nearly the same each time.
    const twin = arrows.some((o) => dot(o.way, a.way) > 0.85 && distance(o.tip, a.tip) < 1.3 * cap && Math.abs(cross(o.way, minus(a.tip, o.tip))) < 0.25 * cap);
    if (!twin) arrows.push(a);
  }
  return { arrows, ...kept };
}

// The longest stretch between two places where the picture has no ink.
function gapIn({ w, b }, from, to) {
  const way = unit(from, to);
  let [gap, most] = [0, 0];
  for (let s = 0; s <= distance(from, to); s += 1) {
    const hit = [-1, 0, 1].some((t) => b[Math.round(from[1] + way[1] * s + way[0] * t) * w + Math.round(from[0] + way[0] * s - way[1] * t)]);
    gap = hit ? 0 : gap + 1;
    most = Math.max(most, gap);
  }
  return most;
}

// Two arrows on one straight line: {a, b, inward, arrows}. Those that point away from each other first.
function straightPairs(arrows, ink, cap) {
  const free = new Set(arrows);
  const pairs = [];
  for (const inward of [false, true]) {
    const all = [];
    for (const p of free) for (const q of free) {
      if (p === q || dot(p.way, q.way) > -0.98 || Math.abs(cross(p.way, minus(q.tip, p.tip))) > Math.max(2, 0.12 * cap)) continue;
      const d = dot(minus(q.tip, p.tip), p.way) * (inward ? 1 : -1);
      if (d < 0.25 * cap || (inward && d > 12 * cap)) continue;
      all.push({ p, q, d });
    }
    all.sort((x, y) => x.d - y.d);
    for (const { p, q } of all) {
      if (!free.has(p) || !free.has(q)) continue;
      // Between two arrows that belong together runs a line, but for the number.
      if (!inward && gapIn(ink, p.tip, q.tip) > 7 * cap) continue;
      free.delete(p);
      free.delete(q);
      const [a, b] = [p.tip, q.tip].sort((x, y) => x[0] - y[0] || x[1] - y[1]);
      pairs.push({ kind: "length", a, b, inward, arrows: [p, q] });
    }
  }
  return { pairs, free: [...free] };
}

function meeting(p, q) {
  const [u, v] = [unit(p.a, p.b), unit(q.a, q.b)];
  const d = cross(u, v);
  return Math.abs(d) < 0.05 ? null : along(p.a, u, cross(minus(q.a, p.a), v) / d);
}

const onLine = (p, { a, b }) => Math.abs(cross(unit(a, b), minus(p, a)));
const full = (a) => ((a % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI);

// Two arrows around the place where two sides meet: {corner, sides, from, sweep, radius}. The arrows say which way round.
function roundPairs(arrows, corners, cap) {
  const sides = sidesOf(corners);
  const free = new Set(arrows);
  const pairs = [];
  const tries = [];
  for (const p of arrows) for (const q of arrows) {
    if (p === q) continue;
    for (const [i, s] of sides.entries()) for (const [k, t] of sides.entries()) {
      if (i === k || onLine(p.tip, s) > 0.2 * cap || onLine(q.tip, t) > 0.2 * cap) continue;
      const c = meeting(s, t);
      if (!c) continue;
      const [r1, r2] = [distance(c, p.tip), distance(c, q.tip)];
      if (Math.min(r1, r2) < cap || Math.abs(r1 - r2) > 0.12 * Math.max(r1, r2)) continue;
      const out = [unit(c, p.tip), unit(c, q.tip)];
      // The way of an arrow runs along the circle, and the arc lies behind it.
      const [w1, w2] = [cross(out[0], p.way), cross(out[1], q.way)];
      if (Math.abs(dot(out[0], p.way)) > 0.55 || Math.abs(dot(out[1], q.way)) > 0.55 || !(w1 < 0 && w2 > 0)) continue;
      const from = Math.atan2(out[0][1], out[0][0]);
      const sweep = full(Math.atan2(out[1][1], out[1][0]) - from);
      if (sweep * r1 < 0.8 * cap) continue;
      // Near to a corner of the outline first: two sides far apart seldom have an angle of their own.
      const far = Math.min(...corners.map((o) => distance(o, c)));
      tries.push({ kind: "angle", corner: c, sides: [i, k], from, sweep, radius: (r1 + r2) / 2, a: p.tip, b: q.tip, arrows: [p, q], cost: far + Math.abs(r1 - r2) });
    }
  }
  tries.sort((x, y) => x.cost - y.cost);
  for (const t of tries) if (t.arrows.every((a) => free.has(a))) {
    for (const a of t.arrows) free.delete(a);
    pairs.push(t);
  }
  return { pairs, free: [...free] };
}

// Follows a line of the picture from a place on as long as there is ink, and makes it paper.
function follow(pic, below, from, way, cap) {
  const dark = (p) => [-1, 0, 1].some((t) => pic.g[Math.round(p[1] + way[0] * t) * pic.w + Math.round(p[0] - way[1] * t)] < below);
  let [last, start] = [null, null];
  for (let s = -2; s < 60 * cap; s += 1) {
    const p = along(from, way, s);
    if (p[0] < 2 || p[1] < 2 || p[0] > pic.w - 3 || p[1] > pic.h - 3) break;
    if (dark(p)) {
      start ??= s;
      last = s;
    } else if (s - (last ?? 0) > (last === null ? 0.5 * cap : 3)) break;
  }
  return last === null ? null : [along(from, way, start), along(from, way, last)];
}

// Takes the lines and arrows of the dimensions out of the picture. A letter is never as long as these lines.
function lettersOnly(thin, below, marks, arrows, lines, cap) {
  const out = { ...thin, g: thin.g.slice() };
  const gone = [];
  for (const m of marks) {
    if (m.kind === "angle") {
      for (const [at, sign] of [[m.a, 1], [m.b, -1]]) {
        const a0 = Math.atan2(at[1] - m.corner[1], at[0] - m.corner[0]);
        const r = distance(at, m.corner);
        let miss = 0;
        for (let s = 0; s < m.sweep * r && miss < 4; s += 1) {
          const a = a0 + (sign * s) / r;
          const spot = [-2, -1, 0, 1, 2].map((t) => [m.corner[0] + (r + t) * Math.cos(a), m.corner[1] + (r + t) * Math.sin(a)]).filter(([x, y]) => thin.g[Math.round(y) * thin.w + Math.round(x)] < below);
          miss = spot.length ? 0 : miss + 1;
          for (const p of spot) gone.push([p, p]);
        }
      }
      continue;
    }
    const way = unit(m.a, m.b);
    const normal = [-way[1], way[0]];
    for (const [at, sign] of [[m.a, 1], [m.b, -1]]) {
      for (const w of [normal, normal.map((v) => -v), [way[0] * sign, way[1] * sign], [-way[0] * sign, -way[1] * sign]]) gone.push(follow(thin, below, at, w, cap));
    }
  }
  for (const { a, b } of lines) if (distance(a, b) > 1.45 * cap) gone.push([a, b]);
  for (const g of gone) if (g) wipe(out, along(g[0], unit(g[1], g[0]), 1), along(g[1], unit(g[0], g[1]), 1), 2.5);
  for (const arrow of arrows) {
    const [tip, p, q] = cornersOf({ ...arrow, long: Math.min(arrow.long, 1.4 * cap) });
    const n = Math.ceil(distance(p, q));
    for (let i = 0; i <= n; i += 1) wipe(out, tip, [p[0] + ((q[0] - p[0]) * i) / n, p[1] + ((q[1] - p[1]) * i) / n], 2);
  }
  return out;
}

// {marks, free, letters}: the dimension lines, the arrows that belong to none, and the picture with nothing but letters.
export function marksOf(pic, outline, below, cap) {
  const thin = withoutOutline(pic, outline);
  const { arrows, ink, lines } = arrowsIn(thin, below, outline.corners, cap);
  const straight = straightPairs(arrows, ink, cap);
  const round = roundPairs(straight.free, outline.corners, cap);
  const marks = [...straight.pairs, ...round.pairs];
  return { marks, free: round.free, letters: lettersOnly(thin, Math.min(238, below + 25), marks, arrows, lines, cap) };
}
