// A scanned sheet as black and white (#5): the paper made even, the ink told from it, the sheet turned straight, and
// the pieces of ink that hang together. A picture is {w, h, g}: a byte for each pixel, 0 black, 255 white.
// Textbook image processing (threshold, projection profile, connected components). Original code.

export const MOST_PIXELS = 18e6; // of the picture that is read; a larger one is made smaller first

// Is it light on dark, as many screens of CAD programs are? In each tile ink is what differs from the most of it: here
// it is lighter. A shadow or a dark table around a sheet stands in few tiles, or is even within them.
function isDark(g, w, h) {
  const size = Math.max(16, Math.round(Math.max(w, h) / 60));
  let [dark, lighter, darker, tiles] = [0, 0, 0, 0];
  for (let y0 = 0; y0 < h; y0 += size) for (let x0 = 0; x0 < w; x0 += size) {
    const seen = new Uint32Array(256);
    let n = 0;
    for (let y = y0; y < Math.min(h, y0 + size); y += 1) for (let x = x0; x < Math.min(w, x0 + size); x += 1) {
      seen[g[y * w + x]] += 1;
      n += 1;
    }
    let middle = 0;
    for (let left = n / 2; (left -= seen[middle]) > 0;) middle += 1;
    tiles += 1;
    if (middle < 110) dark += 1;
    for (let v = 0; v < 256; v += 1) if (Math.abs(v - middle) > 30) [lighter, darker] = v > middle ? [lighter + seen[v], darker] : [lighter, darker + seen[v]];
  }
  return dark > 0.5 * tiles && lighter > 2 * darker;
}

// Light on dark made dark on light: how far each pixel is from the most common color, in the color that differs most, so
// that a blue or a red line counts like a white one. Each line is measured against the lightest pixel near to it, so that
// grey letters come out as dark as white ones. What is hardly lighter than the ground, such as a grid, stays pale.
const FAINT = 90;
function turnedLight(rgba, w, h) {
  const ground = [0, 1, 2].map((c) => {
    const seen = new Uint32Array(256);
    for (let k = c; k < rgba.length; k += 4) seen[rgba[k]] += 1;
    return seen.indexOf(Math.max(...seen));
  });
  const far = new Uint8Array(w * h);
  for (let i = 0, k = 0; i < far.length; i += 1, k += 4) far[i] = Math.max(Math.abs(rgba[k] - ground[0]), Math.abs(rgba[k + 1] - ground[1]), Math.abs(rgba[k + 2] - ground[2]));
  // The largest of 5 x 5 pixels, first along the rows, then along the columns.
  const most = (from, step, long) => {
    const out = new Uint8Array(from.length);
    for (let i = 0; i < from.length; i += 1) {
      const at = step === 1 ? i % w : Math.floor(i / w);
      let v = 0;
      for (let d = Math.max(-2, -at); d <= Math.min(2, long - 1 - at); d += 1) v = Math.max(v, from[i + d * step]);
      out[i] = v;
    }
    return out;
  };
  const near = most(most(far, 1, w), w, h);
  return far.map((v, i) => 255 - (v * 255) / Math.max(FAINT, near[i]));
}

// Grey from the four bytes of a canvas. What is see-through is paper. `dark`: it was light on dark, and is turned.
export function greyOf(rgba, w, h) {
  const g = new Uint8Array(w * h);
  for (let i = 0, k = 0; i < g.length; i += 1, k += 4) {
    const v = 0.299 * rgba[k] + 0.587 * rgba[k + 1] + 0.114 * rgba[k + 2];
    g[i] = v + ((255 - v) * (255 - rgba[k + 3])) / 255;
  }
  return isDark(g, w, h) ? { w, h, g: turnedLight(rgba, w, h), dark: true } : { w, h, g };
}

// The picture seen through `m`: the pixel (x, y) of the new one is the point m(x, y) of the old one.
export function through({ w, h, g }, m, nw, nh) {
  const out = new Uint8Array(nw * nh).fill(255);
  for (let y = 0; y < nh; y += 1) for (let x = 0; x < nw; x += 1) {
    const u = m[0] * x + m[2] * y + m[4];
    const v = m[1] * x + m[3] * y + m[5];
    const [i, j] = [Math.floor(u), Math.floor(v)];
    if (i < -1 || j < -1 || i >= w || j >= h) continue;
    const at = (a, b) => (a < 0 || b < 0 || a >= w || b >= h ? 255 : g[b * w + a]);
    const [s, t] = [u - i, v - j];
    out[y * nw + x] = (at(i, j) * (1 - s) + at(i + 1, j) * s) * (1 - t) + (at(i, j + 1) * (1 - s) + at(i + 1, j + 1) * s) * t + 0.5;
  }
  return { w: nw, h: nh, g: out };
}

// The paper made white everywhere: each tile's paper is its brightest tenth, and between the tiles it is even. A dark
// band, as of a fold or a shadow, is paper too when it is wider than a tile.
export function evened({ w, h, g }) {
  const size = Math.max(24, Math.round(Math.max(w, h) / 90));
  const [cols, rows] = [Math.ceil(w / size), Math.ceil(h / size)];
  let paper = new Float32Array(cols * rows);
  for (let r = 0; r < rows; r += 1) for (let c = 0; c < cols; c += 1) {
    const seen = new Uint32Array(256);
    let n = 0;
    for (let y = r * size; y < Math.min(h, (r + 1) * size); y += 2) for (let x = c * size; x < Math.min(w, (c + 1) * size); x += 2) {
      seen[g[y * w + x]] += 1;
      n += 1;
    }
    let [v, left] = [255, n * 0.3];
    while (v > 0 && (left -= seen[v]) > 0) v -= 1;
    paper[r * cols + c] = Math.max(40, v);
  }
  // A tile that is full of ink takes the paper of its neighbours.
  const at = (p, c, r) => p[Math.min(rows - 1, Math.max(0, r)) * cols + Math.min(cols - 1, Math.max(0, c))];
  paper = paper.map((v, i) => {
    const [c, r] = [i % cols, Math.floor(i / cols)];
    const near = [-1, 0, 1].flatMap((dy) => [-1, 0, 1].map((dx) => at(paper, c + dx, r + dy))).sort((a, b) => a - b);
    return Math.max(v, near[4]);
  });
  const out = new Uint8Array(w * h);
  for (let y = 0; y < h; y += 1) {
    const fy = (y + 0.5) / size - 0.5;
    const r = Math.floor(fy);
    for (let x = 0; x < w; x += 1) {
      const fx = (x + 0.5) / size - 0.5;
      const c = Math.floor(fx);
      const p = (at(paper, c, r) * (1 - fx + c) + at(paper, c + 1, r) * (fx - c)) * (1 - fy + r) + (at(paper, c, r + 1) * (1 - fx + c) + at(paper, c + 1, r + 1) * (fx - c)) * (fy - r);
      out[y * w + x] = Math.min(255, (g[y * w + x] * 255) / p);
    }
  }
  return { w, h, g: out };
}

// The grey below which a pixel is ink. Between the paper with its noise and the darkest ink; nearer to the paper, because
// a thin line is never as dark as a thick one.
export function inkBelow({ g }) {
  const seen = new Float64Array(256);
  for (let i = 0; i < g.length; i += 1) seen[g[i]] += 1;
  let n = 0;
  let sum = 0;
  for (let v = 160; v < 256; v += 1) [n, sum] = [n + seen[v], sum + seen[v] * v];
  const mean = sum / (n || 1);
  let far = 0;
  for (let v = 160; v < 256; v += 1) far += seen[v] * (v - mean) ** 2;
  let [dark, left] = [0, g.length * 0.004];
  while (dark < 160 && (left -= seen[dark]) > 0) dark += 1;
  const noise = Math.sqrt(far / (n || 1));
  return Math.round(Math.min(mean - 4.5 * noise, dark + 0.72 * (mean - dark)));
}

export function inkOf({ w, h, g }, below) {
  const b = new Uint8Array(w * h);
  for (let y = 1; y < h - 1; y += 1) for (let x = 1; x < w - 1; x += 1) if (g[y * w + x] < below) b[y * w + x] = 1;
  return { w, h, b };
}

// How far the sheet lies askew, in degrees, up to `most` each way: turned right, long lines fall into few rows and
// columns. 0 when no way is clearly better.
export function skewOf({ w, h, b }, most = 6) {
  const [xs, ys] = [[], []];
  const step = Math.max(1, Math.round((w * h) / 9e6));
  // The upper and the left edge of the ink is enough.
  for (let y = 1; y < h; y += 1) for (let x = 1 + (y % step); x < w; x += step) {
    if (!b[y * w + x]) continue;
    if (!b[(y - 1) * w + x]) ys.push(x, y);
    if (!b[y * w + x - 1]) xs.push(x, y);
  }
  const size = Math.ceil(Math.hypot(w, h)) * 2;
  const bins = new Float64Array(size);
  const score = (degrees) => {
    const a = (degrees * Math.PI) / 180;
    const [cos, sin] = [Math.cos(a), Math.sin(a)];
    let all = 0;
    for (const [list, p, q] of [[ys, -sin, cos], [xs, cos, sin]]) {
      bins.fill(0);
      for (let i = 0; i < list.length; i += 2) bins[Math.round(list[i] * p + list[i + 1] * q) + (size >> 1)] += 1;
      for (let i = 0; i < size; i += 1) all += bins[i] * bins[i];
    }
    return all;
  };
  let best = { a: 0, s: score(0) };
  const flat = best.s;
  for (const [reach, by] of [[most, 0.25], [0.25, 0.05], [0.05, 0.01]]) {
    const { a: from } = best;
    for (let a = from - reach; a <= from + reach + 1e-9; a += by) {
      const s = score(a);
      if (s > best.s) best = { a, s };
    }
  }
  return best.s > 1.02 * flat ? Math.round(best.a * 100) / 100 : 0;
}

// The pieces of ink that hang together, also over a corner: {id: Int32Array, list: [{x0, y0, x1, y1, n}]}, ids from 1.
export function pieces({ w, h, b }) {
  const id = new Int32Array(w * h);
  const list = [];
  const todo = [];
  for (let start = 0; start < b.length; start += 1) {
    if (!b[start] || id[start]) continue;
    const p = { id: list.length + 1, x0: w, y0: h, x1: 0, y1: 0, n: 0 };
    list.push(p);
    id[start] = p.id;
    todo.push(start);
    while (todo.length) {
      const i = todo.pop();
      const x = i % w;
      const y = (i - x) / w;
      p.n += 1;
      if (x < p.x0) p.x0 = x;
      if (x > p.x1) p.x1 = x;
      if (y < p.y0) p.y0 = y;
      if (y > p.y1) p.y1 = y;
      // The outermost pixels are never ink (inkOf), so no neighbour is off the picture.
      for (const k of [i - w - 1, i - w, i - w + 1, i - 1, i + 1, i + w - 1, i + w, i + w + 1]) if (b[k] && !id[k]) {
        id[k] = p.id;
        todo.push(k);
      }
    }
  }
  return { id, list };
}
