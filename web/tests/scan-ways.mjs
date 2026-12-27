// Which way up a scan stands (#5, #6): only words prove it. A sheet of numbers alone is always asked, and so is a word on
// its side beside more numbers that are level, and a drawing on its side with level words; then the sheet is read as the
// person says. And pictures that are light on
// dark, or nearly all ink, are done soon. Usage: node web/tests/scan-ways.mjs <built page> <folder> [chrome].
// Original code, no packages.

import assert from "node:assert/strict";
import { painter, readScan, recognizer, sheetOf, UP } from "./scan-hands.mjs";
import { darkened, quartered } from "./scan-worse.mjs";

const recognize = await recognizer();
const { paint, file, end } = await painter("scan-ways");
const page = (pic, dpi) => ({ width: (pic.w * 72) / dpi, height: (pic.h * 72) / dpi, unit: "pt" });
const values = (got) => got.sizes.filter((s) => s.kind === "length" && s.value !== null).map((s) => s.value).sort((a, b) => a - b);
const quarter = (got) => ((Math.round(-got.turn / 90) % 4) + 4) % 4;
const drawn = async (name, what, dpi) => paint(await file(`${name}.pdf`, sheetOf(what)), "pdf", dpi);
const problems = [];
const check = (name, body) => {
  try {
    console.log(`${name}: ${body() ?? "ok"}`);
  } catch (e) {
    problems.push(name);
    console.log(`FAILED ${name}: ${e.message}`);
  }
};

try {
  // On its head 160 is 091, 90 is 06, 61 is 19 and 108 is 801.
  const figures = { level: [160, 90, 61, 108, 80], upright: [96, 60, 19] };
  const all = [...figures.level, ...figures.upright].sort((a, b) => a - b);
  for (const dpi of [150, 300]) {
    const clean = await drawn("figures", figures, dpi);
    for (const turn of [0, 1, 2, 3]) check(`only 6, 8, 9, 0 and 1, ${dpi} dpi, turned by ${90 * turn}`, () => {
      const pic = quartered(clean, turn);
      const got = readScan(pic, page(pic, dpi), recognize);
      assert.equal(got.state, "way", `says ${values(got)}, by ${got.proof}`);
      assert.deepEqual([got.sizes, got.others], [[], []]);
      assert.equal(quarter(got), turn, "the question shows it upright, because its lengths agree so");
      assert.deepEqual(values(readScan(pic, page(pic, dpi), recognize, turn)), all);
    });
  }

  // 88, 906 and 689 say the same on their head: nothing can prove it. (A printed 1 has a flag, so it can.)
  const same = await drawn("same", { level: [888, 808, 906, 88], upright: [689, 609], scale: 0.15 }, 200);
  for (const turn of [0, 1, 2, 3]) check(`the same on its head, turned by ${90 * turn}`, () => {
    const pic = quartered(same, turn);
    const got = readScan(pic, page(pic, 200), recognize);
    assert.equal(got.state, "way", `says ${values(got)}`);
    assert.deepEqual([got.sizes, got.others], [[], []]);
    // The person says how it stands: then it is read so.
    assert.deepEqual(values(readScan(pic, page(pic, 200), recognize, turn)), [88, 609, 689, 808, 888, 906]);
  });

  // The digits prove which way round the numbers of one direction stand, not which of the two directions is level: that
  // is asked. So it is with a word on its side beside more numbers that are level.
  for (const [name, what] of [
    ["3, 4 and 7 on their side", { level: [128, 166, 58, 54], upright: [74, 63, 106] }],
    ["3, 4 and 7 both ways", { level: [134, 73, 47], upright: [74, 43, 37] }],
    ["numbers in one direction only", { level: [134, 73, 47, 143] }],
    ["a word on its side", { level: [128, 166, 58, 54, 98], words: [[700, 200, 14, "DRILL THRU", UP]] }],
  ]) {
    const clean = await drawn("level", what, 150);
    for (const turn of [0, 1, 2, 3]) check(`which direction is level, ${name}, turned by ${90 * turn}`, () => {
      const pic = quartered(clean, turn);
      const got = readScan(pic, page(pic, 150), recognize);
      assert.equal(got.state, "way", `says ${values(got)}, turned by ${90 * quarter(got)}, by ${got.proof}`);
      assert.deepEqual([got.sizes, got.others], [[], []]);
      return `asks, and shows it ${quarter(got) === turn ? "upright" : "turned"}`;
    });
  }

  // The words stand in another direction than the drawing, and there are far more letters in them than digits in the numbers.
  const TITLE = [[720, 60, 14, "MATERIAL STEEL SCALE", UP], [750, 60, 14, "DRAWING NUMBER SHEET", UP]];
  const CELLS = ["MATERIAL STEEL", "4471902", "DRAWING NUMBER", "10234567", "DATE", "12101987"].map((t, i) => [690 + 24 * i, 60, 14, t, UP]);
  for (const [name, what, asked] of [
    ["the words on their side", { level: [160, 90, 66], upright: [80, 60], words: TITLE }, true],
    ["as many digits both ways", { level: [120, 75], upright: [104, 60], words: TITLE }, true],
    ["numbers in cells of their own", { level: [68, 98], upright: [66], words: CELLS }, true], // #81
    ["words and most numbers level", { level: [120, 75, 43], upright: [60, 34], words: [[560, 380, 14, "MATERIAL STEEL SCALE"]] }, false],
  ]) {
    const clean = await drawn("title", what, 200);
    for (const turn of [0, 1, 2, 3]) check(`${name}, turned by ${90 * turn}`, () => {
      const pic = quartered(clean, turn);
      const got = readScan(pic, page(pic, 200), recognize);
      assert.equal(got.state, asked ? "way" : "read", `says ${values(got)}, turned by ${90 * quarter(got)}, by ${got.proof}`);
      if (asked) assert.deepEqual([got.sizes, got.others], [[], []]);
      const upright = asked ? readScan(pic, page(pic, 200), recognize, turn) : got;
      assert.deepEqual(values(upright), [...what.level, ...what.upright].sort((a, b) => a - b));
    });
  }

  // Light on dark, as large as a screen: read in seconds, and right.
  const plate = await drawn("dark", { level: [120, 75, 43], words: [[600, 40, 12, "MATERIAL STEEL"], [600, 60, 12, "SCALE 1:1"]] }, 170);
  for (const [name, ...colors] of [["white on black", [[255, 255, 255]], [0, 0, 0]], ["grey on dark", [[130, 134, 138]], [33, 40, 48]], ["colored lines"], ["white on blue", [[240, 245, 255]], [20, 60, 140]]]) check(`a dark screen, ${name}`, () => {
    const start = performance.now();
    const got = readScan(darkened(plate, ...colors), page(plate, 170), recognize);
    assert.ok(performance.now() - start < 30_000, "it takes too long");
    assert.deepEqual(values(got), [43, 75, 120]);
    assert.ok(got.tell.some((t) => /light on dark/.test(t)), "the person is told");
  });
  check("a picture that is nearly all ink", () => {
    const g = new Uint8Array(2000 * 1400).map((_, i) => ((i % 2000) % 8 < 6 || (i / 2000) % 8 < 6 ? 20 : 250));
    const start = performance.now();
    assert.equal(readScan({ w: 2000, h: 1400, g }, { width: 2000, height: 1400, unit: "px" }, recognize).state, "mostly ink");
    assert.ok(performance.now() - start < 10_000, "it is refused at once");
  });
} finally {
  await end();
}
if (problems.length) {
  console.error(`${problems.length} failed`);
  process.exit(1);
}
process.exit(0); // the core keeps a handle open
