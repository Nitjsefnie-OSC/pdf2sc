// Texts that belong to the sheet and say nothing about the size beside them (#64), each shown by the sheet itself: the letter
// of a view or a cut that a title names, with that title, the numbers of an inspection plan, 1, 2, 3 ... in circles of
// one size, and the letters and numbers of the zones, which stand at two opposite edges. What the sheet does not show is no such text, and stays a question. Original code.

import { distance } from "./geometry.js";
import { middle } from "./read-texts.js";

const TITLE = /^(SECTION|VIEW|DETAIL) ([A-Z])(?: ?- ?([A-Z]))?$/;
// A number in a circle can also point to a note of this number: "1. DEBURR", "#1 GROUND", "ITEM 1", "SEE NOTE 1". 1/4-20 UNC,
// 1 OF 2 and 2 HOLES are none. With a sign behind the number any text can follow: "1. M6 TAP", "2. 0.2 MAX FLASH".
const NOTES = /\b(?:NOTES?|REMARKS?|LEGENDE?|ANMERKUNG(?:EN)?|BEMERKUNG(?:EN)?|HINWEISE?)(?!\p{L})/iu;
const NAMED = /\b(?:ITEMS?|POS|POSITION|BALLOON|FLAG|CALLOUT)(?!\p{L})[ .:#(]*(\d+)(?![\d/]|[.,]\d)/giu;
// Also "HARDEN AT 1", "SURFACE 2" and "KEY 1", but not AT 2 PLACES, ON 3 SIDES or AT 1 1/4 PCD.
const PLACED = /\b(?:KEY|AT|SEE|PER|ON|SURFACES?|FACES?|EDGES?|HOLES?|POINTS?|SIEHE|BEI|FL\u00c4CHEN?|KANTEN?)(?!\p{L})[ .:#(]*(\d+)(?![\d/]|[.,]\d| \d+\/\d| ?(?:[X\u00d7\u00b0"']|MM|CM|IN|INCH|INCHES|DEG|OF|PL|PLCS?|PLACES?|SIDES?|ENDS?|HOLES?|EDGES?|CORNERS?|FACES?)(?!\p{L}))/giu;
const SIGNED = /^(?:\p{L}+[ .]*)?[#(\[]*(\d+) ?[.):\]=]+ +\S/u;
const NUMBERED = /^([#(\[]*)(\d+)(?![\d/]|[.,]\d)([^\p{L}\d]*)(?!OF\b|(?:MM|CM|IN|INCH|INCHES|DIA|THRU|REF|TYP|MAX|MIN)\.?$)\p{L}{2}/iu;
// The same with a number or a short sign before its words, "1 M6 TAP", "1 100% INSPECT", but not 1 1/2 DRILL or 1 X 45° CHAMFER.
const SHORT = /^1 (?!\d+\/\d|X\b|OF\b)[^ ]*[\d%][^ ]* .*\p{L}{2}/iu;
const LABEL = /^([#(\[]*)(\d+)([.):\]=-]*)$/;
const LIKE = 0.3; // points, between two circles
// Behind these words a letter names the view or the cut itself: SEE VIEW C, SECTION A-A.
const OF_VIEW = /\b(?:SECTIONS?|VIEWS?|DETAILS?|CUTS?)[ .:#"(]*(?:[A-Z] ?(?:-|,|&|AND) ?)*$/i;
const OF_THING = /\b(?:SURFACES?|FACES?|EDGES?|HOLES?|SIDES?|POINTS?|ENDS?|DATUMS?|FEATURES?|AREAS?|REV|REVISION|AT|FL\u00c4CHEN?|KANTEN?)[ .:#"(]*$/i;

// Does another text name this letter, as C = GROUND or SURFACE C do? An A before a word is no name, but SURFACE A TO BE GROUND is one.
const isNamed = (letter, runs) => runs.some((r) => r.text !== letter && !r.frame && [...r.text.matchAll(new RegExp(`(?<![\\p{L}\\d])${letter}(?![\\p{L}\\d]|[-.]?\\d| \\d)`, "gu"))].some(({ index }) => {
  const [before, after] = [r.text.slice(0, index), r.text.slice(index + 1)];
  return !OF_VIEW.test(before) && (letter !== "A" || OF_THING.test(before) || !/^ \p{L}/u.test(after));
}));

// Does a text of the same letters stand in the same row right beside this one? Then it can be a part of that one.
const inRow = (r, runs) => runs.some((o) => o !== r && o.along[0] * r.along[0] + o.along[1] * r.along[1] > 0.999 && Math.abs(o.y - r.y) < 0.3 * r.size && Math.abs(o.size - r.size) < 0.2 * r.size
  && Math.max(o.x0 - r.x1, r.x0 - o.x1) < 3 * r.size);

// Does a text begin with one of the numbers 1 to `most`, as a note does, or stand such a number alone before words in its row?
// `numbers`: the texts in circles. In the title block a bare number can be that of the sheet: there a 2 has to stand below the 1.
function listed(runs, others, numbers, most) {
  const plain = runs.filter((r) => !numbers.has(r));
  const some = (n) => Number(n) >= 1 && Number(n) <= most;
  const known = (n, signs) => some(n) && (Number(n) === 1 || Boolean(signs.trim()));
  const along = (a, b) => a.along[0] * b.along[0] + a.along[1] * b.along[1] > 0.999;
  const next = (r) => plain.filter((o) => o !== r && along(o, r) && Math.abs(o.y - r.y) < 0.3 * r.size && o.x0 > r.x1 - 0.3 * r.size).sort((a, b) => a.x0 - b.x0)[0];
  return plain.some((r) => {
    if (NOTES.test(r.text) || SHORT.test(r.text) || some(r.text.match(SIGNED)?.[1]) || [NAMED, PLACED].some((p) => [...r.text.matchAll(p)].some((m) => some(m[1])))) return true;
    const whole = r.text.match(NUMBERED);
    if (whole) return known(whole[2], whole[1] + whole[3]);
    const [, open, n, end] = r.text.match(LABEL) ?? [];
    if (!n || !known(n, open + end) || !(open + end ? /\S/u : /^\P{L}*\p{L}{2}/u).test(next(r)?.text ?? "")) return false;
    return Boolean(open + end) || others.get(r) !== "title" || plain.some((o) => o.text === "2" && along(o, r) && o.y < r.y && Math.abs(o.x0 - r.x0) < 0.3 * r.size);
  });
}

// Do these two letters stand at the two ends of one straight line, drawn whole or only at its ends, as those of a cut do?
function atCut(near, a, b) {
  const [p, q] = [middle(a), middle(b)];
  const away = 3 * a.size;
  const linesAt = ([x, y], i) => near.in([x - away, y - away, x + away, y + away]).flatMap(({ line }) => (line && Math.abs(line[0][i] - line[1][i]) < 0.3 && Math.abs(line[0][i] - [x, y][i]) < away ? [line[0][i]] : []));
  // i: 0 for a cut that runs upright, 1 for a level one.
  return [0, 1].some((i) => {
    if (Math.abs(p[i] - q[i]) > a.size || Math.abs(p[1 - i] - q[1 - i]) < away) return false;
    const other = linesAt(q, i);
    return linesAt(p, i).some((v) => other.some((w) => Math.abs(v - w) < LIKE));
  });
}

const circleOf = (r, near) => {
  const [x, y] = middle(r);
  return near.in([x - 1, y - 1, x + 1, y + 1]).map(({ arc }) => arc).filter((a) => a && a.sweep > 6 && a.radius < 2 * r.size && distance(a.centre, [x, y]) < 0.4 * r.size)
    .sort((a, b) => a.radius - b.radius)[0] ?? null;
};

// The zones of a sheet: A, B, C ... or 1, 2, 3 ... at one edge, and the same row at the edge across from it. All of the row has to
// be there, each at both edges, in letters of one size: a single letter near the edge can be anything.
function zones(runs, others) {
  const all = runs.filter((r) => others.get(r) === "zone" && /^(?:[A-Z]|[1-9]\d?)$/.test(r.text) && !r.frame && !r.odd).map((r) => ({ r, at: middle(r), n: /\d/.test(r.text) ? Number(r.text) : r.text.charCodeAt(0) - 64 }));
  // i: 0 for rows of letters that stand below each other at the left and the right edge, 1 for the upper and the lower one.
  return [0, 1].flatMap((i) => [/[A-Z]/, /\d/].flatMap((kind) => {
    const pairs = all.filter(({ r }) => kind.test(r.text)).flatMap((a, _, list) => list.filter((b) => b.r.text === a.r.text && b.at[i] - a.at[i] > 10 * a.r.size && Math.abs(b.at[1 - i] - a.at[1 - i]) < 1).map((b) => [a, b]));
    const sorted = pairs.sort(([a], [b]) => a.n - b.n);
    const whole = pairs.length >= 2 && sorted.every(([a, b], k) => a.n === k + 1 && [[a, 0], [b, 1]].every(([o, side]) => Math.abs(o.at[i] - pairs[0][side].at[i]) < 1 && Math.abs(o.r.size - pairs[0][0].r.size) < LIKE));
    const steps = sorted.slice(1).map(([a], k) => a.at[1 - i] - sorted[k][0].at[1 - i]);
    return whole && (steps.every((d) => d > 0) || steps.every((d) => d < 0)) ? pairs.flat().map(({ r }) => r) : [];
  }));
}

// `others`: the texts that are no size, with their reason (read-sheet.js). Returns {own: Set of runs, plan: the last number of an
// inspection plan, or 0, tell}.
export function ofSheet(runs, others, near) {
  const own = new Set(zones(runs, others));
  const letters = runs.filter((r) => others.get(r) === "letter" && /^[A-Z]$/.test(r.text));
  const titles = runs.map((r) => ({ r, m: r.text.toUpperCase().match(TITLE) })).filter(({ r, m }) => m && others.has(r));
  for (const { r, m: [, what, a, b] } of titles) {
    // A cut has its letter at both ends of its line, a view or a detail once. Another letter of the same name can be
    // that of a surface or of a revision: then nobody knows which is which. The line of a cut shows that its letters are its own.
    if (what === "SECTION" ? a !== b : b) continue;
    const named = letters.filter((l) => l.text === a);
    if (named.length !== (what === "SECTION" ? 2 : 1) || titles.some((t) => t.r !== r && t.m[2] === a)) continue;
    if (what === "SECTION" ? !atCut(near, ...named) : isNamed(a, runs)) continue;
    if ([r, ...named].some((l) => l.frame || l.odd || circleOf(l, near) || inRow(l, runs))) continue;
    for (const l of [r, ...named]) own.add(l);
  }
  const numbers = runs.filter((r) => others.get(r) === "letter" && /^\d+$/.test(r.text)).map((r) => ({ r, n: Number(r.text), circle: circleOf(r, near) }));
  const row = numbers.map(({ n }) => n).sort((a, b) => a - b);
  const whole = row.length >= 3 && row.every((n, i) => n === i + 1) && numbers.every(({ circle }) => circle && Math.abs(circle.radius - numbers[0].circle.radius) < LIKE);
  if (!whole || listed(runs, others, new Set(numbers.map(({ r }) => r)), row.length)) return { own, plan: 0, tell: [] };
  for (const { r } of numbers) own.add(r);
  return { own, plan: row.length, tell: [`The numbers 1 to ${row.length} stand in circles of one size, each once, and the page found no notes for them. It takes them as those of an inspection plan: no size asks because of them.`] };
}
