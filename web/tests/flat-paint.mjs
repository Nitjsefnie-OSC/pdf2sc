// Paints made-up drawings of flat parts for the tests of the outline reader (#31): thick black edges and holes, thin grey
// dimension lines with arrows, and letters from strokes drawn here by hand. No drawing of anybody else is in here. Original code.

const BLACK = 245;
const GREY = 118; // how dark the dimension lines are, of 255
const HIGH = 28; // pixels: a digit

const arc = (cx, cy, rx, ry, from, to) => Array.from({ length: 25 }, (_, i) => {
  const a = ((from + ((to - from) * i) / 24) * Math.PI) / 180;
  return [cx + rx * Math.cos(a), cy + ry * Math.sin(a)];
});
// In a box 0.62 wide and 1 high, y down: the plain round digits of technical lettering.
const DIGITS = {
  0: [arc(0.31, 0.5, 0.29, 0.48, 0, 360)],
  1: [[[0.12, 0.2], [0.36, 0.02], [0.36, 0.98]]],
  2: [[...arc(0.31, 0.29, 0.27, 0.27, 190, 385), [0.04, 0.98], [0.6, 0.98]]],
  3: [arc(0.29, 0.26, 0.25, 0.24, 200, 450), arc(0.29, 0.73, 0.29, 0.25, -90, 160)],
  4: [[[0.46, 0.98], [0.46, 0.02], [0.02, 0.68], [0.62, 0.68]]],
  5: [[[0.55, 0.02], [0.12, 0.02], [0.07, 0.46], ...arc(0.3, 0.67, 0.29, 0.31, -140, 150)]],
  6: [arc(0.31, 0.68, 0.28, 0.3, 0, 360), [[0.5, 0.02], [0.22, 0.32], [0.04, 0.62]]],
  7: [[[0.03, 0.02], [0.6, 0.02], [0.22, 0.98]]],
  8: [arc(0.31, 0.25, 0.24, 0.23, 0, 360), arc(0.31, 0.73, 0.29, 0.25, 0, 360)],
  9: [arc(0.31, 0.32, 0.28, 0.3, 0, 360), [[0.58, 0.38], [0.4, 0.68], [0.12, 0.98]]],
  ".": [[[0.1, 0.95], [0.1, 0.97]]],
  "°": [arc(0.14, 0.13, 0.12, 0.12, 0, 360)],
  "Ø": [arc(0.36, 0.5, 0.33, 0.4, 0, 360), [[0.08, 1], [0.64, 0]]],
  "±": [[[0.31, 0.12], [0.31, 0.7]], [[0.03, 0.41], [0.59, 0.41]], [[0.03, 0.92], [0.59, 0.92]]],
  x: [[[0.06, 0.38], [0.54, 0.98]], [[0.54, 0.38], [0.06, 0.98]]],
  T: [[[0.02, 0.02], [0.62, 0.02]], [[0.32, 0.02], [0.32, 0.98]]],
  H: [[[0.05, 0.02], [0.05, 0.98]], [[0.6, 0.02], [0.6, 0.98]], [[0.05, 0.48], [0.6, 0.48]]],
  R: [[[0.05, 0.98], [0.05, 0.02], [0.36, 0.02], ...arc(0.36, 0.27, 0.24, 0.25, -90, 90), [0.05, 0.52]], [[0.34, 0.52], [0.62, 0.98]]],
  U: [[[0.04, 0.02], [0.04, 0.66], ...arc(0.32, 0.68, 0.28, 0.3, 180, 0), [0.6, 0.02]]],
  Y: [[[0.02, 0.02], [0.32, 0.5], [0.62, 0.02]], [[0.32, 0.5], [0.32, 0.98]]],
  P: [[[0.05, 0.98], [0.05, 0.02], [0.36, 0.02], ...arc(0.36, 0.28, 0.24, 0.26, -90, 90), [0.05, 0.54]]],
  E: [[[0.58, 0.02], [0.05, 0.02], [0.05, 0.98], [0.58, 0.98]], [[0.05, 0.48], [0.48, 0.48]]],
  D: [[[0.05, 0.02], [0.05, 0.98], [0.26, 0.98], ...arc(0.26, 0.5, 0.36, 0.48, 90, -90), [0.05, 0.02]]],
  " ": [],
};
const WIDE = { ".": 0.26, "°": 0.34, "Ø": 0.92, " ": 0.5 };

class Paper {
  constructor(w, h) {
    Object.assign(this, { w, h, dark: new Float32Array(w * h) });
  }

  // A stroke with soft edges. Where two meet, the darker one stays.
  stroke([ax, ay], [bx, by], thick, ink) {
    const half = thick / 2;
    const [dx, dy] = [bx - ax, by - ay];
    const square = dx * dx + dy * dy || 1;
    for (let y = Math.max(0, Math.floor(Math.min(ay, by) - half - 1)); y <= Math.min(this.h - 1, Math.max(ay, by) + half + 1); y += 1) {
      for (let x = Math.max(0, Math.floor(Math.min(ax, bx) - half - 1)); x <= Math.min(this.w - 1, Math.max(ax, bx) + half + 1); x += 1) {
        const t = Math.max(0, Math.min(1, ((x - ax) * dx + (y - ay) * dy) / square));
        const near = Math.hypot(x - ax - t * dx, y - ay - t * dy);
        const v = ink * Math.max(0, Math.min(1, half - near + 0.5));
        if (v > this.dark[y * this.w + x]) this.dark[y * this.w + x] = v;
      }
    }
  }

  // `way`: over the tip, as an angle.
  arrow([x, y], way, ink = GREY) {
    for (let s = 0; s <= 26; s += 0.5) {
      const [px, py] = [x - Math.cos(way) * s, y - Math.sin(way) * s];
      const half = (s / 26) * 5;
      this.stroke([px - Math.sin(way) * half, py + Math.cos(way) * half], [px + Math.sin(way) * half, py - Math.cos(way) * half], 1.2, ink);
    }
  }

  // Written around its middle; gives its box.
  text(text, [x, y], { high = HIGH, ink = 135 } = {}) {
    const long = [...text].reduce((s, c) => s + (WIDE[c] ?? 0.82) * high, 0) - 0.2 * high;
    let at = x - long / 2;
    for (const c of text) {
      for (const line of DIGITS[c]) for (let i = 1; i < line.length; i += 1) this.stroke(...[line[i - 1], line[i]].map(([u, v]) => [at + u * high, y - high / 2 + v * high]), 2.8, ink);
      at += (WIDE[c] ?? 0.82) * high;
    }
    return [x - long / 2, y - high / 2, x + long / 2, y + high / 2];
  }

  ring([x, y], r, thick, ink, from = 0, to = 360) {
    const n = Math.max(24, Math.ceil(r));
    const at = (i) => [x + r * Math.cos(((from + ((to - from) * i) / n) * Math.PI) / 180), y + r * Math.sin(((from + ((to - from) * i) / n) * Math.PI) / 180)];
    for (let i = 0; i < n; i += 1) this.stroke(at(i), at(i + 1), thick, ink);
  }

  // Makes a place so soft that no number can be read there.
  smear([x0, y0, x1, y1]) {
    const mean = 60;
    for (let y = Math.round(y0 - 3); y < y1 + 3; y += 1) for (let x = Math.round(x0 - 3); x < x1 + 3; x += 1) this.dark[y * this.w + x] = Math.abs(((x * 7) % 11) - 5) < 3 && y > y0 + 6 && y < y1 - 6 ? mean : 20;
  }

  picture() {
    return { w: this.w, h: this.h, g: Uint8Array.from(this.dark, (v) => 255 - v) };
  }
}

const tidy = (v, digits) => String(Number(v.toFixed(digits)));

// A part: {corners: [[x, y]] in mm with y up, k: pixels for a mm, sizes, digits}. A size is one of
// {x: [i, k], off}, {y: [i, k], off}: how far two corners are apart, its line so many pixels below or right of the part
// (above or left when `off` is negative); {long: [i, k], off}: beside a slope; {angle: i, r}: inside, at corner i.
// `say`: another text than the true one; `hide`: "number" (only the line), "all", "smear"; `out`: arrows from outside.
// `holes`: [{at: [x, y], d, say, to: [x, y]}]: a circle, and with `say` a line from it to its text at `to`. In `x` and `y` the
// holes come behind the corners. `thin`: [[from, to]], lines as thin as those of the sizes; `thick`: as heavy as the edges.
export function paint({ corners, k, sizes, holes = [], thin = [], thick = [], rings = [], digits = 2, extra = [] }) {
  const xs = corners.map((c) => c[0]);
  const ys = corners.map((c) => c[1]);
  const margin = 190;
  const place = ([x, y]) => [margin + (x - Math.min(...xs)) * k, margin + (Math.max(...ys) - y) * k];
  const at = [...corners, ...holes.map((h) => h.at)].map(place);
  const paper = new Paper(Math.round(2 * margin + (Math.max(...xs) - Math.min(...xs)) * k), Math.round(2 * margin + (Math.max(...ys) - Math.min(...ys)) * k));
  const [left, right] = [margin, paper.w - margin];
  const [top, bottom] = [margin, paper.h - margin];
  const line = (a, b) => paper.stroke(a, b, 1.7, GREY);
  const truth = [];
  // A line with two arrows, a gap for its number, and the two lines that lead to it.
  const measure = (p, q, a, b, value, { say, hide, out }) => {
    if (hide === "all") return;
    const text = say ?? tidy(value, digits);
    const long = Math.hypot(b[0] - a[0], b[1] - a[1]);
    const way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
    const turn = Math.atan2(way[1], way[0]);
    for (const [from, to] of [[p, a], [q, b]]) {
      const d = Math.hypot(to[0] - from[0], to[1] - from[1]);
      const u = [(to[0] - from[0]) / d, (to[1] - from[1]) / d];
      line([from[0] + 7 * u[0], from[1] + 7 * u[1]], [to[0] + 13 * u[0], to[1] + 13 * u[1]]);
    }
    const middle = [(a[0] + b[0]) / 2, (a[1] + b[1]) / 2];
    const wide = ([...text].length * 0.75 * HIGH) / 2;
    const gap = Math.min(long, Math.abs(way[0]) * wide + Math.abs(way[1]) * HIGH * 0.5 + 9);
    if (out) {
      for (const [end, sign] of [[a, 1], [b, -1]]) {
        line(end, [end[0] - sign * way[0] * 55, end[1] - sign * way[1] * 55]);
        paper.arrow(end, turn + (sign > 0 ? 0 : Math.PI));
      }
    } else {
      line(a, [middle[0] - way[0] * gap, middle[1] - way[1] * gap]);
      line(b, [middle[0] + way[0] * gap, middle[1] + way[1] * gap]);
      paper.arrow(a, turn + Math.PI);
      paper.arrow(b, turn);
    }
    if (hide !== "number") {
      const box = paper.text(text, middle);
      if (hide === "smear") paper.smear(box);
    }
    truth.push({ text, value: Number(text), at: middle, kind: "length" });
  };
  for (const s of sizes) {
    if (s.x) {
      const [p, q] = s.x.map((i) => at[i]).sort((a, b) => a[0] - b[0]);
      const y = s.off > 0 ? bottom + s.off : top + s.off;
      measure(p, q, [p[0], y], [q[0], y], (q[0] - p[0]) / k, s);
    } else if (s.y) {
      const [p, q] = s.y.map((i) => at[i]).sort((a, b) => a[1] - b[1]);
      const x = s.off > 0 ? right + s.off : left + s.off;
      measure(p, q, [x, p[1]], [x, q[1]], (q[1] - p[1]) / k, s);
    } else if (s.long) {
      const [p, q] = s.long.map((i) => at[i]);
      const long = Math.hypot(q[0] - p[0], q[1] - p[1]);
      const n = [(-(q[1] - p[1]) / long) * s.off, ((q[0] - p[0]) / long) * s.off];
      measure(p, q, [p[0] + n[0], p[1] + n[1]], [q[0] + n[0], q[1] + n[1]], long / k, s);
    } else if (s.hide !== "all") {
      const c = at[s.angle];
      const n = corners.length;
      const [p, q] = [at[(s.angle + n - 1) % n], at[(s.angle + 1) % n]];
      let [from, to] = [p, q].map((o) => Math.atan2(o[1] - c[1], o[0] - c[0]));
      // The corners run clockwise on the picture, so the inside lies from the next one to the one before.
      [from, to] = [to, from];
      while (to < from) to += 2 * Math.PI;
      const value = ((to - from) * 180) / Math.PI;
      const text = s.say ?? `${tidy(value, 1)}°`;
      const on = (a, r = s.r) => [c[0] + r * Math.cos(a), c[1] + r * Math.sin(a)];
      const middle = (from + to) / 2;
      const gap = ([...text].length * 0.4 * HIGH + 8) / s.r;
      for (const [a, b] of [[from, middle - gap], [middle + gap, to]]) for (let i = 0; i < 20; i += 1) line(on(a + ((b - a) * i) / 20), on(a + ((b - a) * (i + 1)) / 20));
      paper.arrow(on(from), from - Math.PI / 2 + 13 / s.r);
      paper.arrow(on(to), to + Math.PI / 2 - 13 / s.r);
      if (s.hide !== "number") {
        const box = paper.text(text, on(middle));
        if (s.hide === "smear") paper.smear(box);
      }
      truth.push({ text, value: parseFloat(text), at: on(middle), kind: "angle" });
    }
  }
  for (const { text, at: spot } of extra) paper.text(text, place(spot));
  const edge = at.slice(0, corners.length);
  edge.forEach((p, i) => paper.stroke(p, edge[(i + 1) % edge.length], 4.2, BLACK));
  for (const [list, wide, ink] of [[thin, 1.7, GREY], [thick, 4.2, BLACK]]) for (const [a, b] of list) paper.stroke(place(a), place(b), wide, ink);
  for (const { at: c, d, thin: pale } of rings) paper.ring(place(c), (d / 2) * k, pale ? 1.7 : 4.2, pale ? GREY : BLACK);
  for (const { at: c, d, say, to, from = 0, till = 360 } of holes) {
    const [x, y] = place(c);
    const r = (d / 2) * k;
    paper.ring([x, y], r, 4.2, BLACK, from, till);
    for (const [u, v] of [[1, 0], [0, 1]]) line([x - 0.35 * r * u, y - 0.35 * r * v], [x + 0.35 * r * u, y + 0.35 * r * v]);
    if (!say) continue;
    const [tx, ty] = place(to);
    const box = paper.text(say, [tx, ty]);
    const end = [tx > x ? box[0] - 10 : box[2] + 10, ty];
    const bend = [end[0] + (tx > x ? -16 : 16), ty];
    const long = Math.hypot(bend[0] - x, bend[1] - y);
    const way = [(bend[0] - x) / long, (bend[1] - y) / long];
    const tip = [x + way[0] * (r + 2), y + way[1] * (r + 2)];
    line(tip, bend);
    line(bend, end);
    paper.arrow(tip, Math.atan2(-way[1], -way[0]));
    truth.push({ text: say, value: d, at: [tx, ty], kind: "diameter" });
  }
  return { pic: paper.picture(), truth, corners: edge };
}

// The area of a polygon.
export const area = (corners) => Math.abs(corners.reduce((s, [x, y], i) => {
  const [u, v] = corners[(i + 1) % corners.length];
  return s + x * v - u * y;
}, 0)) / 2;

// A plate with a step, a cut corner and a slope, all corners clockwise as they are seen from the upper left one on. The
// angle at the foot of the slope and one height follow from the others, so there are two sizes more than it needs.
export const PLATE = {
  k: 9,
  corners: [[0, 58], [36, 58], [36, 44], [80, 44], [80, 24], [56, 0], [12, 0], [0, 9]],
  sizes: [
    { x: [0, 1], off: -45 }, { x: [0, 3], off: -115 }, { y: [1, 3], off: 45 }, { y: [3, 4], off: 45 },
    { y: [0, 6], off: -125 }, { y: [6, 7], off: -45, out: true }, { x: [6, 5], off: 50 }, { x: [6, 7], off: 50 }, { long: [5, 4], off: 55 }, { angle: 5, r: 120 },
  ],
};

// A plate with five holes: four equal ones in two rows, and a larger one. The rows are drawn in line, and no size says so.
export const HOLES = {
  k: 8,
  corners: [[0, 60], [90, 60], [90, 0], [0, 0]],
  holes: [
    { at: [12, 48], d: 9, say: "4x Ø9 THRU", to: [26, 74] }, { at: [78, 48], d: 9 }, { at: [12, 12], d: 9 }, { at: [78, 12], d: 9 },
    { at: [45, 30], d: 20, say: "Ø20 THRU", to: [70, 74] },
  ],
  sizes: [
    { x: [3, 2], off: 115 }, { x: [3, 6], off: 45 }, { x: [6, 7], off: 45 }, { y: [1, 2], off: 115 }, { y: [7, 2], off: 45 }, { y: [5, 7], off: 45 },
    { x: [0, 8], off: -150 }, { y: [8, 3], off: -80 },
  ],
};
