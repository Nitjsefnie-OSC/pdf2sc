// Makes a bad picture out of a clean one (#4): turned, blurred, with coffee stains. A picture is {w, h, g}, one grey
// byte for each pixel. The same input gives the same picture. For tests only. Original code, no packages.

import { crc32, deflateSync } from "node:zlib";

// Turned around its middle; what comes from outside is white.
export function turned({ w, h, g }, degrees) {
  const a = (degrees * Math.PI) / 180;
  const [c, s] = [Math.cos(a), Math.sin(a)];
  const out = new Uint8Array(w * h).fill(255);
  for (let y = 0; y < h; y += 1) for (let x = 0; x < w; x += 1) {
    const [u, v] = [w / 2 + c * (x - w / 2) + s * (y - h / 2), h / 2 - s * (x - w / 2) + c * (y - h / 2)];
    const [i, j] = [Math.floor(u), Math.floor(v)];
    if (i < 0 || j < 0 || i >= w - 1 || j >= h - 1) continue;
    const [p, q, k] = [u - i, v - j, j * w + i];
    out[y * w + x] = Math.round((g[k] * (1 - p) + g[k + 1] * p) * (1 - q) + (g[k + w] * (1 - p) + g[k + w + 1] * p) * q);
  }
  return { w, h, g: out };
}

// Where a place of the clean sheet is on the turned one, for a sheet of w x h in the same measure.
export const turnedPlace = (w, h, degrees) => ([x, y]) => {
  const a = (degrees * Math.PI) / 180;
  const [dx, dy] = [x - w / 2, y - h / 2];
  return [w / 2 + Math.cos(a) * dx - Math.sin(a) * dy, h / 2 + Math.sin(a) * dx + Math.cos(a) * dy];
};

// The mean of the square around each pixel, twice, which is close to a round blur.
export function blurred({ w, h, g }, radius) {
  const pass = (from, step, across, along, jump) => {
    const to = new Uint8Array(from.length);
    for (let r = 0; r < across; r += 1) {
      const at = (i) => from[r * jump + Math.min(along - 1, Math.max(0, i)) * step];
      let sum = 0;
      for (let i = -radius; i <= radius; i += 1) sum += at(i);
      for (let i = 0; i < along; i += 1) {
        to[r * jump + i * step] = Math.round(sum / (2 * radius + 1));
        sum += at(i + radius + 1) - at(i - radius);
      }
    }
    return to;
  };
  let out = g;
  for (let i = 0; i < 2; i += 1) out = pass(pass(out, 1, h, w, w), w, w, h, 1);
  return { w, h, g: out };
}

// Rings of a cup and a spill: the paper gets darker, and the ink below stays darker than the paper.
export function stained({ w, h, g }) {
  const out = new Uint8Array(g);
  const small = Math.min(w, h);
  const rings = [[0.36, 0.52, 0.115], [0.7, 0.62, 0.15]].map(([x, y, r]) => [x * w, y * h, r * small]);
  const [sx, sy, sr] = [0.13 * w, 0.74 * h, 0.09 * small];
  for (let y = 0; y < h; y += 1) for (let x = 0; x < w; x += 1) {
    let light = 1;
    for (const [cx, cy, r] of rings) {
      const d = Math.hypot(x - cx, y - cy);
      const wave = r * (1 + 0.01 * Math.sin(5 * Math.atan2(y - cy, x - cx)));
      if (Math.abs(d - wave) < 0.05 * r) light *= 1 - 0.4 * (1 - Math.abs(d - wave) / (0.05 * r));
      if (d < wave) light *= 0.94;
    }
    const turn = Math.atan2(y - sy, x - sx);
    if (Math.hypot(x - sx, y - sy) < sr * (1 + 0.15 * Math.sin(3 * turn) + 0.08 * Math.sin(7 * turn))) light *= 0.72;
    out[y * w + x] = Math.round(g[y * w + x] * light);
  }
  return { w, h, g: out };
}

// A grey PNG, after the public specification (W3C PNG, third edition).
export function png({ w, h, g }) {
  const piece = (type, data) => {
    const body = Buffer.concat([Buffer.from(type, "latin1"), data]);
    const [long, sum] = [Buffer.alloc(4), Buffer.alloc(4)];
    long.writeUInt32BE(data.length);
    sum.writeUInt32BE(crc32(body));
    return Buffer.concat([long, body, sum]);
  };
  const head = Buffer.alloc(13);
  head.writeUInt32BE(w, 0);
  head.writeUInt32BE(h, 4);
  head.set([8, 0, 0, 0, 0], 8);
  const rows = Buffer.alloc((w + 1) * h);
  for (let y = 0; y < h; y += 1) rows.set(g.subarray(y * w, (y + 1) * w), y * (w + 1) + 1);
  return Buffer.concat([Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]), piece("IHDR", head), piece("IDAT", deflateSync(rows)), piece("IEND", Buffer.alloc(0))]);
}
