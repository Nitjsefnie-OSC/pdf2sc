// A size that a picture says in two units (#163): when the two agree it is sure, when one is unreadable the other gives it, and
// when they differ both are shown. By hand from 1 inch = 25.4 mm. Also: a corner, a half arrow and a round that a letter or a
// leader touches. All made up. Usage: node web/tests/two-units.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdtempSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const load = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href);
const { inTwoUnits, shortest, twoIn } = await load("scan-two.js");
const { UNKNOWN } = await load("scan-letters.js");
const { closed } = await load("scan-exact.js");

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
  const row = rowOf("2x Ø6 [0.236in]");
  assert.deepEqual([row.text, row.doubts, row.notes], ["2X Ø6 [0.236in]", [], []]);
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
