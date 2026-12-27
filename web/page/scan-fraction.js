// Fractions and single strokes on a scan (#83). The space in 1 3/8 is often lost, and no shop drawing writes 13/8 for a
// length: so 1 3/8 stands first, and the length of its line decides when the scale is known. A sheet of fractions is in
// inches. A single stroke is a 1 only in the gap of a dimension line. Common practice of dimensioning. Original code.

import { distance } from "./geometry.js";
import { parseValue } from "./values.js";

const IMPROPER = /^((?:\d{1,3} ?[X×] ?)?[ØR]? ?)(\d{2,3})\/(2|4|8|16|32|64)(?![\d/.]| \d)/i;
const FRACTION = /(?:^|[^\d.,/])\d{1,2}\/(?:2|4|8|16|32|64)"?$/;
export const STROKE = "A single stroke stands in the gap of this line. It is read as 1";

// A row that begins with 13/8 says 1 3/8, and `mixed` has all that its digits can say. 113/16 can be 1 13/16 or 11 3/16.
// Halves of halves, 1 4/8, are not usual, so they come after the others.
export function mixedRow(row) {
  const [all, before, top, bottom] = row.text.match(IMPROPER) ?? [];
  if (!all || Number(top) <= Number(bottom)) return row;
  const ways = Array.from({ length: top.length - 1 }, (_, i) => [top.slice(0, i + 1), top.slice(i + 1)])
    .filter(([whole, rest]) => whole[0] !== "0" && rest[0] !== "0" && Number(rest) < Number(bottom)).sort((a, b) => (b[1] % 2) - (a[1] % 2))
    .map(([whole, rest]) => `${whole} ${rest}/${bottom}`);
  return ways.length ? { ...row, text: `${before}${ways[0]}${row.text.slice(all.length)}`, mixed: [...ways, `${top}/${bottom}`] } : row;
}

// Which of the readings `mixed` a size says: {number, clear}. `long`: what its line measures, or null. They lie so far apart,
// 1 3/8 and 13/8 by 18 percent, that the nearest one is clear also on a short line, whose arrows are not found exactly.
export function decided(mixed, valueOf, long) {
  const off = (n) => Math.abs(valueOf(n) / long - 1);
  const [best, next] = long ? [...mixed].sort((a, b) => off(a) - off(b)) : [];
  return best && off(best) < 0.04 && off(next) > 0.1 ? { number: best, clear: true } : { number: mixed[0], clear: false };
}

// Is this a sheet of fractions that names no unit? More than half of its sizes are, and at least two. A whole number is no
// fraction, and a metric sheet has none.
export function inFractions({ units, foreign }, sizes) {
  const all = sizes.filter((s) => ["length", "diameter", "radius"].includes(s.kind) && s.value);
  const n = all.filter((s) => FRACTION.test(s.text)).length;
  return !units.length && !foreign && n >= 2 && n > all.length / 2;
}

// The single strokes (scan-letters.js) that stand upright in the gap of a line. With an arrow at each end of it the stroke
// is a 1: `ones`, as rows. Else nobody knows what it is: `lost`, the line as [from, to], so that the place is told.
export function strokesIn(strokes, { lines, arrows }, cap) {
  const [ones, lost] = [[], []];
  for (const row of strokes) {
    const { up, x0, y0, x1, y1 } = row.word;
    const [u, v] = up ? [1, 0] : [0, 1]; // along the line, and across it
    const middle = [(x0 + x1) / 2, (y0 + y1) / 2];
    const tall = up ? x1 - x0 + 1 : y1 - y0 + 1;
    if (tall < 0.7 * cap || tall > 1.35 * cap) continue;
    const on = (p) => Math.abs(p[v] - middle[v]) < 0.35 * cap;
    const ends = [-1, 1].map((side) => {
      const out = (p) => (p[u] - middle[u]) * side;
      const [line] = lines.map(({ a, b }) => (out(a) < out(b) ? [a, b] : [b, a])).filter(([a, b]) => on(a) && on(b) && out(a) > 0 && out(a) < 3 * cap && out(b) - out(a) > 0.8 * cap).sort((p, q) => out(p[0]) - out(q[0]));
      const tip = line && arrows.find((a) => on(a.tip) && distance(a.tip, line[1]) < 0.7 * cap && a.way[u] * side > 0.95);
      return line && { to: line[1], tip };
    });
    if (!ends.every(Boolean)) continue;
    if (ends.every(({ tip }) => tip)) ones.push({ ...row, text: "1", doubts: [], notes: [STROKE] });
    else lost.push(ends.map(({ to }) => to));
  }
  return { ones, lost };
}

// What a row says when it is read from the other side, as a number for this size; null when that is none.
export function otherSide({ flipped }, kind, unit) {
  const number = flipped?.match(/^\D*?(\d[\d.,/ ]*|[.,]\d+)\D*$/)?.[1].trim();
  return number && parseValue(number, kind, unit ?? "inch").value ? number : null;
}
