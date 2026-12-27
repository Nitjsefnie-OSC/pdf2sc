// The file of docs/format.md from a flat outline that the person has agreed to (#31): the edges as lines, the holes as circles,
// each size with its ends on them, and the thickness as a size that is missing on the drawing. The plugin works the places out
// again from the sizes, so nothing in here comes from the pixels but which edge or hole a size belongs to. Original code.

import { isThrough } from "./flat-next.js";
import { radiusOf } from "./flat-state.js";
import { show } from "./flat-sum.js";

const APART = 0.5; // pixels between two edges that are not in one line, though the picture shows them so
const FULL = 2 * Math.PI;
const round = (n) => Math.round(n * 1000) / 1000;

// What a size is, in plain words. The outline runs clockwise, so the way of an edge says on which side the part lies.
export function nameOf({ n, sides, levels, at }, tie) {
  if (tie.angle) return "corner angle";
  if (tie.round !== undefined) return "hole";
  if (tie.slant) return tie.slant.some((i) => i >= n) ? "distance to a hole" : "slope";
  const { axis, from, to } = tie;
  const corners = [...new Set(levels[axis].slice(0, n))];
  const all = corners.map((l) => at[axis][l]);
  const [first, last] = [from, to].map((l) => (corners.includes(l) ? at[axis][l] : null));
  if (first === null && last === null) return axis === "x" ? "width between holes" : "height between holes";
  if (first === null || last === null) {
    const [low, high] = [Math.min(...all), Math.max(...all)];
    const edge = { x: { [low]: "the left edge", [high]: "the right edge" }, y: { [low]: "the upper edge", [high]: "the lower edge" } }[axis][first ?? last];
    return edge ? `hole from ${edge}` : axis === "x" ? "width to a hole" : "height to a hole";
  }
  if (first === Math.min(...all) && last === Math.max(...all)) return axis === "x" ? "total width" : "total height";
  const side = sides.find(({ a, b }) => [levels[axis][a], levels[axis][b]].sort().join() === [from, to].sort().join());
  const ahead = side && levels[axis][side.a] === from;
  if (side?.lay === "level") return ahead ? "upper edge" : "lower edge";
  if (side?.lay === "upright") return ahead ? "right edge" : "left edge";
  return axis === "x" ? "width between corners" : "height between corners";
}

// Where the levels lie in the file: those that are one stand at one place, those that are not stand apart.
function placesOf({ shape, sames }, corners) {
  const out = {};
  for (const [k, axis] of ["x", "y"].entries()) {
    const at = [...shape.at[axis]];
    for (const { a, b } of sames.filter((s) => s.same && s.axis === axis)) {
      const middle = (at[a] + at[b]) / 2;
      at.forEach((v, i) => { if (v === at[a] || v === at[b]) at[i] = middle; });
    }
    const truth = at.map((_, level) => corners[shape.levels[axis].indexOf(level)][k].value);
    const order = [...at.keys()].sort((p, q) => at[p] - at[q] || truth[p] - truth[q]);
    for (let i = 1; i < order.length; i += 1) {
      const [p, q] = [order[i - 1], order[i]];
      if (Math.abs(truth[p] - truth[q]) < 1e-6) at[q] = Math.abs(at[q] - at[p]) < APART ? at[p] : at[q];
      else if (at[q] - at[p] < APART) at[q] = at[p] + APART;
    }
    out[axis] = at;
  }
  return out;
}

const between = (v, max) => Math.max(0, Math.min(max, v));

// The points of a size, or null when they do not lie on the page. `perUnit`: a circle is as large as its size says.
function pointsOf({ shape, perUnit }, row, at, page) {
  const { tie, size } = row;
  const corner = (i) => [at.x[shape.levels.x[i]], at.y[shape.levels.y[i]]];
  if (tie.round !== undefined) {
    const [[x, y], r] = [corner(shape.n + tie.round), radiusOf(row) * perUnit];
    return [[x - r, y], [x, y - r], [x + r, y]];
  }
  if (tie.slant) return tie.slant.map(corner);
  if (tie.axis) {
    const [from, to] = [at[tie.axis][tie.from], at[tie.axis][tie.to]];
    const { a, b } = size.mark ?? {};
    // Beside the part, where its line stands; without one at the edge itself.
    if (tie.axis === "x") {
      const y = a ? between((a[1] + b[1]) / 2, page.height) : at.y[shape.levels.y[shape.levels.x.indexOf(tie.from)]];
      return [[from, y], [to, y]];
    }
    const x = a ? between((a[0] + b[0]) / 2, page.width) : at.x[shape.levels.x[shape.levels.y.indexOf(tie.from)]];
    return [[x, from], [x, to]];
  }
  // Where the two edges meet, also when they have no corner in common, and then a place on each of them.
  const { sides, from, sweep, radius } = size.mark;
  const [p, q] = sides.map((s) => [shape.sides[s].a, shape.sides[s].b].map(corner));
  const [u, v] = [p, q].map(([a, b]) => [b[0] - a[0], b[1] - a[1]]);
  const by = ((q[0][0] - p[0][0]) * v[1] - (q[0][1] - p[0][1]) * v[0]) / (u[0] * v[1] - u[1] * v[0]);
  const c = [p[0][0] + by * u[0], p[0][1] + by * u[1]];
  const out = [c, ...[[from, u], [from + sweep, v]].map(([turn, way]) => {
    const long = Math.hypot(...way) * Math.sign(way[0] * Math.cos(turn) + way[1] * Math.sin(turn));
    return [c[0] + (radius * way[0]) / long, c[1] + (radius * way[1]) / long];
  })];
  return out.every(([x, y]) => x >= 0 && y >= 0 && x <= page.width && y <= page.height) ? out : null;
}

// Whether a work is the file of a flat part, by the rule of the plugin (`is_flat` in plugin/src/build/flat.rs). Its thickness has
// no place on the drawing, and needs none.
export const isThickness = (d) => d.kind === "length" && !d.points.length && d.name?.trim().toLowerCase() === "thickness";
export const isFlatFile = ({ drawing, dimensions }) => drawing.lines?.length === 1 && dimensions.filter(isThickness).length === 1;

// What stands beside a hole in the file. That it goes through, the drawing or the person has said.
const besideHole = (size) => (isThrough(size) ? size.words : [size.words, "THRU"].filter(Boolean).join(", "));

// Fills `work` (work.js): {work} or {wrong}. `now`: settle(state), all of it known and agreed to. `thickness`: {value, text}.
// `keyOf(id)`: the lasting key of a size.
export function fileOf(work, state, now, thickness, keyOf) {
  const { shape, unit } = state;
  const { page } = work.drawing;
  const at = placesOf(state, now.corners);
  const out = (p) => p.map(round);
  const dimensions = [];
  const put = ({ from, kind, is }) => dimensions.push({
    id: `d${dimensions.length + 1}`, key: keyOf(from), kind, about: null, name: null, text: null, words: null, belongs_to: null, value: null, unit: null, tolerance: null, count: 1, points: [], view: null,
    read_by: { who: "person", name: null }, confidence: null, doubtful: false, other_readings: [], corrected_from: null, confirmed: true, ...is,
  });
  const reader = { who: "reader", name: state.reader };
  const left = [];
  for (const row of now.list) {
    const { size, tie } = row;
    if (!size) continue;
    if (row.how === "worked") {
      // Its number could not be read, and nobody has said it: it is no size of the file, but it is not kept quiet either.
      left.push(row);
      continue;
    }
    const points = pointsOf(state, row, at, page);
    if (!points) return { wrong: `The angle ${row.text} lies outside of the picture, and the file cannot hold it. Take a screenshot with more room around the part, or mark the sizes by hand.` };
    const { first, readings, role } = size;
    const isHole = tie.round !== undefined;
    const words = isHole ? besideHole(size) : size.words;
    put({ from: row.id, kind: row.kind, is: {
      name: nameOf(shape, tie), text: row.text, words, value: row.value, unit: row.kind === "angle" ? "degree" : unit, tolerance: size.tolerance, count: size.count, points: points.map(out),
      ...(readings.length ? { read_by: reader, confidence: size.sure, other_readings: readings.filter((r) => r.text !== row.text).map((r) => r.text).slice(0, 5) } : {}),
      corrected_from: size.changed || (readings.length && words !== size.words) ? first : null, ...(role && { role }),
    } });
  }
  put({ from: "thickness", kind: "length", is: { name: "thickness", text: thickness.text, value: thickness.value, unit } });
  for (const row of left) {
    put({ from: row.id, kind: "note", is: { about: "other", text: `This number could not be read. From the other sizes it is ${row.text} = ${row.reason}`.slice(0, 500), points: [out(row.size.at)], read_by: reader, confidence: 0.5 } });
  }
  // What the person took away is no size, but it stands on the drawing: the file says so.
  for (const { size, as } of state.out) {
    const what = size.said ? `"${size.said}"` : "A dimension line without a number";
    put({ from: size.id, kind: "note", is: { about: "other", text: `${what} ${as === "thickness" ? "is the thickness" : "is no size of this part"}, as the person said.`.slice(0, 500), points: [out(size.at)], ...(size.said ? { read_by: reader, confidence: size.sure } : {}) } });
  }
  const longest = now.list.filter((r) => r.tie.axis && r.size && r.how !== "worked").sort((a, b) => b.measured - a.measured)[0];
  const scale = longest && { from: null, to: null, distance: longest.value, text: longest.text };
  if (scale) [scale.from, scale.to] = pointsOf(state, longest, at, page).map(out);
  const node = (i) => out([at.x[shape.levels.x[i]], at.y[shape.levels.y[i]]]);
  const arcs = now.list.filter((r) => r.tie.round !== undefined).flatMap((r) => now.cover.of.get(r.id).map((i) => [...node(shape.n + i), round(radiusOf(r) * state.perUnit), 0, FULL]));
  const lines = [{ width: round(2 * state.half), dash: "none", lines: shape.sides.map(({ a, b }) => [...node(a), ...node(b)]), arcs }];
  return { work: { ...work, drawing: { ...work.drawing, turn: 0, unit, scale: scale ?? null, lines }, dimensions } };
}

// How large the part is, for the last look: "80 x 58 x 10 mm". `corners`: without the middles of the holes.
export function spanOf(corners, thickness, unit) {
  const wide = [0, 1].map((k) => corners.map((c) => c[k].value)).map((all) => show(Math.max(...all) - Math.min(...all), unit === "mm" ? 2 : 3));
  return `${wide.join(" x ")} x ${show(thickness, 4)} ${unit}`;
}
