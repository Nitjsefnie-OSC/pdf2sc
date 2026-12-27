// Fractions and a single 1 on a scan (#83), and a number that reads differently from the other side (#77): a free sheet
// of a US Navy book, and small sheets that are drawn here. Nothing here may lose its mark.
// Usage: node web/tests/scan-fractions.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { painter, readScan, recognizer, sheetOf } from "./scan-hands.mjs";

const load = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href);
const { lookAt } = await load("scan-doubt.js");
const { firstUnit, ownOf, why } = await load("unit.js");
const recognize = await recognizer();
const { paint, file, end } = await painter("scan-fractions");
const DPI = 200;
const read = (pic, dpi) => readScan(pic, { width: (pic.w * 72) / dpi, height: (pic.h * 72) / dpi, unit: "pt" }, recognize, 0);
const drawn = async (name, what) => read(await paint(await file(`${name}.pdf`, sheetOf(what)), "pdf", DPI), DPI);
const lengths = (got) => got.sizes.filter((s) => s.kind === "length");
const values = (got) => lengths(got).map((s) => s.value).sort((a, b) => a - b);
const missing = (got) => got.others.filter((o) => o.why === "line").length;
const shown = (got) => JSON.stringify(got.sizes.map((s) => [s.text, s.hints]));
const problems = [];
const check = async (name, body) => {
  try {
    await body();
    console.log(`${name}: ok`);
  } catch (e) {
    problems.push(name);
    console.log(`FAILED ${name}: ${e.message}`);
  }
};
const INCH = 25.4 * 1.5; // of the paper for an inch of the part

try {
  await check("a sheet of a US Navy book, all in fractions", async () => {
    const got = read(await paint(new URL("../../tests/public/navy-step.png", import.meta.url).pathname, "png"), 300);
    assert.deepEqual(values(got), [0.875, 1, 1.375, 1.5, 2.125]);
    assert.ok(got.sizes.every((s) => s.look && s.scan && s.sure < 0.8), "each one has its mark");
    const mixed = got.sizes.find((s) => s.value === 1.375);
    assert.equal(mixed.text, "1 3/8");
    assert.equal(mixed.others[0], "13/8");
    assert.ok(mixed.doubt, "nobody has said yes");
    const one = got.sizes.find((s) => s.value === 1);
    assert.ok(one.doubt && one.hints.some((t) => /single stroke/.test(t)), one.hints.join(" "));
    assert.deepEqual([one, mixed].map((s) => s.points.length), [2, 2], "both stand at their lines");
    // The left arrow of 1 1/2 is too small to be found: then the row says that it has no line.
    assert.ok(got.sizes.every((s) => s.points.length === 2 || s.hints.some((t) => /Not joined/.test(t))));
    // The unit, and why; a press on the other one wins.
    assert.deepEqual([got.unit, ownOf(got), firstUnit(got)], [null, "inch", { unit: "inch", unit_from: "drawing" }]);
    const said = why({ unit: "inch", unit_from: "drawing" }, got);
    assert.deepEqual([said.text, said.check], ["The sizes are fractions, so it is in inches. Please check.", true]);
    assert.equal(firstUnit(got, { unit: "mm", unit_from: "person" }).unit, "mm");
    assert.equal(why({ unit: "mm", unit_from: "person" }, got).text, "You chose it. The sizes are fractions, as on a drawing in inches, please check.");
  });

  await check("the scale decides between 1 3/8 and 13/8", async () => {
    for (const [long, text, other] of [[1.375, "1 3/8", "13/8"], [1.625, "13/8", "1 3/8"]]) {
      const got = await drawn("decides", { level: [[4, "4"], [3.5, "3.50"], [2.25, "2.25"], [long, "13/8"]], scale: INCH });
      const s = lengths(got).find((x) => /\/8/.test(x.text));
      assert.deepEqual([s?.text, s?.value], [text, long], shown(got));
      assert.ok(!s.hints.some((t) => /can say/.test(t)), "the line has said it");
      assert.ok(s.others.includes(other), `${other} is offered`);
      assert.ok(s.look && s.sure < 0.8, "it keeps the mark of a scan");
    }
  });

  await check("without a scale both are said, and a proper fraction stays", async () => {
    const got = await drawn("both", { level: [[3, "13/8"]], upright: [[2, "11/16"]], scale: INCH });
    const [a, b] = ["1 3/8", "11/16"].map((t) => got.sizes.find((s) => s.text === t));
    assert.ok(a?.doubt && a.hints.some((t) => /1 3\/8 or 13\/8/.test(t)), shown(got));
    assert.ok(b && !b.others.includes("1 1/16"), `11/16 is no 1 1/16: ${shown(got)}`);
  });

  await check("the unit from fractions", async () => {
    const FRACTIONS = [[3, "3/4"], [2.5, "5/8"], [2, "2"]];
    assert.equal(ownOf(await drawn("three", { level: FRACTIONS, scale: INCH })), "inch");
    assert.equal(ownOf(await drawn("named", { level: FRACTIONS, scale: INCH, words: [[560, 40, 14, "ALL DIMENSIONS IN MM"]] })), "mm", "what the sheet names wins");
    assert.equal(ownOf(await drawn("one", { level: [[3, "3/4"], [2.5, "25"], [2, "20"]], scale: INCH })), null, "one fraction says nothing");
  });

  await check("a single 1", async () => {
    const SIZES = [[60, "60"], [45, "45"], [40, "I"]]; // a plain stroke, as a 1 in many hands
    const got = await drawn("one-in-a-gap", { level: SIZES, gap: true, scale: 1.5 });
    assert.deepEqual(values(got), [1, 45, 60], shown(got));
    assert.ok(got.sizes.find((s) => s.value === 1).doubt);
    // Without arrows nobody knows that it is a size: the place is told, and no 1 is made up.
    const bare = await drawn("no-arrows", { level: SIZES, gap: true, bare: true, scale: 1.5 });
    assert.ok(!values(bare).includes(1), shown(bare));
    assert.ok(missing(bare) >= 1, "the line without a number is told");
    // The same on an upright line, askew by a hair as each scan is: the place that is told is as long as the line.
    const upright = { level: SIZES.slice(0, 2), upright: [[40, "I"]], gap: true, scale: 1.5 };
    assert.deepEqual(values(await drawn("upright", upright)), [1, 45, 60]);
    const told = (await drawn("upright-bare", { ...upright, bare: true })).others.filter((o) => o.why === "line").map(({ box }) => [0, 1].map((k) => Math.max(...box.map((p) => p[k])) - Math.min(...box.map((p) => p[k]))));
    assert.ok(told.some(([w, h]) => w < 12 && h > 150), JSON.stringify(told));
    // A stroke beside a line is no number.
    const beside = await drawn("beside", { level: [60, 45], words: [[500, 300, 14, "I"]], scale: 1.5 });
    assert.deepEqual([values(beside), missing(beside)], [[45, 60], 0]);
  });

  await check("what the other side says is a button (#77)", async () => {
    const size = { kind: "length", text: "99", value: 99, fits: false, points: [[0, 0], [66.25, 0]], hints: [], others: [], sure: 0.7 };
    const row = { text: "99", doubts: [], notes: ["Read from the other side it says 66"], flipped: "66" };
    const at = { slip: 1, unit: "mm" };
    const s = lookAt(size, [row], { ...at, perPoint: 1 });
    assert.equal(s.others[0], "66", s.others.join());
    assert.match(s.hints.join(" "), /66 would fit|66 or .* would fit/);
    assert.ok(lookAt(size, [row], { ...at, perPoint: 10 }).others.includes("66"), "also when it does not fit");
    assert.ok(!lookAt(size, [{ ...row, flipped: "8/ |" }], { ...at, perPoint: 10 }).others.some((t) => t.includes("/")), "but only a number");
  });
} finally {
  await end();
}
if (problems.length) {
  console.error(`${problems.length} failed`);
  process.exit(1);
}
process.exit(0); // the core keeps a handle open
