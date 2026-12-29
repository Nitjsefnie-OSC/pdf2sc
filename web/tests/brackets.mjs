// Round brackets that a program draws as curves around a size (#60): it is only for reference, as with letters, and never
// passes without a mark. Only one of the two: the page asks. Other curves beside a number are no brackets. The small pages
// are made here, in points, y down. Original code.
// Usage: node web/tests/brackets.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { readPage } = await import(pathToFileURL(resolve(process.argv[2], "read.js")).href);
const [W, EM] = [600, 10];
const text = (t, x, y) => ({ text: t, at: [x, y], along: [1, 0], width: 0.556 * EM * t.length, height: EM });
const arrow = ([x, y], u) => [[x, y], [x - 8 * u, y + 1.4], [x - 8 * u, y - 1.4]];
const level = (t, x0, x1, y, x = (x0 + x1) / 2 - 0.278 * EM * t.length) => ({
  lines: [[[x0, 20], [x0, y + 5]], [[x1, 20], [x1, y + 5]], [[x0 + 8, y], [x1 - 8, y]]], fills: [arrow([x0, y], -1), arrow([x1, y], 1)], texts: [text(t, x, y - 4)],
});
const both = (...parts) => Object.fromEntries(["lines", "arcs", "fills", "texts"].map((k) => [k, parts.flatMap((p) => p[k] ?? [])]));
const turned = (c) => {
  const t = ([x, y]) => [y, W - x];
  const arcs = c.arcs.map((a) => ({ ...a, centre: t(a.centre), from: a.from - Math.PI / 2, ends: a.ends.map(t) }));
  return { ...c, arcs, lines: c.lines.map((l) => l.map(t)), fills: c.fills.map((f) => f.map(t)), texts: c.texts.map((o) => ({ ...o, at: t(o.at), along: [0, -1] })) };
};
const page = (turn, ...parts) => readPage({ pictures: 0, unseen: 0, comments: [], ...(turn ? turned(both(...parts)) : both(...parts)) }, turn ? { width: 400, height: W } : { width: W, height: 400 });

// A bracket from (x, top) to (x, foot) that is `deep` wide; `out`: -1 for "(" and 1 for ")".
const HOW = {
  arc(x, top, foot, deep, out) {
    const h = (foot - top) / 2;
    const r = (h * h + deep * deep) / (2 * deep);
    const half = Math.asin(h / r);
    const centre = [x + out * (deep - r), (top + foot) / 2];
    const mid = out < 0 ? Math.PI : 0;
    return { arcs: [{ centre, radius: r, from: mid - half, sweep: 2 * half, ends: [[x, out < 0 ? foot : top], [x, out < 0 ? top : foot]], dash: false }] };
  },
  strokes(x, top, foot, deep, out) {
    const h = (foot - top) / 2;
    const at = (t) => [x + out * deep * (1 - t * t), (top + foot) / 2 + t * h];
    return { lines: Array.from({ length: 6 }, (_, i) => [at(-1 + i / 3), at(-1 + (i + 1) / 3)]) };
  },
  "three strokes"(x, top, foot, deep, out) {
    const h = (foot - top) / 4;
    const p = [[x, top], [x + out * deep, top + h], [x + out * deep, foot - h], [x, foot]];
    return { lines: [0, 1, 2].map((i) => [p[i], p[i + 1]]) };
  },
  "a filled shape"(x, top, foot, deep, out) {
    const side = (k) => Array.from({ length: 9 }, (_, i) => [x + out * k * (1 - (i / 4 - 1) ** 2), top + ((foot - top) * i) / 8]);
    return { fills: [[...side(deep), ...side(deep - 1).reverse().slice(1, -1)]] };
  },
};
const LAST = level("60", 300, 420, 200);
const FIRST = level("80", 60, 220, 200);
// The number stands from x = 140 on; its letters go from y - 11 to y - 4.
const around = (how, w, { left = true, right = true, room = 1.5, deep = 2.5, x = 140, y = 100 } = {}) => both(
  left ? HOW[how](x - room, y - 13, y - 1.5, deep, -1) : {}, right ? HOW[how](x + w + room, y - 13, y - 1.5, deep, 1) : {});
const of = (got, value) => got.sizes.find((s) => s.value === value);
const ASKS = /On one side of this number a bracket is drawn/;

for (const turn of [false, true]) for (const how of Object.keys(HOW)) {
  const what = `${how}${turn ? ", turned" : ""}`;
  const read = (more) => of(page(turn, FIRST, LAST, level("100", 50, 250, 100, 140), more), 100);
  const plain = read({});
  assert.deepEqual([plain.reference, plain.look, plain.fits], [false, false, true], `${what}: without brackets`);
  for (const [room, deep] of [[1.5, 2.5], [0.5, 1.5], [4, 3.5]]) {
    const s = read(around(how, 16.7, { room, deep }));
    assert.deepEqual([s.text, s.kind, s.reference, s.look, s.fits], ["100", "length", true, true, true], `${what}: two brackets, ${room} away, ${deep} deep`);
    assert.ok(s.hints.some((h) => h.startsWith("In brackets")), what);
  }
  for (const one of [{ left: false }, { right: false }]) {
    const s = read(around(how, 16.7, one));
    assert.deepEqual([s.reference, s.look], [false, true], `${what}: only one, ${JSON.stringify(one)}`);
    assert.ok(s.hints.some((h) => ASKS.test(h)), what);
  }
  // Farther away they can belong to something else: the page asks. One alone there is not enough to ask.
  for (const room of [9, 12, 18, 24]) {
    const s = read(around(how, 16.7, { room }));
    assert.deepEqual([s.reference, s.look, s.hints.some((h) => h.startsWith("Two brackets are drawn a little away"))], [false, true, true], `${what}: two brackets, ${room} away`);
    assert.equal(read(around(how, 16.7, { room, right: false })).look, false, `${what}: one bracket, ${room} away`);
  }
  // Much higher than the number, as around several rows (#88): the page asks, up to six letters. One alone says nothing.
  for (const high of [30, 40, 58]) {
    const tall = (left, right) => both(left ? HOW[how](137, 92 - high / 2, 92 + high / 2, 3 + high / 12, -1) : {}, right ? HOW[how](160, 92 - high / 2, 92 + high / 2, 3 + high / 12, 1) : {});
    const s = read(tall(true, true));
    assert.deepEqual([s.reference, s.look, s.hints.some((h) => h.endsWith("much higher than it. When they belong to it, it is only for reference."))], [false, true, true], `${what}: brackets ${high} high`);
    for (const one of [tall(true, false), tall(false, true)]) assert.equal(read(one).look, false, `${what}: one bracket ${high} high`);
  }
  // The way in which they are bent counts: )100( are no brackets.
  const wrong = read(both(HOW[how](138, 87, 98.5, 2.5, 1), HOW[how](160, 87, 98.5, 2.5, -1)));
  assert.equal(wrong.reference, false, `${what}: bent towards the number`);
}

// With a sign before the number, as a letter and as lines, around an angle, and around a note.
const hole = { arcs: [{ centre: [300, 300], radius: 40, from: 0, sweep: 2 * Math.PI, ends: [[340, 300], [340, 300]], dash: false }], lines: [[[340, 300], [400, 300]]], fills: [arrow([340, 300], -1)] };
for (const how of Object.keys(HOW)) {
  const at = (t, w, x, lines = []) => page(false, FIRST, LAST, hole, { texts: [text(t, x, 303.5)], lines }, around(how, w, { x: 408, y: 307.5 }));
  const s = at("Ø40", 16.7, 408).sizes.find((o) => o.value === 40);
  assert.deepEqual([s?.kind, s?.reference, s?.look, s?.fits], ["diameter", true, true, true], `${how}: around Ø40`);
  const ring = Array.from({ length: 24 }, (_, i) => [i, i + 1].map((k) => [412.5 + 3.1 * Math.cos((Math.PI * k) / 12), 300 + 3.1 * Math.sin((Math.PI * k) / 12)]));
  const drawn = at("40", 21, 418, [...ring, [[410.5, 304.8], [414.5, 295.2]]]).sizes.find((o) => o.value === 40);
  assert.deepEqual([drawn.kind, drawn.reference, drawn.look], ["diameter", true, true], `${how}: around a drawn Ø`);
  const angle = at("45°", 16.7, 408).sizes.find((o) => o.kind === "angle");
  assert.deepEqual([angle.value, angle.reference, angle.look], [45, true, true], `${how}: around an angle`);
  // A note has no field for it: it says so.
  const note = at("M6 x 1", 33.4, 408).sizes.find((o) => o.kind === "note");
  assert.deepEqual([note.look, note.hints.some((h) => h.startsWith("In brackets"))], [true, true], `${how}: around a thread`);
}

// Limits above each other, and the size on the row of one of them (#61): brackets as high as this row, or as both.
for (const how of Object.keys(HOW)) for (const lower of [true, false]) {
  const [own, above, other] = lower ? ["-0.1", "+0.2", 85.5] : ["+0.2", "-0.1", 106.5];
  const limited = (top, foot) => of(page(false, FIRST, LAST, level("100", 50, 250, 100, 140), { texts: [text(own, 159.5, 96), text(above, 159.5, other)] }, HOW[how](138.5, top, foot, 2.5, -1), HOW[how](184, top, foot, 2.5, 1)), 100);
  const what = `${how}, on the ${lower ? "lower" : "upper"} row`;
  const [row, both, elsewhere] = [limited(87, 98.5), lower ? limited(76.5, 98.5) : limited(87, 109), lower ? limited(76.5, 88) : limited(97.5, 109)];
  for (const [s, high] of [[row, "one row"], [both, "both rows"]]) assert.deepEqual([s.tolerance, s.reference, s.look], [{ upper: 0.2, lower: -0.1 }, true, true], `${what}: brackets as high as ${high}`);
  assert.ok(elsewhere.look, `${what}: brackets at the other row`);
}

// Large filled shapes under many numbers are no brackets and take no time. A filled zigzag over the page is read too.
{
  const face = (x, y, w, h, n = 14) => [[0, 0], [1, 0], [1, 1], [0, 1]].flatMap(([a, b], k) => Array.from({ length: n }, (_, i) => {
    const t = (Math.PI / 2) * (k + 2 + i / (n - 1));
    return [x + 9 + a * (w - 18) + 9 * Math.cos(t), y + 9 + b * (h - 18) + 9 * Math.sin(t)];
  }));
  const many = { fills: Array.from({ length: 60 }, (_, i) => face(i, i / 2, 520, 350)), texts: Array.from({ length: 300 }, (_, i) => text(String(100 + i), 20 + 28 * (i % 20), 20 + 24 * Math.floor(i / 20))) };
  const start = performance.now();
  page(false, many);
  const took = performance.now() - start;
  assert.ok(took < 4000, `300 numbers on 60 filled faces: ${Math.round(took)} ms`);
  const zigzag = { fills: [Array.from({ length: 58 }, (_, i) => [10 * i + 5, i % 2 ? 395 : 5])], texts: [{ ...text("7", 300, 380), height: 1, width: 0.6 }] };
  assert.equal(of(page(false, FIRST, LAST, zigzag), 80).fits, true, "a filled zigzag over the page");
}

// Other curves beside a number say nothing: a round corner that goes on into its edges, a circle around it, the round line
// of an angle. Square brackets hold a second unit.
const read = (more) => of(page(false, FIRST, LAST, level("100.0", 50, 250, 100, 140), more), 100);
const quiet = (what, more) => assert.deepEqual([read(more).reference, read(more).look], [false, false], what);
quiet("a round that goes on into two edges", both(HOW.arc(138.5, 87, 98.5, 2.5, -1), { lines: [[[138.5, 87], [190, 70]], [[138.5, 98.5], [190, 115]]] }));
quiet("a circle around the number", { arcs: [{ centre: [148, 92], radius: 12, from: 0, sweep: 2 * Math.PI, ends: [[160, 92], [160, 92]], dash: false }] });
quiet("the two halves of a circle", { arcs: [0, Math.PI].map((from) => ({ centre: [148, 92], radius: 12, from: from - Math.PI / 2, sweep: Math.PI, ends: [[148, 80], [148, 104]], dash: false })) });
quiet("a large round line", { arcs: [{ centre: [200, 92], radius: 62, from: Math.PI - 0.6, sweep: 1.2, ends: [[149, 57], [149, 127]], dash: false }] });
const square = (x, out) => [[[x, 87], [x + 2.5 * out, 87]], [[x + 2.5 * out, 87], [x + 2.5 * out, 98.5]], [[x + 2.5 * out, 98.5], [x, 98.5]]];
assert.equal(read({ lines: [...square(138.5, -1), ...square(158.2, 1)] }).reference, false, "square brackets");
// A frame around a number is a sign of the same kind: the basic size, and the row says so.
const frame = (x0, x1, y0, y1) => ({ lines: [[[x0, y0], [x1, y0]], [[x1, y0], [x1, y1]], [[x0, y1], [x1, y1]], [[x0, y0], [x0, y1]]] });
const basic = (got, value) => got.sizes.find((o) => o.value === value).hints.some((h) => h.startsWith("Basic size"));
assert.ok(basic(page(false, FIRST, LAST, level("100", 50, 250, 100, 140), frame(137.5, 159.2, 86, 98.5)), 100), "a frame around a length");
for (const [t, value] of [["Ø40", 40], ["45°", 45], ["R12.5", 12.5]]) {
  const w = 0.556 * EM * t.length;
  assert.ok(basic(page(false, FIRST, LAST, hole, { texts: [text(t, 408, 303.5)] }, frame(405.5, 410.5 + w, 293.5, 306)), value), `a frame around ${t}`);
}
console.log("Brackets that are drawn as curves: all as they should be.");
