// The holes of a flat part in a clean picture (#31): full circles that are drawn as heavy as the edges, which size is for which
// of them, and whether each one has room in the part. A round that is no plain hole ends the outline with a reason, so that
// nothing is built without it. School geometry. Original code.

import { distance, toSegment } from "./geometry.js";

const SAME = 1.5; // pixels between the radii of two holes that are equal

// The ink across a line at a place: {n: how much, off: where its middle lies beside the place}. `n`ormal is a unit vector.
export function across({ w, h, g }, [x, y], [u, v], reach) {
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

export function isInside(p, corners) {
  let inside = false;
  corners.forEach((a, i) => {
    const b = corners[(i + 1) % corners.length];
    if ((a[1] > p[1]) !== (b[1] > p[1]) && p[0] < a[0] + ((b[0] - a[0]) * (p[1] - a[1])) / (b[1] - a[1])) inside = !inside;
  });
  return inside;
}

// How much of a round is as heavy as an edge, 0 to 1.
function heavyOn(pic, { centre, radius }, from, sweep, above, reach) {
  const n = Math.max(24, Math.round(sweep * Math.max(12, radius / 2)));
  let heavy = 0;
  for (let i = 0; i < n; i += 1) {
    const a = from + (sweep * (i + 0.5)) / n;
    const way = [Math.cos(a), Math.sin(a)];
    if (across(pic, [centre[0] + way[0] * radius, centre[1] + way[1] * radius], way, Math.min(reach, 0.6 * radius)).n > above) heavy += 1;
  }
  return heavy / n;
}

// Small circles are as large as letters, and the reader of scans takes them for some: each piece of ink that is as wide as it
// is high, and hollow, as a round. `list`: the pieces that stand in no word.
export function smallRounds(pic, list, cap) {
  const inkAt = (x, y) => 255 - (pic.g[Math.round(y) * pic.w + Math.round(x)] ?? 255);
  const N = 32;
  return list.flatMap(({ x0, y0, x1, y1 }) => {
    const [w, h] = [x1 - x0 + 1, y1 - y0 + 1];
    const [centre, outer] = [[(x0 + x1) / 2, (y0 + y1) / 2], (w + h) / 4];
    if (Math.abs(w - h) > 2 + 0.06 * w || outer < 4 || outer > 1.2 * cap) return [];
    let [sum, far, inner] = [0, 0, 0];
    for (let i = 0; i < N; i += 1) {
      const way = [Math.cos((2 * Math.PI * i) / N), Math.sin((2 * Math.PI * i) / N)];
      for (let r = 0.4 * outer; r <= outer + 1.5; r += 0.25) {
        const ink = inkAt(centre[0] + way[0] * r, centre[1] + way[1] * r);
        [sum, far] = [sum + ink, far + ink * r];
      }
      inner += inkAt(centre[0] + way[0] * 0.3 * outer, centre[1] + way[1] * 0.3 * outer) > 100 ? 1 : 0;
    }
    return sum && inner < 0.4 * N ? [{ centre, radius: far / sum, from: 0, sweep: 2 * Math.PI, small: true }] : [];
  });
}

// {holes: [{centre, radius}]}, or {holes: [], wrong: {why, at}}. `corners`: of the outline, when there is one.
export function holesIn(pic, rounds, above, reach, cap, corners) {
  const holes = [];
  const stop = (why, { centre }) => ({ holes: [], wrong: { why, at: centre } });
  for (const c of [...rounds].sort((p, q) => q.sweep - p.sweep)) {
    if ((!c.small && (c.radius < 0.2 * cap || c.sweep * c.radius < 1.2 * cap)) || heavyOn(pic, c, c.from, c.sweep, above, reach) <= 0.7) continue;
    if (holes.some((h) => distance(h.centre, c.centre) < 3 && Math.abs(h.radius - c.radius) < 3)) continue;
    // All the way round there is an edge, or it is a corner, a slot or a circle with a gap.
    if (heavyOn(pic, c, 0, 2 * Math.PI, above, reach) < 0.97) {
      if (c.small) continue; // it is told as something that is drawn there (flat-more.js)
      return stop("round", c);
    }
    const { centre, radius } = c;
    if (holes.some((h) => distance(h.centre, centre) < h.radius + radius)) return stop("rings", c);
    if (corners && !isInside(centre, corners)) return stop("more", c);
    holes.push({ centre, radius });
  }
  // From the upper left one on, in rows.
  holes.sort((p, q) => (Math.abs(p.centre[1] - q.centre[1]) > SAME ? p.centre[1] - q.centre[1] : p.centre[0] - q.centre[0]));
  return { holes, wrong: null };
}

const equal = (holes, i, k) => Math.abs(holes[i].radius - holes[k].radius) < SAME;
export const equalTo = (holes, i) => holes.map((_, k) => k).filter((k) => equal(holes, i, k));

// Which holes each size is for: {of: Map(id -> [hole]), free: [hole]}. As the plugin does it (flat_holes.rs): a size stands at
// one circle, and a count means equal ones, the nearest first. `rows`: {id, tie: {round}, size: {count, typical}}.
export function coverOf(holes, rows) {
  const of = new Map(rows.map((r) => [r.id, [r.tie.round]]));
  const taken = new Set(rows.map((r) => r.tie.round));
  const free = [];
  holes.forEach((hole, i) => {
    if (taken.has(i)) return;
    const mine = rows.filter((r) => equal(holes, r.tie.round, i) && (r.size.typical || of.get(r.id).length < r.size.count))
      .sort((p, q) => distance(holes[p.tie.round].centre, hole.centre) - distance(holes[q.tie.round].centre, hole.centre))[0];
    if (mine) of.get(mine.id).push(i);
    else free.push(i);
  });
  return { of, free };
}

// Does each hole lie in the part, with material around it? Places and radii in the unit of the drawing.
export const haveRoom = (outline, holes) => holes.every(({ centre, radius }, i) => isInside(centre, outline)
  && outline.every((a, k) => toSegment(centre, a, outline[(k + 1) % outline.length]) > radius)
  && holes.slice(0, i).every((h) => distance(h.centre, centre) > h.radius + radius));
