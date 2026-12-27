// The round line of an angle that a file draws in pieces (#65). When the places of a file lie on a grid, each short piece
// gives a circle of its own, points away from that of the next one. Here pieces that go on end to end are put together, when
// all their points lie on one circle. The circle through many points: Kasa's least squares, a sum that is solved directly.
// Used for the round lines of angles only: the circles of the part stay as they are drawn. Original code.

import { distance } from "./geometry.js";
import { Near } from "./read-near.js";

const TOUCH = 0.05; // points: one piece ends where the next one begins
const OFF = 0.15; // points: places that are rounded to a grid of up to 0.12, and the curve between them
const ROUGH = 0.02; // points: an exact file is nearer to its circle, also with one curve for a quarter of it
const SLIP = 0.6; // points, as for the ends of a length (read.js)

const at = (a, t) => [a.centre[0] + a.radius * Math.cos(a.from + t * a.sweep), a.centre[1] + a.radius * Math.sin(a.from + t * a.sweep)];

// {centre, radius, off: how far the farthest point is from it}, or null.
export function fit(points) {
  const n = points.length;
  const [mx, my] = [0, 1].map((i) => points.reduce((s, p) => s + p[i], 0) / n);
  let [uu, vv, uv, uz, vz] = [0, 0, 0, 0, 0];
  for (const [x, y] of points) {
    const [u, v] = [x - mx, y - my];
    const z = u * u + v * v;
    uu += u * u;
    vv += v * v;
    uv += u * v;
    uz += u * z;
    vz += v * z;
  }
  const d = 2 * (uu * vv - uv * uv);
  if (!(d > 1e-9)) return null;
  const [a, b] = [(uz * vv - vz * uv) / d, (vz * uu - uz * uv) / d];
  const centre = [mx + a, my + b];
  const radius = Math.sqrt(a * a + b * b + (uu + vv) / n);
  return { centre, radius, off: Math.max(...points.map((p) => Math.abs(distance(p, centre) - radius))) };
}

// The arcs that go on from piece to piece, each chain as one circle like those of circlesOf (read-lines.js), and the arcs in none.
export function roundLines(arcs) {
  const starts = new Near();
  const open = arcs.filter((a) => a.sweep < 6.2);
  for (const a of open) starts.add(a, [...a.ends[0], ...a.ends[0]]);
  // Both run the way of growing angles, so the next one bends to the same side.
  const next = new Map();
  const before = new Map();
  for (const a of open) {
    const [x, y] = a.ends[1];
    const on = starts.in([x - TOUCH, y - TOUCH, x + TOUCH, y + TOUCH]).filter((b) => b !== a && Boolean(b.dash) === Boolean(a.dash) && b.radius < 1.6 * a.radius && a.radius < 1.6 * b.radius);
    if (on.length !== 1 || before.has(on[0])) continue;
    next.set(a, on[0]);
    before.set(on[0], a);
  }
  const chains = [];
  const used = new Set();
  for (const first of open) {
    if (before.has(first) || !next.has(first)) continue;
    const list = [];
    for (let a = first; a; a = next.get(a)) list.push(a);
    const round = fit([first.ends[0], ...list.flatMap((a) => [at(a, 0.5), a.ends[1]])]);
    if (!round || round.off > OFF) continue;
    const [p, q] = [first.ends[0], list.at(-1).ends[1]].map((e) => Math.atan2(e[1] - round.centre[1], e[0] - round.centre[0]));
    const sweep = (((q - p) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI);
    round.off = Math.max(round.off, ...list.map((a) => a.off ?? 0)); // a piece can show better how rough the places are
    chains.push({ ...round, sweep, dash: first.dash, arcs: [{ ...round, from: p, sweep, ends: [first.ends[0], list.at(-1).ends[1]] }] });
    for (const a of list) used.add(a);
  }
  return { chains, single: arcs.filter((a) => !used.has(a)) };
}

// How far an angle may be off, in degrees. Only a file whose own arc shows that its places are rounded gets more than the
// 0.6 degrees of before: what 0.6 points are at this radius.
export const slipOf = ({ radius, off = 0 }) => Math.max(0.6, off > ROUGH ? (SLIP / radius) * (180 / Math.PI) : 0);

// Is the round line drawn in the direction in which this point lies?
export const covers = ({ centre, arcs }, [x, y]) => arcs.some((a) => (((Math.atan2(y - centre[1], x - centre[0]) - a.from) % (2 * Math.PI)) + 2 * Math.PI) % (2 * Math.PI) < a.sweep);
