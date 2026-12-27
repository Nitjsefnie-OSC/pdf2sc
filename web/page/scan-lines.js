// Straight lines and circles from the thinned lines of a scan (#5). Lines: a run is split where it leaves its chord most
// (Ramer 1972, Douglas and Peucker 1973), pieces in one line are put together and fitted by least squares. Circles: the
// algebraic least squares fit (Kåsa 1976), then a look whether there is ink all the way round. Original code.

import { distance } from "./geometry.js";

const minus = (a, b) => [a[0] - b[0], a[1] - b[1]];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1];
const cross = (a, b) => a[0] * b[1] - a[1] * b[0];

// The straight line through points that is nearest to all of them: {at, way}. `way` is a unit vector.
export function lineThrough(sum) {
  const [n, x, y, xx, xy, yy] = sum;
  const at = [x / n, y / n];
  const [a, b, c] = [xx / n - at[0] ** 2, xy / n - at[0] * at[1], yy / n - at[1] ** 2];
  const turn = 0.5 * Math.atan2(2 * b, a - c);
  return { at, way: [Math.cos(turn), Math.sin(turn)] };
}
const sums = (points) => points.reduce((s, [x, y]) => [s[0] + 1, s[1] + x, s[2] + y, s[3] + x * x, s[4] + x * y, s[5] + y * y], [0, 0, 0, 0, 0, 0]);
const both = (a, b) => a.map((v, i) => v + b[i]);

// The circle that is nearest to all points: {centre, radius}, or null.
export function circleThrough(points) {
  const n = points.length;
  const [mx, my] = [points.reduce((s, p) => s + p[0], 0) / n, points.reduce((s, p) => s + p[1], 0) / n];
  let [uu, uv, vv, uz, vz] = [0, 0, 0, 0, 0];
  for (const p of points) {
    const [u, v] = [p[0] - mx, p[1] - my];
    const z = u * u + v * v;
    [uu, uv, vv, uz, vz] = [uu + u * u, uv + u * v, vv + v * v, uz + u * z, vz + v * z];
  }
  const det = uu * vv - uv * uv;
  if (Math.abs(det) < 1e-6 * (uu + vv) ** 2) return null;
  const [a, b] = [(uz * vv - vz * uv) / (2 * det), (vz * uu - uz * uv) / (2 * det)];
  return { centre: [a + mx, b + my], radius: Math.sqrt(a * a + b * b + (uu + vv) / n) };
}

const worst = (points, c) => points.reduce((m, p) => Math.max(m, Math.abs(distance(p, c.centre) - c.radius)), 0);

// Splits a run of pixels into straight pieces and round ones.
function split(points, slip, least, out) {
  if (points.length < 2) return;
  const [a, z] = [points[0], points.at(-1)];
  const long = distance(a, z);
  let [far, at] = [0, 0];
  for (let i = 1; i < points.length - 1; i += 1) {
    const d = long < 1 ? distance(points[i], a) : Math.abs(cross(minus(z, a), minus(points[i], a))) / long;
    if (d > far) [far, at] = [d, i];
  }
  // Paper is wavy: a long line may leave its chord a little more, before it is an arc.
  if (long >= 1 && far <= (long > 60 * slip ? 1.8 : 1) * slip) {
    out.lines.push(points);
    return;
  }
  // A short run that is bent by a pixel or two is a stroke, not an arc.
  if (points.length >= least && (points.length > 5 * least || far > 2 * slip)) {
    const c = circleThrough(points);
    if (c && c.radius < 40 * points.length && worst(points, c) <= slip) {
      out.rounds.push({ ...c, points });
      return;
    }
  }
  split(points.slice(0, at + 1), slip, least, out);
  split(points.slice(at), slip, least, out);
}

// Is there ink at this place, or right beside it?
const inkAt = ({ w, h, b }, x, y, r = 1) => {
  const [i, j] = [Math.round(x), Math.round(y)];
  for (let v = j - r; v <= j + r; v += 1) for (let u = i - r; u <= i + r; u += 1) if (u >= 0 && v >= 0 && u < w && v < h && b[v * w + u]) return true;
  return false;
};

// Do two short pieces that touch end to end lie near the straight line between their far ends?
function bent(l, p, slip) {
  if (distance(l.a, l.b) > 24 * slip || p.long < 4 * slip) return false;
  const [e, f] = [["a", "a"], ["a", "b"], ["b", "a"], ["b", "b"]].map((o) => ({ o, d: distance(l[o[0]], p[o[1]]) })).sort((x, y) => x.d - y.d)[0].o;
  const other = (k) => (k === "a" ? "b" : "a");
  const [u, v] = [l[other(e)], p[other(f)]];
  const long = distance(u, v);
  return distance(l[e], p[f]) < 3 * slip && long > 0.93 * (distance(l.a, l.b) + p.long) && [l[e], p[f]].every((x) => Math.abs(cross(minus(v, u), minus(x, u))) / long < 1.3 * slip);
}

// Pieces that lie in one straight line become one line: [{a, b, sum, long}]. A piece can come before what it touches has
// grown up to it, so it is done until nothing changes.
function joined(pieces, slip, gap) {
  let all = pieces.map((points) => ({ a: points[0], b: points.at(-1), sum: sums(points), long: distance(points[0], points.at(-1)) }));
  for (let n = Infinity, rounds = 0; all.length < n && rounds < 5; rounds += 1) {
    n = all.length;
    all = once(all, slip, gap);
  }
  return all;
}

function once(pieces, slip, gap) {
  const all = pieces.sort((p, q) => q.long - p.long);
  const out = [];
  const reach = (l) => {
    const { at, way } = lineThrough(l.sum);
    const on = (p) => dot(minus(p, at), way);
    return { at, way, s: [on(l.a), on(l.b)].sort((x, y) => x - y) };
  };
  const cells = new Map(); // of the lines that are kept, by the places along them
  const CELL = 64;
  const keysOf = (a, b) => {
    const n = Math.ceil(distance(a, b) / 32) + 1;
    const keys = new Set();
    for (let i = 0; i <= n; i += 1) {
      const [x, y] = [a[0] + ((b[0] - a[0]) * i) / n, a[1] + ((b[1] - a[1]) * i) / n].map((v) => Math.floor(v / CELL));
      for (const dx of [-1, 0, 1]) for (const dy of [-1, 0, 1]) keys.add((x + dx) * 65_536 + y + dy);
    }
    return keys;
  };
  const put = (l) => {
    for (const k of keysOf(l.a, l.b)) {
      if (!cells.has(k)) cells.set(k, new Set());
      cells.get(k).add(l);
    }
  };
  let left = all;
  for (let changed = true; changed;) {
    changed = false;
    const wait = [];
    for (const p of left) {
      const near = new Set([p.a, p.b].flatMap(([x, y]) => [...(cells.get(Math.floor(x / CELL) * 65_536 + Math.floor(y / CELL)) ?? [])]));
      const mine = p.long > 12 * slip ? lineThrough(p.sum).way : null;
      let best = null;
      for (const l of near) {
        const { at, way, s } = l.reach;
        const off = Math.max(...[p.a, p.b].map((q) => Math.abs(cross(way, minus(q, at)))));
        // Two short pieces of one stroke are bent where another line crosses it.
        if ((off > slip * 1.4 && !bent(l, p, slip)) || (mine && Math.abs(cross(way, mine)) > 0.06)) continue;
        const t = [p.a, p.b].map((q) => dot(minus(q, at), way)).sort((x, y) => x - y);
        const apart = Math.max(t[0] - s[1], s[0] - t[1]);
        if (apart <= gap && (!best || off < best.off)) best = { l, off, t };
      }
      if (best) {
        const { l, t } = best;
        const { at, way, s } = l.reach;
        const [low, high] = [Math.min(s[0], t[0]), Math.max(s[1], t[1])];
        Object.assign(l, { a: [at[0] + way[0] * low, at[1] + way[1] * low], b: [at[0] + way[0] * high, at[1] + way[1] * high], sum: both(l.sum, p.sum) });
        l.reach = reach(l);
        put(l);
        changed = true;
      } else if (p.long > 3 * slip) {
        const l = { ...p, reach: reach(p) };
        out.push(l);
        put(l);
        changed = true;
      } else wait.push(p);
    }
    left = changed ? wait : [];
  }
  return out.map(({ sum, reach: { at, way, s } }) => ({ a: [at[0] + way[0] * s[0], at[1] + way[1] * s[0]], b: [at[0] + way[0] * s[1], at[1] + way[1] * s[1]], sum, long: s[1] - s[0] }));
}

// Round pieces with the same middle and radius become one circle or arc: {centre, radius, from, sweep, full, share}.
function rounded(rounds, ink, cap) {
  const groups = [];
  for (const r of [...rounds].sort((a, b) => b.points.length - a.points.length)) {
    if (r.points.length < 0.5 * cap && r.radius > cap) continue;
    // A short arc alone says little about its circle; both together have to lie on one.
    let best = null;
    for (const g of groups) {
      if (worst(r.points, g) > 2 + 0.1 * g.radius) continue;
      const points = [...g.points, ...r.points];
      const c = circleThrough(points);
      const off = c ? worst(points, c) : Infinity;
      if (off < 1.6 + Math.min(0.006 * c.radius, 0.12 * cap) + 0.04 * cap && (!best || off < best.off)) best = { g, c, points, off };
    }
    if (best) Object.assign(best.g, best.c, { points: best.points });
    else groups.push({ ...r });
  }
  const out = [];
  for (const g of groups) {
    const { centre: [x, y], radius } = g;
    const n = Math.max(24, Math.round(2 * Math.PI * radius));
    const hit = Array.from({ length: n }, (_, i) => inkAt(ink, x + radius * Math.cos((2 * Math.PI * i) / n), y + radius * Math.sin((2 * Math.PI * i) / n), 1));
    const share = hit.filter(Boolean).length / n;
    if (share > 0.88 && g.points.length > 0.45 * n) {
      out.push({ centre: g.centre, radius, from: 0, sweep: 2 * Math.PI, share });
      continue;
    }
    // The part of the circle that its own points cover, without its largest gap.
    const at = g.points.map((p) => Math.atan2(p[1] - y, p[0] - x)).sort((a, b) => a - b);
    let [gap, first] = [at[0] + 2 * Math.PI - at.at(-1), at[0]];
    for (let i = 1; i < at.length; i += 1) if (at[i] - at[i - 1] > gap) [gap, first] = [at[i] - at[i - 1], at[i]];
    const sweep = 2 * Math.PI - gap;
    if (sweep * radius < 0.8 * cap || g.points.length < 0.4 * sweep * radius) continue;
    out.push({ centre: g.centre, radius, from: first, sweep, share, dash: g.points.length < 0.8 * sweep * radius });
  }
  return out;
}

// All lines and circles of the thinned picture. `cap`: the height of the letters; everything is measured by it.
export function linesOf(chains, ink, cap) {
  const slip = 0.9 + 0.03 * cap;
  const found = { lines: [], rounds: [] };
  for (const { points, open } of chains) {
    // A short run with a free end grows out of the corner of a thick line or of an arrow: it is no line of its own.
    if ((open[0] || open[1]) && !(open[0] && open[1]) && points.length < 0.28 * cap) continue;
    split(points, slip, 0.5 * cap, found);
  }
  const rounds = rounded(found.rounds, ink, cap);
  // Short straight pieces that lie on a circle belong to it.
  const lies = (p) => rounds.some((c) => c.sweep > 6 && worst([p[0], p[p.length >> 1], p.at(-1)], c) < slip);
  const lines = joined(found.lines.filter((p) => !(p.length < 1.2 * cap && lies(p))), slip, 0.24 * cap).filter(({ a, b }) => distance(a, b) > 0.2 * cap);
  for (const l of lines) level(l, 0.13 * cap);
  return { lines, rounds };
}

// A line that is level or upright but for a few pixels is made so: the paper is not flat, and the reader of CAD pages
// expects the exact lines of a program.
function level({ a, b }, slip) {
  for (const i of [0, 1]) if (Math.abs(a[i] - b[i]) <= slip && Math.abs(a[1 - i] - b[1 - i]) > 4 * Math.abs(a[i] - b[i])) a[i] = b[i] = (a[i] + b[i]) / 2;
}
