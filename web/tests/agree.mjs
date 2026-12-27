// A note and a title block that both give a general tolerance (#96): when they say the same for each size of the sheet, nothing
// is asked, whatever else stands in the block. As soon as one size gets two values, the page asks as before. A line about how
// rough a surface may be limits no length. The sheets are made up (blocks.mjs). Original code, no packages.
// Usage: node web/tests/agree.mjs <built page>

import assert from "node:assert/strict";
import { at, check, done, general, page, rules, usual } from "./blocks.mjs";
import { from, put } from "./sheet.mjs";

const { toleranceOf } = await from("general.js");
const T = (words, y, x = 480) => [words, x, y];
const NOTE = T("TOLERANCES ARE ±.003 UNLESS OTHERWISE NOTED", 60);
const BLOCK = ["TOLERANCES:", "FRACTIONAL ±1/64", "TWO PLACE DECIMAL ±.020", "THREE PLACE DECIMAL ±.003"];
// The plate of blocks.mjs in inches; `texts`: other sizes that stand on it for themselves.
const inch = (number, { tolerances = BLOCK, notes = [NOTE], all = true, own = [] } = {}) => page(number, {
  unit: "inch", notes, rows: usual({ tolerances }),
  more: (c) => {
    // Its two outer sizes in the same number of decimals as the drawing of a person has them.
    if (all) c.texts = c.texts.map((t) => ({ ...t, text: { 120: "120.000", 70: "70.000" }[t.text] ?? t.text }));
    c.texts.push(...own.map(([t, x, y]) => put(t, x, y)));
  },
});
const value = (got, text) => toleranceOf(got.work.dimensions.find((d) => d.text === text), got.work.drawing)?.tolerance;

check("the same for all sizes of the sheet: read, and said at each", () => {
  const got = inch("60.000");
  assert.deepEqual([general(got).state, general(got).doubts], ["read", []], JSON.stringify(general(got)));
  assert.deepEqual(value(got, "60.000"), { upper: 0.003, lower: -0.003 });
  assert.match(at(got, "60.000"), /^General tolerance ±0\.003 inch, from \.XXX on the drawing\.$/);
  assert.match(general(got).text, /TOLERANCES ARE ±\.003.*THREE PLACE DECIMAL ±\.003/);
  // What the two do not agree about is not in it: no size may get one of the two values in silence later.
  assert.equal(rules(got).decimals2, undefined);
  assert.equal(rules(got).fraction, undefined);
  assert.equal(rules(got).all, undefined);
});
check("a size with two decimals that is added later gets none, and the reason", () => {
  const got = inch("60.000");
  const [d] = got.work.dimensions;
  d.text = "60.00";
  assert.equal(value(got, "60.00"), undefined);
  assert.match(at(got, "60.00"), /^No general tolerance: the drawing gives more than one for a size with these decimals: .*TWO PLACE DECIMAL ±\.020/);
});
for (const [name, number, more] of [
  ["one size with two decimals", "60.00", {}],
  ["a fraction", "60 1/2", {}],
  ["another value for three decimals", "60.000", { tolerances: ["TOLERANCES:", "TWO PLACE DECIMAL ±.020", "THREE PLACE DECIMAL ±.005"] }],
  ["one digit more in the block", "60.000", { tolerances: ["TOLERANCES:", "THREE PLACE DECIMAL ±.0030", "THREE PLACE DECIMAL ±.0003"] }],
]) {
  check(`it differs for a size of the sheet: ${name}`, () => {
    const got = inch(number, more);
    assert.equal(general(got).state, "doubt", JSON.stringify(general(got)));
    assert.equal(got.work.drawing.general_tolerance, undefined);
    assert.match(at(got, number), /^General tolerance: not clear /);
  });
}
check("a size whose decimals are not clear: asked", () => assert.equal(general(inch("1,250")).state, "doubt"));
check("a size with a tolerance of its own needs none, whatever its decimals", () => {
  const got = inch("60.00 ±.01");
  assert.equal(general(got).state, "read", JSON.stringify(general(got)));
  assert.equal(at(got, "60.00"), "");
});
check("the depth of a hole counts as a size", () => {
  const got = page("Ø20.000", { unit: "inch", notes: [NOTE], rows: usual({ tolerances: BLOCK }), more: (c) => {
    c.texts = c.texts.map((t) => ({ ...t, text: { 120: "120.000", 70: "70.000", "Ø20.000": "Ø20.000 ↧.25" }[t.text] ?? t.text }));
  } });
  assert.equal(general(got).state, "doubt", JSON.stringify(general(got)));
});

// How rough a surface may be.
for (const words of ["SURFACES 63 RA UNLESS OTHERWISE NOTED", "SURFACE FINISH 32", "ALL SURFACES 3.2 RA", "SURFACE ROUGHNESS RA 1.6 MAX", "MACHINED SURFACES 63 RMS", "2. SURFACES 63 RA"]) {
  check(`no limit of a length: ${words}`, () => {
    const got = page("76.2", { notes: [T("GENERAL TOLERANCES ±0.5", 60), T(words, 69)] });
    assert.equal(general(got).state, "read", JSON.stringify(general(got)));
    assert.match(at(got, "76.2"), /^General tolerance ±0\.5 mm/);
  });
}
for (const words of ["MACHINED SURFACES", "MACHINED SURFACES ±0.1", "ON MACHINED SURFACES 63 RA", "SURFACES OVER 63 RA", "SURFACES 32", "SURFACES 63 RA ONLY"]) {
  check(`still a limit: ${words}`, () => assert.equal(general(page("76.2", { notes: [T("GENERAL TOLERANCES ±0.5", 60), T(words, 69)] })).state, "doubt"));
}
check("a limit below the line about surfaces is still seen", () => {
  assert.equal(general(page("76.2", { notes: [T("GENERAL TOLERANCES ±0.5", 60), T("SURFACES 63 RA", 69), T("OVER 100 MM", 78)] })).state, "doubt");
});

done("a note and a title block that say the same");
