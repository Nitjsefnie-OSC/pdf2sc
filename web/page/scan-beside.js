// What stands close to a number in a scan and was not read (#6): a letter that touches a line is no piece of its
// own, so it is lost among the lines. The person has to know that something is there. Original code.

import { distance } from "./geometry.js";

export const UNREAD = "Something stands close to this number that the page could not read";

const off = ([x, y], { a, way, long }) => {
  const [dx, dy] = [x - a[0], y - a[1]];
  const on = dx * way[0] + dy * way[1];
  return on < -2 || on > long + 2 ? Infinity : Math.abs(dx * way[1] - dy * way[0]);
};

// Adds UNREAD to the rows with a number that have ink near them which belongs to no long line, circle or arrow.
// `rows`: from readRow, with their `word`; `blank`: the rows of letters that could
// not be read; `chains`: the thinned ink that is no letter; `cap`: the height of the letters.
export function unreadBeside(rows, blank, chains, { lines, rounds, arrows }, cap) {
  const long = lines.map(({ a, b }) => ({ a, long: distance(a, b), way: [b[0] - a[0], b[1] - a[1]].map((v) => v / (distance(a, b) || 1)) })).filter((l) => l.long > 1.6 * cap);
  const drawn = (p) => long.some((l) => off(p, l) < 0.17 * cap)
    || rounds.some((c) => c.radius > 0.7 * cap && Math.abs(distance(p, c.centre) - c.radius) < 0.17 * cap)
    || open.some((a) => distance(a.tip, p) < a.long + 0.3 * cap);
  // The legs of open arrows are drawn too, on a sheet that has such arrows. One alone can be the X of 4X on a line.
  const legs = arrows.filter((a) => a.open);
  const open = legs.length > 3 && legs.length > 0.5 * arrows.length ? legs : [];
  const cells = new Map(); // of the points, so that a row looks only at those near to it
  const CELL = 32;
  for (const { points } of chains) for (const p of points) {
    const key = Math.floor(p[0] / CELL) * 65_536 + Math.floor(p[1] / CELL);
    if (!cells.has(key)) cells.set(key, []);
    cells.get(key).push(p);
  }
  const ink = ([x0, y0, x1, y1]) => {
    let n = 0;
    for (let i = Math.floor(x0 / CELL); i <= x1 / CELL; i += 1) for (let j = Math.floor(y0 / CELL); j <= y1 / CELL; j += 1) {
      for (const p of cells.get(i * 65_536 + j) ?? []) if (p[0] >= x0 && p[0] <= x1 && p[1] >= y0 && p[1] <= y1 && !drawn(p)) n += 1;
    }
    return n / cap;
  };
  for (const r of rows) {
    if (!/\d/.test(r.text)) continue;
    const { up, x0, y0, x1, y1 } = r.word;
    const [u0, u1, v0, v1] = up ? [y0, y1, x0, x1] : [x0, x1, y0, y1];
    const box = (a, b, c, d) => (up ? [c, a, d, b] : [a, c, b, d]);
    const [near, far] = [0.7 * cap, 2.6 * cap];
    const beside = (by) => ink(box(u0 - by, u0 - 1, v0, v1)) + ink(box(u1 + 1, u1 + by, v0, v1));
    const over = [[v0 - 1.7 * cap, v0 - 0.15 * cap], [v1 + 0.15 * cap, v1 + 1.7 * cap]];
    const [bu, bv] = up ? ["y", "x"] : ["x", "y"];
    const lost = blank.some((w) => w[`${bu}0`] < u1 + 1.5 * cap && w[`${bu}1`] > u0 - 1.5 * cap && w[`${bv}0`] < v1 + cap && w[`${bv}1`] > v0 - cap);
    if (beside(near) > 0.6 || beside(far) > 1.1 || over.some((v) => ink(box(u0, u1, ...v)) > 2) || lost) r.notes.push(UNREAD);
  }
}
