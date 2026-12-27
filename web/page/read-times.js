// Is 2x 60 two times 60, or 2 by 60 (#63)? The sheet itself has to show it: the length fits its dimension line with two arrows,
// the number before it does not, and no shape on the sheet is as long as the one and as wide as the other. Original code.

import { boxOf } from "./read-near.js";

const SLIP = 0.6; // points, as for a length (read.js)

// Does the sheet write its whole sizes with a point, 2.00, and none without? Then a 2 is no size. 12.5 does not show that.
// `sizes`: the main readings.
export function pointed(sizes) {
  const texts = sizes.filter((m) => ["length", "diameter", "radius"].includes(m.kind)).map((m) => m.text);
  return texts.some((t) => /[.,]0+(?!\d)/.test(t)) && !texts.some((t) => /^[ØR]?\d+(?!\d|[.,/]| \d)/.test(t));
}

// `either`: {n, apart: is it written as two sides, with blanks or without any}, from read-words.js. `fits`: does this value fit the line?
export function isCount({ main, place, fits, perPoint, near, points, far }) {
  const { n, apart } = main.either;
  if (!place?.pair || place.circle || !perPoint || !fits(main.value) || fits(n)) return false;
  if (points && /\d[.,]\d|^[.,]\d/.test(main.text)) return true;
  return !apart && !shaped(near, place.pair, n / perPoint, far);
}

// Is there a slot, a pocket or a rectangle between the two ends of this dimension, `wide` points across? Its corners can be
// round or cut, by up to half of its shorter side, so its longer sides are drawn at least between these corners. A side can be
// drawn in pieces.
function shaped(near, { p, q, long }, wide, far) {
  const way = [(q[0] - p[0]) / long, (q[1] - p[1]) / long];
  const local = ([x, y]) => [(x - p[0]) * way[0] + (y - p[1]) * way[1], (y - p[1]) * way[0] - (x - p[0]) * way[1]];
  // All that stands between the two ends, however far from the dimension line: `far` is the longer side of the page.
  const at = (u, v) => [p[0] + u * way[0] - v * way[1], p[1] + u * way[1] + v * way[0]];
  const [flat, upright] = [new Map(), []];
  for (const { line } of near.in(boxOf([at(0, -far), at(long, -far), at(long, far), at(0, far)]))) {
    if (!line) continue;
    const [a, b] = [local(line[0]), local(line[1])];
    if (Math.min(a[0], b[0]) < -SLIP || Math.max(a[0], b[0]) > long + SLIP) continue;
    if (Math.abs(a[1] - b[1]) < 0.3 && Math.abs(a[0] - b[0]) > SLIP) {
      const key = Math.round(a[1] / SLIP);
      const old = [key - 1, key, key + 1].map((k) => flat.get(k)).find(Boolean);
      const side = old ?? { v: a[1], from: Infinity, to: -Infinity };
      Object.assign(side, { from: Math.min(side.from, a[0], b[0]), to: Math.max(side.to, a[0], b[0]) });
      if (!old) flat.set(key, side);
    } else if (Math.abs(a[0] - b[0]) < 0.3 && [0, long].some((u) => Math.abs(a[0] - u) < SLIP)) upright.push({ end: a[0] > long / 2, from: Math.min(a[1], b[1]), to: Math.max(a[1], b[1]) });
  }
  const like = (a, b) => Math.abs(a - b) < 2 * SLIP;
  const whole = (side, size, other) => like(side.to - side.from, size) || (size > other && like(side.to - side.from, size - other));
  const corner = Math.min(long, wide) / 2 + 2 * SLIP;
  const middle = long > wide ? [corner, long - corner] : [long / 2, long / 2];
  const sides = [...flat.values()].filter((s) => s.from <= middle[0] && s.to >= middle[1]).sort((a, b) => a.v - b.v);
  // When the sides along the length are the shorter ones, both of the others have to be there too.
  const closed = (low, high) => [false, true].every((end) => {
    const here = upright.filter((s) => s.end === end && s.to > low && s.from < high);
    return here.some((s) => s.from <= low + corner) && here.some((s) => s.to >= high - corner);
  });
  const ends = upright.filter((s) => whole(s, wide, long));
  return apart(sides, wide).some(([a, b]) => long > wide || closed(a.v, b.v)) || ends.some((a) => !a.end && ends.some((b) => b.end && like(a.from, b.from) && like(a.to, b.to)));
}

// The pairs of these, given from the lowest on, that are so far from each other. Two sides closer than a line is thick can be
// one here: that one counts as both.
function apart(sides, wide) {
  const pairs = [];
  let i = 0;
  for (const [last, s] of sides.entries()) {
    while (s.v - sides[i].v > wide + 2 * SLIP) i += 1;
    for (let k = i; k <= last && Math.abs(s.v - sides[k].v - wide) < 2 * SLIP; k += 1) pairs.push([sides[k], s]);
  }
  return pairs;
}
