// Reads a PNG file into grey values without a browser, for the tests of the picture reader (#31): eight bits a channel, not
// interlaced, as screenshots are. After the PNG specification (W3C, third edition). Original code, no packages.

import { inflateSync } from "node:zlib";
import { greyOf } from "../page/scan-picture.js";

const CHANNELS = { 0: 1, 2: 3, 4: 2, 6: 4 };

function paeth(a, b, c) {
  const [p, q, r] = [Math.abs(b - c), Math.abs(a - c), Math.abs(a + b - 2 * c)];
  return p <= q && p <= r ? a : q <= r ? b : c;
}

// {w, h, g} of the bytes of a PNG file.
export function readPng(bytes) {
  if (bytes.readUInt32BE(0) !== 0x89504e47) throw new Error("no PNG");
  const data = [];
  let head = null;
  for (let at = 8; at < bytes.length;) {
    const long = bytes.readUInt32BE(at);
    const kind = bytes.toString("latin1", at + 4, at + 8);
    const body = bytes.subarray(at + 8, at + 8 + long);
    if (kind === "IHDR") head = { w: body.readUInt32BE(0), h: body.readUInt32BE(4), bits: body[8], colour: body[9], laced: body[12] };
    if (kind === "IDAT") data.push(body);
    at += 12 + long;
  }
  const { w, h, bits, colour, laced } = head;
  const n = CHANNELS[colour];
  if (bits !== 8 || laced || !n) throw new Error("this kind of PNG is not read here");
  const raw = inflateSync(Buffer.concat(data));
  const row = w * n;
  const out = new Uint8Array(row * h);
  for (let y = 0; y < h; y += 1) {
    const filter = raw[y * (row + 1)];
    for (let x = 0; x < row; x += 1) {
      const i = y * row + x;
      const a = x >= n ? out[i - n] : 0;
      const b = y ? out[i - row] : 0;
      const c = x >= n && y ? out[i - row - n] : 0;
      out[i] = raw[y * (row + 1) + 1 + x] + [0, a, b, (a + b) >> 1, paeth(a, b, c)][filter];
    }
  }
  const rgba = new Uint8Array(4 * w * h);
  for (let i = 0; i < w * h; i += 1) {
    const at = i * n;
    const grey = n < 3;
    rgba.set([out[at], out[at + (grey ? 0 : 1)], out[at + (grey ? 0 : 2)], n % 2 ? 255 : out[at + n - 1]], 4 * i);
  }
  return greyOf(rgba, w, h);
}
