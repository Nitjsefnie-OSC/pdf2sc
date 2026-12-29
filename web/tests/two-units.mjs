// A size that a picture says in two units (#163): when the two agree it is sure, when one is unreadable the other gives it, and
// when they differ both are shown. By hand from 1 inch = 25.4 mm. Also: a corner, a half arrow and a round that a letter or a
// leader touches; a shaded view that is left out is told, and a scan is read as before. All made up. Usage: node web/tests/two-units.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import { inflateSync } from "node:zlib";
import { readScan, recognizer } from "./scan-hands.mjs";

const load = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href);
const { inTwoUnits, shortest, twoIn } = await load("scan-two.js");
const { UNKNOWN } = await load("scan-letters.js");
const { closed } = await load("scan-exact.js");
const { LEFT_OUT, withoutShade } = await load("scan-shade.js");

const stateOf = (text) => twoIn(text)?.state ?? null;
const rowOf = (text) => inTwoUnits([{ text, doubts: [{ digit: 0 }], notes: [] }])[0];
let failed = 0;
const check = (name, body) => {
  try {
    body();
    console.log(`${name}: ok`);
  } catch (e) {
    failed += 1;
    console.log(`FAILED ${name}: ${e.message}`);
  }
};

check("two units that agree, within what is shown", () => {
  for (const text of ["40 [1.575in]", "Ø8 [0.315in]", "6 [.236in]", "2X Ø6 [0.236in]", "1.575 [40mm]", "40 (1.575in)", "14 [0.551in]"]) assert.equal(stateOf(text), "agree", text);
  const [row] = inTwoUnits([{ text: "2x Ø6 [0.236in]", doubts: [{ digit: 0 }, { digit: 1 }, { digit: 3 }], notes: [] }]);
  // How many times it counts, the inches do not say.
  assert.deepEqual([row.text, row.doubts, row.notes], ["2X Ø6 [0.236in]", [{ digit: 0 }], []]);
});

check("a rough second number proves nothing: another first one would agree too", () => {
  // What stands on the sheet, and what a misread digit makes of it. By hand: 0.50 in is 12.57 to 12.83 mm and more, 2.7 in 66 to 70.
  for (const text of ["12.6 [0.50in]", "12.8 [0.50in]", "68 [2.7in]", "69 [2.7in]", "12.65 [0.498in]"]) {
    const [row] = inTwoUnits([{ text, doubts: [{ digit: 1, others: ["8"] }, { digit: 5, others: [] }], notes: [] }]);
    assert.equal(row.two.state, "near", text);
    assert.deepEqual([row.text, row.doubts], [text, [{ digit: 1, others: ["8"] }]], "the number and its doubt stay");
    assert.match(row.notes.join(), /inches beside it would also fit another number than/);
  }
  assert.equal(stateOf("12.7 [0.500in]"), "agree");
});

check("a first number with a tolerance or a fit stays as it is", () => {
  for (const text of ["40±0.1 [1.575in]", "40±0.1 [1.6in]", "8H7 [0.315in]", "2X Ø8H7 [0.315in]", "40+0.1/-0.2 [1.575in]"]) {
    const row = rowOf(text);
    assert.deepEqual([row.text, row.doubts, row.notes, row.two], [text, [{ digit: 0 }], [], undefined]);
  }
});

check("the i of in as a 1, and an n that a line has taken away", () => {
  for (const text of ["40 [1.5751n]", `40 [1.575${UNKNOWN}n]`, "40 1.575in]", `14 [0.551${UNKNOWN} ]`, "14 0.5511 ]"]) assert.equal(stateOf(text), "agree", text);
  // Without an agreement the lost end proves nothing.
  assert.notEqual(stateOf("15 0.5511 ]"), "agree");
});

check("one that cannot be read comes from the other", () => {
  const row = rowOf(`${UNKNOWN}0 [1.575in]`);
  assert.equal(row.two.state, "main");
  assert.equal(row.text, "40 [1.575in]");
  assert.match(row.notes[0], /^The first number cannot be read\. 40 comes from the 1\.575 inches beside it$/);
  assert.equal(rowOf(`40 [1.${UNKNOWN}75in]`).two.state, "other");
  assert.equal(rowOf(`40 [1.${UNKNOWN}75in]`).text, "40");
  // A second number that lost its last digit is off by more than a hundredth: it proves nothing.
  assert.equal(stateOf("6 [0.2in]"), "other");
});

check("two that differ are both shown", () => {
  const row = rowOf("46 [1.575in]");
  assert.deepEqual([row.two.state, row.two.said, row.text], ["differ", "40", "46"]);
  assert.match(row.notes[0], /^The two units do not say the same: 1\.575 inches are 40, not 46$/);
});

check("what is no size in two units stays as it is", () => {
  for (const text of ["40", "R15", "THIRD ANGLE PROJECTION.", "2.500in [63.5mm]", "[A]"]) assert.equal(stateOf(text), null, text);
});

check("the shortest number that rounds to the other unit", () => {
  assert.equal(shortest(0.787 * 25.4, 0.0005 * 25.4), "20");
  assert.equal(shortest(0.413 * 25.4, 0.0005 * 25.4), "10.5");
});

// A picture of tests/shots, as files.mjs writes it: one block of rows without a filter.
const bytes = readFileSync(new URL("../../tests/shots/shelf-bracket-100.png", import.meta.url));
const [w, h] = [16, 20].map((at) => bytes.readUInt32BE(at));
const rows = inflateSync(bytes.subarray(41, 41 + bytes.readUInt32BE(33)));
const shot = { w, h, g: Uint8Array.from({ length: w * h }, (_, i) => rows[i + Math.floor(i / w) + 1]) };
const recognize = await recognizer();
const read = (pic, unit) => readScan(pic, { width: w, height: h, unit }, recognize, 0);

check("a shaded view that is left out is told, beside the part too", () => {
  const { state, lost, tell } = read(shot, "px");
  assert.equal(state, "read");
  assert.ok(lost.includes(LEFT_OUT) && tell.includes(LEFT_OUT), JSON.stringify([lost, tell]));
  const without = read(withoutShade(shot), "px");
  assert.ok(without.state === "read" && !without.tell.includes(LEFT_OUT), "nothing is said when there is none");
});

check("a scan in a PDF is read as before, not in two units", () => {
  const { state, sizes } = read(shot, "pt");
  assert.ok(state === "read" && sizes.length > 5);
  assert.ok(sizes.every(({ two, look }) => !two && look), JSON.stringify(sizes.map(({ text, two }) => [text, two])));
});

// A half circle in ink of three pixels, and lines on from both its ends.
const [W, H, MIDDLE, R] = [200, 200, [100, 100], 60];
const g = new Uint8ClampedArray(W * H).fill(255);
for (let y = 0; y < H; y += 1) for (let x = 0; x < W; x += 1) {
  const off = Math.abs(Math.hypot(x - MIDDLE[0], y - MIDDLE[1]) - R);
  if ((y <= 100 && off < 1.5) || (y > 100 && y < 180 && Math.abs(Math.abs(x - 100) - R) < 1.5)) g[y * W + x] = 0;
}
const piece = (from, sweep) => ({ centre: [...MIDDLE], radius: R, from, sweep, dash: false });

check("a round goes on as far as there is ink on it", () => {
  const [one, ...more] = closed({ w: W, h: H, g }, [piece(-1.6, 1.5), piece(-3.1, 1.2)]);
  assert.deepEqual(more, [], "its other piece is a part of it");
  assert.ok(Math.abs(one.sweep - Math.PI) < 0.5, `${one.sweep}`);
  assert.ok(Math.abs(one.from + Math.PI) < 0.25, `${one.from}`);
  const small = piece(-0.8, 0.5);
  assert.deepEqual(closed({ w: W, h: H, g }, [small]), [small], "a small piece proves no circle");
});

check("tests/shots/truth.json is what the script draws", () => {
  const out = mkdtempSync(join(tmpdir(), "shots-"));
  try {
    const done = spawnSync("python3", ["-B", fileURLToPath(new URL("../../tests/shots/make.py", import.meta.url)), out], { encoding: "utf8" });
    assert.equal(done.status, 0, done.stderr);
    assert.equal(readFileSync(join(out, "truth.json"), "utf8"), readFileSync(new URL("../../tests/shots/truth.json", import.meta.url), "utf8"));
  } finally {
    rmSync(out, { recursive: true });
  }
});

if (failed) process.exit(1);
