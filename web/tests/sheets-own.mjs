// Letters of views and numbers in circles that belong to the sheet (#64): a size beside one asks for no look when the sheet
// itself shows what they are, by a title that names the letter or by a whole row 1, 2, 3 ... in circles of one size. What the
// sheet does not show stays a question. The pages are made up (sheet.mjs). Original code, no packages.
// Usage: node web/tests/sheets-own.mjs <built page>

import assert from "node:assert/strict";
import { L, put, read, sheet } from "./sheet.mjs";

// The size 60 stands at (170, 297).
const NEAR = [174, 283];
const at = (text, x, y, size = 10) => put(text, x, y, size);
const page = (texts, balloons = [], lines = []) => {
  const c = sheet("60", [], { ...L, more: texts });
  c.lines.push(...lines.map(([a, b]) => [a, b, false]));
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
// The two letters of a cut stand at the two ends of one line, which is drawn whole or only at its ends.
const [upper, whole, ends] = [at("A", 174, 100, 14), [[[195, 80], [195, 290]]], [[[195, 80], [195, 105]], [[195, 270], [195, 290]]]];
calm(page([at("A", ...NEAR, 14), upper, at("SECTION A-A", ...far)], [], whole), "the letter of a section", "A");
calm(page([at("A", ...NEAR, 14), upper, at("SECTION A-A", ...far)], [], ends), "a cut that is drawn at its ends only", "A");
calm(page([at("A", ...NEAR, 14), at("A", 500, 283, 14), at("SECTION A-A", ...far)], [], [[[160, 268], [530, 268]]]), "a level cut", "A");
calm(page([at("A", ...NEAR, 14), upper, at("SECTION A - A", ...far)], [], whole), "with blanks");
calm(page([at("SECTION A-A", 160, 281), at("A", 400, 150, 14), at("A", 400, 350, 14)], [], [[[416, 130], [416, 360]]]), "the title itself", "SECTION A-A");
// One end of the cut is not found, and the other A is that of a surface.
asks(page([at("A", ...NEAR, 14), at("A", 400, 150, 14), at("SECTION A-A", ...far)], [], [[[416, 130], [416, 360]]]), "a letter of a surface and one end of a cut");
asks(page([at("A", ...NEAR, 14), upper, at("SECTION A-A", ...far)]), "two letters without a line");
// No title, another title, or another number of letters than the title says.
asks(page([at("C", ...NEAR, 14)]), "no title");
asks(page([at("C", ...NEAR, 14), at("VIEW D", ...far)]), "another title");
asks(page([at("A", ...NEAR, 14), at("SECTION A-A", ...far)]), "a section with one end");
asks(page([at("C", ...NEAR, 14), at("C", 400, 150, 14), at("VIEW C", ...far)]), "a letter more: it can be a revision");
asks(page([at("SECTION A-A", 160, 281)]), "a title without its letters");
asks(page([at("SEE VIEW C", 160, 281), at("C", 400, 150, 14)]), "other words with it");
// On the row of the number, in letters of its size, it can belong to the number.
asks(page([at("C", 186, 297), at("VIEW C", ...far)]), "right behind the number");
// Another text names the letter: it can be that of a surface (#88).
for (const t of ["C = GROUND", "SURFACE C", "GRIND SURFACE C", "C: GROUND", "(C) GROUND", "DEBURR C", "REV C"]) asks(page([at("C", ...NEAR, 14), at("VIEW C", ...far), at(t, 600, 200)]), `a letter that a text names: ${t}`);
asks(page([at("A", ...NEAR, 14), at("DETAIL A", ...far), at("SURFACE A TO BE GROUND", 600, 200)]), "an A that a text names");
for (const t of ["SEE VIEW C", "VIEWS B AND C", "C-1045 STEEL", "COLD ROLLED", "R0.5 C2"]) calm(page([at("C", ...NEAR, 14), at("VIEW C", ...far), at(t, 600, 200)]), `no name of a surface: ${t}`, "C");
calm(page([at("A", ...NEAR, 14), at("DETAIL A", ...far), at("BREAK EDGES WITH A FILE", 600, 200)]), "an article", "A");
calm(page([at("A", ...NEAR, 14), upper, at("SECTION A-A", ...far), at("SURFACE A", 600, 200)], [], whole), "the letters at the ends of a cut", "A");

// The zones of the sheet (#64): A and B at the left edge, each again at the right one. The size stands beside the B at the left.
{
  const zones = (list, y = [430, 283]) => {
    const c = sheet("60", [], L);
    // The size near the edge: its dimension line runs down there.
    c.texts = c.texts.filter((t) => t.text !== "70").concat(["A", "B"].flatMap((t, i) => [at(t, 6, y[i], 14), at(t, 824, y[i], 14)]).filter((_, i) => list.includes(i)), put("70", 24, 283));
    return read(c);
  };
  const near = (got) => got.result.sizes.find((s) => s.value === 70).hints.some((h) => /stands B/.test(h));
  assert.equal(near(zones([0, 1, 2, 3])), false, "the letters of the zones at both edges");
  assert.equal(near(zones([0, 1, 2])), true, "a letter at one edge only");
  assert.equal(near(zones([2, 3])), true, "a row that does not begin with A");
}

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
const lists = {
  "a number and its words far apart": [["1.", 560, 100], ["HARD CHROME PLATE", 620, 100]],
  "a bare number and its words": [["1", 560, 100], ["HARD CHROME PLATE", 620, 100]],
  "a number sign": [["#1 GROUND", 600, 100]],
  "a number sign, the second one only": [["#2 GROUND", 600, 100]],
  "an equals sign": [["1 = GROUND", 600, 100]],
  "a heading of another name": [["REMARKS", 600, 100]],
  "a dash": [["1 - GROUND", 600, 100]],
  "a colon": [["2: GROUND", 600, 100]],
  "brackets": [["(1) GROUND", 600, 100]],
  "a point before a thread": [["1. M6 TAP", 600, 100], ["2. R5 ALL", 600, 115], ["3. 100% INSPECT", 600, 130]],
  "a point before a number": [["1. 2 COATS PAINT", 600, 100], ["2. 0.2 MAX FLASH", 600, 115]],
  "a point before one word with a number": [["3. 100% INSPECT", 600, 100]],
  "a bracket before a number": [["2) 0.2 MAX", 600, 100]],
  "a point and a thread far apart": [["2.", 560, 100], ["M6 TAP", 620, 100]],
  "items": [["ITEM 1: GROUND", 600, 100], ["ITEM 2: PLATED", 600, 115]],
  "an item without a sign": [["ITEM 2 GROUND", 600, 100]],
  "an item and its words far apart": [["ITEM 2", 560, 100], ["GROUND", 640, 100]],
  "an item that is named": [["SEE ITEM 3", 600, 100]],
  "an item before a count": [["ITEM 1 HOLES REAMED", 600, 100]],
  "an item before a thread": [["ITEM 1 1/4-20 UNC", 600, 100]],
  "a flag before a count": [["FLAG 2 EDGES GROUND", 600, 100]],
  "a word before the number": [["SURFACE 2: 0.2 MAX", 600, 100]],
  "no point before a thread": [["1 M6 TAP", 600, 100]],
  "no point before a number": [["1 100% INSPECT", 600, 100]],
  "words of another language": [["1 ÖLFREI", 600, 100]],
  "a note without a blank": [["NOTE1", 600, 100]],
  "a place": [["HARDEN AT 1", 600, 100]],
  "a surface": [["GRIND SURFACE 2", 600, 100]],
  "a key": [["KEY 1 GROUND", 600, 100]],
  "a note in German": [["ANMERKUNG 1", 600, 100]],
  "a surface in German": [["FLÄCHE 3 GESCHLIFFEN", 600, 100]],
};
for (const [what, texts] of Object.entries(lists)) none(page(texts.map((t) => at(...t)), [here, two, three]), what);
// Words and numbers that are no list of notes.
for (const t of ["1/4-20 UNC", "1 OF 1", "1.5 THICK", "SHEET 1 OF 2", "SCALE 1:1", "2 HOLES", "ITEM 7", "1 1/2 DRILL", "1:1", "7. M6 TAP", "BREAK AT 2 PLACES", "CHAMFER ON 3 SIDES", "HOLES AT 1 1/4 PCD", "KEYWAY", "EDGES 1 X 45°", "HOLES 2 MM DEEP"]) calm(page([at(t, 600, 100)], [here, two, three]), t, "1", "2", "3");

console.log("letters and numbers of the sheet: ok");
