// Texts that belong to the sheet and say nothing about the size beside them (#64), each shown by the sheet itself: the letter
// of a view or a cut that a title names, with that title, and the numbers of an inspection plan, 1, 2, 3 ... in circles of
// one size. What the sheet does not show is no such text, and stays a question. Original code.

import { distance } from "./geometry.js";
import { middle } from "./read-texts.js";

const TITLE = /^(SECTION|VIEW|DETAIL) ([A-Z])(?: ?- ?([A-Z]))?$/;
// A number in a circle can also point to a note of this number: "1. DEBURR", "SEE NOTE 1".
const NOTES = /\bNOTES?\b|^\(?1 ?[.):-]? ?[A-Z]{2}/i;
const LIKE = 0.3; // points, between two circles

// Does a text of the same letters stand in the same row right beside this one? Then it can be a part of that one.
const inRow = (r, runs) => runs.some((o) => o !== r && o.along[0] * r.along[0] + o.along[1] * r.along[1] > 0.999 && Math.abs(o.y - r.y) < 0.3 * r.size && Math.abs(o.size - r.size) < 0.2 * r.size
  && Math.max(o.x0 - r.x1, r.x0 - o.x1) < 3 * r.size);

const circleOf = (r, near) => {
  const [x, y] = middle(r);
  return near.in([x - 1, y - 1, x + 1, y + 1]).map(({ arc }) => arc).filter((a) => a && a.sweep > 6 && a.radius < 2 * r.size && distance(a.centre, [x, y]) < 0.4 * r.size)
    .sort((a, b) => a.radius - b.radius)[0] ?? null;
};

// `others`: the texts that are no size, with their reason (read-sheet.js). Returns {own: Set of runs, tell}.
export function ofSheet(runs, others, near) {
  const own = new Set();
  const letters = runs.filter((r) => others.get(r) === "letter" && /^[A-Z]$/.test(r.text));
  const titles = runs.map((r) => ({ r, m: r.text.toUpperCase().match(TITLE) })).filter(({ r, m }) => m && others.has(r));
  for (const { r, m: [, what, a, b] } of titles) {
    // A cut has its letter at both ends of its line, a view or a detail once. Another letter of the same name can be
    // that of a surface or of a revision: then nobody knows which is which.
    if (what === "SECTION" ? a !== b : b) continue;
    const named = letters.filter((l) => l.text === a);
    if (named.length !== (what === "SECTION" ? 2 : 1) || titles.some((t) => t.r !== r && t.m[2] === a)) continue;
    if ([r, ...named].some((l) => l.frame || l.odd || circleOf(l, near) || inRow(l, runs))) continue;
    for (const l of [r, ...named]) own.add(l);
  }
  const numbers = runs.filter((r) => others.get(r) === "letter" && /^\d+$/.test(r.text)).map((r) => ({ r, n: Number(r.text), circle: circleOf(r, near) }));
  const row = numbers.map(({ n }) => n).sort((a, b) => a - b);
  const whole = row.length >= 3 && row.every((n, i) => n === i + 1) && numbers.every(({ circle }) => circle && Math.abs(circle.radius - numbers[0].circle.radius) < LIKE);
  if (!whole || runs.some((r) => NOTES.test(r.text))) return { own, tell: [] };
  for (const { r } of numbers) own.add(r);
  return { own, tell: [`The numbers 1 to ${row.length} stand in circles of one size, each once, as those of an inspection plan. They are no sizes, and change none.`] };
}
