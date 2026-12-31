// A count such as 4 HOLES and the circles of that size on the drawing (#58): the page knows which they are, and another
// number of them is a doubt that it says. The page is made up (sheet.mjs).
// Usage: node web/tests/count.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { app, from, H, K, L, mayConfirm, read, sheet } from "./sheet.mjs";

const { doubt } = await from("judge.js");
const ring = ([x, y], r = 10 * K, dash = false) => ({ centre: [x, y], radius: r, from: 0, sweep: 2 * Math.PI, ends: [[x + r, y], [x + r, y]], points: [], dash });
const PLACES = [[600, 200], [600, 330], [600, 430], [700, 430]];
const look = (number, more) => {
  const content = sheet(number, [], H);
  content.arcs.push(...more);
  const { result, work, hints } = read(content);
  const d = work.dimensions.find((x) => x.kind === "diameter");
  const said = hints.get(d.id).filter((x) => /circles? of this size/.test(x));
  return { d, said, sign: doubt(d, work.drawing, app.reading)?.sign ?? null, may: mayConfirm(d, work.drawing), alike: result.sizes.find((s) => s.kind === "diameter").alike };
};

{
  const got = look("4x Ø20", PLACES.slice(0, 3).map((p) => ring(p)));
  assert.equal(got.d.count, 4);
  assert.deepEqual(got.alike, PLACES.slice(0, 3), "the three others");
  assert.deepEqual([got.said, got.sign, got.may], [[], null, true], "the count is right: no doubt");
}
for (const [number, n, words] of [["4x Ø20", 3, /says 4, but the page finds 3 circles/], ["4x Ø20", 5, /says 4, but the page finds 5 circles/], ["Ø20", 2, /finds 2 circles of this size, but the drawing says no count/]]) {
  const got = look(number, PLACES.slice(0, n - 1).map((p) => ring(p)));
  assert.equal(got.alike?.length, n - 1, `${number}, ${n} circles`);
  assert.match(got.said.join(), words);
  assert.deepEqual([got.sign, got.may], ["?", false], `${number}, ${n} circles: a doubt`);
}
{
  // Another size, a dashed circle and a part of a circle do not count.
  const got = look("Ø20", [ring(PLACES[0], 9 * K), ring(PLACES[1], 10 * K, true), { ...ring(PLACES[2]), sweep: 2 }]);
  assert.deepEqual([got.alike, got.said], [[], []]);
}
assert.ok(read(sheet("60", [], L)).result.sizes.every((s) => !s.alike?.length), "a length has none");
{
  // How many places a number in a row from a zero is for (#370) changes nothing about it, and other words beside it can.
  const { work } = read(sheet("60", [], L));
  const d = work.dimensions.find((x) => x.kind === "length");
  for (const [words, sign] of [[null, null], ["2 places from the zero", null], ["2 places from the zero, THRU", null], ["2 places from the zero, SEE SHEET 2", "?"], ["2 places", "?"]]) {
    d.words = words;
    assert.equal(doubt(d, work.drawing, app.reading)?.sign ?? null, sign, words);
  }
}
console.log("the count and the circles of a hole: ok");
