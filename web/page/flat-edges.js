// Finds the one closed outline of a clean picture of a flat part (#31): its edges are drawn heavier than all other lines, so
// the ink across each line is weighed, the heavy ones are fitted by least squares and followed from corner to corner.
// Textbook methods (weighted line fit, a walk around a polygon). Original code.

import { distance } from "./geometry.js";
import { lineThrough } from "./scan-lines.js";

const LEVEL = 0.35; // degrees: an edge that is less askew was meant to be level or upright
const UNSURE = 1.1; // up to here nobody can say, from a picture, whether it was
const HEAVIER = 1.7; // edges weigh at least so many times as much as other lines

const minus = (a, b) => [a[0] - b[0], a[1] - b[1]];
const cross = (a, b) => a[0] * b[1] - a[1] * b[0];
const median = (list) => [...list].sort((a, b) => a - b)[list.length >> 1];

export const none = (why, at = null) => ({ state: "none", why, at });

// The ink across a line at a place: {n: how much, off: where its middle lies beside the place}. `n`ormal is a unit vector.
function across({ w, h, g }, [x, y], [u, v], reach) {
  let [sum, off] = [0, 0];
  for (let s = -reach; s <= reach; s += 0.5) {
    const [i, j] = [Math.round(x + u * s), Math.round(y + v * s)];
    if (i < 0 || j < 0 || i >= w || j >= h) continue;
    const ink = 255 - g[j * w + i];
    sum += ink;
    off += ink * s;
  }
  return { n: sum / 2, off: sum ? off / sum : 0 };
}

// How heavy a line is, pixel by pixel along it.
function weigh(pic, { a, b }, reach) {
  const long = distance(a, b);
  const way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
  const normal = [-way[1], way[0]];
  // Edges are often found a little short: a look past both ends.
  return Array.from({ length: Math.round(long) + 9 }, (_, i) => {
    const p = [a[0] + way[0] * (i - 4), a[1] + way[1] * (i - 4)];
    const { n, off } = across(pic, p, normal, reach);
    return { n, at: [p[0] + normal[0] * off, p[1] + normal[1] * off] };
  });
}

// The weight that parts edges from other lines, or null when the lines of the drawing are all alike.
function parting(weighed, cap) {
  const all = weighed.filter((l) => l.list.length > 1.5 * cap).map((l) => ({ n: median(l.list.map((p) => p.n)), long: l.list.length })).sort((a, b) => a.n - b.n);
  let best = null;
  for (let i = 1; i < all.length; i += 1) {
    const by = all[i].n / Math.max(1, all[i - 1].n);
    if (by > HEAVIER && (!best || by > best.by)) best = { by, i };
  }
  if (!best) return null;
  return Math.sqrt(all[best.i].n * all[best.i - 1].n);
}

// The straight line through the middle of the ink of a run, without the places where something else touches it.
function fitted(points) {
  const sum = (list) => list.reduce((s, [x, y]) => [s[0] + 1, s[1] + x, s[2] + y, s[3] + x * x, s[4] + x * y, s[5] + y * y], [0, 0, 0, 0, 0, 0]);
  let kept = points;
  let line = lineThrough(sum(kept));
  for (const slip of [1.5, 0.8, 0.5]) {
    const near = points.filter((p) => Math.abs(cross(line.way, minus(p, line.at))) <= slip);
    if (near.length < 0.5 * points.length || near.length < 4) break;
    kept = near;
    line = lineThrough(sum(kept));
  }
  return line;
}

function runOf(points) {
  const { at, way } = fitted(points);
  const on = (p) => (p[0] - at[0]) * way[0] + (p[1] - at[1]) * way[1];
  const [s, t] = [on(points[0]), on(points.at(-1))].sort((x, y) => x - y);
  return { at, way, points, ends: [s, t].map((d) => [at[0] + way[0] * d, at[1] + way[1] * d]), long: t - s };
}

// The heavy parts of a line.
function heavy({ list }, above, least) {
  const out = [];
  let [from, last] = [-1, -1];
  const end = () => {
    if (from >= 0 && last - from >= least) out.push(runOf(list.slice(from, last + 1).map((p) => p.at)));
    from = -1;
  };
  list.forEach(({ n }, i) => {
    if (n > above) {
      if (from < 0) from = i;
      last = i;
    } else if (from >= 0 && i - last > 3) end();
  });
  end();
  return out;
}

const bend = (p, q) => Math.asin(Math.min(1, Math.abs(cross(p.way, q.way))));

function meet(p, q) {
  const d = cross(p.way, q.way);
  if (Math.abs(d) < 0.02) return null;
  const t = cross(minus(q.at, p.at), q.way) / d;
  return [p.at[0] + p.way[0] * t, p.at[1] + p.way[1] * t];
}

// Runs in one straight line that touch or overlap are one: a line that crosses an edge can break it.
function whole(runs, gap) {
  const all = [...runs].sort((p, q) => q.long - p.long);
  for (let i = 0; i < all.length; i += 1) for (let k = i + 1; k < all.length; k += 1) {
    const [p, q] = [all[i], all[k]];
    const off = Math.max(...q.ends.map((e) => Math.abs(cross(p.way, minus(e, p.at)))));
    if (off > 1.6 || (q.long > 3 * gap && bend(p, q) > 0.03)) continue;
    const on = (e) => (e[0] - p.at[0]) * p.way[0] + (e[1] - p.at[1]) * p.way[1];
    const [a, b] = [p.ends.map(on), q.ends.map(on).sort((x, y) => x - y)];
    if (b[0] > a[1] + gap || b[1] < a[0] - gap) continue;
    const points = [...p.points, ...q.points].sort((x, y) => on(x) - on(y));
    all[i] = runOf(points);
    all.splice(k, 1);
    k = i;
  }
  return all;
}

// The closed way from run to run: the runs in turn, or why there is none.
function around(runs, reach) {
  const ends = runs.flatMap((run, i) => run.ends.map((at, side) => ({ i, side, at, run })));
  for (const e of ends) {
    const near = ends.filter((o) => o.i !== e.i).map((o) => {
      const at = meet(e.run, o.run);
      return { o, at, d: at ? Math.max(distance(at, e.at), distance(at, o.at)) : Infinity };
    }).filter(({ d }) => d <= reach).sort((a, b) => a.d - b.d);
    [e.next] = near;
    // Three edges at one place: the inside of the part has edges too.
    e.fork = near.length > 1 ? near[1].at : null;
  }
  const loops = [];
  const seen = new Set();
  for (const first of ends) {
    if (seen.has(first.i) || first.side) continue;
    const loop = [];
    let [e, fork] = [ends.find((x) => x.i === first.i && x.side === 1), null];
    for (let n = 0; n <= runs.length; n += 1) {
      const back = e.next?.o.next?.o === e;
      if (!back) break;
      fork ??= e.fork;
      loop.push({ run: e.run, i: e.i, corner: e.next.at });
      const other = e.next.o;
      if (other.i === first.i) {
        if (other.side === 0 && loop.length > 2) loops.push({ loop, fork });
        break;
      }
      e = ends.find((x) => x.i === other.i && x.side !== other.side);
    }
    for (const { i } of loop) seen.add(i);
  }
  return loops;
}

export const area = (corners) => corners.reduce((s, p, i) => s + cross(p, corners[(i + 1) % corners.length]), 0) / 2;

// "level", "upright", "slope", or null when a picture cannot say it.
export function layOf(a, b) {
  const [dx, dy] = [Math.abs(a[0] - b[0]), Math.abs(a[1] - b[1])];
  const off = (Math.atan2(Math.min(dx, dy), Math.max(dx, dy)) * 180) / Math.PI;
  // A short edge can be askew by a part of a pixel.
  const slack = (Math.atan2(0.35, Math.max(dx, dy)) * 180) / Math.PI;
  if (off <= Math.max(LEVEL, slack)) return dx > dy ? "level" : "upright";
  return off < UNSURE + slack ? null : "slope";
}

// {state: "outline", corners, heavy, half} from the evened picture, its lines and circles: the corners clockwise as the
// picture is seen, from the upper left one on. `half`: how far the ink of an edge reaches from its middle. Or {state: "none", why, at}.
export function outlineOf(pic, { lines, rounds }, cap) {
  const reach = Math.min(9, Math.max(4, 0.2 * cap));
  const weighed = lines.filter(({ a, b }) => distance(a, b) > 0.3 * cap).map((l) => ({ list: weigh(pic, l, reach) }));
  const above = parting(weighed, cap);
  if (!above) return none("alike");
  const runs = whole(weighed.flatMap((l) => heavy(l, above, 0.3 * cap)), 0.35 * cap);
  const loops = around(runs, 0.4 * cap).map((l) => ({ ...l, corners: l.loop.map(({ corner }) => corner) }));
  loops.sort((p, q) => Math.abs(area(q.corners)) - Math.abs(area(p.corners)));
  const [best] = loops;
  // An edge that is a part of a circle, or a hole: what this module cannot do yet.
  const round = rounds.find((c) => {
    const n = Math.max(12, Math.round(c.sweep * 12));
    const on = Array.from({ length: n }, (_, i) => {
      const a = c.from + (c.sweep * (i + 0.5)) / n;
      const way = [Math.cos(a), Math.sin(a)];
      return across(pic, [c.centre[0] + way[0] * c.radius, c.centre[1] + way[1] * c.radius], way, Math.min(reach, 0.6 * c.radius)).n;
    });
    return c.sweep * c.radius > 1.2 * cap && c.radius > 0.4 * cap && on.filter((v) => v > above).length > 0.7 * n;
  });
  if (round) return none("round", round.centre);
  if (!best) return none("open");
  if (best.fork) return none("inside", best.fork);
  const used = new Set(best.loop.map(({ i }) => i));
  const more = runs.find((r, i) => !used.has(i) && r.long > 1.6 * cap);
  if (more) return none("more", more.ends[0]);
  let corners = area(best.corners) < 0 ? [...best.corners].reverse() : best.corners;
  const first = corners.reduce((m, p, i) => (p[0] + p[1] < corners[m][0] + corners[m][1] ? i : m), 0);
  corners = [...corners.slice(first), ...corners.slice(0, first)];
  const thick = median(best.loop.flatMap(({ run }) => run.points.map((p) => across(pic, p, [-run.way[1], run.way[0]], reach).n)));
  return { state: "outline", corners, heavy: above, half: Math.min(reach, thick / 255 / 2 + 1) };
}
