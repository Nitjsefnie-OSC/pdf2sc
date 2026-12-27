// A scan that is read again adds sizes, or the page says what it reads differently (#6): unit, scale and what the person
// has confirmed stay as they are. The readings are made up here, one for each thing that can differ.
// Usage: node web/tests/scan-keeps.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { app, newWork, propose } from "./sheet.mjs";

const dir = process.argv[2];
const version = (await readFile(resolve(dir, "proposals.js"), "utf8")).match(/work\.js(\?[^"]*)?"/)[1] ?? "";
const from = (name) => import(pathToFileURL(resolve(dir, name)).href + version);
const { hintsOf, parts, setUnit } = await from("proposals.js");
const { askScan } = await from("scan-page.js");
const { takeBack } = await from("scan-again.js");
const { changes } = await from("scan-kept.js");

const length = (value, x, y, more = {}) => ({ kind: "length", about: null, text: String(value), words: "", reference: false, value, tolerance: null, count: 1, points: [[x, y], [x + 4 * value, y]], sure: 0.7, others: [], hints: [], look: true, at: [x + 100, y], box: [[x + 95, y - 12], [x + 120, y - 12], [x + 120, y + 3], [x + 95, y + 3]], ...more });
const LINES = { state: "lines", said: null, fit: 3, of: 3, perPoint: 0.25 };
const reading = (sizes, more = {}) => ({ state: "read", reader: "pdf2sc scan reader 1", scan: true, turn: 0, unit: null, units: [], foreign: null, by: null, marks: { mm: 0, inch: 0, none: sizes.length }, scale: LINES, sizes, others: [], tell: [], ...more });
const NOTHING = reading([], { scale: { state: "none" }, none: "stopped" });
const FIRST = () => [length(120, 50, 100), length(75, 50, 200), length(60, 50, 300)];
const PAGE = { width: 800, height: 600, unit: "px" };
const INCH = { unit: "inch", units: ["inch"], by: "words" };
const SCALE = { from: [50, 100], to: [530, 100], distance: 120, text: "120" };

// A scan that was read, with 75 confirmed.
function begin(result = reading(FIRST(), INCH)) {
  const work = newWork({ sha256: "0".repeat(64), kind: "png", pages: 1 }, 1, PAGE);
  app.work = work;
  propose(work, result);
  const sure = work.dimensions.find((d) => d.value === 75);
  if (sure) sure.confirmed = true;
  return { work, sure };
}

// Turned, and read again: what the page then says.
function readAgain(work, result) {
  const { reading: old } = app;
  takeBack(work, old);
  propose(work, result, true, undefined, old);
  return changes(work).join(" ");
}

let failed = 0;
function check(name, body) {
  try {
    body();
  } catch (e) {
    failed += 1;
    console.error(`${name}: ${e.message}`);
  }
}

for (const [name, next] of [["names no unit", reading(FIRST())], ["was stopped", NOTHING], ["names another unit", reading(FIRST(), { unit: "mm", units: ["mm"], by: "words" })]]) {
  check(`the unit, when the new reading ${name}`, () => {
    const { work, sure } = begin();
    work.drawing.scale = { ...SCALE };
    const before = JSON.stringify([sure, work.drawing]);
    const said = readAgain(work, next);
    assert.equal(JSON.stringify([work.dimensions[0], work.drawing]), before);
    assert.ok(work.dimensions.every((d) => d.unit === "inch"));
    if (next.unit) assert.match(said, /now reads millimeters.*stays inches/);
    else assert.equal(said, "");
  });
}

check("a scale that is set stays, and another one is a question", () => {
  const { work } = begin();
  work.drawing.scale = { ...SCALE };
  const said = readAgain(work, reading(FIRST(), { ...INCH, scale: { ...LINES, perPoint: 0.5 } }));
  assert.deepEqual(work.drawing.scale, SCALE);
  assert.match(said, /another scale.*stays/);
  const [text, answers] = askScan(app.reading, "", "");
  assert.match(text, /not the one that 3 of 3 lengths.*Which one is right\?/);
  assert.deepEqual(answers.map(([a]) => a), ["lines"]);
});

check("a scale from the title block still follows the unit", () => {
  const said = { text: "1:2", of: 2, to: 1 };
  const { work } = begin(reading(FIRST(), { ...INCH, scale: { state: "words", said, fit: 0, of: 0 } }));
  // As the button does (it needs the page): a level line over most of the page.
  const far = Number((((640 / 72) * said.to) / said.of).toFixed(5));
  work.drawing.scale = { from: [80, 300], to: [720, 300], distance: far, text: String(far) };
  readAgain(work, reading(FIRST()));
  setUnit(work, "mm");
  assert.ok(Math.abs(work.drawing.scale.distance / far - 25.4) < 0.001, "1:2 is worked out again");
});

check("a confirmed size that now reads differently is told, and stays", () => {
  const { work, sure } = begin();
  const before = JSON.stringify(sure);
  const said = readAgain(work, reading([length(120, 50, 100), length(15, 50, 200, { points: [[50, 200], [350, 200]] })]));
  assert.equal(JSON.stringify(sure), before);
  assert.deepEqual(work.dimensions.map((d) => d.value).sort((a, b) => a - b), [75, 120], "no second one at its place");
  assert.match(said, /1 of the sizes that stayed/);
  assert.match(hintsOf(sure)[0], /75.*now reads 15.*Which one is right\?/);
  const [[title, look]] = parts(work.dimensions, work.drawing);
  assert.match(title, /Look at these first/);
  assert.ok(look.some(([d]) => d === sure));
  // The answer of the person: the form puts a new dimension in its place.
  work.dimensions[0] = { ...sure };
  assert.deepEqual(hintsOf(work.dimensions[0]), []);
  assert.deepEqual(changes(work), []);
});

check("a confirmed size of a saved work, where only its points are known", () => {
  const { work, sure } = begin();
  app.reading.places.clear();
  readAgain(work, reading([length(15, 50, 200, { points: [[350, 200], [50, 200]] })]));
  assert.deepEqual(work.dimensions, [sure]);
  assert.match(hintsOf(sure)[0], /now reads 15/);
});

check("a size that the person has corrected is no news when it is misread in the same way", () => {
  const { work, sure } = begin();
  Object.assign(sure, { value: 76, text: "76", corrected_from: { text: "75", value: 75 } });
  assert.equal(readAgain(work, reading(FIRST())), "");
  assert.equal(sure.value, 76);
});

check("the first reading fills in the unit when nothing was read before", () => {
  const { work } = begin({ ...NOTHING, none: "way" });
  assert.equal(work.drawing.unit_from, "default");
  readAgain(work, reading(FIRST(), INCH));
  assert.deepEqual([work.drawing.unit, work.drawing.unit_from], ["inch", "drawing"]);
  assert.ok(work.dimensions.every((d) => d.unit === "inch"));
});

if (failed) {
  console.error(`${failed} failed`);
  process.exit(1);
}
console.log("a scan that is read again: ok");
