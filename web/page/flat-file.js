// The file of docs/format.md from a flat outline that the person has agreed to (#31): the edges as lines, each size with its
// two ends on them, and the thickness as a size that is missing on the drawing. The plugin works the corners out again from
// the sizes, so nothing in here comes from the pixels but which edge a size belongs to. Original code.

import { show } from "./flat-sum.js";

export const FLAT_READER = "pdf2sc outline reader 1";
const APART = 0.5; // pixels between two edges that are not in one line, though the picture shows them so
const round = (n) => Math.round(n * 1000) / 1000;

// What a size is, in plain words. The outline runs clockwise, so the way of an edge says on which side the part lies.
export function nameOf({ sides, levels, at }, tie) {
  if (tie.angle) return "corner angle";
  if (tie.slant) return "slope";
  const { axis, from, to } = tie;
  const all = at[axis];
  if (all[from] === Math.min(...all) && all[to] === Math.max(...all)) return axis === "x" ? "total width" : "total height";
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

// The points of a size, or null when they do not lie on the page.
function pointsOf({ shape }, { tie, size }, at, page) {
  const corner = (i) => [at.x[shape.levels.x[i]], at.y[shape.levels.y[i]]];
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

// Fills `work` (work.js): {work} or {wrong}. `now`: settle(state), all of it known and agreed to. `thickness`: {value, text}.
// `keyOf(id)`: the lasting key of a size. The state is in pixels of the reading, `k` of the page's units each.
export function fileOf(work, state, now, thickness, keyOf, k = 1) {
  const { shape, unit } = state;
  const page = { width: work.drawing.page.width / k, height: work.drawing.page.height / k };
  const at = placesOf(state, now.corners);
  const out = (p) => p.map((n) => round(n * k));
  const dimensions = [];
  const put = (d) => dimensions.push({
    id: `d${dimensions.length + 1}`, key: keyOf(d.from), kind: d.kind, about: null, name: null, text: null, words: null, belongs_to: null, value: null, unit: null, tolerance: null, count: 1, points: [], view: null,
    read_by: { who: "person", name: null }, confidence: null, doubtful: false, other_readings: [], corrected_from: null, confirmed: true, ...d.is,
  });
  const reader = { who: "reader", name: FLAT_READER };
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
    const { first, readings } = size;
    const others = [...new Set(readings.filter((r) => !r.like && r.text !== row.text).map((r) => r.text))].slice(0, 5);
    put({ from: row.id, kind: row.kind, is: {
      name: nameOf(shape, tie), text: row.text, value: row.value, unit: row.kind === "angle" ? "degree" : unit, points: points.map(out),
      ...(size.mark ? { read_by: reader, confidence: row.how === "read" ? 0.9 : 0.5, other_readings: others } : {}),
      corrected_from: first && (first.text !== row.text || first.value !== row.value) ? first : null,
    } });
  }
  put({ from: "thickness", kind: "length", is: { name: "thickness", text: thickness.text, value: thickness.value, unit } });
  for (const row of left) {
    put({ from: row.id, kind: "note", is: { about: "other", text: `This number could not be read. From the other sizes it is ${row.text} = ${row.reason}`.slice(0, 500), points: [out(row.size.at)], read_by: reader, confidence: 0.5 } });
  }
  const longest = now.list.filter((r) => r.tie?.axis && r.size && r.how !== "worked").sort((a, b) => b.measured - a.measured)[0];
  const scale = longest && { from: null, to: null, distance: longest.value, text: longest.text };
  if (scale) [scale.from, scale.to] = pointsOf(state, longest, at, page).map(out);
  const corner = (i) => out([at.x[shape.levels.x[i]], at.y[shape.levels.y[i]]]);
  const lines = [{ width: round(2 * state.half * k), dash: "none", lines: shape.sides.map(({ a, b }) => [...corner(a), ...corner(b)]), arcs: [] }];
  return { work: { ...work, drawing: { ...work.drawing, turn: 0, unit, scale: scale ?? null, lines }, dimensions } };
}

// How large the part is, for the last look: "80 x 58 x 10 mm".
export function spanOf(corners, thickness, unit) {
  const wide = [0, 1].map((k) => corners.map((c) => c[k].value)).map((all) => show(Math.max(...all) - Math.min(...all), unit === "mm" ? 2 : 3));
  return `${wide.join(" x ")} x ${show(thickness, 4)} ${unit}`;
}
