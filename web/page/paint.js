// Draws the marks over the drawing, on the screen and in the saved picture (#2). A mark says what is
// open about it by a sign and a dashed line, not only by its color. Original code.

import { beside } from "./beside.js";
import { apply, circle, distance, toSegment, turnedSize, viewMatrix } from "./geometry.js";
import { drawGrips } from "./grips.js";
import { doubt, KINDS, partners, POINTS } from "./judge.js";
import { showCount, showShort, showTolerance, showValue } from "./values.js";

export const COLORS = { fine: "#1f5fbf", open: "#b3261e", chosen: "#8a3d00", next: "#5b2ca0" };

const STUB = 34;

// The ring that marks a circle: on its line, but around a small one, which it would cover.
const ringOf = (radius) => radius + Math.max(0, Math.min(5.5, (30 - radius) / 3));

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
    if (free) return { lines: [stub(a, b), stub(b, a)], ticks, from: b, label: [b[0] + 40 * ny, b[1] - 40 * nx] };
    return { lines: [[a, b]], ticks, mid: [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2], away: Math.atan2(up * ny, up * nx), label: [(a[0] + b[0]) / 2 + 18 * up * nx, (a[1] + b[1]) / 2 + 18 * up * ny] };
  }
  if (d.kind === "note") return { lines: [], spot: p[0], from: p[0], label: [p[0][0], p[0][1] - 20] };
  if (d.kind === "angle") {
    const [c, a, b] = p;
    const r = Math.min(distance(c, a), distance(c, b), 22);
    const [from, to] = [Math.atan2(a[1] - c[1], a[0] - c[0]), Math.atan2(b[1] - c[1], b[0] - c[0])];
    const sweep = ((((to - from) % (2 * Math.PI)) + 3 * Math.PI) % (2 * Math.PI)) - Math.PI;
    const mid = from + sweep / 2;
    // The number of an angle stands between its sides: the arc is small, and the label is behind the corner.
    return { lines: [[c, a], [c, b]], arc: [c, r, from, to, sweep < 0], from: c, label: [c[0] - 28 * Math.cos(mid), c[1] - 28 * Math.sin(mid)] };
  }
  const round = circle(...p);
  if (!round) return { lines: [[p[0], p[1]], [p[1], p[2]]], label: p[1] };
  const { centre, radius } = round;
  if (d.kind === "radius") {
    // Only the curve that was marked: from the first point through the second to the third.
    const [from, by, to] = p.map((q) => Math.atan2(q[1] - centre[1], q[0] - centre[0]));
    const on = (a) => (a - from + 4 * Math.PI) % (2 * Math.PI);
    const out = [(p[1][0] - centre[0]) / radius, (p[1][1] - centre[1]) / radius];
    return { lines: [free ? stub(p[1], centre) : [centre, p[1]]], on: p, arc: [centre, ringOf(radius), from, to, on(by) > on(to)], from: p[1], label: [p[1][0] + 20 * out[0], p[1][1] + 20 * out[1]] };
  }
  const ring = ringOf(radius);
  return { lines: [], arc: [centre, ring, 0, 2 * Math.PI, false], label: [centre[0] + (ring + 14) * Math.SQRT1_2, centre[1] - (ring + 14) * Math.SQRT1_2] };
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
  return { lines: p.map((q, i) => [q, p[(i + 1) % 4]]), from: right, label: [right[0] + 18, right[1]] };
}

// Where the thin line of a tag at (x, y) starts: on the mark itself, for beside it another dimension can be nearer.
function start({ mid, from, arc, label }, { x, y }) {
  if (mid || from || !arc) return mid ?? from ?? label;
  const [[cx, cy], r] = arc;
  const way = Math.atan2(y - cy, x - cx);
  return [cx + r * Math.cos(way), cy + r * Math.sin(way)];
}

function boxAt(corners, m) {
  const p = corners.map((q) => apply(m, q));
  const [xs, ys] = [p.map((q) => q[0]), p.map((q) => q[1])];
  return { p, x0: Math.min(...xs), y0: Math.min(...ys), x1: Math.max(...xs), y1: Math.max(...ys) };
}

const asBox = ({ x0, y0, x1, y1 }, more = 0) => ({ x: (x0 + x1) / 2, y: (y0 + y1) / 2, w: x1 - x0 + more, h: y1 - y0 + more });

// The numbers of the drawing that stay free, as boxes on the screen.
export const numbers = (m, places, avoid) => [...(places?.values() ?? []), ...avoid].map((o) => asBox(boxAt(o, m)));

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

// The place of a note: a filled diamond, for a small round looks like a hole.
function diamond(c, [x, y], color) {
  c.beginPath();
  c.moveTo(x, y - 7);
  for (const p of [[x + 7, y], [x, y + 7], [x - 7, y]]) c.lineTo(...p);
  c.closePath();
  c.fillStyle = color;
  c.fill();
  c.lineWidth = 2;
  c.strokeStyle = "#fff";
  c.stroke();
}

// What a tag keeps free of a mark, as small boxes: along its lines and round, and a small circle as a whole.
function covered({ lines, arc, spot, on }) {
  const out = [];
  const add = ([x, y], side = 8) => out.push({ x, y, w: side, h: side });
  for (const [a, b] of lines) {
    const n = Math.min(80, Math.ceil(distance(a, b) / 10));
    for (let i = 0; i <= n; i += 1) add([a[0] + ((b[0] - a[0]) * i) / (n || 1), a[1] + ((b[1] - a[1]) * i) / (n || 1)]);
  }
  if (spot) add(spot, 14);
  if (on) on.forEach((p) => add(p));
  else if (arc && !lines.length) {
    const [[x, y], r] = arc;
    if (r < 40) add([x, y], 2 * r + 5);
    else for (let i = 0; i < 48; i += 1) add([x + r * Math.cos((i * Math.PI) / 24), y + r * Math.sin((i * Math.PI) / 24)]);
  }
  return out;
}

// The nearest free place for a tag around the point (x, y): {x, y, w, h}, or null when all is taken by a number of the
// drawing or another tag. It looks first in the direction `away`, from `least` pixels on. Without `room` nobody sees the
// tag, and it stays where it is.
const FAR = 170;
const WAYS = Array.from({ length: 16 }, (_, i) => (((i % 2 ? i + 1 : -i) / 2) * Math.PI) / 8);
function place(c, [x, y], text, size, taken, room, { least = 0, away = -Math.PI / 2 }) {
  const [w, h] = [Math.max(size * 1.5, c.measureText(text).width + 12), size * 1.5];
  if (!room) return { x, y, w, h };
  const near = taken.filter((t) => Math.abs(t.x - x) < (t.w + w) / 2 + FAR + 2 && Math.abs(t.y - y) < (t.h + h) / 2 + FAR + 2);
  let last; // what was in the way is often in the way of the next place too
  for (let far = least; far <= FAR; far += 7) {
    for (const way of far ? WAYS : [0]) {
      const [bx, by] = [x + far * Math.cos(away + way), y + far * Math.sin(away + way)];
      if (bx < w / 2 + 3 || by < h / 2 + 3 || bx > room[0] - w / 2 - 3 || by > room[1] - h / 2 - 3) continue;
      const hits = (t) => Math.abs(t.x - bx) < (t.w + w) / 2 + 2 && Math.abs(t.y - by) < (t.h + h) / 2 + 2;
      if (last && hits(last)) continue;
      last = near.find(hits);
      if (!last) return { x: bx, y: by, w, h };
    }
  }
  return null;
}

const over = (a, b) => Math.abs(a.x - b.x) < (a.w + b.w) / 2 && Math.abs(a.y - b.y) < (a.h + b.h) / 2;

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

// 4 x 9 mm +0.1 0: a size with all that belongs to its number.
const amount = (d) => `${showCount(d)} ${showValue(d)} ${showTolerance(d.tolerance)}`.trim();

// Draws all marks, then their tags over them: the value as it stands on the drawing, and a sign only where the page is not
// sure (#31). `values` writes them in full; `room` is the size of the picture or the screen: a tag of a mark that is seen
// there does not leave it. Where no place is free there is no tag: the number of the drawing is worth more. Returns where the
// tags are: id -> {x, y, w, h, full}; full: all that was to be written there is written and in sight. `now`: {kind, points} of
// the chosen one while it is moved; `grips`: gripsOf (grips.js), no tag stands on them; `seen`: a list that gets the color of
// each mark, whether it is only a spot, and whether a person made it, for the legend (legend.js).
export function drawMarks(c, m, work, { chosen = null, values = false, room = null, places = null, avoid = [], reading = null, now = null, grips = [], seen = [] } = {}) {
  const size = 15;
  const all = work.dimensions.map((d) => (now && d.id === chosen ? { ...d, ...now } : d)).map((d) => ({ d, box: d.points.length ? null : places?.get(d.id) })).filter(({ d, box }) => d.points.length || box);
  all.sort((a, b) => (a.d.id === chosen) - (b.d.id === chosen)); // the chosen one on top
  // The numbers that were read stay free: a person has to see them to confirm them.
  const texts = [...(places?.values() ?? [])].map((o) => boxAt(o, m));
  for (const mark of all) {
    const { d } = mark;
    const why = doubt(d, work.drawing, reading);
    mark.sign = why?.sign ?? "";
    mark.color = d.id === chosen ? COLORS.chosen : why ? COLORS.open : COLORS.fine;
    mark.shape = mark.box ? around(mark.box, m, 3) : shape(d, m, d.id === chosen && !places?.has(d.id));
    seen.push({ color: mark.color, spot: Boolean(mark.shape.spot), hand: d.read_by?.who === "person" });
    // What was read beside the number is written beside it here too: H7, TYP, for reference.
    const more = d.kind !== "note" && d.read_by?.who === "reader" && beside(d) ? ` (${beside(d)})` : "";
    const full = amount(d) + more;
    const value = values || d.id === chosen ? full : showShort(d);
    // Where the first one finds no room, the shorter one, and of a doubt at least its sign.
    mark.texts = [value.length > 45 ? `${value.slice(0, 44)}...` : value, showShort(d)].map((t) => `${t} ${mark.sign}`.trim()).concat(why ? why.sign : []);
    mark.whole = value.length <= 45;
  }
  // The other circles that the count of the chosen one means: 4 HOLES shows four.
  const one = all.find(({ d, shape: s }) => d.id === chosen && d.kind === "diameter" && s.arc);
  const more = one ? partners(one.d, reading).map((p) => ({ lines: [], arc: [apply(m, p), ...one.shape.arc.slice(1)] })) : [];
  c.font = `600 ${size}px system-ui, sans-serif`;
  const taken = numbers(m, places, avoid);
  for (const { grip: [x, y] } of grips) taken.push({ x, y, w: 26, h: 26 });
  // The marks stay in sight too, where there is room beside them: each small round, and all of its own one.
  const rounds = [...all.map((o) => o.shape), ...more].flatMap((s) => (s.on || s.spot || (s.arc && s.arc[1] < 40) ? covered({ ...s, lines: s.on || s.spot ? [] : s.lines }) : []));
  const labels = new Map();
  // The chosen one and the doubts get their place first.
  const first = ({ d, sign }) => (d.id === chosen ? 0 : sign ? 1 : 2);
  for (const mark of [...all].sort((a, b) => first(a) - first(b))) {
    const { d, box: corners, shape: s } = mark;
    const seen = room && [s.label, ...(corners ?? d.points).map((p) => apply(m, p))].some(([x, y]) => x >= 0 && y >= 0 && x <= room[0] && y <= room[1]);
    const at = seen ? (s.mid ?? s.label).map((v, i) => Math.max(20, Math.min(room[i] - 20, v))) : s.label;
    const from = s.mid ? { least: 18, away: s.away } : {};
    const read = d.id === chosen ? places?.get(d.id) : null; // it has a frame (drawSpot)
    const clear = seen ? [...taken, ...rounds, ...covered(s), ...(read ? [asBox(boxAt(read, m), 14)] : [])] : taken;
    // On the screen a shorter text beside the marks is better than a longer one on them; the saved picture says all it can.
    const words = mark.texts.slice(0, 2);
    const ways = values ? mark.texts.flatMap((t) => [[t, clear], [t, taken]]) : [...words.map((t) => [t, clear]), ...mark.texts.map((t) => [t, taken])];
    for (const [text, full] of ways) {
      const box = place(c, at, text, size, full, seen ? room : null, from);
      // The tag of a mark that is just out of sight can reach into the screen: there it covers no number either.
      if (!box || (room && !seen && taken.some((t) => over(t, box)))) continue;
      box.full = Boolean(seen) && mark.whole && text === mark.texts[0];
      labels.set(d.id, box);
      taken.push(box);
      mark.text = text;
      break;
    }
  }
  c.save();
  for (const { p, x0, y0, x1, y1 } of texts) {
    if (room && (x1 < 0 || y1 < 0 || x0 > room[0] || y0 > room[1])) continue;
    c.beginPath();
    c.rect(-1e5, -1e5, 2e5, 2e5);
    p.forEach((q, i) => (i ? c.lineTo(...q) : c.moveTo(...q)));
    c.closePath();
    c.clip("evenodd");
  }
  for (const s of more) stroke(c, s, COLORS.chosen, 2, false);
  for (const { d, shape: s, color, sign } of all) {
    const box = labels.get(d.id);
    // A tag that stands away from its mark has a thin line to it.
    if (box && distance([box.x, box.y], s.mid ?? s.label) > box.h * 1.7) {
      c.beginPath();
      c.moveTo(...start(s, box));
      c.lineTo(box.x, box.y);
      c.lineWidth = 1.5;
      c.strokeStyle = color;
      c.stroke();
    }
    stroke(c, s, color, d.id === chosen ? 4 : 2.5, Boolean(sign));
    if (s.spot) diamond(c, s.spot, color);
  }
  c.restore();
  c.textAlign = "center";
  c.textBaseline = "middle";
  for (const { d, text, color } of all) if (labels.has(d.id)) badge(c, labels.get(d.id), text, color);
  return labels;
}

// The points that a person is setting now, a small cross at each, and the mark that they make. `next`: where the pointer is
// while a point is still to come; a line runs there from the last one.
export function drawPoints(c, m, points, kind, next = null) {
  // What a question is about (make-ask.js): one length, or several lines, two points for each.
  if (kind === "asked") {
    const lines = points.flatMap((p, i) => (i % 2 ? [[apply(m, points[i - 1]), apply(m, p)]] : []));
    return stroke(c, lines.length > 1 ? { lines } : shape({ kind: "length", points }, m), COLORS.next, lines.length > 8 ? 2 : 5, false);
  }
  const p = points.map((q) => apply(m, q));
  if (kind && p.length === POINTS[kind]) {
    const s = shape({ kind, points }, m, true);
    stroke(c, s, COLORS.next, 2, kind !== "length");
    if (s.spot) diamond(c, s.spot, COLORS.next);
    return undefined;
  }
  const way = [...(kind === "angle" ? p : p.slice(-1)), ...(next ? [apply(m, next)] : [])];
  stroke(c, { lines: way.slice(1).map((q, i) => [way[i], q]) }, COLORS.next, 2.5, true);
  stroke(c, { lines: p.flatMap(([x, y]) => [[[x - 6, y - 6], [x + 6, y + 6]], [[x - 6, y + 6], [x + 6, y - 6]]]) }, COLORS.next, 2, false);
  return undefined;
}

export const showGrips = (c, grips, active) => drawGrips(c, grips, COLORS.next, active);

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
    let away = Math.min(Infinity, ...s.lines.map(([a, b]) => toSegment(at, a, b)), ...[...(s.on ?? []), ...(s.spot ? [s.spot] : [])].map((p) => distance(at, p)));
    if (d.kind === "diameter" && s.arc) away = Math.min(away, Math.abs(distance(at, s.arc[0]) - s.arc[1]));
    if (away < best.away) best = { away, id: d.id };
  }
  return best.id;
}

const LETTERS = "600 15px system-ui, sans-serif";

// What the drawing itself does not say, as lines of text that fit the width: how many sizes nobody has confirmed, what has no
// place on it, and what has one but no room there for all its text. `labels`: what drawMarks gave.
function missing(c, work, places, reading, labels, width) {
  const n = work.dimensions.filter((d) => !d.confirmed).length;
  const said = n ? [`Not confirmed yet: ${n} of ${work.dimensions.length}`] : [];
  const all = work.dimensions.map((d, i) => ({ d, words: `${i + 1}: ${d.name ?? KINDS[d.kind]}, ${amount(d)}${d.words ? ` (${d.words})` : ""} ${doubt(d, work.drawing, reading)?.sign ?? ""}`.trim() }));
  const placed = ({ d }) => d.points.length > 0 || Boolean(places?.has(d.id));
  const lines = [...said];
  for (const [title, list] of [["Not marked on the drawing:", all.filter((x) => !placed(x))], ["No room on the drawing for all of:", all.filter((x) => placed(x) && !labels.get(x.d.id)?.full)]]) {
    if (!list.length) continue;
    lines.push(title);
    for (const word of list.map(({ words }) => words).join("; ").split(" ")) {
      if (c.measureText(`${lines.at(-1)} ${word}`).width > width) lines.push(word);
      else lines[lines.length - 1] += ` ${word}`;
    }
  }
  return lines;
}

// The whole drawing, upright, with all marks and their values, as a PNG file.
export async function picture(bitmap, work, places = null, avoid = [], reading = null) {
  const { page, turn } = work.drawing;
  const [w, h] = turnedSize(page.width, page.height, turn);
  const zoom = Math.min(bitmap.width / page.width, 4000 / Math.max(w, h));
  const canvas = document.createElement("canvas");
  const [wide, high] = [Math.ceil(w * zoom), Math.ceil(h * zoom)];
  // Marks are drawn as for a screen of 1200 pixels, so that they are as large on a large picture.
  const k = Math.max(1, Math.max(wide, high) / 1200);
  const c = canvas.getContext("2d");
  // Once only to see which tags find room: the height of the picture depends on it.
  const marks = () => drawMarks(c, viewMatrix(turn, zoom / k, [page.width / 2, page.height / 2], [wide / 2 / k, high / 2 / k]), work, { values: true, room: [wide / k, high / k], places, avoid, reading });
  const labels = marks();
  c.font = LETTERS;
  const below = missing(c, work, places, reading, labels, wide / k - 20);
  [canvas.width, canvas.height] = [wide, high + Math.ceil(below.length * 22 * k + (below.length ? 12 * k : 0))];
  c.fillStyle = "#fff";
  c.fillRect(0, 0, canvas.width, canvas.height);
  c.setTransform(...viewMatrix(turn, zoom, [page.width / 2, page.height / 2], [wide / 2, high / 2]));
  c.imageSmoothingQuality = "high";
  c.drawImage(bitmap, 0, 0, page.width, page.height);
  c.setTransform(k, 0, 0, k, 0, 0);
  marks();
  c.font = LETTERS;
  c.textAlign = "left";
  c.fillStyle = COLORS.open;
  below.forEach((line, i) => c.fillText(line, 10, high / k + 17 + 22 * i));
  return new Promise((ok, fail) => canvas.toBlob((b) => (b ? ok(b) : fail(new Error("Your browser cannot make a picture of this size."))), "image/png"));
}
