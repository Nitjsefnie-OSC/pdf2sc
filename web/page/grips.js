// The grips by which a person moves a mark (#58). A grip stands beside its place, with a thin line to it, so that neither
// the grip nor a finger on it hides what is marked. A circle has two: its middle and its edge. School geometry; original code.

import { apply, circle, distance } from "./geometry.js";

const HALF = 11; // pixels: half the side of a grip
const OFF = 32; // from its place to its middle
const APART = 46; // two fingers' places do not overlap
const TURNS = [0, 1, -1, 2, -2, 3, -3, 4].map((n) => (n * Math.PI) / 4);

const roundOf = (points, kind) => (["diameter", "radius"].includes(kind) && points.length === 3 ? circle(...points) : null);
const edgeOf = (points, kind) => points[kind === "radius" ? 1 : 0];

// The places of a mark that have a grip, on the page: the middle and the edge of a circle, else each point.
const placesOf = (points, kind) => {
  const round = roundOf(points, kind);
  return round ? [round.centre, edgeOf(points, kind)] : points;
};

// Where the grips are on the screen: [{at, grip, from, cross}]; `at` is the place that it moves, `from` where its line starts.
// `room`: the size of the screen; `busy`: boxes {x, y, w, h} that a grip leaves free when it can, such as the numbers.
// `held`: the grips when a drag began; they stay on their side as long as it lasts.
export function gripsOf(m, points, kind, room, busy = [], held = null) {
  const at = placesOf(points, kind).map((p) => apply(m, p));
  const round = roundOf(points, kind) !== null;
  const radius = round ? distance(...at) : 0;
  const middle = [0, 1].map((i) => at.reduce((n, p) => n + p[i], 0) / at.length);
  const out = [];
  for (const [i, p] of at.entries()) {
    // The grip of the middle stands in a large circle, and outside of a small one; aslant, for centre lines are level.
    const centre = round && i === 0;
    const way = centre ? 0.75 * Math.PI : Math.atan2(p[1] - middle[1], p[0] - middle[0]);
    const far = centre && radius < 60 ? radius + OFF : OFF;
    const spots = TURNS.map((t) => [p[0] + far * Math.cos(way + t), p[1] + far * Math.sin(way + t)]);
    const free = ([x, y]) => x > HALF && y > HALF && x < room[0] - HALF && y < room[1] - HALF
      && out.every(({ grip }) => distance(grip, [x, y]) >= APART)
      && (!round || Math.abs(distance(at[0], [x, y]) - radius) > HALF * 1.5);
    const clear = ([x, y]) => busy.every((b) => Math.abs(b.x - x) > b.w / 2 + HALF + 2 || Math.abs(b.y - y) > b.h / 2 + HALF + 2);
    const old = held?.[i];
    const grip = old ? [p[0] + old.grip[0] - old.at[0], p[1] + old.grip[1] - old.at[1]] : spots.find((s) => free(s) && clear(s)) ?? spots.find(free) ?? spots[0];
    // In a small circle there is no room for a line or a cross: they would hide it.
    const small = round && radius < 20;
    const long = distance(at[0], grip) || 1;
    const from = small ? [0, 1].map((k) => at[0][k] + ((grip[k] - at[0][k]) * (radius + 9)) / long) : p;
    out.push({ at: p, grip, from, cross: centre && !small });
  }
  return out;
}

// The points of the mark after its grip number `i` was moved to the place `to` of the page. The middle takes the whole circle
// with it; the edge changes the size and leaves the middle where it is.
export function regrip(points, kind, i, to) {
  const round = roundOf(points, kind);
  if (!round) return points.map((p, k) => (k === i ? to : p));
  const [cx, cy] = round.centre;
  if (i === 0) return points.map(([x, y]) => [x + to[0] - cx, y + to[1] - cy]);
  const edge = edgeOf(points, kind);
  const [ax, ay, bx, by] = [edge[0] - cx, edge[1] - cy, to[0] - cx, to[1] - cy];
  const [cos, sin] = [(ax * bx + ay * by) / round.radius ** 2, (ax * by - ay * bx) / round.radius ** 2];
  return points.map(([x, y]) => [cx + cos * (x - cx) - sin * (y - cy), cy + sin * (x - cx) + cos * (y - cy)]);
}

// The part of the page that a mark takes: its middle and how long it is.
export function extent(points, kind) {
  const round = roundOf(points, kind);
  if (round) return { centre: round.centre, long: 2 * round.radius };
  const centre = [0, 1].map((i) => points.reduce((n, p) => n + p[i], 0) / points.length);
  return { centre, long: 2 * Math.max(...points.map((p) => distance(p, centre))) };
}

// A filled square with six dots, as handles have it: nothing on a drawing looks like that. `active`: the one that the keys move.
export function drawGrips(c, grips, color, active = null) {
  const line = (a, b) => {
    c.moveTo(...a);
    c.lineTo(...b);
  };
  for (const { at: [x, y], from, grip, cross } of grips) {
    c.beginPath();
    line(from, grip);
    if (cross) {
      line([x - 4, y - 4], [x + 4, y + 4]);
      line([x - 4, y + 4], [x + 4, y - 4]);
    }
    for (const [style, width] of [["#ffffffcc", 4], [color, 1.5]]) {
      c.strokeStyle = style;
      c.lineWidth = width;
      c.stroke();
    }
  }
  for (const [i, { grip: [x, y] }] of grips.entries()) {
    const half = i === active ? HALF + 4 : HALF;
    c.beginPath();
    c.roundRect(x - half, y - half, 2 * half, 2 * half, 5);
    c.fillStyle = color;
    c.fill();
    c.lineWidth = 2;
    c.strokeStyle = "#fff";
    c.stroke();
    c.fillStyle = "#fff";
    for (const dx of [-3, 3]) for (const dy of [-5.5, 0, 5.5]) c.fillRect(x + dx - 1.5, y + dy - 1.5, 3, 3);
  }
}
