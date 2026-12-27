// Reads a sheet that is only a picture (#5, #6): turns it straight, finds its lines, circles, arrows and letters, and
// gives them to the reader of CAD pages (read.js) as if a program had drawn them. So a number finds its line by the same
// rules. Each size from here needs a look of its own (scan-doubt.js); nothing is ever sure. Original code.

import { apply, distance } from "./geometry.js";
import { boxOf } from "./read-near.js";
import { readPage, weigh } from "./read.js";
import { arrowsOn, arrowsOnArcs, cornersOf, slashed } from "./scan-arrows.js";
import { unreadBeside } from "./scan-beside.js";
import { cropOf } from "./scan-crop.js";
import { asContent, framesOn, without } from "./scan-frames.js";
import { lookAt, titleAsked } from "./scan-doubt.js";
import { inFractions, mixedRow, strokesIn } from "./scan-fraction.js";
import { readRow, UNKNOWN } from "./scan-letters.js";
import { linesOf } from "./scan-lines.js";
import { evened, inkBelow, inkOf, pieces, skewOf, through } from "./scan-picture.js";
import { chainsOf, thinned } from "./scan-thin.js";
import { wayUp } from "./scan-way.js";
import { heightsOf, letterHeight, wordsOf } from "./scan-words.js";

export const READER = "pdf2sc scan reader 1";
const CAP = 24; // pixels: letters are made at least this high
const EM = 9; // the reader of CAD pages measures in points; letters are given to it at this size
const SMALL = 13; // pixels: below this height most numbers are read wrong
const ROUND = 1.5; // pixels: so far apart are the radii that are measured on equal holes
const CAPITAL = 0.72; // height of a capital letter in a font of size 1
const INKED = 0.4; // of the picture: with more ink than this it is no drawing, and to thin it would take minutes
const DARK = "This picture is light on dark. To read it the page made it dark on light, and so are the pieces beside the numbers.";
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

// The rows of letters of a picture, not read yet: {id, cap, words, bars, taken}; null: far too many.
// With `recognize` the tolerance frames are read first: their cells are no rows of words.
function rowsIn(sheet, recognize = null, { id, list } = pieces(sheet.ink)) {
  if (list.length > MOST.pieces) return null;
  const cap = letterHeight(list);
  if (!cap) return { id, list, cap: 0, words: [], bars: [], taken: new Set(), frames: [] };
  const { frames, taken } = recognize ? framesOn(sheet, { id, list }, heightsOf(list), recognize) : { frames: [], taken: new Set() };
  const found = wordsOf(list.filter((p) => !taken.has(p.id)), cap);
  for (const i of taken) found.taken.add(i);
  return found.words.length > MOST.words ? null : { id, list, cap, frames, ...found };
}

// What they say: `rows`, and `blank`, those that nothing could be read of. `strokes`: each can be a 1, or no letter at all.
function lettersOf({ pic }, { id, cap, words }, recognize) {
  const [rows, blank, strokes] = [[], [], []];
  for (const word of words) {
    let row = readRow(pic, id, word, cap, recognize);
    if (row?.stroke) strokes.push({ ...row, word });
    if (!row?.text) row = null;
    // Letters on their side are read from below on most sheets, and from above on some.
    if (word.up && !(row?.sure > 0.985 && !/^[01689. ]+$/.test(row.text) && !row.doubts.length)) row = better(row, readRow(pic, id, word, cap, recognize, true));
    if (row?.text) rows.push(mixedRow({ ...row, word }));
    else if (word.items.length > 1 || word.items.some((p) => p.role === "letter")) blank.push(word);
  }
  return { rows, blank, strokes };
}

// Of the same row read from below and from above: the one that makes more sense. 96 can be 69 and 16 can be 91, so when
// both make sense it is said.
function better(a, b) {
  const worth = (r) => (r ? r.sure - 0.12 * r.doubts.length - (r.text.includes(UNKNOWN) ? 0.4 : 0) - 0.1 * r.notes.length : -1);
  const [good, other] = worth(b) > worth(a) + 0.03 ? [b, a] : [a, b];
  if (good && other?.text && good.text !== other.text && worth(good) - worth(other) < 0.1) {
    good.notes.push(`Read from the other side it says ${other.text}`);
    good.flipped = other.text;
  }
  return good;
}

// The lines, circles and arrows of a sheet, or null: far too many.
function drawnOn({ ink }, { id, cap, taken }) {
  const chains = chainsOf(thinned(ink, (i) => !taken.has(id[i])));
  if (chains.length > MOST.chains) return null;
  const { lines: found, rounds } = linesOf(chains, ink, cap);
  const lines = slashed(found, cap);
  return { chains, lines, rounds, arrows: [...arrowsOn(ink, lines, rounds, cap), ...arrowsOnArcs(ink, rounds, cap)] };
}

// All of it for the reader of CAD pages: points, with letters of the size that it knows. `q`: points of a pixel.
function contentOf(rows, bars, { lines, rounds, arrows }, q, frames = [], cap = 0) {
  const p = ([x, y]) => [x * q, y * q];
  const texts = rows.map((r) => {
    const { frame, line, own, word, down } = r;
    r.at = p(frame.at(0, line.base));
    const along = word.up ? [0, down ? 1 : -1] : [down ? -1 : 1, 0];
    return { text: r.text, cell: false, at: r.at, along, width: frame.w * q, height: (own * q) / CAPITAL, unsure: false };
  });
  const flat = bars.map((b) => (b.up ? [[(b.x0 + b.x1) / 2, b.y0], [(b.x0 + b.x1) / 2, b.y1]] : [[b.x0, (b.y0 + b.y1) / 2], [b.x1, (b.y0 + b.y1) / 2]]));
  const framed = asContent(frames);
  texts.push(...framed.texts.map((t) => ({ text: t.text, cell: true, at: p(t.at), along: [1, 0], width: t.width * q, height: (t.height * q) / CAPITAL, unsure: false })));
  return {
    texts,
    lines: [...framed.lines.map(([a, b]) => [p(a), p(b), false]), ...without(lines, frames, cap).map(({ a, b }) => [p(a), p(b), false]), ...flat.map(([a, b]) => [p(a), p(b), false])],
    arcs: rounds.map((c) => ({ centre: p(c.centre), radius: c.radius * q, from: c.from, sweep: c.sweep, dash: Boolean(c.dash), ends: [c.from, c.from + c.sweep].map((a) => p([c.centre[0] + c.radius * Math.cos(a), c.centre[1] + c.radius * Math.sin(a)])) })),
    fills: arrows.map((a) => cornersOf(a).map(p)),
    pictures: 0, comments: [], unseen: 0, tooMuch: false,
    scan: true,
    near: ROUND * q, // how far the radii of equal holes can be apart (read-count.js)
  };
}

// Which way is up: {quarter, proof}, from the sheet as it lies (scan-way.js).
function uprightOf(sheet, got, recognize) {
  let drawn;
  const q = (EM * CAPITAL) / got.cap;
  return wayUp({ pic: sheet.pic, ...got }, recognize, (rows) => {
    drawn ??= drawnOn(sheet, got) ?? { lines: [], rounds: [], arrows: [] };
    if (!rows.length) return { fit: 0, sizes: 0, lined: [0, 0] };
    const { scale, sizes } = readPage(contentOf(rows, got.bars, drawn, q), { width: sheet.pic.w * q, height: sheet.pic.h * q });
    // The digits of the sizes that stand at a line: in the level rows, and in those on their side.
    const lined = [0, 0];
    for (const { text, points, box: [a, b] } of sizes) if (points.length && text) lined[Math.abs(b[0] - a[0]) > Math.abs(b[1] - a[1]) ? 0 : 1] += text.match(/\d/g)?.length ?? 0;
    return { fit: scale.fit ?? 0, sizes: sizes.length, lined };
  });
}

const nothing = (state, tell = []) => ({ state, scan: true, turn: 0, unit: null, scale: { state: "none" }, sizes: [], others: [], tell });

// `grey`: {w, h, g}; `page`: {width, height, unit} as it is shown; `recognize`: from scan-ocr.js. Returns what readPage
// returns, and `scan: true`. `quarter`: how a person has turned it, 0 to 3. Without it the sheet has to prove which way is
// up; when it does not, the state is "way", `turn` is only a guess, and no size is given.
// `keep` gets what was found on the way there, for the outline of a flat part (flat.js): the straight picture and its map to
// the first one, its lines, circles and arrows, and how high its letters are.
export function readScan(grey, page, recognize, quarter = null, keep = () => {}) {
  const zoom = grey.w / page.width;
  const first = evened(grey);
  const ink = inkOf(first, inkBelow(first));
  if (ink.b.reduce((n, v) => n + v, 0) > INKED * ink.b.length) return nothing("mostly ink");
  const { list } = pieces(ink);
  if (list.length > MOST.pieces) return nothing("too much");
  const seen = letterHeight(list);
  if (!seen) return nothing("no letters");
  const skew = skewOf(ink);
  const k = Math.max(1, Math.min(3, CAP / seen, Math.sqrt(20e6 / (grey.w * grey.h))) * (seen < CAP ? 1 : 0));
  const lying = straight(first, skew, quarter ?? 0, k);
  const seenThere = rowsIn(lying);
  if (!seenThere) return nothing("too much");
  if (!seenThere.words.length) return nothing("no letters");
  const way = quarter === null ? uprightOf(lying, seenThere, recognize) : { quarter, proof: "person" };
  if (!way.proof) return { ...nothing("way"), turn: turnOf(skew, way.quarter) };
  const now = way.quarter === (quarter ?? 0) ? lying : straight(first, skew, way.quarter, k);
  const got = now === lying ? rowsIn(now, recognize, seenThere) : rowsIn(now, recognize);
  if (!got) return nothing("too much");
  const { rows, blank, strokes } = lettersOf(now, got, recognize);
  const { cap, bars } = got;
  if (!rows.length && !got.frames.length) return nothing("no letters");
  const drawn = drawnOn(now, got);
  if (!drawn) return nothing("too much");
  const { ones, lost } = strokesIn(strokes, drawn, cap);
  for (const one of ones) {
    const i = rows.findIndex((r) => r.word === one.word); // when it was read as a letter
    if (i < 0) rows.push(one);
    else rows[i] = one;
    if (blank.includes(one.word)) blank.splice(blank.indexOf(one.word), 1);
  }
  unreadBeside(rows, blank, drawn.chains, drawn, cap);

  keep({ grey, zoom, ...now, cap, ...drawn });

  const q = (EM * CAPITAL) / cap;
  const p = ([x, y]) => [x * q, y * q];
  const content = contentOf(rows, bars, drawn, q, got.frames, cap);
  const size = { width: now.pic.w * q, height: now.pic.h * q };
  const read = readPage(content, size);
  if (read.state !== "read") return nothing(read.state === "scan" ? "no letters" : read.state);

  // It was read once more, and better: then the question comes after all.
  if (way.proof === "no size" && read.sizes.length) return { ...nothing("way"), turn: turnOf(skew, way.quarter) };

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
    return { ...done, crop: pieceAt(s), points: s.points.map(back), box: s.box.map(back), at: back(s.at), alike: s.alike?.map(back) };
  });
  const worry = (s) => (s.kind === "note" ? 3 : !s.points.length || s.fits === false || s.value === null ? 0 : s.doubt ? 1 : 2);
  sizes.sort((a, b) => worry(a) - worry(b));
  const joined = read.joined.map((box) => box.map(back));
  const others = read.others.map((o) => ({ ...o, text: o.text.replaceAll(UNKNOWN, "?"), box: o.box.map(back) }));
  for (const w of blank) others.push({ why: "strange", text: "?", box: [[w.x0, w.y0], [w.x1, w.y0], [w.x1, w.y1], [w.x0, w.y1]].map(([x, y]) => back(p([x, y]))) });
  for (const [a, b] of lost) {
    const by = Math.abs(a[0] - b[0]) > Math.abs(a[1] - b[1]) ? [0, cap / 3] : [cap / 3, 0];
    others.push({ why: "line", text: `a line of ${Math.round(distance(back(p(a)), back(p(b))))} points`, box: [[a, -1], [b, -1], [b, 1], [a, 1]].map(([c, s]) => back(p([c[0] + s * by[0], c[1] + s * by[1]]))) });
  }
  return { ...read, fractions: inFractions(read, sizes), reader: READER, scan: true, turn: turnOf(skew, way.quarter), proof: way.proof, scale: scaleOf(read, page, perPoint && perPoint / perUnit), sizes, others, joined, title: titleAsked(read.title), general: { ...read.general, doubts: read.general.doubts.map((d) => ({ ...d, text: d.text.replaceAll(UNKNOWN, "?") })) }, tell: [...(grey.dark ? [DARK] : []), ...(seen < SMALL ? [`The letters of this scan are only ${seen} pixels high. Many numbers will be missing or wrong. A scan with 300 dpi or more is better.`] : []), ...read.tell] };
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
