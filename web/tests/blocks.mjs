// Made-up sheets with a title block and notes for the tests of the general tolerance (#56), and what is asked of them.
// Original code, no packages.

import { from, L, put, read, sheet } from "./sheet.mjs";

const { generalAt } = await from("general.js");

let failed = 0;
let count = 0;
export function check(name, body) {
  count += 1;
  try {
    body();
  } catch (e) {
    failed += 1;
    console.error(`${name}: ${e.message.split("\n").slice(0, 14).join("\n   ")}`);
  }
}

// A box of rows at the lower right corner. Each row: [height, [[width, text, text...]...]]; a text: [words, right, down, size].
function block(rows, [left, top] = [480, 440]) {
  const out = { lines: [], texts: [] };
  let y = top;
  const box = (a, b, c, d) => out.lines.push([[a, b], [c, b], false], [[a, d], [c, d], false], [[a, b], [a, d], false], [[c, b], [c, d], false]);
  for (const [height, cells] of rows) {
    let x = left;
    for (const [width, ...texts] of cells) {
      box(x, y, x + width, y + height);
      for (const [words, dx, dy, size = 7] of texts) out.texts.push(put(words, x + dx, y + dy, size));
      x += width;
    }
    y += height;
  }
  return out;
}
// The made-up plate of sheet.mjs, without its line DIMENSIONS IN MM, with this block and these notes.
export function page(number, { rows = [], at, notes = [], unit = "mm", more = () => {} } = {}) {
  const content = sheet(number, [], L);
  content.texts = content.texts.filter((t) => t.text !== "DIMENSIONS IN MM");
  if (unit) content.texts.push(put(unit === "mm" ? "DIMENSIONS IN MM" : "DIMENSIONS ARE IN INCHES", 300, 560, 7));
  const made = block(rows, at);
  content.lines.push(...made.lines);
  content.texts.push(...made.texts, ...notes.map(([t, x, y, size = 7]) => put(t, x, y, size)));
  more(content);
  return { ...read(content), content };
}
export const cell = (width, label, value, size = 9) => [width, [label, 3, 8, 5], ...(value ? [[value, 6, 22, size]] : [])];

// The usual block: a small label in the corner of each cell, its value below.
export const usual = ({ title = "COVER PLATE", number = "PD-1042", rev = "C", material = "6061-T6 ALUMINUM", tolerances = [] } = {}) => [
  [44, [[170, ...tolerances.map((t, i) => [t, 4, 9 + 9 * i, 6])], cell(170, "MATERIAL", material)]],
  [28, [cell(340, "TITLE", title, 12)]],
  [28, [cell(150, "DWG NO.", number), cell(40, "REV", rev), cell(70, "SCALE", "1:1"), cell(80, "SHEET", "1 OF 1")]],
];
export const INCH = ["UNLESS OTHERWISE SPECIFIED", "TOLERANCES:", ".XX ±.01", ".XXX ±.005", "ANGLES ±1°"];
export const general = ({ result }) => result.general;
export const rules = (got) => Object.fromEntries((got.work.drawing.general_tolerance?.rules ?? []).map((r) => [r.for + (r.places ?? ""), [r.upper, r.lower]]));
export const at = (got, text) => generalAt(got.work.dimensions.find((d) => d.text === text), got.work.drawing);

// The last line of a test.
export function done(what) {
  if (failed) {
    console.error(`${failed} of ${count} failed`);
    process.exit(1);
  }
  console.log(`${what}: ${count} cases: ok`);
}
