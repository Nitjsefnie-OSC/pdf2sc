// A second opinion on each digit of a scan (#6), without anything learned: the piece of ink is laid over digits that are
// drawn here by hand as strokes, thin and thick. It never replaces what the text recognition says. It only says when
// another digit looks as likely, so that both are shown. Template matching is textbook; the strokes are ours. Original code.

const [W, H] = [14, 20];

// Strokes in a box from 0 to 1, y down. `ring(middle x, y, half width, half height, from, to)` in degrees.
const ring = (cx, cy, rx, ry, from = 0, to = 360) => Array.from({ length: 25 }, (_, i) => {
  const a = ((from + ((to - from) * i) / 24) * Math.PI) / 180;
  return [cx + rx * Math.cos(a), cy + ry * Math.sin(a)];
});
const upside = (strokes) => strokes.map((s) => s.map(([x, y]) => [1 - x, 1 - y]));
const SIX = [
  [ring(0.5, 0.68, 0.5, 0.32), ring(0.55, 0.55, 0.55, 0.55, -45, -180)],
  [ring(0.5, 0.68, 0.5, 0.32), ring(0.62, 0.68, 0.62, 0.68, -75, -180)],
  [ring(0.5, 0.7, 0.5, 0.3), [[0.8, 0], [0.3, 0.35], [0.02, 0.65]]],
];
const SHAPES = {
  0: [[ring(0.5, 0.5, 0.5, 0.5)], [[[0.3, 0], [0.7, 0], [0.95, 0.15], [1, 0.4], [1, 0.6], [0.95, 0.85], [0.7, 1], [0.3, 1], [0.05, 0.85], [0, 0.6], [0, 0.4], [0.05, 0.15], [0.3, 0]]]],
  1: [[[[0, 0.27], [0.55, 0.18], [1, 0], [1, 1]]], [[[0, 0.3], [1, 0], [1, 1]]], [[[0.1, 0.25], [0.55, 0], [0.55, 1]], [[0, 1], [1, 1]]]],
  2: [[ring(0.5, 0.29, 0.48, 0.29, -170, 35), [[0.9, 0.45], [0.45, 0.72], [0, 1], [1, 1]]], [ring(0.5, 0.3, 0.5, 0.3, -180, 20), [[0.97, 0.4], [0, 1], [1, 1]]]],
  3: [[ring(0.47, 0.25, 0.45, 0.25, -170, 90), ring(0.47, 0.73, 0.53, 0.27, -90, 165)], [[[0.02, 0], [0.95, 0], [0.42, 0.38]], ring(0.45, 0.69, 0.55, 0.31, -90, 160)]],
  4: [[[[0.75, 1], [0.75, 0], [0, 0.68], [1, 0.68]]], [[[0.62, 1], [0.62, 0], [0, 0.74], [1, 0.74]]], [[[0.35, 0], [0, 0.65], [1, 0.65]], [[0.72, 0.35], [0.72, 1]]]],
  5: [[[[0.92, 0], [0.18, 0], [0.06, 0.5]], ring(0.48, 0.67, 0.52, 0.33, -150, 155)], [[[0.95, 0], [0.08, 0], [0.06, 0.45], [0.5, 0.4]], ring(0.45, 0.7, 0.55, 0.3, -90, 160)]],
  6: SIX,
  7: [[[[0, 0], [1, 0], [0.62, 0.42], [0.35, 1]]], [[[0, 0], [1, 0], [0.3, 1]]]],
  8: [[ring(0.5, 0.25, 0.43, 0.25), ring(0.5, 0.74, 0.5, 0.26)], [ring(0.5, 0.24, 0.5, 0.24), ring(0.5, 0.74, 0.5, 0.26)]],
  9: SIX.map(upside),
};

// Blurs a little, takes the mean away and makes the length 1, so that two pictures are compared by their product.
function plain(cells) {
  const at = (x, y) => (x < 0 || y < 0 || x >= W || y >= H ? 0 : cells[y * W + x]);
  const soft = new Float32Array(W * H);
  for (let y = 0; y < H; y += 1) for (let x = 0; x < W; x += 1) {
    for (let v = -1; v <= 1; v += 1) for (let u = -1; u <= 1; u += 1) soft[y * W + x] += (at(x + u, y + v) * (2 - Math.abs(u)) * (2 - Math.abs(v))) / 16;
  }
  const mean = soft.reduce((a, b) => a + b, 0) / soft.length;
  const long = Math.sqrt(soft.reduce((a, b) => a + (b - mean) ** 2, 0)) || 1;
  return soft.map((v) => (v - mean) / long);
}

function drawn(strokes, thick) {
  const cells = new Float32Array(W * H);
  const half = thick / 2; // of the height; the box holds the ink, not its middle line
  const lines = strokes.flatMap((s) => s.slice(1).map((p, i) => [s[i], p])).map((l) => l.map(([x, y]) => [half * H + x * (W - 2 * half * H), half * H + y * (H - 2 * half * H)]));
  for (let y = 0; y < H; y += 1) for (let x = 0; x < W; x += 1) {
    let near = Infinity;
    for (const [[ax, ay], [bx, by]] of lines) {
      const [dx, dy, px, py] = [bx - ax, by - ay, x + 0.5 - ax, y + 0.5 - ay];
      const t = Math.max(0, Math.min(1, (px * dx + py * dy) / (dx * dx + dy * dy || 1)));
      near = Math.min(near, Math.hypot(px - t * dx, py - t * dy));
    }
    cells[y * W + x] = Math.max(0, Math.min(1, half * H - near + 0.5));
  }
  return plain(cells);
}

let known = null;
const templates = () => (known ??= Object.entries(SHAPES).flatMap(([digit, forms]) => forms.flatMap((form) => [0.09, 0.14, 0.2, 0.27].map((thick) => ({ digit, cells: drawn(form, thick) })))));

// How many closed holes the ink has: 0 for 1 2 3 5 7, 1 for 0 4 6 9, 2 for 8. A hole of a pixel or two does not count.
export function holesIn({ w, h, on }) {
  const seen = new Uint8Array((w + 2) * (h + 2));
  const ink = (x, y) => x >= 0 && y >= 0 && x < w && y < h && on(x, y);
  const out = [];
  for (let y = -1; y <= h; y += 1) for (let x = -1; x <= w; x += 1) {
    if (seen[(y + 1) * (w + 2) + x + 1] || ink(x, y)) continue;
    const todo = [[x, y]];
    seen[(y + 1) * (w + 2) + x + 1] = 1;
    const o = { n: 0, x: 0, y: 0, edge: false };
    while (todo.length) {
      const [u, v] = todo.pop();
      [o.n, o.x, o.y] = [o.n + 1, o.x + u, o.y + v];
      if (u < 0 || v < 0 || u >= w || v >= h) o.edge = true;
      for (const [p, q] of [[u + 1, v], [u - 1, v], [u, v + 1], [u, v - 1]]) {
        if (p < -1 || q < -1 || p > w || q > h || seen[(q + 1) * (w + 2) + p + 1] || ink(p, q)) continue;
        seen[(q + 1) * (w + 2) + p + 1] = 1;
        todo.push([p, q]);
      }
    }
    if (!o.edge && o.n >= Math.max(2, 0.008 * w * h)) out.push({ n: o.n, x: o.x / o.n, y: o.y / o.n });
  }
  return out;
}

// How well each digit fits a piece of ink: Map(digit -> -1 to 1), and the holes in it. A piece: {w, h, on(x, y)}, upright.
export function digitsLike(piece) {
  const { w, h, on } = piece;
  const cells = new Float32Array(W * H);
  const fine = 3;
  for (let y = 0; y < H * fine; y += 1) for (let x = 0; x < W * fine; x += 1) {
    if (on(Math.min(w - 1, Math.floor(((x + 0.5) * w) / (W * fine))), Math.min(h - 1, Math.floor(((y + 0.5) * h) / (H * fine))))) cells[Math.floor(y / fine) * W + Math.floor(x / fine)] += 1 / (fine * fine);
  }
  const mine = plain(cells);
  const fits = new Map(Object.keys(SHAPES).map((d) => [d, -1]));
  for (const { digit, cells: theirs } of templates()) {
    let sum = 0;
    for (let i = 0; i < mine.length; i += 1) sum += mine[i] * theirs[i];
    if (sum > fits.get(digit)) fits.set(digit, sum);
  }
  // Without a foot or a flag a 1 is only a stroke, and fills its whole box.
  if (w < 0.36 * h) return { fits: new Map([...fits].map(([d, v]) => [d, d === "1" ? 0.95 : Math.min(v, 0.2)])), holes: 0 };
  return { fits, holes: holesIn(piece).length };
}

const HOLES = { 0: 1, 1: 0, 2: 0, 3: 0, 4: 1, 5: 0, 6: 1, 7: 0, 8: 2, 9: 1 };

// The other digits that this piece could be, when the text recognition says `said`: [] when nothing speaks against it.
export function othersFor(piece, said) {
  const { fits, holes } = digitsLike(piece);
  const mine = fits.get(said) ?? -1;
  const order = [...fits].filter(([d]) => d !== said).sort((a, b) => b[1] - a[1]);
  // An open 4 has no hole. A hole that ink has filled is missing, but no hole comes from nothing.
  const wrong = HOLES[said] !== holes && !(said === "4" && holes === 0);
  const out = order.filter(([d, v]) => v > mine - 0.02 || (wrong && HOLES[d] === holes && v > mine - 0.2)).map(([d]) => d);
  return { others: out.slice(0, 2), wrong: wrong || mine < 0.45, mine };
}
