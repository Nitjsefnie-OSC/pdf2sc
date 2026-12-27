// Draws what is known about a flat outline over its drawing (#31): a box around each number that was read, a label for each
// length that was worked out, and the sizes that a question is about in strong lines. A sign says it too, not only a color.
// Original code.

import { apply, distance } from "./geometry.js";

const COLORS = { read: "#1f5fbf", person: "#1f5fbf", worked: "#5b2ca0", unsure: "#b3261e", missing: "#b3261e", chosen: "#8a3d00", lit: "#8a3d00" };
export const SIGNS = { read: "✓", person: "✎", worked: "=", unsure: "?", missing: "!" };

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
function linesOf({ shape }, { tie, size }) {
  if (!tie) return size?.mark?.a ? [[size.mark.a, size.mark.b]] : [];
  if (tie.angle) {
    const { corner, from, sweep, radius } = size.mark;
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

function label(c, [x, y], text, color, taken) {
  const box = { x, y, w: Math.max(24, c.measureText(text).width + 12), h: 22 };
  for (const [u, v] of [[0, 0], [0, -1], [0, 1], [-1, 0], [1, 0], [0, -2], [0, 2]]) {
    Object.assign(box, { x: x + u * (box.w + 4), y: y + v * 26 });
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

// `chosen`: the id of the size that is looked at, `lit`: the ids of those that it follows from, `levels`: {axis, a, b}, two
// edges that are asked about, `spot`: a box. `k`: units of the page for a pixel of the reading. Gives id -> its label.
export function drawFlat(c, matrix, { state, now, chosen = null, lit = [], levels = null, spot = null, k = 1 }) {
  const m = ([x, y]) => apply(matrix, [x * k, y * k]);
  const labels = new Map();
  const box = ([x0, y0, x1, y1]) => [m([x0, y0]), m([x1, y0]), m([x1, y1]), m([x0, y1])];
  c.save();
  const outline = state.shape.corners.map(m);
  strong(c, [[...outline, outline[0]]], "#1f5fbf88", 2);
  if (levels) {
    const { shape } = state;
    const mine = shape.sides.filter(({ a, b, lay }) => lay === (levels.axis === "x" ? "upright" : "level") && [a, b].some((i) => [levels.a, levels.b].includes(shape.levels[levels.axis][i])));
    strong(c, mine.map(({ a, b }) => [a, b].map((i) => m(shape.corners[i]))), COLORS.chosen, 6);
  }
  for (const row of now.list) {
    const mine = row.id === chosen;
    if (!mine && !lit.includes(row.id)) continue;
    strong(c, linesOf(state, row).map((line) => line.map(m)), COLORS.chosen, mine ? 6 : 4, mine ? [] : [10, 7]);
  }
  Object.assign(c, { font: "600 14px system-ui, sans-serif", textAlign: "center", textBaseline: "middle" });
  // The numbers of the drawing stay free: a person has to see them to compare them.
  const taken = now.list.filter((r) => r.size?.box).map(({ size }) => box(size.box)).map((p) => ({ x: (p[0][0] + p[2][0]) / 2, y: (p[0][1] + p[2][1]) / 2, w: distance(p[0], p[1]) + 8, h: distance(p[0], p[3]) + 8 }));
  for (const row of now.list) {
    const color = row.id === chosen || lit.includes(row.id) ? COLORS.lit : COLORS[row.how];
    if (row.size?.box) {
      const p = box(row.size.box);
      const [x, y, w, h] = [p[0][0] - 5, p[0][1] - 5, p[2][0] - p[0][0] + 10, p[2][1] - p[0][1] + 10];
      c.beginPath();
      c.roundRect(x, y, w, h, 6);
      Object.assign(c, { strokeStyle: color, lineWidth: row.id === chosen ? 4 : 2 });
      c.setLineDash(["unsure", "missing"].includes(row.how) ? [7, 5] : []);
      c.stroke();
      c.setLineDash([]);
      labels.set(row.id, { x: x + w / 2, y: y + h / 2, w, h });
      if (row.how !== "read") label(c, [x + w + 6, y - 6], row.how === "worked" ? `= ${row.text}` : SIGNS[row.how] + (row.how === "person" ? ` ${row.text}` : ""), color, taken);
    } else {
      const [line] = linesOf(state, row);
      if (!line) continue;
      const [a, b] = [m(line[0]), m(line.at(-1))];
      labels.set(row.id, label(c, [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], row.text ? `${SIGNS[row.how]} ${row.text}` : SIGNS[row.how], color, taken));
    }
  }
  if (spot) strong(c, [[...box(spot), m([spot[0], spot[1]])]], COLORS.chosen, 3);
  c.restore();
  return labels;
}
