// Works out a flat outline from its sizes and never from the pixels (#31). Corners that a level or upright edge joins share a
// place; each size ties two places together, and a slope ties them by its length and its angle. What follows from the sizes
// is followed until nothing new comes. The picture only says on which side a corner lies. School geometry. Original code.

import { circle, distance } from "./geometry.js";
import { layOf } from "./flat-edges.js";
import { legOf, longOf, minusOf, nothing, plus, sizeOf, sizeSum, slopeOf, times, turned } from "./flat-sum.js";

const AXES = ["x", "y"];
const K = { x: 0, y: 1 };
// How far a number may be from what its line measures: pixels, and a little for the stretch of the picture.
const SLIP = { pixels: 1.2, round: 2, share: 0.004, degrees: 0.5 };
export const fitsLine = (value, { kind, long }, perUnit) => (kind === "angle" ? Math.abs(value - long) <= SLIP.degrees
  : Math.abs(value * perUnit - measureOf(kind, long)) <= Math.max(kind === "length" ? SLIP.pixels : SLIP.round, SLIP.share * long));
// A round is as long as its diameter; the size of a radius is half of it.
export const measureOf = (kind, long) => (kind === "radius" ? long / 2 : long);
const full = (a, by) => ((a % by) + by) % by;

// {n, corners, sides: [{a, b, lay}], levels: {x: [level of each corner], y}, at: {x: [pixels of each level], y}}, or null when a
// picture cannot say whether an edge is level. Corners that share a level are put exactly on it. Behind the `n` corners come
// the middles of the holes, each with levels of its own: that two of them stand in one line has to be said.
export function shapeOf(outline, holes = []) {
  const n = outline.length;
  const found = [...outline, ...holes.map((h) => h.centre)];
  const sides = outline.map((p, i) => ({ a: i, b: (i + 1) % n, lay: layOf(p, outline[(i + 1) % n]) }));
  if (sides.some(({ lay }) => !lay)) return null;
  const levels = {};
  const at = {};
  for (const axis of AXES) {
    const of = found.map((_, i) => i);
    for (const { a, b, lay } of [...sides, ...sides]) if (lay === (axis === "x" ? "upright" : "level")) of[a] = of[b] = Math.min(of[a], of[b]);
    // Three corners in a row on one line, around the first one.
    for (let i = 0; i < n; i += 1) while (of[of[i]] !== of[i]) of[i] = of[of[i]];
    const names = [...new Set(of)];
    levels[axis] = of.map((l) => names.indexOf(l));
    at[axis] = names.map((l) => {
      const all = found.filter((_, i) => of[i] === l).map((p) => p[K[axis]]);
      return all.reduce((s, v) => s + v, 0) / all.length;
    });
  }
  return { n, holes, sides, levels, at, corners: found.map((_, i) => AXES.map((axis) => at[axis][levels[axis][i]])) };
}

// What the sizes tie together. A size: {id, value, text, tie}; a tie is one of
// {axis, from, to}: from one level to the next one, in the direction of the pixels; {slant: [corner, corner]};
// {angle: {sides: [i, k], sweep}}: clockwise from side i to side k; {round: hole}: across a hole, no place follows from it; {same: {axis, a, b}}: two levels are one.
class Net {
  constructor(shape, sizes, slack) {
    Object.assign(this, { shape, edges: { x: [], y: [] }, slants: new Map(), ways: new Map() });
    const sum = (s) => sizeSum(s, s.tie.angle ? slack.angle : slack.length);
    for (const s of sizes) {
      const { axis, same } = s.tie;
      if (axis && !this.way(axis, s.tie.from, s.tie.to)) this.edges[axis].push({ from: s.tie.from, to: s.tie.to, sum: sum(s) });
      if (same && !this.way(same.axis, same.a, same.b)) this.edges[same.axis].push({ from: same.a, to: same.b, sum: nothing() });
    }
    for (const { a, b, lay } of shape.sides) if (lay === "slope") this.slants.set(`${Math.min(a, b)}-${Math.max(a, b)}`, { a, b, long: null });
    for (const s of sizes) if (s.tie.slant) {
      const [a, b] = [...s.tie.slant].sort((p, q) => p - q);
      const slant = this.slants.get(`${a}-${b}`) ?? { a, b, long: null };
      slant.long ??= sum(s);
      this.slants.set(`${a}-${b}`, slant);
    }
    this.angles = sizes.filter((s) => s.tie.angle).map((s) => ({ ...s.tie.angle, sum: sum(s) }));
    shape.sides.forEach(({ lay }, i) => { if (lay !== "slope") this.ways.set(i, turned(lay === "level" ? 0 : 90)); });
    while (this.step());
  }

  // From one level to another as a sum of sizes, over as few of them as can be; null when nothing leads there.
  way(axis, from, to) {
    const came = new Map([[from, nothing()]]);
    for (const at of came.keys()) {
      if (at === to) break;
      for (const e of this.edges[axis]) {
        if (e.from === at && !came.has(e.to)) came.set(e.to, plus(came.get(at), e.sum));
        if (e.to === at && !came.has(e.from)) came.set(e.from, plus(came.get(at), e.sum, -1));
      }
    }
    return came.get(to) ?? null;
  }

  between(axis, a, b) {
    return this.way(axis, this.shape.levels[axis][a], this.shape.levels[axis][b]);
  }

  // The angle of a slope to the level, 0 to 90 degrees, when an angle of the drawing gives it.
  tilt(side) {
    const way = this.ways.get(side);
    if (!way) return null;
    const halves = 180 * Math.floor(way.value / 180);
    const rest = way.value - halves;
    return rest <= 90 ? plus(way, turned(halves), -1) : plus(turned(180 + halves), way, -1);
  }

  sideOf({ a, b }) {
    return this.shape.sides.findIndex((s) => (s.a === a && s.b === b) || (s.a === b && s.b === a));
  }

  // One more thing that follows; false when nothing does.
  step() {
    for (const { sides: [i, k], sum } of this.angles) {
      for (const [from, to, sign] of [[i, k, 1], [k, i, -1]]) {
        if (!this.ways.has(from) || this.ways.has(to)) continue;
        this.ways.set(to, plus(this.ways.get(from), sum, sign));
        return true;
      }
    }
    for (const slant of this.slants.values()) {
      const { a, b, long } = slant;
      const [dx, dy] = AXES.map((axis) => this.between(axis, a, b));
      if (dx && dy) continue;
      const side = this.sideOf(slant);
      const tilt = side < 0 ? null : this.tilt(side);
      const [level, upright] = [dx, dy].map((d) => d && sizeOf(d));
      let gives = null;
      if (tilt && long) gives = [times.cos(long, tilt), times.sin(long, tilt)];
      else if (tilt && level) gives = [null, times.tan(level, tilt)];
      else if (tilt && upright) gives = [times.cot(upright, tilt), null];
      else if (long && level) gives = [null, legOf(long, level)];
      else if (long && upright) gives = [legOf(long, upright), null];
      if (!gives) continue;
      let new_ = false;
      AXES.forEach((axis, k) => {
        if ([dx, dy][k] || !gives[k]) return;
        const [from, to] = [a, b].map((c) => this.shape.levels[axis][c]);
        const ahead = this.shape.at[axis][to] > this.shape.at[axis][from];
        this.edges[axis].push({ from, to, sum: ahead ? gives[k] : minusOf(gives[k]) });
        new_ = true;
      });
      if (new_) return true;
    }
    return false;
  }

  // The direction of a side in degrees, 0 to 180 clockwise from the level, from an angle or from how far it goes.
  direction(side) {
    if (this.ways.has(side)) return this.ways.get(side);
    const { a, b } = this.shape.sides[side];
    const [dx, dy] = AXES.map((axis) => this.between(axis, a, b));
    if (!dx || !dy) return null;
    const slope = slopeOf(sizeOf(dx), sizeOf(dy));
    return dx.value * dy.value > 0 ? slope : plus(turned(180), slope, -1);
  }

  // What a tie measures, from the sizes; null when they do not say it.
  valueOf(tie) {
    if (tie.round !== undefined) return null;
    if (tie.axis) return this.way(tie.axis, tie.from, tie.to);
    if (tie.slant) {
      const [dx, dy] = AXES.map((axis) => this.between(axis, ...tie.slant));
      return dx && dy ? longOf(sizeOf(dx), sizeOf(dy)) : null;
    }
    const { sides, sweep } = tie.angle;
    const [from, to] = sides.map((s) => this.direction(s));
    if (!from || !to) return null;
    const turn = plus(to, from, -1);
    return plus(turn, turned(180 * Math.round((sweep - turn.value) / 180)));
  }

  // The parts that hang together along an axis: [[levels], ...]. One part: everything there is known.
  parts(axis) {
    const left = new Set(this.shape.at[axis].keys());
    const out = [];
    while (left.size) {
      const [first] = left;
      const mine = [...left].filter((l) => this.way(axis, first, l));
      for (const l of mine) left.delete(l);
      out.push(mine);
    }
    return out;
  }

  done() {
    return AXES.every((axis) => this.parts(axis).length === 1);
  }

  // The corners in true size, from the first one on, x to the right and y down.
  corners() {
    return this.shape.corners.map((_, i) => AXES.map((axis) => this.between(axis, 0, i)));
  }
}

export const netOf = (shape, sizes, slack) => new Net(shape, sizes, slack);

// What a side of the outline measures, as a tie.
export function tieOfSide(shape, i) {
  const { a, b, lay } = shape.sides[i];
  if (lay === "slope") return { slant: [a, b] };
  return tieOfLevels(shape, lay === "level" ? "x" : "y", a, b);
}

function tieOfLevels({ levels, at }, axis, a, b) {
  const [from, to] = [a, b].map((c) => levels[axis][c]).sort((p, q) => at[axis][p] - at[axis][q]);
  return { axis, from, to };
}

// How long a tie is in the picture: pixels, or degrees.
export function pixelsOf({ at, corners, holes }, tie) {
  if (tie.round !== undefined) return 2 * holes[tie.round].radius;
  if (tie.axis) return Math.abs(at[tie.axis][tie.to] - at[tie.axis][tie.from]);
  return tie.slant ? distance(...tie.slant.map((c) => corners[c])) : tie.angle.sweep;
}

export function sameTie(p, q) {
  if (p.round !== undefined || q.round !== undefined) return p.round === q.round;
  if (p.axis) return p.axis === q.axis && p.from === q.from && p.to === q.to;
  if (p.slant) return Boolean(q.slant) && [...p.slant].sort().join() === [...q.slant].sort().join();
  return Boolean(q.angle) && Boolean(p.angle) && p.angle.sides.join() === q.angle.sides.join();
}

// Which corners or edges a dimension line measures, or null when that is not clear. `reach`: how far a tip may be off.
export function tieOf(shape, mark, reach) {
  if (["diameter", "radius"].includes(mark.kind)) {
    const c = circle(...mark.points);
    const near = c ? shape.holes.findIndex((h) => distance(h.centre, c.centre) < reach && Math.abs(h.radius - c.radius) < reach) : -1;
    return near < 0 ? null : { round: near };
  }
  if (mark.kind === "angle") {
    // The arrows say which angle is meant, the edges how large it is.
    const [from, to] = mark.sides.map((s) => shape.sides[s]).map(({ a, b }) => (Math.atan2(shape.corners[b][1] - shape.corners[a][1], shape.corners[b][0] - shape.corners[a][0]) * 180) / Math.PI);
    const turn = full(to - from, 180);
    const sweep = turn + 180 * Math.round(((mark.sweep * 180) / Math.PI - turn) / 180);
    return { angle: { sides: mark.sides, sweep } };
  }
  const { a, b } = mark;
  const turn = full((Math.atan2(b[1] - a[1], b[0] - a[0]) * 180) / Math.PI, 180);
  const off = Math.min(turn, 180 - turn);
  const axis = off < 1.2 ? "x" : Math.abs(turn - 90) < 1.2 ? "y" : null;
  if (axis) {
    const other = axis === "x" ? 1 : 0;
    const ends = [a, b].map((p) => {
      const near = shape.at[axis].map((v, l) => ({ l, off: Math.abs(v - p[K[axis]]) })).filter((o) => o.off < reach).sort((x, y) => x.off - y.off);
      if (!near.length) return null;
      // Edges in one line: the size belongs to the one that its extension line begins at, the nearest.
      const alike = near.filter((o) => Math.abs(shape.at[axis][o.l] - shape.at[axis][near[0].l]) < 1.2);
      if (alike.length < near.length) return null;
      const far = ({ l }) => Math.min(...shape.corners.map((c, i) => (shape.levels[axis][i] === l ? Math.abs(c[other] - p[other]) : Infinity)));
      return alike.sort((x, y) => far(x) - far(y))[0].l;
    });
    if (ends.includes(null) || ends[0] === ends[1]) return null;
    const [from, to] = ends.sort((p, q) => shape.at[axis][p] - shape.at[axis][q]);
    return { axis, from, to };
  }
  const long = distance(a, b);
  const way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
  const on = (p) => p[0] * way[0] + p[1] * way[1];
  const pairs = [];
  shape.corners.forEach((p, i) => shape.corners.forEach((q, k) => {
    if (i === k || Math.abs(on(p) - on(a)) > reach || Math.abs(on(q) - on(b)) > reach) return;
    const d = [q[0] - p[0], q[1] - p[1]];
    if (Math.abs(d[0] * way[1] - d[1] * way[0]) < 0.02 * long) pairs.push([i, k]);
  }));
  return pairs.length === 1 ? { slant: pairs[0] } : null;
}
