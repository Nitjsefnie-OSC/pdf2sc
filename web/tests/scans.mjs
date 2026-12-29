// Measures the reader of scans (#4, #5, #6) on pictures whose true sizes are known: the drawings of tests/drawings,
// painted by the built page itself in headless Chrome and made worse (scan-worse.mjs), and two scans of a book of the
// US Navy (tests/scans). It fails when a size comes without a mark, or when the numbers get worse than in KNOWN.
// When a sheet does not prove which way is up, the reader asks, and here it gets the answer: "asked" counts these.
// Usage: node web/tests/scans.mjs <built page> <folder> <chrome> <number of the kind, or "public"> [-v]
// Original code, no packages.

import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { painter, readScan, recognizer } from "./scan-hands.mjs";
import { circle } from "../page/geometry.js";
import { add, count, HEAD, row, zero } from "./scan-count.mjs";
import { KINDS, placeOn } from "./scan-worse.mjs";

const verbose = process.argv.includes("-v");
const which = process.argv[5];
// At least so many right, at most so many wrong without a doubt of their own, at least so many sheets with the unit that
// they name: a little below what was measured.
const KNOWN = [[130, 0, 17], [128, 0, 17], [129, 0, 17], [127, 0, 17], [118, 0, 17], [115, 0, 17], [120, 0, 17], [120, 0, 17], [106, 0, 17], [129, 0, 17], [129, 0, 17], [129, 0, 17], [114, 0, 17], [110, 0, 17]];
const PUBLIC = { clevis: [0, 0], pivot: [4, 0] };

const recognize = await recognizer();
const { paint, end } = await painter();
const clear = [0, 1, 9, 10, 11].includes(Number(which)); // where a circle is drawn as a whole
const lines = [];
let slow = 0;
let asked = 0;
// Is there ink at this place of the page, or beside it?
const inked = ({ w, h, g }, dpi, [x, y]) => {
  const [px, py] = [x, y].map((v) => Math.round((v * dpi) / 72));
  for (let i = -2; i <= 2; i += 1) for (let k = -2; k <= 2; k += 1) if (px + i >= 0 && px + i < w && py + k >= 0 && py + k < h && g[(py + k) * w + px + i] < 170) return true;
  return false;
};
// The other holes that a count means stand where a circle is drawn, also on a sheet that lies on its side.
let holes = 0;
let units = 0;
function rings(name, sizes, pic, dpi) {
  for (const s of sizes.filter((x) => x.alike?.length)) {
    const { radius } = circle(...s.points);
    for (const [x, y] of s.alike) {
      const hit = Array.from({ length: 24 }, (_, i) => inked(pic, dpi, [x + radius * Math.cos(i * 0.2618), y + radius * Math.sin(i * 0.2618)])).filter(Boolean).length;
      assert.ok(hit >= 20, `${name}: no circle at ${x}, ${y}, which ${s.count}x ${s.text} means`);
      holes += 1;
    }
  }
}
function measure(name, sizes, pic, dpi, at, near, upright = 0, unit = null) {
  const start = performance.now();
  const page = { width: (pic.w * 72) / dpi, height: (pic.h * 72) / dpi, unit: "pt" };
  let got = readScan(pic, page, recognize);
  if (got.state === "way") {
    asked += 1;
    assert.equal(got.sizes.length, 0, `${name}: no size before it is known which way is up`);
    got = readScan(pic, page, recognize, upright);
  }
  slow = Math.max(slow, performance.now() - start);
  assert.equal(((Math.round(-got.turn / 90) % 4) + 4) % 4, upright, `${name}: read upright`);
  assert.ok(got.sizes.every((s) => s.crop?.w > 0), `${name}: a piece of the picture for each size`);
  if (clear) rings(name, got.sizes, pic, dpi);
  // A sheet that names its unit has it in the title block or in a note (#84).
  assert.ok(!unit || !got.unit || got.unit === unit, `${name}: the unit is ${unit}, and the scan says ${got.unit}`);
  if (unit && got.unit) units += 1;
  else if (unit) lines.push(`  ${name}: the unit is ${unit}, and the scan says none`);
  // Where each size stands in both units, the scan says which of them it took.
  const n = count(got.unit === "inch" ? sizes.map((t) => ({ ...t, value: t.inch ?? t.value })) : sizes, got, at, near, (s) => lines.push(`  ${name}: ${s}`));
  assert.equal(n.silent, 0, `${name}: a size without a mark`);
  return n;
}

try {
  if (which === "public") {
    const truth = JSON.parse(await readFile(new URL("../../tests/scans/truth.json", import.meta.url), "utf8"));
    for (const [name, { dpi, sizes }] of Object.entries(truth)) {
      const pic = await paint(new URL(`../../tests/scans/${name}.png`, import.meta.url).pathname, "png");
      const n = measure(name, sizes, pic, dpi, ([x, y]) => [(x * 72) / dpi, (y * 72) / dpi], 18);
      console.log(row(`${name} (US Navy)`, n));
      const [right, bare] = PUBLIC[name];
      assert.ok(n.right + n.rightDoubt >= right && n.wrongBare <= bare, `${name}: worse than before`);
    }
  } else {
    const [name, dpi, make] = KINDS[which];
    const truth = JSON.parse(await readFile(new URL("../../tests/drawings/truth.json", import.meta.url), "utf8"));
    const files = (await readdir(new URL("../../tests/drawings/", import.meta.url))).filter((f) => f.endsWith(".pdf")).sort();
    let all = zero();
    for (const file of files) {
      const pic = make(await paint(new URL(`../../tests/drawings/${file}`, import.meta.url).pathname, "pdf", dpi), dpi);
      all = add(all, measure(file, truth[file.replace(".pdf", "")].sizes, pic, dpi, placeOn(KINDS[which], (pic.w * 72) / dpi, (pic.h * 72) / dpi), 16, (Number(KINDS[which][3]) || 0) >= 90 ? KINDS[which][3] / 90 : 0, truth[file.replace(".pdf", "")].scale[1]));
    }
    if (clear) assert.ok(holes >= 10, `only ${holes} holes are known by a count`);
    if (which === "0") console.log(HEAD);
    console.log(row(name, all));
    const [right, bare, named] = KNOWN[which];
    assert.ok(all.right + all.rightDoubt >= right && all.wrongBare <= bare, `${name}: worse than before`);
    assert.ok(units >= named, `${name}: only ${units} units are read`);
  }
  console.log(`scans ${which}: ok, ${units} units, asked which way is up ${asked} times, the slowest took ${Math.round(slow)} ms`);
} finally {
  if (verbose) console.log(lines.join("\n"));
  await end();
}
process.exit(process.exitCode ?? 0); // the core keeps a handle open
