// A count before a length (#63): 2x 60 is read as two times 60, but 10 x 60 can also be a slot of 10 by 60. The page asks
// only when the sheet does not show which: the length has to fit its dimension line, the count must not, and nothing on the
// sheet may be as long as the one and as wide as the other. The pages are made up (sheet.mjs). Original code, no packages.
// Usage: node web/tests/times.mjs <built page>

import assert from "node:assert/strict";
import { H, K, L, dimension, put, read, sheet } from "./sheet.mjs";

const of = (got, value = 60) => got.result.sizes.find((s) => s.value === value && s.count > 1);
const by = (s) => s.hints.some((h) => h.includes("but it can also be"));
const sure = (content, count, what) => {
  const got = read(content);
  const s = of(got);
  assert.deepEqual([s?.count, s?.look, s?.fits, s?.others, by(s)], [count, false, true, [], false], `${what}: ${JSON.stringify(s)}`);
  assert.ok(got.offered.some((d) => d.value === 60), `${what}: offered`);
};
const asks = (content, count, what, value = 60) => {
  const got = read(content);
  const s = of(got, value);
  assert.deepEqual([s?.count, s?.look, s?.others.includes(String(count)), by(s)], [count, true, true, true], `${what}: ${JSON.stringify(s)}`);
  assert.ok(!got.offered.some((d) => d.value === value && d.count === count), `${what}: not offered`);
};
const shape = (c, points, move = [0, 0]) => {
  const p = points.map(([x, y]) => [x * K + move[0], move[1] - y * K]);
  for (const [i, a] of p.entries()) if (i % 2 === 0) c.lines.push([a, p[i + 1], false]);
  return c;
};

for (const t of ["2x 60", "2X 60", "4X 60", "10x 60"]) sure(sheet(t, [], L), Number.parseInt(t, 10), t);
sure(sheet("2X 60 ±0.1", [], L), 2, "with a tolerance");

// With blanks around the sign, or with none, it is written as the two sides of a slot: a slot can also be seen from its side only.
for (const t of ["10 x 60", "2 X 60", "10x60"]) asks(sheet(t, [], L), Number.parseInt(t, 10), t);
// On a sheet that writes no length as a whole number, a whole number is no length. One such length, and it can be one.
const point = (t, others = []) => {
  const c = sheet(t, [], L);
  c.texts = c.texts.map((o) => ({ ...o, text: { 120: "120.0", 70: "70.0" }[o.text] ?? o.text }));
  return others.reduce((all, [words, y]) => {
    dimension(all, [500, y], [500 + 30 * K, y]);
    all.texts.push(put(words, 535, y - 3));
    return all;
  }, c);
};
sure(point("10 x 60.0"), 10, "a sheet with a point in each length");
asks(point("10 x 60.0", [["30", 100]]), 10, "a sheet with one whole length");

asks(point("10 x 60.0", [["Ø30", 100]]), 10, "a sheet with one whole diameter");
{
  // 60.5 has a point whatever the sheet does with whole numbers.
  const c = sheet("10 x 60.5", [], L);
  c.texts = c.texts.filter((t) => !["120", "70"].includes(t.text));
  dimension(c, [500, 100], [500 + 12.5 * K, 100]);
  c.texts.push(put("12.5", 508, 97));
  asks(c, 10, "a sheet with points only where they are needed", 60.5);
}

// The slot itself is on the sheet, along the length or across it, with round or with square ends, also in pieces.
const X = 100;
const slots = {
  round: [[5, 0], [55, 0], [5, 10], [55, 10]],
  square: [[0, 0], [60, 0], [0, 10], [60, 10]],
  pieces: [[5, 0], [20, 0], [20, 0], [55, 0], [5, 10], [55, 10]],
};
for (const [name, points] of Object.entries(slots)) asks(shape(sheet("10x 60", [], L), points, [X, 260]), 10, `a slot, ${name}`);
const tall = [[0, 0], [0, 80], [60, 0], [60, 80]];
asks(shape(sheet("80x 60", [], L), tall, [X, 290]), 80, "a slot that is longer the other way");
// A pocket with round corners of any radius up to half its width, or with chamfers: its sides are shorter by that at each end.
const pocket = (long, wide, r, [a, b, c, d] = [r, r, r, r]) => [[a, 0], [long - b, 0], [long, b], [long, wide - c], [long - c, wide], [d, wide], [0, wide - d], [0, a]];
for (const r of [0.3, 1, 2, 3, 4, 4.7, 5]) asks(shape(sheet("10x 60", [], L), pocket(60, 10, r), [X, 260]), 10, `a pocket with corners of ${r}`);
asks(shape(sheet("20x 60", [], L), pocket(60, 20, 5), [X, 280]), 20, "a pocket of 20 with corners of 5");
asks(shape(sheet("10x 60", [], L), pocket(60, 10, 0, [3, 0, 0, 0]), [X, 260]), 10, "a pocket with one round corner");
for (const r of [2, 10, 29]) asks(shape(sheet("80x 60", [], L), pocket(60, 80, r), [X, 290]), 80, `a pocket that is longer the other way, corners of ${r}`);
asks(shape(sheet("80x 60", [], L), [[5, 0], [55, 0], [5, 80], [55, 80], [0, 5], [0, 40], [0, 40], [0, 75], [60, 5], [60, 75]], [X, 290]), 80, "the same, a side in pieces");
// On a sheet at 1:10 a groove of 2 is as thin as a line: one side of it is enough to ask.
{
  const c = shape(sheet("2x 600", [], L), [[0, 0], [60, 0]], [X, 260]);
  c.texts = c.texts.map((o) => ({ ...o, text: { 120: "1200", 70: "700" }[o.text] ?? o.text }));
  asks(c, 2, "a groove as thin as a line", 600);
}
// Not a slot of this size: lines that are shorter, that stand elsewhere, or are another distance apart.
sure(shape(sheet("10x 60", [], L), [[5, 0], [25, 0], [5, 10], [25, 10]], [X, 260]), 10, "a short slot");
sure(shape(sheet("10x 60", [], L), slots.square, [X + 150 * K, 260]), 10, "elsewhere");
sure(shape(sheet("10x 60", [], L), [[0, 0], [60, 0], [0, 12], [60, 12]], [X, 260]), 10, "another width");
// With a point in all lengths the sheet says it by its numbers, whatever is drawn.
sure(shape(point("10x 60.0"), slots.square, [X, 260]), 10, "a sheet with a point in each length and a shape of 10 by 60");

// Nothing shows it: no line, a leader to a hole, a line that the number does not fit or that the count fits too.
{
  const c = sheet("50", [], L);
  c.texts.push(put("2x 60", 600, 300));
  asks(c, 2, "without a line");
}
{
  const got = read(sheet("2x 60", [], H)).result.sizes.find((s) => s.count === 2);
  assert.ok(got.look && by(got), "at a leader");
}
{
  const got = read(sheet("2x 80", [], L)).result.sizes.find((s) => s.value === 80);
  assert.ok(got.look && !got.fits && by(got), "does not fit");
}
asks(sheet("60x 60", [], L), 60, "both fit");

console.log("a count before a length: ok");
