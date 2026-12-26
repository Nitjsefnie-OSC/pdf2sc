// Nothing that stands beside a number is lost (#6): tolerances that stand apart, fits, limits, words, counts. Each
// case is a small made-up page with one length of 60 or one hole of Ø20 and other texts near it. What the reader
// cannot put into the size must be said, and such a size is never offered with "Confirm all that fit".
// Usage: node web/tests/kept.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

// By the address with the version that the modules use for each other (web/stamp.py): else `app` is there twice.
const version = (await readFile(resolve(process.argv[2], "proposals.js"), "utf8")).match(/work\.js(\?[^"]*)?"/)[1] ?? "";
const from = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href + version);
const { readPage } = await from("read.js");
const { mayConfirm, propose } = await from("proposals.js");
const { app, newWork } = await from("work.js");

const K = 72 / 25.4;
const PAGE = { width: 842, height: 595 };
const wide = (s, size) => [...s].reduce((n, c) => n + (c === " " || c === "." ? 0.278 : 0.56), 0) * size;
const put = (text, x, y, height = 10) => ({ text, at: [x, y], along: [1, 0], width: wide(text, height), height });
const arrow = ([x, y], [u, v]) => [[x, y], [x - 9 * u - 1.5 * v, y - 9 * v + 1.5 * u], [x - 9 * u + 1.5 * v, y - 9 * v - 1.5 * u]];
function dimension(out, a, b) {
  const long = Math.hypot(b[0] - a[0], b[1] - a[1]);
  const way = [(b[0] - a[0]) / long, (b[1] - a[1]) / long];
  out.lines.push([a, b, false]);
  out.fills.push(arrow(b, way), arrow(a, [-way[0], -way[1]]));
}

// A plate of 120 x 70 at 1:1. `near`: [text, right, down, size] from the first letter of the number.
function sheet(number, near = [], { hole = false, more = [] } = {}) {
  const out = { texts: [], lines: [], arcs: [], fills: [], pictures: 0, tooMuch: false };
  dimension(out, [100, 500], [100 + 120 * K, 500]);
  out.texts.push(put("120", 260, 497), put("DIMENSIONS IN MM", 500, 560));
  dimension(out, [60, 480], [60, 480 - 70 * K]);
  out.texts.push({ text: "70", at: [57, 390], along: [0, -1], width: 11, height: 10 });
  let [x, y] = [170, 297];
  if (hole) {
    const [cx, cy, r] = [400, 200, 10 * K];
    out.arcs.push({ centre: [cx, cy], radius: r, from: 0, sweep: 2 * Math.PI, ends: [[cx + r, cy], [cx + r, cy]], points: [], dash: false });
    out.fills.push(arrow([cx + r, cy], [-1, 0]));
    out.lines.push([[cx + r, cy], [500, cy], false]);
    [x, y] = [503, cy + 3.5];
  } else dimension(out, [100, 300], [100 + 60 * K, 300]);
  out.texts.push(put(number, x, y), ...near.map(([t, dx, dy, size]) => put(t, x + dx, y + dy, size)), ...more);
  return out;
}

// Reads a page and says what the list of the page would hold.
function read(content) {
  const result = readPage(content, PAGE);
  const work = newWork({ sha256: "0".repeat(64), kind: "pdf", pages: 1 }, 1, { ...PAGE, unit: "pt" });
  propose(work, result);
  const scale = { from: [0, 0], to: [120 * K, 0], distance: 120, text: "120" };
  work.drawing.scale ??= scale;
  app.work = work;
  return { result, work, offered: work.dimensions.filter((d) => mayConfirm(d, work.drawing)) };
}

let failed = 0;
function check(name, body) {
  try {
    body();
  } catch (e) {
    failed += 1;
    console.error(`${name}: ${e.message.split("\n").slice(0, 12).join("\n   ")}`);
  }
}

// [number, texts near it, what is expected]. `says`: what the hints or the name must hold. `together`: may be
// confirmed with the others.
const both = (t) => t && [t.upper, t.lower];
const L = { hole: false };
const H = { hole: true };
const CASES = [
  ["60", [], L, { value: 60, together: true }],
  ["Ø20", [], H, { value: 20, together: true }],
  // A tolerance that stands apart (review, 1).
  ["60", [["±0.1", 18, 0]], L, { value: 60, tolerance: [0.1, -0.1], says: /±0\.1/ }],
  ["60", [["±0.1", 0, 12, 7]], L, { value: 60, tolerance: [0.1, -0.1], says: /±0\.1/ }],
  ["60", [["+0.2", 21, -5, 8], ["-0.1", 21, 4, 8]], L, { value: 60, tolerance: [0.2, -0.1], says: /\+0\.2 -0\.1/ }],
  ["60", [["0", 24, -5, 8], ["-0.1", 24, 4, 8]], L, { value: 60, tolerance: [0, -0.1], says: /0 -0\.1/ }],
  ["60", [["+0.2/-0.1", 20, 0]], L, { value: 60, tolerance: [0.2, -0.1], says: /\+0\.2\/-0\.1/ }],
  ["Ø20", [["±0.05", 30, 0]], H, { value: 20, tolerance: [0.05, -0.05], says: /±0\.05/ }],
  ["60 ±0.1", [["±0.2", 60, 0]], L, { value: 60, tolerance: [0.1, -0.1], says: /±0\.2/ }],
  ["60", [["+0.2", 20, 0]], L, { value: 60, tolerance: null, says: /\+0\.2/ }],
  // A fit, a word, a count that stands apart.
  ["Ø20", [["H7", 27, 0]], H, { value: 20, says: /H7/ }],
  ["60", [["TYP", 20, 0]], L, { value: 60, says: /TYP/ }],
  ["60", [["MAX", 0, 11]], L, { value: 60, says: /MAX/ }],
  ["Ø20", [["4X", -22, 0]], { ...H, hole: true }, { value: 20, count: 4, says: /4X/ }],
  ["Ø20", [["4 PLACES", 0, 12]], H, { value: 20, count: 4, says: /4 PLACES/ }],
  ["Ø20", [["AFTER PLATING", 0, 11]], H, { value: 20, says: /AFTER PLATING/ }],
  ["60", [["REF", 18, 0]], L, { value: 60, says: /REF/ }],
  // What stands in the same text (review, 2, 4, 5).
  ["Ø20 H7", [], H, { value: 20, says: /H7/ }],
  ["Ø20 h7", [], H, { value: 20, says: /h7/, never: /H7/ }],
  ["Ø20 g6", [], H, { value: 20, says: /g6/, never: /G6/ }],
  ["60 MAX", [], L, { value: 60, says: /MAX/ }],
  ["60 MIN", [], L, { value: 60, says: /MIN/ }],
  ["60 TYP", [], L, { value: 60, says: /TYP/ }],
  ["60 BSC", [], L, { value: 60, says: /BSC/ }],
  ["Ø20 THRU", [], H, { value: 20, says: /THRU/, together: true }],
  ["Ø20 B.C.", [], H, { value: 20, says: /B\.C\./ }],
  ["Ø20 EQ SP", [], H, { value: 20, says: /EQ SP/ }],
  ["2X Ø20 4 PLACES", [], H, { value: 20, says: /4/ }],
  // Two numbers and an x (review, 6).
  ["10 x 60", [], L, { value: 60, count: 10, says: /10 by 60/, other: "10" }],
  ["4x Ø20", [], H, { value: 20, count: 4, together: true }],
  // Units and signs that would change the meaning.
  ["60 ±0.1 mm", [], L, { value: 60, tolerance: [0.1, -0.1], together: true }],
  ["60 [9.99]", [], L, { value: 60, says: /9\.99/ }],
  ["60 [2.362]", [], L, { value: 60, says: /2\.362/, together: true }],
  ["□60", [], L, { value: 60, says: /square/ }],
  ["60*", [], L, { value: 60, says: /\*/ }],
  ["A-60", [], L, { value: null, says: /A-60/ }],
  ["60", [["M6", 18, 0]], L, { value: 60, more: 1, together: true }],
  ["R10", [], H, { value: 10, together: true }],
  ["Ø20 MM STOCK", [], H, { value: 20, says: /STOCK/ }],
  ["60 +0.1", [], L, { value: 60, says: /\+0\.1/ }],
  ["1,250 ±0.1", [], L, { value: null, says: /±0\.1/ }],
];
for (const [number, near, how, want] of CASES) {
  check([number, ...near.map(([t]) => t)].join(" & "), () => {
    const { result, work, offered } = read(sheet(number, near, how));
    const at = how.hole ? [503, 200] : [170, 297];
    const own = work.dimensions.filter((d, i) => Math.hypot(result.sizes[i].at[0] - at[0], result.sizes[i].at[1] - at[1]) < 60);
    assert.equal(own.length, 1 + (want.more ?? 0), `one size, not ${own.map((d) => d.text).join(", ") || "none"}`);
    const [d] = own;
    const words = [d.name ?? "", ...(app.reading.hints.get(d.id) ?? [])].join(" | ");
    assert.equal(d.value, want.value, "value");
    assert.deepEqual(both(d.tolerance), want.tolerance ?? null, "tolerance");
    assert.equal(d.count, want.count ?? (/^2X/.test(number) ? 2 : 1), "count");
    if (want.says) assert.match(words, want.says);
    if (want.never) assert.doesNotMatch(words, want.never);
    if (want.other) assert.ok(d.other_readings.includes(want.other), `other readings: ${d.other_readings}`);
    assert.equal(offered.includes(d), Boolean(want.together), `offered with the others: ${offered.includes(d)}`);
  });
}

check("a tolerance between two sizes belongs to neither by itself", () => {
  const page = sheet("60", [["±0.1", 18, 0]], { more: [put("33", 170 + 48, 297)] });
  const { work, offered, result } = read(page);
  assert.ok(work.dimensions.filter((d) => d.value === 60 || d.value === 33).every((d) => d.tolerance === null && /±0\.1/.test(app.reading.hints.get(d.id).join())), "both say it");
  assert.ok(!offered.some((d) => d.value === 60));
  assert.ok(result.others.some((o) => o.text === "±0.1"));
});
check("a tolerance far from any size has a place of its own in the list", () => {
  const { result, offered } = read(sheet("60", [], { more: [put("±0.4", 650, 100)] }));
  assert.deepEqual(result.others.filter((o) => o.why === "tolerance").map((o) => o.text), ["±0.4"]);
  assert.equal(offered.length, 3);
});
check("the limits of a depth do not become those of the hole", () => {
  const { work } = read(sheet("Ø20 ↧ 30", [["+0.5", 44, -5, 8], ["-0.1", 44, 4, 8]], H));
  const [hole, depth] = [work.dimensions.find((d) => d.kind === "diameter"), work.dimensions.find((d) => d.about === "depth")];
  assert.equal(hole.tolerance, null);
  assert.match(depth.text, /30.*\+0\.5 -0\.1/);
});
check("a word at the edge of the sheet still belongs to the size beside it", () => {
  const page = sheet("60");
  dimension(page, [100, 12], [100 + 90 * K, 12]);
  page.texts.push(put("90", 200, 9), put("TYP", 220, 9));
  const { work, offered } = read(page);
  const d = work.dimensions.find((x) => x.value === 90);
  assert.match([d.name, ...app.reading.hints.get(d.id)].join(), /TYP/);
  assert.ok(!offered.includes(d));
});
check("two limits behind a number are not written into it", () => {
  const { work } = read(sheet("60", [["60.10", 13, -5, 10], ["59.90", 13, 6, 10]], L));
  assert.ok(!work.dimensions.some((d) => d.value > 6000), work.dimensions.map((d) => d.text).join());
});
check("a size at a line in a corner of the sheet is not hidden with its edge", () => {
  const page = sheet("60");
  dimension(page, [100, 12], [100 + 90 * K, 12]);
  page.texts.push(put("90", 200, 9));
  const { work } = read(page);
  assert.ok(work.dimensions.some((d) => d.value === 90), "90 is in the list");
});
check("a hole whose sign stands among other words is in the list, also without a line", () => {
  const { work } = read(sheet("60", [], { more: [put("BORE Ø33 (PART B)", 600, 100)] }));
  assert.ok(work.dimensions.some((d) => d.value === 33 && !d.points.length));
});
check("a dimension line without a number that can be read is told", () => {
  const { result } = read(sheet("W60"));
  assert.equal(result.others.filter((o) => o.why === "line").length, 1);
  assert.ok(result.tell.some((t) => /1 line with two arrows has no number/.test(t)));
  assert.equal(read(sheet("60")).result.others.filter((o) => o.why === "line").length, 0);
});
check("general tolerances are told", () => {
  const { result } = read(sheet("60", [], { more: [put("GENERAL TOLERANCES ±0.3", 500, 540)] }));
  assert.ok(result.tell.some((t) => /GENERAL TOLERANCES ±0\.3/.test(t)), JSON.stringify(result.tell));
});
check("what lies in a picture or in a comment is told", () => {
  const page = { ...sheet("60"), pictures: 0.2, comments: [{ text: "make it 61", box: [[1, 1], [9, 1], [9, 9], [1, 9]] }] };
  const { result } = read(page);
  assert.ok(result.tell.some((t) => /picture/.test(t)) && result.others.some((o) => o.why === "comment" && o.text === "make it 61"));
});
check("a circle where a length stands is not renamed in silence", () => {
  const { work, offered } = read(sheet("20", [], H));
  const d = work.dimensions.find((x) => x.value === 20);
  assert.ok(d && !offered.includes(d), "the sign is a guess");
});

if (failed) {
  console.error(`${failed} of ${CASES.length + 11} failed`);
  process.exit(1);
}
console.log("nothing beside a number is lost: ok");
