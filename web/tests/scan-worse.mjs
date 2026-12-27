// Makes a bad scan out of a clean picture of a drawing (#4): turned a little, on grey uneven paper with noise, blurred,
// with a fold. The same input gives the same picture. For tests only. Original code.

import { greyOf, through } from "../page/scan-picture.js";

// Mulberry32, a well known small generator in the public domain.
function chance(seed) {
  let a = seed;
  return () => {
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4_294_967_296;
  };
}

// The matrix that turns a page of w x h by so many degrees around its middle: from the new picture to the old one.
export function turning(w, h, degrees) {
  const a = (degrees * Math.PI) / 180;
  const [c, s] = [Math.cos(a), Math.sin(a)];
  return [c, -s, s, c, w / 2 - (c * w) / 2 - (s * h) / 2, h / 2 + (s * w) / 2 - (c * h) / 2];
}

export function turned(pic, degrees) {
  return through(pic, turning(pic.w, pic.h, degrees), pic.w, pic.h);
}

export function blurred({ w, h, g }) {
  const out = new Uint8Array(g);
  for (let y = 1; y < h - 1; y += 1) for (let x = 1; x < w - 1; x += 1) {
    const i = y * w + x;
    out[i] = (4 * g[i] + 2 * (g[i - 1] + g[i + 1] + g[i - w] + g[i + w]) + g[i - w - 1] + g[i - w + 1] + g[i + w - 1] + g[i + w + 1]) / 16;
  }
  return { w, h, g: out };
}

// Paper that is grey and darker to one side, ink that is not black, and noise.
export function greyed({ w, h, g }, seed = 1) {
  const next = chance(seed);
  const out = new Uint8Array(g.length);
  for (let y = 0; y < h; y += 1) for (let x = 0; x < w; x += 1) {
    const paper = 215 - (45 * x) / w - (20 * y) / h;
    const noise = (next() + next() + next() - 1.5) * 16;
    out[y * w + x] = Math.max(0, Math.min(255, 55 + ((paper - 55) * g[y * w + x]) / 255 + noise));
  }
  return { w, h, g: out };
}

// Two folds: a dark crease with a shadow beside it, and the ink on it rubbed off.
export function folded({ w, h, g }, dpi) {
  const out = new Uint8Array(g);
  const wide = dpi / 25;
  const crease = (d) => {
    const near = Math.abs(d) / wide;
    if (near < 0.12) return [0.55, 0.5]; // [how light, how much of the ink is left]
    if (near < 0.3) return [1, 0.45];
    return near < 4 ? [1 - 0.2 * Math.exp(-near), 1] : [1, 1];
  };
  for (let y = 0; y < h; y += 1) for (let x = 0; x < w; x += 1) {
    const i = y * w + x;
    for (const d of [x - 0.5 * w - 0.01 * y, y - 0.5 * h + 0.008 * x]) {
      const [light, left] = crease(d);
      if (light !== 1 || left !== 1) out[i] = (255 - (255 - out[i]) * left) * light;
    }
  }
  return { w, h, g: out };
}

// A photo that was not taken straight from above: the far edge of the sheet is shorter than the near one by about TILT.
const TILT = 0.06;
export function tilted({ w, h, g }) {
  const out = new Uint8Array(g.length).fill(255);
  for (let y = 0; y < h; y += 1) {
    const s = 1 + TILT * (y / h - 0.5);
    for (let x = 0; x < w; x += 1) {
      const [u, v] = [w / 2 + (x - w / 2) / s, h / 2 + (y - h / 2) / s];
      const [i, j] = [Math.floor(u), Math.floor(v)];
      if (i < 0 || j < 0 || i >= w - 1 || j >= h - 1) continue;
      const [a, b, k] = [u - i, v - j, j * w + i];
      out[y * w + x] = (g[k] * (1 - a) + g[k + 1] * a) * (1 - b) + (g[k + w] * (1 - a) + g[k + w + 1] * a) * b + 0.5;
    }
  }
  return { w, h, g: out };
}
// Where a point of the sheet is on that photo.
export const tilting = (w, h) => ([x, y]) => {
  const v = y / h - 0.5;
  const s = 1 / (1 - TILT * v);
  return [w / 2 + (x - w / 2) * s, h / 2 + (y - h / 2) * s];
};

// The sheet laid down by so many quarters, clockwise.
export function quartered({ w, h, g }, quarters) {
  if (!quarters) return { w, h, g };
  const out = new Uint8Array(g.length);
  for (let y = 0; y < h; y += 1) for (let x = 0; x < w; x += 1) out[x * h + h - 1 - y] = g[y * w + x];
  return quartered({ w: h, h: w, g: out }, quarters - 1);
}
const QUARTERS = { "90": (w) => ([x, y]) => [w - y, x], "180": (w, h) => ([x, y]) => [w - x, h - y], "270": (w, h) => ([x, y]) => [y, h - x] };

// Where a point of the clean sheet is on a scan of this kind, which is w x h.
export const placeOn = ([, , , degrees], w, h) => {
  if (degrees === "tilt") return tilting(w, h);
  if (QUARTERS[degrees]) return QUARTERS[degrees](w, h);
  const [a, b, c, d, e, f] = turning(w, h, degrees); // turned back: the inverse of a turn is its transpose
  return ([x, y]) => [a * (x - e) + b * (y - f), c * (x - e) + d * (y - f)];
};

// A picture of the screen: small, and its thin lines are pale grey.
export function paled({ w, h, g }) {
  return { w, h, g: g.map((v) => (v > 90 ? 255 - (255 - v) * 0.7 : v)) };
}

// The dark screen of a CAD program, as the page gets it: `inks` are the colors of its lines, one beside the other.
const GROUND = [33, 40, 48];
const COLORS = [[235, 235, 235], [130, 134, 138], [70, 120, 255], [255, 70, 60], [250, 220, 60], [60, 210, 220]];
export function darkened({ w, h, g }, inks = COLORS, ground = GROUND) {
  const rgba = new Uint8ClampedArray(4 * w * h).fill(255);
  for (let i = 0; i < g.length; i += 1) {
    const ink = inks[Math.floor((i % w) / 90) % inks.length];
    for (let c = 0; c < 3; c += 1) rgba[4 * i + c] = ground[c] + ((255 - g[i]) / 255) * (ink[c] - ground[c]);
  }
  return greyOf(rgba, w, h);
}

// The kinds of scans that are tried: [name, dots per inch, (picture, dpi) -> picture, degrees clockwise or "tilt"].
export const KINDS = [
  ["300 dpi, clean", 300, (p) => p, 0],
  ["150 dpi, clean", 150, (p) => p, 0],
  ["300 dpi, turned by 2 degrees", 300, (p) => turned(p, 2), 2],
  ["300 dpi, grey paper with noise", 300, (p) => greyed(blurred(p)), 0],
  ["300 dpi, with folds", 300, (p, dpi) => folded(p, dpi), 0],
  ["300 dpi, turned, grey, with folds", 300, (p, dpi) => greyed(folded(blurred(turned(p, 2)), dpi)), 2],
  ["150 dpi, turned, grey", 150, (p) => greyed(turned(p, 2)), 2],
  ["a screenshot: 110 dpi, thin lines pale", 110, (p) => paled(p), 0],
  ["a photo of 300 dpi, a little at an angle, grey", 300, (p) => greyed(blurred(tilted(p))), "tilt"],
  ["200 dpi, lying on its right side (90 degrees)", 200, (p) => quartered(p, 1), "90"],
  ["200 dpi, on its head (180 degrees)", 200, (p) => quartered(p, 2), "180"],
  ["200 dpi, lying on its left side (270 degrees)", 200, (p) => quartered(p, 3), "270"],
  ["a dark screen, 110 dpi, white on black", 110, (p) => darkened(p, [[255, 255, 255]], [0, 0, 0]), 0],
  ["a dark screen, 110 dpi, grey and colored lines", 110, (p) => darkened(p), 0],
];
