// Draws the marks over the drawing, on the screen and in the saved picture (#2). A mark says what is
// open about it by a sign and a dashed line, not only by its color. Original code.

import { apply, circle, distance, toSegment, turnedSize, viewMatrix } from "./geometry.js";
import { flags, POINTS } from "./judge.js";
import { showTolerance, showValue } from "./values.js";

const COLORS = { fine: "#1f5fbf", open: "#b3261e", chosen: "#8a3d00", next: "#5b2ca0" };

function shape(d, m) {
  const p = d.points.map((q) => apply(m, q));
  if (d.kind === "length") {
    const [a, b] = p;
    const long = distance(a, b) || 1;
    const [nx, ny] = [-(b[1] - a[1]) / long, (b[0] - a[0]) / long];
    const up = ny > 0 || (ny === 0 && nx > 0) ? -1 : 1;
    return { lines: [[a, b]], ticks: [a, b].map((q) => [[q[0] - 8 * nx, q[1] - 8 * ny], [q[0] + 8 * nx, q[1] + 8 * ny]]), label: [(a[0] + b[0]) / 2 + 18 * up * nx, (a[1] + b[1]) / 2 + 18 * up * ny] };
  }
  if (d.kind === "note") return { lines: [], dots: p, label: [p[0][0], p[0][1] - 20] };
  if (d.kind === "angle") {
    const [c, a, b] = p;
    const r = Math.min(distance(c, a), distance(c, b), 60);
    const [from, to] = [Math.atan2(a[1] - c[1], a[0] - c[0]), Math.atan2(b[1] - c[1], b[0] - c[0])];
    const sweep = ((((to - from) % (2 * Math.PI)) + 3 * Math.PI) % (2 * Math.PI)) - Math.PI;
    const mid = from + sweep / 2;
    return { lines: [[c, a], [c, b]], arc: [c, r, from, to, sweep < 0], label: [c[0] + (r + 18) * Math.cos(mid), c[1] + (r + 18) * Math.sin(mid)] };
  }
  const round = circle(...p);
  if (!round) return { lines: [[p[0], p[1]], [p[1], p[2]]], label: p[1] };
  const { centre, radius } = round;
  if (d.kind === "radius") {
    // Only the curve that was marked: from the first point through the second to the third.
    const [from, by, to] = p.map((q) => Math.atan2(q[1] - centre[1], q[0] - centre[0]));
    const on = (a) => (a - from + 4 * Math.PI) % (2 * Math.PI);
    const out = [(p[1][0] - centre[0]) / radius, (p[1][1] - centre[1]) / radius];
    return { lines: [[centre, p[1]]], dots: p, arc: [centre, radius, from, to, on(by) > on(to)], label: [p[1][0] + 20 * out[0], p[1][1] + 20 * out[1]] };
  }
  return { lines: [], dots: p, arc: [centre, radius, 0, 2 * Math.PI, false], label: [centre[0] + (radius + 14) * Math.SQRT1_2, centre[1] - (radius + 14) * Math.SQRT1_2] };
}

function trace(c, s) {
  c.beginPath();
  for (const [a, b] of s.lines) {
    c.moveTo(...a);
    c.lineTo(...b);
  }
  if (s.arc) {
    const [[x, y], r, from, to, back] = s.arc;
    c.moveTo(x + r * Math.cos(from), y + r * Math.sin(from));
    c.arc(x, y, r, from, to, back);
  }
}

function dot(c, [x, y], r, color) {
  c.beginPath();
  c.arc(x, y, r, 0, 2 * Math.PI);
  c.fillStyle = "#fff";
  c.fill();
  c.lineWidth = 2.5;
  c.strokeStyle = color;
  c.stroke();
}

// Finds a free place for a label near `label`, so that no number covers another one: {x, y, w, h}.
function place(c, [x, y], text, size, taken, room) {
  const [w, h] = [Math.max(size * 1.5, c.measureText(text).width + 12), size * 1.5];
  let box;
  for (const k of [0, -1, 1, -2, 2, -3, 3, -4, 4]) {
    box = { x, y: y + k * (h + 3), w, h };
    if (room) {
      box.x = Math.max(w / 2 + 3, Math.min(room[0] - w / 2 - 3, x));
      box.y = Math.max(h / 2 + 3, Math.min(room[1] - h / 2 - 3, box.y));
    }
    const { x: bx, y: by } = box;
    if (!taken.some((t) => Math.abs(t.x - bx) < (t.w + w) / 2 + 2 && Math.abs(t.y - by) < (t.h + h) / 2 + 2)) break;
  }
  return box;
}

function badge(c, { x, y, w, h }, text, color) {
  c.beginPath();
  c.roundRect(x - w / 2, y - h / 2, w, h, h / 2);
  c.fillStyle = color;
  c.fill();
  c.lineWidth = 2;
  c.strokeStyle = "#fff";
  c.stroke();
  c.fillStyle = "#fff";
  c.fillText(text, x, y + 1);
}

function stroke(c, s, color, width, dashed) {
  c.lineCap = "round";
  for (const [style, w] of [["#ffffffcc", width + 4], [color, width]]) {
    c.strokeStyle = style;
    c.lineWidth = w;
    c.setLineDash(dashed && w === width ? [8, 6] : []);
    trace(c, s);
    c.stroke();
    c.setLineDash([]);
    if (!s.ticks) continue;
    trace(c, { lines: s.ticks });
    c.stroke();
  }
}

// Draws all marks, then all numbers over them. `values` writes the values beside the numbers; `room` is
// the size of the picture or the screen: a label of a mark that is seen there does not leave it. Returns
// where the labels are: id -> {x, y, w, h}.
export function drawMarks(c, m, work, { chosen = null, values = false, room = null } = {}) {
  const size = 15;
  const all = work.dimensions.map((d, i) => ({ d, i })).filter(({ d }) => d.points.length);
  all.sort((a, b) => (a.d.id === chosen) - (b.d.id === chosen)); // the chosen one on top
  for (const mark of all) {
    const { d, i } = mark;
    const open = flags(d, work.drawing).filter((f) => f.flag !== "corrected");
    mark.color = d.id === chosen ? COLORS.chosen : open.length ? COLORS.open : COLORS.fine;
    mark.shape = shape(d, m);
    stroke(c, mark.shape, mark.color, d.id === chosen ? 4 : 2.5, open.length > 0);
    for (const p of mark.shape.dots ?? []) dot(c, p, 4, mark.color);
    const count = d.count > 1 ? `${d.count} x ` : "";
    const value = values || d.id === chosen ? `: ${count}${showValue(d)} ${showTolerance(d.tolerance)}`.trimEnd() : "";
    mark.text = `${i + 1}${open.length ? ` ${open[0].sign}` : ""}${value.length > 45 ? `${value.slice(0, 44)}...` : value}`;
  }
  c.font = `600 ${size}px system-ui, sans-serif`;
  c.textAlign = "center";
  c.textBaseline = "middle";
  const labels = new Map();
  for (const { d, shape: s, text, color } of all) {
    const seen = room && [s.label, ...d.points.map((p) => apply(m, p))].some(([x, y]) => x >= 0 && y >= 0 && x <= room[0] && y <= room[1]);
    const box = place(c, s.label, text, size, [...labels.values()], seen ? room : null);
    labels.set(d.id, box);
    badge(c, box, text, color);
  }
  return labels;
}

// The points that a person is setting now, or can move, with a cross in each.
export function drawPoints(c, m, points, kind) {
  const p = points.map((q) => apply(m, q));
  if (kind && p.length === POINTS[kind] && kind !== "note") stroke(c, shape({ kind, points }, m), COLORS.next, 2, true);
  else if (kind === "angle" && p.length > 1) stroke(c, { lines: [p] }, COLORS.next, 2, true);
  for (const [x, y] of p) {
    dot(c, [x, y], 11, COLORS.next);
    c.lineWidth = 1.5;
    trace(c, { lines: [[[x - 7, y], [x + 7, y]], [[x, y - 7], [x, y + 7]]] });
    c.stroke();
  }
}

export function drawCross(c, [x, y]) {
  for (const [style, w] of [["#ffffffdd", 5], [COLORS.next, 2]]) {
    c.strokeStyle = style;
    c.lineWidth = w;
    trace(c, { lines: [[[x - 22, y], [x - 4, y]], [[x + 4, y], [x + 22, y]], [[x, y - 22], [x, y - 4]], [[x, y + 4], [x, y + 22]]] });
    c.stroke();
  }
}

// The id of the mark at a point of the screen, or null.
export function pick(work, m, at, reach, labels) {
  for (const [id, { x, y, w, h }] of labels) if (Math.abs(at[0] - x) <= w / 2 && Math.abs(at[1] - y) <= h / 2) return id;
  let best = { away: reach, id: null };
  for (const d of work.dimensions) {
    if (!d.points.length) continue;
    const s = shape(d, m);
    let away = Math.min(Infinity, ...s.lines.map(([a, b]) => toSegment(at, a, b)), ...(s.dots ?? []).map((p) => distance(at, p)));
    if (d.kind === "diameter" && s.arc) away = Math.min(away, Math.abs(distance(at, s.arc[0]) - s.arc[1]));
    if (away < best.away) best = { away, id: d.id };
  }
  return best.id;
}

// The whole drawing, upright, with all marks and their values, as a PNG file.
export async function picture(bitmap, work) {
  const { page, turn } = work.drawing;
  const [w, h] = turnedSize(page.width, page.height, turn);
  const zoom = Math.min(bitmap.width / page.width, 4000 / Math.max(w, h));
  const canvas = document.createElement("canvas");
  [canvas.width, canvas.height] = [Math.ceil(w * zoom), Math.ceil(h * zoom)];
  const c = canvas.getContext("2d");
  c.fillStyle = "#fff";
  c.fillRect(0, 0, canvas.width, canvas.height);
  c.setTransform(...viewMatrix(turn, zoom, [page.width / 2, page.height / 2], [canvas.width / 2, canvas.height / 2]));
  c.imageSmoothingQuality = "high";
  c.drawImage(bitmap, 0, 0, page.width, page.height);
  // Marks are drawn as for a screen of 1200 pixels, so that they are as large on a large picture.
  const k = Math.max(1, Math.max(canvas.width, canvas.height) / 1200);
  c.setTransform(k, 0, 0, k, 0, 0);
  drawMarks(c, viewMatrix(turn, zoom / k, [page.width / 2, page.height / 2], [canvas.width / 2 / k, canvas.height / 2 / k]), work, { values: true, room: [canvas.width / k, canvas.height / k] });
  return new Promise((ok, fail) => canvas.toBlob((b) => (b ? ok(b) : fail(new Error("Your browser cannot make a picture of this size."))), "image/png"));
}
