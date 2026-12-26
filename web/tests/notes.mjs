// Numbered notes and threads with their count (#17): the numbers of a list of notes, and those inside of it, are no
// sizes, and 3/8-16 threads 5x is a thread that stands five times. Small pages in points, y down. Original code.
// Usage: node web/tests/notes.mjs <built page>

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const { readPage } = await import(pathToFileURL(resolve(process.argv[2], "read.js")).href);
const PAGE = { width: 600, height: 400 };
const text = (t, x, y, height = 10) => ({ text: t, at: [x, y], along: [1, 0], width: 0.52 * height * t.length, height });
const arrow = ([x, y], u) => [[x, y], [x - 8 * u, y + 1.4], [x - 8 * u, y - 1.4]];
// A level dimension of 200 points, with its number above it.
const size = (t, y = 300) => ({ lines: [[[300, y - 60], [300, y + 5]], [[500, y - 60], [500, y + 5]], [[308, y], [492, y]]], fills: [arrow([300, y], -1), arrow([500, y], 1)], texts: [text(t, 390, y - 3)] });
const page = (texts, more = size("80")) => readPage({ arcs: [], pictures: 0, unseen: 0, comments: [], ...more, texts: [...more.texts, ...texts] }, PAGE);
const sizes = (got) => got.sizes.filter((s) => s.kind !== "note").map((s) => s.text);
const why = (got, t) => got.others.find((o) => o.text === t)?.why;

let count = 0;
function check(name, body) {
  count += 1;
  try {
    body();
  } catch (e) {
    e.message = `${name}: ${e.message}`;
    throw e;
  }
}

const NOTES = [["1.", "BREAK ALL SHARP EDGES .015 MAX"], ["2.", "HEAT TREAT TO 50 HRC"], ["3.", "MACHINE FROM 1.25 PLATE"]];
check("the numbers of a list stand apart from their words", () => {
  const got = page(NOTES.flatMap(([n, words], i) => [text(n, 40, 60 + 16 * i), text(words, 62, 60 + 16 * i)]));
  assert.deepEqual(sizes(got), ["80"]);
  for (const t of NOTES.flat()) assert.equal(why(got, t), "note", t);
});
check("numbers in one text with their words, and lines that go on below", () => {
  const got = page([text("1. DRILL ALL HOLES", 40, 60), text(".250 DEEP", 56, 73), text("2. PLATE", 40, 90), text("1.25 THICK", 56, 103)]);
  assert.deepEqual(got.sizes.map((s) => s.text), ["80"]);
  assert.equal(got.others.filter((o) => o.why === "note").length, 4);
});
check("a line that goes on below its words, numbers apart", () => {
  const got = page([text("1)", 40, 60), text("POLISH THE BORE TO", 62, 60), text("0.4", 62, 73), text("2)", 40, 90), text("PAINT", 62, 90)]);
  assert.deepEqual(sizes(got), ["80"]);
});
check("one note below its title", () => {
  const got = page([text("NOTES:", 40, 44), text("1.", 40, 60), text("DEBURR .010", 62, 60)]);
  assert.deepEqual(sizes(got), ["80"]);
});
check("a size of 1. or 2. at its line stays a size", () => {
  assert.deepEqual(sizes(page([], size("2."))), ["2."]);
  assert.deepEqual(sizes(page([text("1.", 40, 60), text("2.", 40, 76)], size("2."))).filter((t) => t === "2.").length >= 1, true);
});
check("a size beside the list is not swallowed", () => {
  const got = page([text("1.", 40, 200), text("DEBURR", 62, 200), text("2.", 40, 216), text("PAINT", 62, 216)], size("12.5", 240));
  assert.deepEqual(sizes(got), ["12.5"]);
});

const thread = (t) => page([text(t, 40, 60)]).sizes.filter((s) => s.kind === "note").map((s) => [s.about, s.count, s.text])[0];
const THREADS = [["3/8-16 threads 5x", 5], ["3/8-16 5x", 5], ["3/8-16", 1], ["4X 1/4-20 UNC", 4], ["1/4-20 UNC-2B 6 PLACES", 6], ["5/16-24 UNF (3X)", 3], ["#10-32 4x", 4], ["1-1/8-12 UNF 2X", 2],
  ["M6 4X", 4], ["4X M6 x 1", 4], ["M8 x 1.25 THRU 2X", 2], ["M20 x 1.5 - 6g", 1], ["M6 TAP 3 HOLES", 3], ["1/4 NPT 2X", 2], ["2x 1/8 NPT", 2], ["1/2 pipe thread 2x", 2], ["G 1/4 2X", 2]];
for (const [t, n] of THREADS) check(t, () => assert.deepEqual(thread(t), ["thread", n, t]));
for (const t of ["3/8", "2X 3/8", "1-1/2", "12-14", "Ø3/8 5X", "10 x 60", "1/2-13/16"]) check(`${t} is no thread`, () => assert.notEqual(thread(t)?.[0], "thread"));
console.log(`numbered notes and threads: ${count} checks ok`);
