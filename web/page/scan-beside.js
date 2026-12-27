// What stands beside a number in a scan and was not read (#6): a letter that touches a line is no piece of its own, so it
// is lost among the lines. The person has to know that something is there. Original code.

import { distance } from "./geometry.js";

export const UNREAD = "Something stands beside this number that the page could not read";

// Adds UNREAD to the rows with a number that have short strokes beside them which belong to no arrow.
// `rows`: from readRow, with their `word`; `lines`, `arrows` in pixels; `cap`: the height of the letters.
export function unreadBeside(rows, lines, arrows, cap) {
  const short = lines.map((l) => ({ long: distance(l.a, l.b), at: [0, 1].map((i) => (l.a[i] + l.b[i]) / 2) }))
    .filter(({ long, at }) => long < 1.6 * cap && !arrows.some((a) => distance(a.tip, at) < a.long + 0.4 * cap));
  for (const r of rows) {
    if (!/\d/.test(r.text)) continue;
    const { up, x0, y0, x1, y1 } = r.word;
    let [near, close] = [0, 0];
    for (const { long, at } of short) {
      const [u, v] = up ? [at[1], at[0]] : at;
      const [u0, u1, v0, v1] = up ? [y0, y1, x0, x1] : [x0, x1, y0, y1];
      const off = Math.max(u0 - u, u - u1);
      if (v < v0 - 0.1 * cap || v > v1 + 0.1 * cap || off < 0 || off > 2.6 * cap) continue;
      near += long;
      if (off < 0.7 * cap) close += long;
    }
    if (near > 1.4 * cap || close > 0.7 * cap) r.notes.push(UNREAD);
  }
}
