// What a person must be told of at the size itself (#17, #23): a tolerance frame near it, a comment that lies on it, and two
// units that do not say the same. And how much of it: a page full of texts gives a few hints, not a million. Small pages in
// points, y down. Usage: node web/tests/told.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { H, K, L, dimension, put, read, sheet } from "./sheet.mjs";

let count = 0;
function check(name, body) {
  count += 1;
  try {
    body();
  } catch (e) {
    console.error(`${name}: ${e.message}`);
    throw e;
  }
}
const of = ({ result, offered }, text) => {
  const size = result.sizes.find((s) => s.text === text);
  assert.ok(size, `${text} is a size: ${result.sizes.map((s) => s.text)}`);
  return { ...size, offered: offered.some((d) => d.text === text) };
};

// A tolerance frame with its cells [text, width], its left lower corner at (x, y), maybe from bottom to top.
function framed(content, x, y, { up = false } = {}) {
  const at = (u, v) => (up ? [x + v, y - u] : [x + u, y + v]);
  const line = (a, b) => content.lines.push([at(...a), at(...b), false]);
  let u = 0;
  line([0, 0], [0, -16]);
  for (const [t, w] of [["0.05", 32], ["A", 16]]) {
    content.texts.push({ ...put(t, 0, 0), at: at(u + 4, -4), along: up ? [0, -1] : [1, 0] });
    u += w;
    line([u, 0], [u, -16]);
  }
  line([0, 0], [u, 0]);
  line([0, -16], [u, -16]);
  return content;
}
for (const [name, how, text, end] of [["a hole", H, "Ø20", 19], ["a length", L, "60", 11.2]]) {
  for (const far of [12, 18, 25, 27]) check(`a tolerance frame ${far} points behind ${name} is told there`, () => {
    const content = sheet(text, [], how);
    const [x, y] = content.texts.at(-1).at;
    const got = of(read(framed(content, x + end + far, y)), text);
    assert.ok(!got.offered && got.look && got.hints.some((h) => h.startsWith("A tolerance frame stands at it") && h.includes("0.05 | A")), got.hints.join());
  });
  check(`a frame far from ${name} changes nothing`, () => {
    const content = sheet(text, [], how);
    const [x, y] = content.texts.at(-1).at;
    const got = of(read(framed(content, x + end + 45, y)), text);
    assert.ok(got.offered, JSON.stringify(got));
  });
}
check("a frame in another direction is told too", () => {
  const content = sheet("Ø20", [], H);
  const [x, y] = content.texts.at(-1).at;
  assert.ok(!of(read(framed(content, x + 19 + 30, y + 20, { up: true })), "Ø20").offered);
});

const comment = (text, x0, y0, x1, y1) => ({ text, box: [[x0, y1], [x1, y1], [x1, y0], [x0, y0]] });
for (const [name, box, on] of [["on", [166, 286, 190, 301], true], ["beside", [195, 286, 215, 301], true], ["far from", [300, 200, 330, 215], false]]) check(`a comment ${name} a size`, () => {
  const content = { ...sheet("60"), comments: [comment("61", ...box)] };
  const got = read(content);
  assert.equal(of(got, "60").offered, !on);
  assert.equal(of(got, "60").hints.some((h) => h.includes("comment") && h.includes("61")), on);
  assert.ok(of(got, "120").offered, "the other sizes stay as they are");
  assert.ok(got.result.others.some((o) => o.why === "comment" && o.text === "61"));
});

check("a page full of texts gives a few hints for each size, and says how many more there are", () => {
  const content = sheet("60");
  for (let i = 0; i < 1600; i += 1) content.texts.push(put(i % 2 ? `W${i}` : `${i}.5`, 171 + (i % 9), 297 + (i % 7)));
  const start = performance.now();
  const { result } = read(content);
  const most = Math.max(...result.sizes.map((s) => s.hints.length));
  assert.ok(most <= 16, `${most} hints`);
  assert.ok(result.sizes.some((s) => s.hints.some((h) => /^And \d+ more texts stand near it/.test(h))));
  assert.ok(performance.now() - start < 15_000, `${performance.now() - start} ms`);
});

// Two units, one over the other, each with its tolerance.
function units(mm, inch) {
  const content = sheet("60");
  content.texts.pop();
  content.texts.push(put(mm, 160, 285), put(inch, 160, 297));
  return read(content);
}
for (const [mm, inch, same] of [["60 ±0.1", "2.362 ±.004", true], ["60 ±0.25", "2.362 ±.010", true], ["60 ±0.13", "2.362 ±.005", true], ["60 ±0.1", "2.362 ±.010", false], ["60 ±0.1", "2.362 ±.002", false], ["60 +0.1 -0.2", "2.362 +.008 -.004", false], ["60 ±0.1", "2.362", true]]) check(`${mm} over ${inch}`, () => {
  const { result, offered } = units(mm, inch);
  const [got] = result.sizes.filter((s) => s.value === 60);
  assert.ok(got.hints.some((h) => h.includes("the same size in inches")), got.hints.join());
  assert.equal(offered.some((d) => d.value === 60), same);
  assert.equal(got.hints.some((h) => h.startsWith("The tolerances of the two units are not the same")), !same);
});

// Points 5 of #23: a small size over its rounded inches, without brackets.
const over = (mm, inch, between) => {
  const content = sheet("60");
  content.texts.pop();
  content.texts.push(put(mm, 180, 283), put(inch, 180, 297));
  if (between) dimension(content, [170, 286], [170 + 0.8 * K, 286]);
  return read(content).result.sizes.filter((s) => !["120", "70"].includes(s.text));
};
for (const [mm, inch] of [["0.8", ".03"], ["0.4", ".02"]]) check(`${mm} over ${inch} is one size, and is asked about`, () => {
  const got = over(mm, inch);
  assert.deepEqual(got.map((s) => [s.value, s.points.length, s.look]), [[Number(mm), 2, true]]);
  assert.ok(got[0].hints.some((h) => h.includes("only when the inches are rounded")));
});
check("two numbers that are not the same in two units stay two", () => assert.equal(over("0.8", ".05").length, 2));
console.log(`frames, comments and two units are told at their size: ${count} checks ok`);
