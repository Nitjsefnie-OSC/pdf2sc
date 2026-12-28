// A fraction as many CAD programs set it (#49): two numbers in small letters, the first one raised, with a slanted line between
// them, and often its whole number right before it, in full size or as large as they are. Common practice of lettering; the distances were chosen on our
// own drawings. Original code.

import { boxOf, Near } from "./read-near.js";

const WHOLE = /^\d+$/;
// The number under the line, with what a file can hold in one text with it: 4 - 7 UNC 2B, or 2".
const UNDER = /^(\d+)(?![\d.,/\u2044])/;
const ENDS_WHOLE = /(?:^|[^\d.,/\u2044])\d+$/;
const DIGITS = 0.72; // the height of a digit, of the size of its letters

const place = (r) => boxOf([r.corner(r.x0, r.y), r.corner(r.x1, r.y), r.corner(r.x1, r.y + DIGITS * r.size), r.corner(r.x0, r.y + DIGITS * r.size)]);

// Is there the slanted line of a fraction between these two? "clear", "crossed" when another line runs through the fraction
// too, or "".
function slashOf(near, up, down) {
  const em = up.size;
  const [top, end] = [up.y + DIGITS * em, down.x0 + 0.6 * em * down.text.match(UNDER)[1].length];
  const all = near.in(boxOf([up.corner(up.x0, down.y), up.corner(end, down.y), up.corner(end, top), up.corner(up.x0, top)])).filter((o) => o.line)
    .map(({ line }) => ({ line, ends: [up.local(line[0]), up.local(line[1])].sort((p, q) => p[1] - q[1]) }));
  const slash = ({ line, ends: [a, b] }) => {
    const high = b[1] - a[1];
    if (line[2] || near.outlined(line) || !(high > 0.7 * (top - down.y)) || Math.abs(a[1] - down.y) > 0.6 * em || Math.abs(b[1] - top) > 0.6 * em) return false;
    const at = (y) => a[0] + ((b[0] - a[0]) * (y - a[1])) / high;
    // It leans to the right, with the first number on its left and the second one on its right. A blank can be behind the first.
    return b[0] - a[0] > 0.1 * high && b[0] - a[0] < 1.5 * high && at(up.y + 0.36 * em) > up.x1 - 0.5 * em && at(down.y + 0.36 * em) < down.x0 + 0.3 * em;
  };
  const found = all.filter(slash);
  if (!found.length) return "";
  // Does it run through the numbers, not only along them?
  const e = 0.15 * em;
  const through = ({ ends: [a, b] }) => {
    let [from, to] = [0, 1];
    for (const [i, low, high] of [[0, up.x0 + e, end - e], [1, down.y + e, top - e]]) {
      const d = b[i] - a[i];
      if (d === 0 && (a[i] < low || a[i] > high)) return false;
      if (d === 0) continue;
      const [s, t] = [(low - a[i]) / d, (high - a[i]) / d];
      from = Math.max(from, Math.min(s, t));
      to = Math.min(to, Math.max(s, t));
    }
    return from < to;
  };
  return all.some((o) => !found.includes(o) && through(o)) ? "crossed" : "clear";
}

// A number before such a fraction that is not taken as its whole part stays by itself: 1 and 1/4 are never 11/4.
export const staysApart = (last, r) => r.from.length > 1 && /^\d+\//.test(r.text) && /\d$/.test(last.text);

// The runs of one direction, with each such fraction as one run on the line of its whole number.
export function slanted(runs, near) {
  const raised = runs.filter((r) => WHOLE.test(r.text));
  if (!raised.length) return runs;
  const places = new Near();
  for (const r of runs) places.add(r, place(r));
  const gone = new Set();
  const around = (r) => places.in(place(r).map((v, i) => v + (i < 2 ? -1.5 : 1.5) * r.size)).filter((o) => o !== r && !gone.has(o));
  for (const up of raised) {
    if (gone.has(up)) continue;
    const em = up.size;
    const low = around(up).flatMap((r) => {
      const [lift, gap, under] = [up.y - r.y, r.x0 - up.x1, r.text.match(UNDER)?.[1]];
      if (!under || !(Number(up.text) < Number(under)) || Math.abs(r.size - em) > 0.2 * em || lift < 0.3 * em || lift > 1.3 * em || gap < -0.5 * em || gap > em) return [];
      const slash = slashOf(near, up, r);
      return slash ? [{ r, slash }] : [];
    });
    if (low.length !== 1) continue;
    const [{ r: down, slash }] = low;
    const before = around(up).filter((h) => h !== down && h.size > 0.95 * em && Math.abs(h.y - down.y) < 0.15 * h.size && up.x0 - h.x1 > -0.2 * h.size && up.x0 - h.x1 < 0.6 * h.size && /\d$/.test(h.text));
    // 1.5 and 1/2 are no whole number: nobody knows what such a fraction belongs to.
    if (before.length > 1 || before.some((h) => !ENDS_WHOLE.test(h.text))) continue;
    const [host] = before;
    const target = host ?? up;
    const text = `${up.text}/${down.text}`;
    // Alone it is as high as a number in full size.
    if (!host) Object.assign(target, { size: em + (up.y - down.y) / DIGITS, y: down.y });
    Object.assign(target, { text: host ? `${host.text} ${text}` : text, x1: down.x1, crossed: slash === "crossed", from: [...new Set([...target.from, ...up.from, ...down.from])] });
    gone.add(down);
    if (host) gone.add(up);
  }
  return runs.filter((r) => !gone.has(r));
}
