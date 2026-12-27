// Reads a sheet that is only a picture (#5, #6): turns it straight, finds its lines, circles, arrows and letters, and
// gives them to the reader of CAD pages (read.js) as if a program had drawn them. So a number finds its line by the same
// rules. Each size from here needs a look of its own (scan-doubt.js); nothing is ever sure. Original code.

import { apply, distance } from "./geometry.js";
import { boxOf } from "./read-near.js";
import { readPage, weigh } from "./read.js";
import { arrowsOn, arrowsOnArcs, cornersOf, slashed } from "./scan-arrows.js";
import { unreadBeside } from "./scan-beside.js";
import { cropOf } from "./scan-crop.js";
import { lookAt } from "./scan-doubt.js";
import { readRow, UNKNOWN } from "./scan-letters.js";
import { linesOf } from "./scan-lines.js";
import { evened, inkBelow, inkOf, pieces, skewOf, through } from "./scan-picture.js";
import { chainsOf, thinned } from "./scan-thin.js";
import { letterHeight, wordsOf } from "./scan-words.js";

export const READER = "pdf2sc scan reader 1";
const CAP = 24; // pixels: letters are made at least this high
const EM = 9; // the reader of CAD pages measures in points; letters are given to it at this size
const SMALL = 13; // pixels: below this height most numbers are read wrong
const CAPITAL = 0.72; // height of a capital letter in a font of size 1
export const MOST = { pieces: 60_000, words: 1200, chains: 60_000 };

// The picture turned and enlarged: {pic, ink, m}. m: from its pixels to those of the first picture.
export function straight(first, skew, quarter, k) {
  const a = ((skew + 90 * quarter) * Math.PI) / 180;
  const [c, s] = [Math.cos(a) / k, Math.sin(a) / k];
  const corners = [[0, 0], [first.w, 0], [0, first.h], [first.w, first.h]].map(([x, y]) => [(x * c + y * s) * k * k, (-x * s + y * c) * k * k]);
  // Only by quarters the sheet gets another size; askew its corners may be cut, where nothing stands.
  const [w, h] = quarter % 2 ? [first.h, first.w] : [first.w, first.h];
  const middle = [0, 1].map((i) => (Math.min(...corners.map((p) => p[i])) + Math.max(...corners.map((p) => p[i]))) / 2);
  const [nw, nh] = [Math.round(w * k), Math.round(h * k)];
  const [x0, y0] = [middle[0] - nw / 2, middle[1] - nh / 2];
  const m = [c, s, -s, c, c * x0 - s * y0, s * x0 + c * y0];
  const pic = through(first, m, nw, nh);
  return { pic, m, ink: inkOf(pic, inkBelow(pic)) };
}

// The rows of letters of a picture with what they say. `most`: only the longest so many, to try which way is up.
function lettersOf({ pic, ink }, recognize, most = Infinity) {
  const { id, list } = pieces(ink);
  if (list.length > MOST.pieces) return null;
  const cap = letterHeight(list);
  if (!cap) return { id, cap: 0, words: [], bars: [], taken: new Set(), rows: [], blank: [] };
  const { words, bars, taken } = wordsOf(list, cap);
  if (words.length > MOST.words) return null;
  const some = most < words.length ? [...words].sort((a, b) => b.items.length - a.items.length).slice(0, most) : words;
  const rows = [];
  const blank = [];
  for (const word of some) {
    let row = readRow(pic, id, word, cap, recognize);
    // Letters on their side are read from below on most sheets, and from above on some.
    if (word.up && !(row?.sure > 0.985 && !/^[01689. ]+$/.test(row.text) && !row.doubts.length)) row = better(row, readRow(pic, id, word, cap, recognize, true));
    if (row) rows.push({ ...row, word });
    else if (word.items.length > 1 || word.items.some((p) => p.role === "letter")) blank.push(word);
  }
  return { id, cap, words, bars, taken, rows, blank };
}

// Of the same row read from below and from above: the one that makes more sense. 96 can be 69 and 16 can be 91, so when
// both make sense it is said.
function better(a, b) {
  const worth = (r) => (r ? r.sure - 0.12 * r.doubts.length - (r.text.includes(UNKNOWN) ? 0.4 : 0) - 0.1 * r.notes.length : -1);
  const [good, other] = worth(b) > worth(a) + 0.03 ? [b, a] : [a, b];
  if (good && other && good.text !== other.text && worth(good) - worth(other) < 0.1) good.notes.push(`Read from the other side it says ${other.text}`);
  return good;
}

const goodness = ({ rows }) => (rows.length ? rows.reduce((n, r) => n + r.sure * r.text.length, 0) / rows.reduce((n, r) => n + r.text.length, 0) : 0);

// Which way is up: 0 to 3 quarters. Letters on their side say two of them; how well they can be read says which one.
function uprightOf(first, skew, k, recognize) {
  const now = straight(first, skew, 0, k);
  const all = lettersOf(now, recognize, 12);
  if (!all || !all.words.length) return { quarter: 0, now };
  const lying = all.words.filter((w) => w.up).reduce((n, w) => n + w.items.length, 0) > 0.6 * all.words.reduce((n, w) => n + w.items.length, 0);
  const tries = (lying ? [1, 3] : [0, 2]).map((quarter) => {
    if (quarter === 0 && goodness(all) > 0.93) return { quarter, now, good: 1 };
    const turned = quarter ? straight(first, skew, quarter, k) : now;
    const got = lettersOf(turned, recognize, 12);
    // Few sheets stand on their head: that has to read clearly better.
    return { quarter, now: turned, good: (got ? goodness(got) : 0) - (quarter > 1 ? 0.1 : 0) };
  });
  return tries.sort((a, b) => b.good - a.good)[0];
}

const nothing = (state, tell = []) => ({ state, scan: true, turn: 0, unit: null, scale: { state: "none" }, sizes: [], others: [], tell });

// `grey`: {w, h, g}; `page`: {width, height, unit} as it is shown; `recognize`: from scan-ocr.js. Returns what readPage
// returns, and `scan: true`.
export function readScan(grey, page, recognize) {
  const zoom = grey.w / page.width;
  const first = evened(grey);
  const ink = inkOf(first, inkBelow(first));
  const { list } = pieces(ink);
  if (list.length > MOST.pieces) return nothing("too much");
  const seen = letterHeight(list);
  if (!seen) return nothing("no letters");
  const skew = skewOf(ink);
  const k = Math.max(1, Math.min(3, CAP / seen, Math.sqrt(20e6 / (grey.w * grey.h))) * (seen < CAP ? 1 : 0));
  const { quarter, now } = uprightOf(first, skew, k, recognize);
  const got = lettersOf(now, recognize);
  if (!got) return nothing("too much");
  const { cap, rows, bars, blank, taken, id } = got;
  if (!rows.length) return nothing("no letters");
  const chains = chainsOf(thinned(now.ink, (i) => !taken.has(id[i])));
  if (chains.length > MOST.chains) return nothing("too much");
  const { lines: found, rounds } = linesOf(chains, now.ink, cap);
  const lines = slashed(found, cap);
  const arrows = [...arrowsOn(now.ink, lines, rounds, cap), ...arrowsOnArcs(now.ink, rounds, cap)];
  unreadBeside(rows, blank, chains, { lines, rounds, arrows }, cap);

  // For the reader of CAD pages: points, with letters of the size that it knows.
  const q = (EM * CAPITAL) / cap;
  const p = ([x, y]) => [x * q, y * q];
  const texts = rows.map((r) => {
    const { frame, line, own } = r;
    r.at = p(frame.at(0, line.base));
    return { text: r.text, at: r.at, along: r.down ? [0, 1] : r.word.up ? [0, -1] : [1, 0], width: frame.w * q, height: (own * q) / CAPITAL, unsure: false };
  });
  const flat = bars.map((b) => (b.up ? [[(b.x0 + b.x1) / 2, b.y0], [(b.x0 + b.x1) / 2, b.y1]] : [[b.x0, (b.y0 + b.y1) / 2], [b.x1, (b.y0 + b.y1) / 2]]));
  const content = {
    texts,
    lines: [...lines.map(({ a, b }) => [p(a), p(b), false]), ...flat.map(([a, b]) => [p(a), p(b), false])],
    arcs: rounds.map((c) => ({ centre: p(c.centre), radius: c.radius * q, from: c.from, sweep: c.sweep, dash: Boolean(c.dash), ends: [c.from, c.from + c.sweep].map((a) => p([c.centre[0] + c.radius * Math.cos(a), c.centre[1] + c.radius * Math.sin(a)])) })),
    fills: arrows.map((a) => cornersOf(a).map(p)),
    pictures: 0, comments: [], unseen: 0, tooMuch: false,
  };
  const size = { width: now.pic.w * q, height: now.pic.h * q };
  const read = readPage(content, size);
  if (read.state !== "read") return nothing(read.state === "scan" ? "no letters" : read.state);

  // Back to the page as it is shown.
  const back = (at) => apply(now.m, [at[0] / q, at[1] / q]).map((v) => Math.round((v / zoom) * 100) / 100);
  const perUnit = distance(back([0, 0]), back([1000, 0])) / 1000; // of the page, for one of the reader's points
  const perPoint = read.scale.perPoint ?? null;
  const inside = (s) => {
    const [x0, y0, x1, y1] = boxOf(s.box);
    return rows.filter(({ at: [x, y] }) => x > x0 - 3 && x < x1 + 3 && y > y0 - 3 && y < y1 + 3);
  };
  const pieceAt = (s) => {
    const { word, down } = inside(s)[0] ?? { word: {} };
    return cropOf(grey, now.m, boxOf(s.box).map((v) => v / q), cap, !word.up ? "level" : down ? "down" : "up");
  };
  const sizes = read.sizes.map((s) => {
    const done = lookAt(s, inside(s), { perPoint, slip: 1.6, unit: read.unit });
    return { ...done, crop: pieceAt(s), points: s.points.map(back), box: s.box.map(back), at: back(s.at) };
  });
  const worry = (s) => (s.kind === "note" ? 3 : !s.points.length || s.fits === false || s.value === null ? 0 : s.doubt ? 1 : 2);
  sizes.sort((a, b) => worry(a) - worry(b));
  const others = read.others.map((o) => ({ ...o, text: o.text.replaceAll(UNKNOWN, "?"), box: o.box.map(back) }));
  for (const w of blank) others.push({ why: "strange", text: "?", box: [[w.x0, w.y0], [w.x1, w.y0], [w.x1, w.y1], [w.x0, w.y1]].map(([x, y]) => back(p([x, y]))) });
  return { ...read, reader: READER, scan: true, turn: turnOf(skew, quarter), scale: scaleOf(read, page, perPoint && perPoint / perUnit), sizes, others, tell: [...(seen < SMALL ? [`The letters of this scan are only ${seen} pixels high. Many numbers will be missing or wrong. A scan with 300 dpi or more is better.`] : []), ...read.tell] };
}

const turnOf = (skew, quarter) => {
  const t = -(skew + 90 * quarter);
  return Math.round((t <= -180 ? t + 360 : t) * 100) / 100 || 0;
};

// The scale is never set by itself from a scan: "agree" becomes a question too. Only the page of a PDF has a known size.
function scaleOf(read, page, perPoint) {
  const { said, fit, of } = read.scale;
  const lines = perPoint ? { perPoint } : null;
  const known = page.unit === "pt" ? said : null;
  return { ...weigh(known, read.unit, lines), said, fit, of };
}
