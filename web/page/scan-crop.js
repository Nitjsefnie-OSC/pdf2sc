// The piece of a scan where a size stands, upright and large, so that a person can compare it with the number that was
// read (#6). Taken from the picture as it came, not from the cleaned one; of a dark screen
// from the one that was made light. Original code.

import { through } from "./scan-picture.js";

const HIGH = 34; // pixels: the letters in the piece
const MOST = { w: 640, h: 220 };

// `grey`: the first picture; `m`: from the pixels of the straight one to those of the first; `box`: [x0, y0, x1, y1] in
// the straight one; `cap`: the height of its letters; `way`: "level", "up" (read from below) or "down".
export function cropOf(grey, m, [x0, y0, x1, y1], cap, way) {
  const [along, across] = [1.3 * cap, 0.55 * cap];
  const lying = way !== "level";
  const [long, high] = lying ? [y1 - y0, x1 - x0] : [x1 - x0, y1 - y0];
  const k = Math.max(cap / HIGH, (long + 2 * along) / MOST.w, (high + 2 * across) / MOST.h); // of its pixels, for one here
  const [w, h] = [Math.round((long + 2 * along) / k), Math.round((high + 2 * across) / k)];
  // Where the right, the lower and the first corner of the piece lie in the straight picture.
  const [right, down, first] = {
    level: [[k, 0], [0, k], [x0 - along, y0 - across]],
    up: [[0, -k], [k, 0], [x0 - across, y1 + along]],
    down: [[0, k], [-k, 0], [x1 + across, y0 - along]],
  }[way];
  const turn = ([x, y]) => [m[0] * x + m[2] * y, m[1] * x + m[3] * y];
  const at = turn(first);
  return through(grey, [...turn(right), ...turn(down), at[0] + m[4], at[1] + m[5]], w, h);
}
