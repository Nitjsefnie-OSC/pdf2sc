// Two limits above each other whose size stands on the line of the lower or of the upper one (#61): .500 -.001 with +.002
// right above the end. The tolerance is read as when the size stands between them, in one text or in pieces, and what could
// belong to two sizes is never taken without a mark. The pages are made up (sheet.mjs). Original code, no packages.
// Usage: node web/tests/level.mjs <built page>

import assert from "node:assert/strict";
import { H, K, L, dimension, put, read, sheet } from "./sheet.mjs";

const wide = (t, size = 10) => put(t, 0, 0, size).width;
// The size and its two limits: `at` is the row of the size. `pieces`: how the row with the size comes out of the file.
function texts(number, [up, down], at, { pieces = "one", small = 10, room = 3, behind = "", row = 1.1 } = {}) {
  const [x, end] = [0, wide(number) + room];
  const step = row * small;
  const [above, below] = { middle: [-step / 2, step / 2], lower: [-step, 0], upper: [0, step] }[at];
  const own = { middle: null, lower: down, upper: up }[at];
  const tail = behind && [behind, end + Math.max(wide(up, small), wide(down, small)) + 3, 0];
  if (!own || pieces !== "one" || small !== 10) return [number, [[up, end, above, small], [down, end, below, small], ...(tail ? [tail] : [])]];
  const other = at === "lower" ? [up, end, above] : [down, end, below];
  return [[number, own, behind].filter(Boolean).join(" "), [[other[0], x + wide(`${number} `), other[2], small]]];
}
const of = (got, kind) => got.result.sizes.filter((s) => s.kind === kind && !["120", "70"].includes(s.text));
const tol = (s) => s.tolerance && [s.tolerance.upper, s.tolerance.lower];

for (const at of ["middle", "lower", "upper"]) for (const how of [{}, { pieces: "many" }, { pieces: "many", room: 6 }, { pieces: "many", room: 10 }, { pieces: "many", small: 8 }, { pieces: "many", small: 7, row: 1.3 }]) {
  const what = `the size ${at}, ${JSON.stringify(how)}`;
  for (const [up, down, a, b] of [["+0.02", "-0.01", 0.02, -0.01], ["0", "-0.03", 0, -0.03], ["0.00", "-0.03", 0, -0.03], ["+0.05", "0", 0.05, 0], ["+0.05", "+0.02", 0.05, 0.02]]) {
    const [n, near] = texts("60", [up, down], at, how);
    const got = read(sheet(n, near, L));
    const list = of(got, "length");
    assert.equal(list.length, 1, `${what}: ${up} ${down} is one size, and no 0 is a size of its own: ${list.map((s) => s.text)}`);
    assert.deepEqual([list[0].value, tol(list[0]), list[0].look, list[0].fits], [60, [a, b], false, true], `${what}: 60 ${up} ${down}`);
    assert.ok(got.offered.some((d) => d.value === 60), `${what}: offered`);
  }
  for (const [n, more] of [["Ø20", {}], ["2X Ø20", { count: 2 }], ["Ø20", { behind: "THRU" }], ["Ø20", { behind: "↧12", depth: "↧12" }]]) {
    const [all, near] = texts(n, ["+0.02", "-0.01"], at, { ...how, behind: more.behind });
    const got = read(sheet(all, near, H));
    const [s, ...others] = of(got, "diameter");
    assert.deepEqual([s?.value, s && tol(s), s?.count, others.length], [20, [0.02, -0.01], more.count ?? 1, 0], `${what}: ${n} ${more.behind ?? ""}`);
    if (more.depth) assert.equal(of(got, "note")[0]?.text, more.depth, what);
    if (more.behind === "THRU") assert.equal(s.words, "THRU", what);
    if (!more.count) assert.equal(s.look, false, `${what}: ${n} ${more.behind ?? ""}`); // the made-up page has one circle, not two
  }
  // The sign for a depth stands before the number.
  const [n, near] = texts("↧12", ["0", "-0.03"], at, how);
  const notes = of(read(sheet("Ø20", [[n, 0, 26], ...near.map(([t, dx, dy, size]) => [t, dx, dy + 26, size])], H)), "note");
  assert.deepEqual(notes.map((s) => [s.about, s.text.replace(/\s/g, "")]), [["depth", "↧12,0-0.03"]], `${what}: a depth`);
}

// What can belong to two sizes, or is something else, is not taken without a word.
const asks = (content, value, what) => {
  const got = read(content);
  const s = got.result.sizes.find((o) => o.value === value);
  assert.ok(s?.look && !got.offered.some((d) => d.value === value), `${what}: ${JSON.stringify(s)}`);
};
// Two sizes in two rows, each with one limit of its own.
const rows = () => {
  const c = sheet("60 -0.1", [], L);
  dimension(c, [100, 288], [100 + 50 * K, 288]);
  c.texts.push(put("50 +0.2", 170, 285));
  return c;
};
asks(rows(), 60, "two rows with one limit each, the lower one");
asks(rows(), 50, "two rows with one limit each, the upper one");
const apart = () => {
  const c = sheet("60", [["-0.1", 14.5, 0], ["50", 0, -12], ["+0.2", 14.5, -12]], L);
  dimension(c, [100, 288], [100 + 50 * K, 288]);
  return c;
};
asks(apart(), 60, "the same in pieces, the lower one");
asks(apart(), 50, "the same in pieces, the upper one");
asks(sheet("60 -0.1", [], L), 60, "one limit alone");
asks(sheet("60 -0.1", [["+0.2", 60, -11]], L), 60, "a limit that stands farther to the right");
asks(sheet("60 -0.1", [["+0.2", 14, -11], ["+0.3", 14, 11]], L), 60, "three rows");
asks(sheet("60 +0.2 -0.1", [["+0.3", 14, -11]], L), 60, "a third limit above two in one row");
// A 0 above a limit that is not taken is still no size.
{
  const got = read(sheet("60 A -0.1", [["0.00", 24, -11, 6]], L));
  assert.ok(!got.result.sizes.some((s) => s.text === "0.00"), "a 0 above a limit");
  assert.ok(got.result.sizes.find((s) => s.value === 60 || /60/.test(s.words ?? "")).look);
}
// A range and a fraction stay what they are.
for (const t of ["60-32", "60 -40", "60 1/2"]) assert.ok(!read(sheet(t, [["+0.2", 14, -11]], L)).result.sizes.some((s) => s.tolerance && !s.look), t);
console.log("Limits with their size on one of the two rows: all as they should be.");
