// What is drawn inside a flat outline and belongs to none of its sizes (#31): a step, a pocket, a bend, a thread or hatching is
// drawn with thin lines too, and a plate without it would be another part. So each thin line has to be explained: as the line
// of a size, one that leads to it, or the middle of a hole. What is left is asked. Plane geometry. Original code.

import { isInside } from "./flat-holes.js";
import { distance, toSegment } from "./geometry.js";

const LEAST = 1; // heights of a letter: with less than this left over it is dirt
const cross = (a, b) => a[0] * b[1] - a[1] * b[0];
const wayOf = ({ a, b }) => {
  const long = distance(a, b) || 1;
  return [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
};
const offLine = (p, { a }, way) => Math.abs(cross(way, [p[0] - a[0], p[1] - a[1]]));

// [[from, to]]: the lines and rounds that nothing explains, all in pixels. {lines, rounds, arrows} are those of the sheet
// (scan.js); `small`: the pieces of ink that are as small as letters and stand in no text.
export function unexplained({ lines, rounds, arrows }, { corners, holes, half }, cap, small) {
  const edges = corners.map((a, i) => ({ a, b: corners[(i + 1) % corners.length] }));
  const onEdge = (p) => edges.some(({ a, b }) => toSegment(p, a, b) < half + 2);
  const onHole = (p) => holes.some((h) => Math.abs(distance(p, h.centre) - h.radius) < half + 2);
  const middle = ({ a, b }) => [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
  const inHere = (l) => [l.a, middle(l), l.b].some((p) => isInside(p, corners) && !onEdge(p));
  const mine = lines.map((l) => ({ ...l, way: wayOf(l), long: distance(l.a, l.b) }))
    .filter((l) => l.long > 0.25 * cap && inHere(l) && ![l.a, middle(l), l.b].every((p) => onEdge(p) || onHole(p)));
  const tips = arrows.map((a) => ({ ...a, back: [a.tip[0] - a.way[0] * a.long, a.tip[1] - a.way[1] * a.long] }));
  const fromHole = (l, p) => holes.some((h) => offLine(h.centre, l, l.way) < 0.15 * cap && distance(p, h.centre) < h.radius + 1.5 * cap);
  const fromCorner = (p) => corners.some((c) => distance(p, c) < cap);
  // The line under an arrow, and the one that an arrow ends at, near its own end. That one begins at a corner or in a hole: one
  // that goes on across the part can be a bend or a step.
  const size = (l) => tips.some((t) => Math.abs(cross(l.way, t.way)) < 0.2 && offLine(t.tip, l, l.way) < 0.3 * cap && [t.tip, t.back].some((p) => toSegment(p, l.a, l.b) < 0.4 * cap));
  const leads = (l) => tips.some((t) => offLine(t.tip, l, l.way) < 0.25 * cap && [[l.a, l.b], [l.b, l.a]].some(([near, far]) => distance(t.tip, near) < 0.9 * cap && (fromHole(l, far) || fromCorner(far))));
  // The cross of a hole, or a line from one middle to another.
  const centre = (l) => fromHole(l, l.a) && fromHole(l, l.b);
  // The two sides of an arrow, when it is found as lines too.
  const head = (l) => l.long < 1.6 * cap && tips.some((t) => [l.a, l.b].every((p) => toSegment(p, t.tip, t.back) < 0.75 * t.wide + 2));
  const why = new Map(mine.map((l) => [l, size(l) ? "size" : leads(l) || head(l) ? "leads" : centre(l) ? "centre" : null]));
  for (let more = true; more;) {
    more = false;
    for (const l of mine) if (!why.get(l)) {
      const from = mine.find((o) => {
        if (!why.get(o)) return false;
        const gap = Math.min(...[o.a, o.b].flatMap((p) => [distance(p, l.a), distance(p, l.b)]));
        const straight = Math.abs(cross(o.way, l.way)) < 0.05 && offLine(l.a, o, o.way) < 0.15 * cap;
        // A line goes on behind its number, and the line of a leader has a bend.
        return straight ? gap < 6 * cap : why.get(o) === "size" && gap < 0.3 * cap && l.long < 4 * cap;
      });
      if (from) {
        why.set(l, why.get(from));
        more = true;
      }
    }
  }
  const out = mine.filter((l) => !why.get(l)).map(({ a, b }) => [a, b]);
  for (const c of rounds) {
    const at = (t) => [c.centre[0] + c.radius * Math.cos(t), c.centre[1] + c.radius * Math.sin(t)];
    const way = Array.from({ length: 13 }, (_, i) => at(c.from + (c.sweep * i) / 12));
    if (!way.some((p) => isInside(p, corners) && !onEdge(p)) || way.every((p) => onHole(p) || onEdge(p))) continue;
    // The arc of an angle has an arrow on it.
    if (tips.some((t) => Math.abs(distance(t.tip, c.centre) - c.radius) < 0.4 * cap && way.some((p) => distance(p, t.tip) < Math.max(1.5 * cap, (c.sweep * c.radius) / 10)))) continue;
    for (let i = 1; i < way.length; i += 1) out.push([way[i - 1], way[i]]);
  }
  for (const p of small) {
    const middle = [(p.x0 + p.x1) / 2, (p.y0 + p.y1) / 2];
    const size = Math.max(p.x1 - p.x0, p.y1 - p.y0) + 1;
    const has = ([x, y], more = 2) => x > p.x0 - more && x < p.x1 + more && y > p.y0 - more && y < p.y1 + more;
    if (size < 0.12 * cap || p.n < 8 || !isInside(middle, corners) || onEdge(middle)) continue;
    if (holes.some((h) => distance(h.centre, middle) < 0.3 * cap || Math.abs(distance(h.centre, middle) - h.radius) < half + 3)) continue;
    if (arrows.some((t) => has(t.tip, 3))) continue;
    if (mine.some((l) => toSegment(middle, l.a, l.b) < size / 2 + 2 && (why.get(l) || l.long > size))) continue; // judged above
    const [a, b, c, d] = [[p.x0, p.y0], [p.x1, p.y0], [p.x1, p.y1], [p.x0, p.y1]];
    out.push([a, b], [b, c], [c, d], [d, a]);
  }
  return out.reduce((s, [a, b]) => s + distance(a, b), 0) > LEAST * cap ? out : [];
}
