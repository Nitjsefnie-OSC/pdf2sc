// Letters of views and numbers in circles that belong to the sheet (#64): a size beside one asks for no look when the sheet
// itself shows what they are, by a title that names the letter or by a whole row 1, 2, 3 ... in circles of one size. What the
// sheet does not show stays a question. The pages are made up (sheet.mjs). Original code, no packages.
// Usage: node web/tests/sheets-own.mjs <built page>

import assert from "node:assert/strict";
import { L, put, read, sheet } from "./sheet.mjs";

// The size 60 stands at (170, 297).
const NEAR = [174, 283];
const at = (text, x, y, size = 10) => put(text, x, y, size);
const page = (texts, balloons = []) => {
  const c = sheet("60", [], { ...L, more: texts });
  for (const [n, x, y, radius = 8] of balloons) {
    c.arcs.push({ centre: [x, y], radius, from: 0, sweep: 2 * Math.PI, ends: [[x + radius, y], [x + radius, y]], points: [], dash: false });
    c.texts.push(put(n, x - 2.5 * n.length, y + 3.2, 9));
  }
  return read(c);
};
const size = (got) => got.result.sizes.find((s) => s.value === 60);
const calm = (got, what, ...texts) => {
  assert.deepEqual([size(got).look, size(got).words, size(got).hints], [false, null, []], what);
  for (const t of texts) assert.ok(got.result.others.some((o) => o.text === t), `${what}: ${t} stands in the list`);
};
const asks = (got, what) => assert.ok(size(got).look && size(got).hints.length, what);

// A letter that a title on the sheet names.
const far = [600, 120];
calm(page([at("C", ...NEAR, 14), at("VIEW C", ...far)]), "the letter of a view", "C", "VIEW C");
calm(page([at("B", ...NEAR, 14), at("DETAIL B", ...far)]), "the letter of a detail", "B");
calm(page([at("A", ...NEAR, 14), at("A", 400, 150, 14), at("SECTION A-A", ...far)]), "the letter of a section", "A");
calm(page([at("A", ...NEAR, 14), at("A", 400, 150, 14), at("SECTION A - A", ...far)]), "with blanks");
calm(page([at("SECTION A-A", 160, 281), at("A", 400, 150, 14), at("A", 400, 350, 14)]), "the title itself", "SECTION A-A");
// No title, another title, or another number of letters than the title says.
asks(page([at("C", ...NEAR, 14)]), "no title");
asks(page([at("C", ...NEAR, 14), at("VIEW D", ...far)]), "another title");
asks(page([at("A", ...NEAR, 14), at("SECTION A-A", ...far)]), "a section with one end");
asks(page([at("C", ...NEAR, 14), at("C", 400, 150, 14), at("VIEW C", ...far)]), "a letter more: it can be a revision");
asks(page([at("SECTION A-A", 160, 281)]), "a title without its letters");
asks(page([at("SEE VIEW C", 160, 281), at("C", 400, 150, 14)]), "other words with it");
// On the row of the number, in letters of its size, it can belong to the number.
asks(page([at("C", 186, 297), at("VIEW C", ...far)]), "right behind the number");

// 1, 2, 3 in circles of one size, one of them beside the size.
const [here, two, three] = [["1", 180, 278], ["2", 400, 150], ["3", 440, 150]];
{
  const got = page([], [here, two, three]);
  calm(got, "a row of numbers in circles", "1", "2", "3");
  assert.equal(got.result.tell.filter((t) => t.includes("in circles")).length, 1, "said once");
}
calm(page([], [["2", 180, 278], ["1", 400, 150], three]), "in any order");
const none = (got, what) => {
  asks(got, what);
  assert.ok(!got.result.tell.some((t) => t.includes("in circles")), what);
};
none(page([], [here]), "one circle alone");
none(page([], [here, two]), "two circles");
none(page([], [here, two, ["4", 440, 150]]), "one is missing");
none(page([], [here, two, three, ["2", 480, 150]]), "one is there twice");
none(page([], [here, two, [...three, 5.6]]), "another size of circle");
// The numbers can point to notes: then the size has a note of its own.
none(page([at("1. DEBURR", 600, 100), at("2. PLATED", 600, 115)], [here, two, three]), "a list of notes");
none(page([at("NOTES", 600, 100), at("1 BREAK EDGES", 600, 115)], [here, two, three]), "a list without points");
none(page([at("SEE NOTE 1", 600, 100)], [here, two, three]), "a note is named");

console.log("letters and numbers of the sheet: ok");
