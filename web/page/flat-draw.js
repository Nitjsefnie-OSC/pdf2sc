// Draws what is known about a flat outline over its drawing (#31): a box around each number that was read, a label for each
// length that was worked out, and what a question is about in strong lines. What still needs a look has a sign and a dashed
// line, not only a color; what the person has looked at is plain (#31).
// Original code.

import { apply, distance } from "./geometry.js";

const COLORS = { read: "#b3261e", right: "#1f5fbf", person: "#1f5fbf", worked: "#5b2ca0", unsure: "#b3261e", missing: "#b3261e", chosen: "#8a3d00", lit: "#8a3d00" };
export const SIGNS = { read: "?", right: "", person: "✎", worked: "=", unsure: "?", missing: "!" };
const OPEN = ["read", "unsure", "missing"];
const ring = ({ centre, radius }) => Array.from({ length: 49 }, (_, i) => [centre[0] + radius * Math.cos((i * Math.PI) / 24), centre[1] + radius * Math.sin((i * Math.PI) / 24)]);

function strong(c, lines, color, width, dash = []) {
  c.lineCap = "round";
  for (const [style, w, d] of [["#ffffffcc", width + 4, []], [color, width, dash]]) {
    c.beginPath();
    for (const line of lines) line.forEach((p, i) => (i ? c.lineTo(...p) : c.moveTo(...p)));
    Object.assign(c, { strokeStyle: style, lineWidth: w });
    c.setLineDash(d);
    c.stroke();
  }
  c.setLineDash([]);
}

// Where a size is on the part: the edge itself, or the line of the size between the two places it measures.
function linesOf({ shape }, { id, tie, size }, cover) {
  if (!tie) return size?.mark?.a ? [[size.mark.a, size.mark.b]] : [];
  if (tie.round !== undefined) return (cover.of.get(id) ?? [tie.round]).map((i) => ring(shape.holes[i]));
  if (tie.angle) {
    const { corner, from, sweep } = size.mark;
    const radius = 0.6 * size.mark.radius; // nearer to the corner than its number, which stays free
    return [Array.from({ length: 25 }, (_, i) => [corner[0] + radius * Math.cos(from + (sweep * i) / 24), corner[1] + radius * Math.sin(from + (sweep * i) / 24)])];
  }
  if (tie.slant) return [tie.slant.map((i) => shape.corners[i])];
  const k = tie.axis === "x" ? 0 : 1;
  const side = shape.sides.find(({ a, b }) => [a, b].map((i) => shape.levels[tie.axis][i]).sort().join() === [tie.from, tie.to].sort().join());
  if (side) return [[side.a, side.b].map((i) => shape.corners[i])];
  const { a, b } = size?.mark ?? {};
  if (!a) return [];
  const ends = [tie.from, tie.to].map((l) => shape.at[tie.axis][l]);
  return [ends.map((v) => (k ? [(a[0] + b[0]) / 2, v] : [v, (a[1] + b[1]) / 2]))];
}

// Places for a label, the nearest first: a label far from its edge would name another one.
const AROUND = [[0, 0], ...[8, 16, 24, 32, 40, 52, 64, 80].flatMap((r) => Array.from({ length: 16 }, (_, i) => [r * Math.cos((i * Math.PI) / 8), r * Math.sin((i * Math.PI) / 8)]))];

function label(c, [x, y], text, color, taken) {
  const box = { x, y, w: Math.max(24, c.measureText(text).width + 12), h: 22 };
  for (const [u, v] of AROUND) {
    Object.assign(box, { x: x + u, y: y + v });
    if (!taken.some((t) => Math.abs(t.x - box.x) < (t.w + box.w) / 2 && Math.abs(t.y - box.y) < (t.h + box.h) / 2)) break;
  }
  taken.push(box);
  c.beginPath();
  c.roundRect(box.x - box.w / 2, box.y - 11, box.w, 22, 11);
  Object.assign(c, { fillStyle: color, strokeStyle: "#fff", lineWidth: 2 });
  c.fill();
  c.stroke();
  c.fillStyle = "#fff";
  c.fillText(text, box.x, box.y + 1);
  return box;
}

// The sign of what is still open, on the corner of the box of its number.
function badge(c, x, y, sign, color) {
  c.beginPath();
  c.arc(x, y, 8, 0, 2 * Math.PI);
  Object.assign(c, { fillStyle: color, strokeStyle: "#fff", lineWidth: 1.5 });
  c.fill();
  c.stroke();
  c.save();
  Object.assign(c, { fillStyle: "#fff", font: "700 12px system-ui, sans-serif" });
  c.fillText(sign, x, y + 0.5);
  c.restore();
}

// `chosen`: the id of the size that is looked at, `lit`: the ids of those that it follows from, `pairs`: [{axis, a, b}], edges
// or holes that are asked about, `spots`: boxes, `lines`: [[from, to]]. Gives id -> its label.
export function drawFlat(c, matrix, { state, now, chosen = null, lit = [], pairs = [], spots = [], lines = [] }) {
  const m = (p) => apply(matrix, p);
  const labels = new Map();
  const box = ([x0, y0, x1, y1]) => [m([x0, y0]), m([x1, y0]), m([x1, y1]), m([x0, y1])];
  c.save();
  const { shape } = state;
  const outline = shape.corners.slice(0, shape.n).map(m);
  strong(c, [[...outline, outline[0]], ...shape.holes.map((h) => ring(h).map(m))], "#1f5fbf88", 2);
  for (const { axis, a, b } of pairs) {
    const isOne = (i) => [a, b].includes(shape.levels[axis][i]);
    const mine = shape.sides.filter((s) => s.lay === (axis === "x" ? "upright" : "level") && isOne(s.a));
    strong(c, [...mine.map((s) => [s.a, s.b].map((i) => m(shape.corners[i]))), ...shape.holes.filter((_, i) => isOne(shape.n + i)).map((h) => ring(h).map(m))], COLORS.chosen, 6);
  }
  if (lines.length) strong(c, lines.map((line) => line.map(m)), COLORS.chosen, 4);
  for (const row of now.list) {
    const mine = row.id === chosen;
    if (!mine && !lit.includes(row.id)) continue;
    strong(c, linesOf(state, row, now.cover).map((line) => line.map(m)), COLORS.chosen, mine ? 6 : 4, mine ? [] : [10, 7]);
  }
  Object.assign(c, { font: "600 14px system-ui, sans-serif", textAlign: "center", textBaseline: "middle" });
  // The numbers of the drawing stay free: a person has to see them to compare them.
  const taken = now.list.filter((r) => r.size?.box).flatMap(({ size, how }) => {
    const p = box(size.box);
    const [w, h] = [distance(p[0], p[1]) + 12, distance(p[0], p[3]) + 12];
    const number = { x: (p[0][0] + p[2][0]) / 2, y: (p[0][1] + p[2][1]) / 2, w, h };
    return [number, ...(OPEN.includes(how) ? [{ x: number.x + w / 2, y: number.y - h / 2, w: 18, h: 18 }] : [])];
  });
  for (const row of now.list) {
    const color = row.id === chosen || lit.includes(row.id) ? COLORS.lit : COLORS[row.how];
    if (row.size?.box) {
      const p = box(row.size.box);
      const [x, y, w, h] = [p[0][0] - 5, p[0][1] - 5, p[2][0] - p[0][0] + 10, p[2][1] - p[0][1] + 10];
      c.beginPath();
      c.roundRect(x, y, w, h, 6);
      Object.assign(c, { strokeStyle: color, lineWidth: row.id === chosen ? 4 : 2 });
      c.setLineDash(OPEN.includes(row.how) ? [7, 5] : []);
      c.stroke();
      c.setLineDash([]);
      labels.set(row.id, { x: x + w / 2, y: y + h / 2, w, h });
      if (OPEN.includes(row.how)) badge(c, x + w, y, SIGNS[row.how], color);
      else if (SIGNS[row.how]) label(c, [x + w + 6, y - 6], row.how === "worked" ? `= ${row.text}` : SIGNS[row.how] + (row.how === "person" ? ` ${row.text}` : ""), color, taken);
    } else {
      const [line] = linesOf(state, row, now.cover);
      if (!line) continue;
      const [a, b] = [m(line[0]), m(line.length > 2 ? line[line.length >> 1] : line.at(-1))];
      labels.set(row.id, label(c, [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], `${SIGNS[row.how]} ${row.text ?? ""}`.trim(), color, taken));
    }
  }
  for (const spot of spots) strong(c, [[...box(spot), m([spot[0], spot[1]])]], COLORS.chosen, 3);
  c.restore();
  return labels;
}
