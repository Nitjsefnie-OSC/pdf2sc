// Draws the marks over the drawing, on the screen and in the saved picture (#2). A mark says what is
// open about it by a sign and a dashed line, not only by its color. Original code.

import { apply, circle, distance, toSegment, turnedSize, viewMatrix } from "./geometry.js";
import { flags, KINDS, POINTS } from "./judge.js";
import { showTolerance, showValue } from "./values.js";

const COLORS = { fine: "#1f5fbf", open: "#b3261e", chosen: "#8a3d00", next: "#5b2ca0" };

const STUB = 34;

// `free`: while a person reads the number and types it, no line runs where numbers stand, such as in the middle of a
// length. Near its points the mark is always as large on the screen, so the number is free after zooming in.
function shape(d, m, free = false) {
  const p = d.points.map((q) => apply(m, q));
  const stub = (a, b) => {
    const t = Math.min(1 / 3, STUB / (distance(a, b) || 1));
    return [a, [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]];
  };
  if (d.kind === "length") {
    const [a, b] = p;
    const long = distance(a, b) || 1;
    const [nx, ny] = [-(b[1] - a[1]) / long, (b[0] - a[0]) / long];
    const up = ny > 0 || (ny === 0 && nx > 0) ? -1 : 1;
    const ticks = [a, b].map((q) => [[q[0] - 8 * nx, q[1] - 8 * ny], [q[0] + 8 * nx, q[1] + 8 * ny]]);
    if (free) return { lines: [stub(a, b), stub(b, a)], ticks, label: [b[0] + 40 * ny, b[1] - 40 * nx] };
    return { lines: [[a, b]], ticks, label: [(a[0] + b[0]) / 2 + 18 * up * nx, (a[1] + b[1]) / 2 + 18 * up * ny] };
  }
  if (d.kind === "note") return { lines: [], dots: p, label: [p[0][0], p[0][1] - 20] };
  if (d.kind === "angle") {
    const [c, a, b] = p;
    const r = Math.min(distance(c, a), distance(c, b), 22);
    const [from, to] = [Math.atan2(a[1] - c[1], a[0] - c[0]), Math.atan2(b[1] - c[1], b[0] - c[0])];
    const sweep = ((((to - from) % (2 * Math.PI)) + 3 * Math.PI) % (2 * Math.PI)) - Math.PI;
    const mid = from + sweep / 2;
    // The number of an angle stands between its sides: the arc is small, and the label is behind the corner.
    return { lines: [[c, a], [c, b]], arc: [c, r, from, to, sweep < 0], label: [c[0] - 28 * Math.cos(mid), c[1] - 28 * Math.sin(mid)] };
  }
  const round = circle(...p);
  if (!round) return { lines: [[p[0], p[1]], [p[1], p[2]]], label: p[1] };
  const { centre, radius } = round;
  if (d.kind === "radius") {
    // Only the curve that was marked: from the first point through the second to the third.
    const [from, by, to] = p.map((q) => Math.atan2(q[1] - centre[1], q[0] - centre[0]));
    const on = (a) => (a - from + 4 * Math.PI) % (2 * Math.PI);
    const out = [(p[1][0] - centre[0]) / radius, (p[1][1] - centre[1]) / radius];
    return { lines: [free ? stub(p[1], centre) : [centre, p[1]]], dots: p, arc: [centre, radius, from, to, on(by) > on(to)], label: [p[1][0] + 20 * out[0], p[1][1] + 20 * out[1]] };
  }
  return { lines: [], dots: p, arc: [centre, radius, 0, 2 * Math.PI, false], label: [centre[0] + (radius + 14) * Math.SQRT1_2, centre[1] - (radius + 14) * Math.SQRT1_2] };
}

// The box around a text that belongs to no line yet, or that is chosen.
function around(corners, m, more = 0) {
  const at = corners.map((q) => apply(m, q));
  const mid = [(at[0][0] + at[2][0]) / 2, (at[0][1] + at[2][1]) / 2];
  // Outward along both sides of the box, so that its line does not cover a small number.
  const [u, v] = [[at[0], at[1]], [at[0], at[3]]].map(([a, b]) => [(b[0] - a[0]) / (distance(a, b) || 1), (b[1] - a[1]) / (distance(a, b) || 1)]);
  const side = (q, w) => (Math.sign((q[0] - mid[0]) * w[0] + (q[1] - mid[1]) * w[1]) * more);
  const p = at.map((q) => [q[0] + side(q, u) * u[0] + side(q, v) * v[0], q[1] + side(q, u) * u[1] + side(q, v) * v[1]]);
  const right = p.reduce((a, b) => (b[0] > a[0] ? b : a));
  return { lines: p.map((q, i) => [q, p[(i + 1) % 4]]), label: [right[0] + 18, right[1]] };
}

function boxAt(corners, m) {
  const p = corners.map((q) => apply(m, q));
  const [xs, ys] = [p.map((q) => q[0]), p.map((q) => q[1])];
  return { p, x0: Math.min(...xs), y0: Math.min(...ys), x1: Math.max(...xs), y1: Math.max(...ys) };
}

export function drawSpot(c, m, corners) {
  stroke(c, around(corners, m, 5), COLORS.chosen, 3, false);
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
  // Up and down first, then also to both sides.
  for (const [k, side] of [0, -1, 1].flatMap((across) => [0, -1, 1, -2, 2, -3, 3, -4, 4].map((v) => [v, across]))) {
    box = { x: x + side * (w + 6), y: y + k * (h + 3), w, h };
    if (room) {
      box.x = Math.max(w / 2 + 3, Math.min(room[0] - w / 2 - 3, box.x));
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
export function drawMarks(c, m, work, { chosen = null, values = false, room = null, places = null, avoid = [] } = {}) {
  const size = 15;
  const all = work.dimensions.map((d, i) => ({ d, i, box: d.points.length ? null : places?.get(d.id) })).filter(({ d, box }) => d.points.length || box);
  all.sort((a, b) => (a.d.id === chosen) - (b.d.id === chosen)); // the chosen one on top
  // The numbers that were read stay free: a person has to see them to confirm them.
  const texts = [...(places?.values() ?? [])].map((o) => boxAt(o, m));
  c.save();
  for (const { p, x0, y0, x1, y1 } of texts) {
    if (room && (x1 < 0 || y1 < 0 || x0 > room[0] || y0 > room[1])) continue;
    c.beginPath();
    c.rect(-1e5, -1e5, 2e5, 2e5);
    p.forEach((q, i) => (i ? c.lineTo(...q) : c.moveTo(...q)));
    c.closePath();
    c.clip("evenodd");
  }
  for (const mark of all) {
    const { d, i } = mark;
    const open = flags(d, work.drawing).filter((f) => f.flag !== "corrected");
    mark.color = d.id === chosen ? COLORS.chosen : open.some((f) => f.flag !== "unconfirmed") ? COLORS.open : COLORS.fine;
    mark.shape = mark.box ? around(mark.box, m, 3) : shape(d, m, d.id === chosen && !places?.has(d.id));
    stroke(c, mark.shape, mark.color, d.id === chosen ? 4 : 2.5, open.length > 0);
    for (const p of mark.shape.dots ?? []) dot(c, p, 4, mark.color);
    const count = d.count > 1 ? `${d.count} x ` : "";
    // What was read beside the number is written beside it here too: H7, TYP, for reference.
    const beside = d.kind !== "note" && d.read_by?.who === "reader" && (d.words || d.name) ? ` (${[d.name, d.words].filter(Boolean).join(", ")})` : "";
    const value = values || d.id === chosen ? `: ${count}${showValue(d)} ${showTolerance(d.tolerance)}`.trimEnd() + beside : "";
    mark.text = `${i + 1}${open.length ? ` ${open[0].sign}` : ""}${value.length > 45 ? `${value.slice(0, 44)}...` : value}`;
  }
  c.restore();
  c.font = `600 ${size}px system-ui, sans-serif`;
  c.textAlign = "center";
  c.textBaseline = "middle";
  const labels = new Map();
  const taken = [...texts, ...avoid.map((o) => boxAt(o, m))].map(({ x0, y0, x1, y1 }) => ({ x: (x0 + x1) / 2, y: (y0 + y1) / 2, w: x1 - x0, h: y1 - y0 }));
  for (const { d, box: corners, shape: s, text, color } of all) {
    const seen = room && [s.label, ...(corners ?? d.points).map((p) => apply(m, p))].some(([x, y]) => x >= 0 && y >= 0 && x <= room[0] && y <= room[1]);
    const box = place(c, s.label, text, size, taken, seen ? room : null);
    labels.set(d.id, box);
    taken.push(box);
    badge(c, box, text, color);
  }
  return labels;
}

// The points that a person is setting now, or can move, with a cross in each. `next`: where the pointer is while a
// point is still to come; a line runs there from the last one.
export function drawPoints(c, m, points, kind, next = null) {
  const p = points.map((q) => apply(m, q));
  if (kind && p.length === POINTS[kind]) {
    if (kind !== "note") stroke(c, shape({ kind, points }, m, true), COLORS.next, 2, kind !== "length");
  } else {
    const way = [...(kind === "angle" ? p : p.slice(-1)), ...(next ? [apply(m, next)] : [])];
    stroke(c, { lines: way.slice(1).map((q, i) => [way[i], q]) }, COLORS.next, 2.5, true);
  }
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

const LETTERS = "600 15px system-ui, sans-serif";

// What has no place on the drawing, as lines of text that fit the width.
function missing(c, work, places, width) {
  const out = work.dimensions.map((d, i) => ({ d, i })).filter(({ d }) => !d.points.length && !places?.has(d.id)).map(({ d, i }) => `${i + 1}: ${d.name ?? d.words ?? KINDS[d.kind]}, ${d.value === null ? "no value" : showValue(d)}`);
  if (!out.length) return [];
  const lines = ["Not marked on the drawing:"];
  for (const word of out.join("; ").split(" ")) {
    if (c.measureText(`${lines.at(-1)} ${word}`).width > width) lines.push(word);
    else lines[lines.length - 1] += ` ${word}`;
  }
  return lines;
}

// The whole drawing, upright, with all marks and their values, as a PNG file.
export async function picture(bitmap, work, places = null, avoid = []) {
  const { page, turn } = work.drawing;
  const [w, h] = turnedSize(page.width, page.height, turn);
  const zoom = Math.min(bitmap.width / page.width, 4000 / Math.max(w, h));
  const canvas = document.createElement("canvas");
  const [wide, high] = [Math.ceil(w * zoom), Math.ceil(h * zoom)];
  // Marks are drawn as for a screen of 1200 pixels, so that they are as large on a large picture.
  const k = Math.max(1, Math.max(wide, high) / 1200);
  const c = canvas.getContext("2d");
  c.font = LETTERS;
  const below = missing(c, work, places, wide / k - 20);
  [canvas.width, canvas.height] = [wide, high + Math.ceil(below.length * 22 * k + (below.length ? 12 * k : 0))];
  c.fillStyle = "#fff";
  c.fillRect(0, 0, canvas.width, canvas.height);
  c.setTransform(...viewMatrix(turn, zoom, [page.width / 2, page.height / 2], [wide / 2, high / 2]));
  c.imageSmoothingQuality = "high";
  c.drawImage(bitmap, 0, 0, page.width, page.height);
  c.setTransform(k, 0, 0, k, 0, 0);
  drawMarks(c, viewMatrix(turn, zoom / k, [page.width / 2, page.height / 2], [wide / 2 / k, high / 2 / k]), work, { values: true, room: [wide / k, high / k], places, avoid });
  c.font = LETTERS;
  c.textAlign = "left";
  c.fillStyle = COLORS.open;
  below.forEach((line, i) => c.fillText(line, 10, high / k + 17 + 22 * i));
  return new Promise((ok, fail) => canvas.toBlob((b) => (b ? ok(b) : fail(new Error("Your browser cannot make a picture of this size."))), "image/png"));
}
