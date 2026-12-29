// The first cell of a tolerance frame in a CAD page (#111): one of the 14 symbols, as a letter or as lines, or a "?". Never
// another sign and never nothing. And the circled letters behind a tolerance or a datum. The small pages are made here, in
// points, y down; the shapes are in symbol-sheets.mjs. Original code.
// Usage: node web/tests/symbols.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { SHAPES, STRANGE } from "./symbol-sheets.mjs";

const { readPage } = await import(pathToFileURL(resolve(process.argv[2], "read.js")).href);
const EM = 10;
const HIGH = 17;
const UNREAD = " (tolerance, not read)";
const problems = [];
const same = (got, want, what) => {
  if (JSON.stringify(got) !== JSON.stringify(want)) problems.push(`${what}: ${JSON.stringify(got)}, not ${JSON.stringify(want)}`);
};

const text = (t, x, y) => ({ text: t, at: [x, y], along: [1, 0], width: 0.55 * EM * [...t].length, height: EM });
const chain = (points) => points.slice(1).map((p, i) => [points[i], p]);
const placed = (shape, [x, y], size) => shape.flatMap((s) => chain(s.map(([u, v]) => [x + u * size, y - v * size])));

// A frame with its upper left corner at (x, y): in each cell a text, strokes of a shape, or both ({text, shape}).
function frame(cells, x = 200, y = 200, size = 11) {
  const [lines, texts] = [[], []];
  let u = x;
  for (const cell of cells) {
    const { said, shape } = typeof cell === "string" ? { said: cell } : Array.isArray(cell) ? { shape: cell } : cell;
    const wide = said ? 0.55 * EM * [...said].length + 12 : 22;
    lines.push([[u, y], [u, y + HIGH]]);
    if (said) texts.push(text(said, u + 6, y + HIGH / 2 + 0.36 * EM));
    if (shape) lines.push(...placed(shape, [u + wide / 2, y + HIGH / 2], size));
    u += wide;
  }
  lines.push([[u, y], [u, y + HIGH]], [[x, y], [u, y]], [[x, y + HIGH], [u, y + HIGH]]);
  return { lines, texts, right: u };
}
const both = (...parts) => Object.fromEntries(["lines", "arcs", "fills", "texts"].map((k) => [k, parts.flatMap((p) => p[k] ?? [])]));
const plate = { lines: [[[60, 60], [160, 60]], [[60, 30], [60, 65]], [[160, 30], [160, 65]]], fills: [[[60, 60], [68, 61.4], [68, 58.6]], [[160, 60], [152, 61.4], [152, 58.6]]], texts: [text("100", 100, 56)] };
// The same page on its side: the frames of a drawing are also read from the right.
const onSide = ({ lines, texts, arcs = [], fills }) => {
  const at = ([x, y]) => [y, 600 - x];
  return { lines: lines.map((l) => l.map(at)), fills: fills.map((f) => f.map(at)), arcs, texts: texts.map((t) => ({ ...t, at: at(t.at), along: [0, -1] })) };
};
const framesOf = (content, page = { width: 600, height: 400 }) => readPage({ pictures: 0, unseen: 0, comments: [], ...content }, page).others.filter((o) => o.why === "frame").map((o) => o.text);
const read = (...parts) => framesOf(both(plate, ...parts));

// Each symbol as a letter of a font, also the letters that some fonts have in their place.
for (const s of Object.keys(SHAPES)) same(read(frame([s, "0.05", "A", "B"])), [`${s} | 0.05 | A | B`], `${s} as a letter`);
for (const [letter, s] of [["⊥", "⟂"], ["//", "∥"], ["▱", "⏥"], ["⌾", "◎"], ["◯", "○"]]) same(read(frame([letter, "0.05", "A"])), [`${s} | 0.05 | A`], `${letter} as a letter`);
// A letter that is none of them, also one that the file does not explain: "?", and what it said stays beside it.
for (const letter of ["⌴", "j", "\ufffd", "Ø", "\ue000", "constructor", "toString", "__proto__"]) {
  const [said] = read(frame([letter, "0.05", "A"]));
  if (!said.startsWith("? | ") || !said.endsWith(`0.05 | A${UNREAD}`)) problems.push(`${letter} in the first cell: ${said}`);
}

// Each symbol as lines, in several sizes, upright and on its side.
for (const [s, forms] of Object.entries(SHAPES)) for (const [i, shape] of forms.entries()) for (const size of [8, 11, 13]) {
  const sheet = both(plate, frame([shape, "0.05", "A", "B"], 200, 200, size));
  same(framesOf(sheet), [`${s} | 0.05 | A | B`], `${s} as lines, form ${i}, size ${size}`);
  same(framesOf(onSide(sheet), { width: 400, height: 600 }), [`${s} | 0.05 | A | B`], `${s} as lines on its side, form ${i}, size ${size}`);
}
// Half a round on two short sides, its bow one large arc: that was shown as a counterbore, without a mark.
for (const [name, bow] of [["one arc", null], ["strokes", Array.from({ length: 21 }, (_, i) => ((20 + 7 * i) * Math.PI) / 180).map((a) => [0.55 * Math.cos(a), 0.55 * Math.sin(a) - 0.3])]]) {
  const [w, h] = [0.55 * Math.cos(Math.PI / 9), 0.55 * Math.sin(Math.PI / 9) - 0.3];
  const f = frame([[[[-w, h], [-w, -0.3], [w, -0.3], [w, h]], ...(bow ? [bow] : [])], "0.05", "A"], 200, 200, 14);
  const centre = [211, 200 + HIGH / 2 + 0.3 * 14];
  const ends = [-1, 1].map((s) => [centre[0] + s * w * 14, 200 + HIGH / 2 - h * 14]);
  const arc = { centre, radius: 0.55 * 14, from: (200 * Math.PI) / 180, sweep: (140 * Math.PI) / 180, ends, dash: false };
  same(read(f, bow ? {} : { arcs: [arc] }), ["⌓ | 0.05 | A"], `⌓ on two short sides, its bow as ${name}`);
}

// Other signs, an empty cell, a symbol with something more in its cell, and a line of the drawing through it: always a "?".
const strange = { ...Object.fromEntries(Object.entries(STRANGE)), "⌓ and a stroke": [...SHAPES["⌓"][0], [[0.1, 0.1], [0.55, 0.5]]], "⟂ and a dot": [...SHAPES["⟂"][0], [[0.3, 0.3], [0.36, 0.3], [0.36, 0.36]]] };
for (const [name, shape] of Object.entries(strange)) for (const size of [8, 11, 13]) same(read(frame([shape, "0.05", "A"], 200, 200, size)), [`? | 0.05 | A${UNREAD}`], `${name}, size ${size}`);
same(read(frame([[], "0.05", "A"])), [`? | 0.05 | A${UNREAD}`], "an empty cell");
same(read(frame([SHAPES["⌒"][0], "0.05"]), { lines: [[[190, 215], [240, 201]]] }), [`? | 0.05${UNREAD}`], "a line of the drawing through the symbol");

// A tolerance whose number is lost, and a row with more cells than a frame has: not without a mark.
same(read(frame(["⌖", "Ø", "A", "B"])), [`⌖ | Ø | A | B | ?${UNREAD}`], "a Ø without its number");
same(read(frame(["⌖", "0.1", "A", "B", "C", "D"])), [`⌖ | 0.1 | A | B | C | D | ?${UNREAD}`], "six cells");

// The letter in its circle: Ⓜ, Ⓛ and Ⓕ. The circle is one arc, or many strokes.
for (const [letter, sign] of [["M", "Ⓜ"], ["L", "Ⓛ"], ["F", "Ⓕ"]]) for (const strokes of [false, true]) {
  const f = frame([SHAPES["⌖"][0], "0.1  M", "A"].map((c) => (c === "0.1  M" ? `0.1  ${letter}` : c)));
  const long = f.texts.find((t) => t.text.startsWith("0.1"));
  const [x, y] = [long.at[0] + 30, long.at[1]];
  long.text = "0.1";
  long.width = 16.5;
  const centre = [x + 4, y - 3.6];
  const ring = strokes ? { lines: chain(Array.from({ length: 33 }, (_, i) => [centre[0] + 6 * Math.cos((i * Math.PI) / 16), centre[1] + 6 * Math.sin((i * Math.PI) / 16)])) } : { arcs: [{ centre, radius: 6, from: 0, sweep: 2 * Math.PI, ends: [[centre[0] + 6, centre[1]], [centre[0] + 6, centre[1]]], dash: false }] };
  const said = read(f, ring, { texts: [{ ...text(letter, x, y), width: 8 }] });
  same(said.map((t) => t.replace(/ (?=[ⒶⒻⓁⓂ])/g, "")), [`⌖ | 0.1${sign} | A`], `${sign}, its circle ${strokes ? "as strokes" : "whole"}`);
}

// The letter and its circle wholly as lines, behind a tolerance and behind a datum: the page cannot read it, so there is a "?".
for (const i of [1, 2]) for (const whole of [true, false]) {
  const f = frame([SHAPES["⌖"][0], "0.1", "A", "B"].map((c, k) => (k === i ? `${c}      ` : c)));
  const t = f.texts[i - 1];
  t.text = t.text.trim();
  t.width = 0.55 * EM * t.text.length;
  const [x, y] = [t.at[0] + t.width + 13, 200 + HIGH / 2];
  const letter = placed([[[-0.3, -0.35], [-0.3, 0.35], [0, -0.1], [0.3, 0.35], [0.3, -0.35]]], [x, y], 10);
  const ring = whole ? { arcs: [{ centre: [x, y], radius: 6, from: 0, sweep: 2 * Math.PI, ends: [[x + 6, y], [x + 6, y]], dash: false }] } : { lines: chain(Array.from({ length: 33 }, (_, k) => [x + 6 * Math.cos((k * Math.PI) / 16), y + 6 * Math.sin((k * Math.PI) / 16)])) };
  const cells = ["⌖", "0.1", "A", "B"].map((c, k) => (k === i ? `${c} ?` : c));
  same(read(f, ring, { lines: letter }), [`${cells.join(" | ")}${UNREAD}`], `Ⓜ all as lines behind cell ${i}, its circle ${whole ? "whole" : "as strokes"}`);
}

// A letter that is smaller than its frame's text, its circle as high as that text (#147), behind the tolerance, a datum and both.
// `ratio`: the radius of the circle by the size of the letter.
function small(letter, at, ratio, whole) {
  const f = frame([SHAPES["⌖"][0], ...["0.1", "A", "B"].map((c, i) => (at.includes(i) ? `${c}      ` : c))]);
  const drawn = { lines: [], arcs: [], texts: [] };
  for (const i of at) {
    const t = f.texts[i];
    t.text = t.text.trim();
    t.width = 0.55 * EM * t.text.length;
    const [x, y, em] = [t.at[0] + t.width + 9, 200 + HIGH / 2, 6 / ratio];
    drawn.texts.push({ text: letter, at: [x - 0.42 * em, y + 0.36 * em], along: [1, 0], width: 0.84 * em, height: em });
    if (whole) drawn.arcs.push({ centre: [x, y], radius: 6, from: 0, sweep: 2 * Math.PI, ends: [[x + 6, y], [x + 6, y]], dash: false });
    else drawn.lines.push(...chain(Array.from({ length: 33 }, (_, k) => [x + 6 * Math.cos((k * Math.PI) / 16), y + 6 * Math.sin((k * Math.PI) / 16)])));
  }
  return read(f, drawn);
}
for (const whole of [true, false]) for (const at of [[0], [1], [2], [0, 1], [0, 1, 2]]) {
  const how = `behind ${at.map((i) => i + 1)}, its circle ${whole ? "whole" : "as strokes"}`;
  const cells = ["0.1", "A", "B"].map((c, i) => (at.includes(i) ? `${c} Ⓜ` : c));
  for (const ratio of [0.6, 0.95, 1.15, 1.35]) same(small("M", at, ratio, whole), [`⌖ | ${cells.join(" | ")}`], `a small Ⓜ (${ratio}) ${how}`);
  // Too small for a letter of this circle, or none of the letters that stand in one: a mark.
  for (const [letter, ratio] of [["M", 1.8], ["R", 0.7], ["R", 1.15]]) {
    const said = small(letter, at, ratio, whole);
    if (said.length !== 1 || !said[0].endsWith(UNREAD)) problems.push(`${letter} (${ratio}) ${how}: ${JSON.stringify(said)}`);
  }
}
// A frame that is much longer than its text is high stays one.
same(read(frame([SHAPES["⌖"][0], ...["Ø0.0500", "A", "B", "C"].map((c) => `${c}        `)])), ["⌖ | Ø0.0500 | A | B | C"], "a long frame");

// Two rows that share the symbol before them: both have it.
{
  const [a, b] = [frame(["0.1", "A"], 222, 200), frame(["0.05", "B"], 222, 200 + HIGH)];
  const cell = { lines: [[[200, 200], [200, 200 + 2 * HIGH]], [[200, 200], [222, 200]], [[200, 200 + 2 * HIGH], [222, 200 + 2 * HIGH]], [[222, 200], [222, 200 + 2 * HIGH]], ...placed(SHAPES["⌓"][0], [211, 200 + HIGH], 13)] };
  const said = read(a, b, cell);
  same(said.sort(), ["⌓ | 0.05 | B", "⌓ | 0.1 | A"], "a symbol for two rows");
}
// A crowd of small strokes is no text, and does not hold up the reader. (Drawn letters: scan-frames.mjs.)
{
  const lines = Array.from({ length: 30_000 }, (_, i) => [200 + (((i * 7919) % 10_007) / 10_007) * 100, 100 + (((i * 104_729) % 10_009) / 10_009) * 100]).map(([x, y]) => [[x, y], [x + 4, y + 5]]);
  const start = performance.now();
  const got = readPage({ pictures: 0, unseen: 0, comments: [], lines, arcs: [], fills: [], texts: [text("PLATE", 40, 40)] }, { width: 600, height: 400 });
  same([got.state, got.drawn], ["read", false], "a crowd of strokes");
  if (performance.now() - start > 10_000) problems.push(`a crowd of strokes took ${Math.round(performance.now() - start)} ms`);
}
assert.deepEqual(problems, []);
console.log("The symbols of tolerance frames: each one known as a letter and as lines, all else has a ?.");
