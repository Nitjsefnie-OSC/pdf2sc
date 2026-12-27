// A tolerance with only one limit written, and the numbers of signs that are no sizes (#141). First what a text says by itself,
// then small made-up pages: what may be confirmed with the others, what asks, and what is no size at all.
// Usage: node web/tests/one-side.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { app, dimension, from, put, read } from "./sheet.mjs";

const { readRun } = await from("read-words.js");
const { inViews } = await from("read-none.js");

let [failed, count] = [0, 0];
function check(name, body) {
  count += 1;
  try {
    body();
  } catch (e) {
    failed += 1;
    console.error(`${name}: ${e.message.split("\n").slice(0, 12).join("\n   ")}`);
  }
}
const both = (t) => t && [t.upper, t.lower];

// [text, unit, value, tolerance, does it ask?]. A tolerance of null: the text is no size with a limit, and it asks.
for (const [text, unit, value, tolerance, asks] of [
  ["1.21-.02", "inch", 1.21, [0, -0.02], false],
  ["Ø.750+.001", "inch", 0.75, [0.001, 0], false],
  [".34-.04", "inch", 0.34, [0, -0.04], false],
  ["R.090-.015", "inch", 0.09, [0, -0.015], false],
  // Not as many digits, a space behind the sign, a limit larger than half of the size or than the size itself.
  ["1.21-.005", "inch", 1.21, [0, -0.005], true],
  ["1.21 - .02", "inch", 1.21, [0, -0.02], true],
  [".07-.04", "inch", 0.07, [0, -0.04], true],
  [".04+.05", "inch", 0.04, [0.05, 0], true],
  // Another unit, or none that is known, and an angle.
  ["1.21-.02", "mm", 1.21, [0, -0.02], true],
  ["1.21-.02", null, 1.21, [0, -0.02], true],
  ["45.0°-.5°", "inch", 45, [0, -0.5], true],
  // Two limits of one size or a range, a whole number, and a limit of zero.
  ["1.01-1.03", "inch", null, null, true],
  ["1.03-1.01", "inch", null, null, true],
  ["60-32", "inch", null, null, true],
  ["1.21-.00", "inch", null, null, true],
  // Both limits are written: as before.
  ["1.21+.01-.02", "inch", 1.21, [0.01, -0.02], false],
  [".01+.01 X 45°", "inch", 0.01, [0.01, 0], true],
]) check(`${text} in ${unit}`, () => {
  const [main] = readRun({ text }, unit) ?? [{ value: null, tolerance: null, look: true }];
  if (!tolerance) return assert.ok(!main.tolerance && (main.look || main.value === null || main.kind === "note"), JSON.stringify(main));
  assert.equal(main.value, value, "value");
  assert.deepEqual(both(main.tolerance), tolerance, "tolerance");
  assert.equal(Boolean(main.look), asks, "asks");
  if (!/[+-].*[+-]/.test(text)) assert.ok(main.hints.some((h) => /Only one limit is written/.test(h)), "it is told");
});
check("a chamfer without a tolerance stays a note", () => assert.equal(readRun({ text: ".01 X 45°" }, "inch")[0].kind, "note"));
check("the angle of a chamfer is told", () => assert.match(readRun({ text: ".01+.01 X 45°" }, "inch")[0].words, /X 45°/));

// A sheet in inches: 6.00 by 3.00, and a line that is `long` with the number to try. `near`: [text, right, down].
const X = 100;
function page(number, long, near = [], more = () => {}) {
  const out = { texts: [put("DIMENSIONS IN INCHES", 500, 560)], lines: [], arcs: [], fills: [], pictures: 0, tooMuch: false };
  dimension(out, [X, 500], [X + 432, 500]);
  dimension(out, [60, 480], [60, 264]);
  dimension(out, [X, 300], [X + long * 72, 300]);
  out.texts.push(put("6.00", 300, 497), { text: "3.00", at: [57, 390], along: [0, -1], width: 20, height: 10 });
  out.texts.push(put(number, X + 8, 297), ...near.map(([t, dx, dy]) => put(t, X + 8 + dx, 297 + dy)));
  more(out);
  return read(out);
}
const theOne = ({ work }, value) => {
  const found = work.dimensions.filter((d) => d.value === value);
  assert.equal(found.length, 1, `one size of ${value}: ${work.dimensions.map((d) => d.text).join(", ")}`);
  return found[0];
};

check("one limit at a line that fits is offered with the others", () => {
  const got = page("1.21-.02", 1.21);
  const d = theOne(got, 1.21);
  assert.deepEqual(both(d.tolerance), [0, -0.02]);
  assert.ok(got.offered.includes(d));
});
check("one limit at a line that does not fit is not", () => {
  const got = page("1.21-.02", 2);
  assert.ok(!got.offered.includes(theOne(got, 1.21)));
});
check("one limit that stands apart is taken, and asks", () => {
  const got = page("1.21", 1.21, [["-.02", 28, 0]]);
  const d = theOne(got, 1.21);
  assert.deepEqual(both(d.tolerance), [0, -0.02]);
  assert.ok(!got.offered.includes(d));
});
check("with a second tolerance near it neither is taken", () => {
  const got = page("1.21-.02", 1.21, [["+.01", 2, 13]]);
  const d = theOne(got, 1.21);
  assert.equal(d.tolerance, null);
  assert.ok(!got.offered.includes(d));
  const told = [d.words, ...app.reading.hints.get(d.id)].join(" ");
  assert.ok(told.includes("-.02") && told.includes("+.01"), told);
});

// Signs that hold a number. Each is drawn in a free corner of the sheet.
const why = ({ result }, text) => result.others.filter((o) => o.text === text).map((o) => o.why);
const strokes = (out, points) => points.slice(1).forEach((p, i) => out.lines.push([points[i], p, false]));
const ring = (n, r) => Array.from({ length: n + 1 }, (_, i) => [700 + r * Math.cos((2 * Math.PI * i) / n), 100 + r * Math.sin((2 * Math.PI * i) / n)]);
const sign = (text, x, points) => page("1.21-.02", 1.21, [], (out) => {
  strokes(out, points);
  out.texts.push(put(text, x, 103.5));
});
check("the number in a hexagon is no size", () => {
  const got = sign("6", 697.2, ring(6, 9));
  assert.deepEqual(why(got, "6"), ["flag"]);
  assert.equal(got.work.dimensions.length, 3);
});
check("a square or a hexagon that is open is no such sign", () => {
  assert.ok(!why(sign("6", 697.2, ring(4, 11)), "6").includes("flag"));
  assert.ok(!why(sign("6", 697.2, ring(6, 9).slice(1)), "6").includes("flag"));
});
// The point of the sign lies below the number, its long leg goes up on the right. Its legs are flatter than those that the page
// knew before (`check` in read-sheet.js).
const surface = (left, right) => [[706 - left, 110 - left], [706, 110], [706 + right, 110 - right]];
check("the roughness at a surface sign is no size", () => {
  assert.deepEqual(why(sign("63", 692, surface(6, 18)), "63"), ["finish"]);
});
check("legs of one length, as of an open arrow or a groove, are no surface sign", () => {
  assert.ok(!why(sign("63", 692, surface(10, 10)), "63").includes("finish"));
});
const scale = (bar) => page("1.21-.02", 1.21, [], (out) => {
  out.texts.push(put("SCALE:", 650, 100), put("4", 692, 94), put("1", 692, 107));
  if (bar) out.lines.push([[690, 96.5], [700, 96.5], false]);
});
check("a scale above and below a bar holds no size", () => {
  const got = scale(true);
  assert.ok(!got.work.dimensions.some((d) => [1, 4].includes(d.value)));
  assert.ok(why(got, "4").includes("scale") && why(got, "1").includes("scale"), JSON.stringify(got.result.others));
});

// A view whose lines touch each other looks like a table. Its numbers come back only when they say that they are sizes.
const views = (arrows, texts) => {
  const runs = texts.map((text, i) => ({ text, x0: 10, x1: 30, y: 10 * i + 5, corner: (x, y) => [x, y] }));
  const others = new Map(runs.map((r) => [r, "table"]));
  const tips = Array.from({ length: arrows }, (_, i) => ({ tip: [i, i] }));
  return inViews({ others, tables: [[0, 0, 100, 100]], up: (p) => p }, tips, (r) => readRun(r, "inch"));
};
check("in a crowded view what has a sign or a tolerance is a size, and asks", () => {
  const got = views(6, ["Ø.500", "1.21-.02", "1.50", "12", "3-11-49", "8-32 UNC"]);
  assert.deepEqual(got.map(({ r }) => r.text), ["Ø.500", "1.21-.02"]);
  assert.ok(got.every(({ main }) => main.look));
});
check("a table without arrows stays one", () => assert.equal(views(5, ["Ø.500", "1.21-.02"]).length, 0));

if (failed) {
  console.error(`${failed} of ${count} cases failed`);
  process.exit(1);
}
console.log(`tolerances to one side and numbers of signs: ${count} cases ok`);
