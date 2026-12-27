// Which general tolerance a size gets (#57): the page and the plugin give the same answer to each case in
// format/general-cases.json (plugin/tests/holds.rs is the other half). And which size the part gets between its limits. Usage: node web/tests/holds.mjs <built page>. Original code.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { from } from "./sheet.mjs";

const { toleranceOf } = await from("general.js");
const cases = JSON.parse(await readFile(new URL("../../format/general-cases.json", import.meta.url), "utf8"));
for (const { rules, standard, size, want } of cases) {
  const got = toleranceOf(size, { general_tolerance: { from: "drawing", text: "as drawn", standard, rules } });
  assert.deepEqual(got && (got.none ? { none: got.none } : got.tolerance), want, JSON.stringify({ rules, standard, size }));
}

const { asWritten } = await from("as-written.js");
const said = (upper, lower, more = {}, hints = []) => asWritten({ value: 0.625, unit: "inch", tolerance: { upper, lower }, ...more }, hints);
assert.equal(said(0, -0.003), "The part is built with 0.625 inch, as written: its upper limit. The lower one is 0.622 inch.");
assert.equal(said(0.003, 0), "The part is built with 0.625 inch, as written: its lower limit. The upper one is 0.628 inch.");
assert.equal(said(0.02, 0.01), "The part is built with 0.625 inch, as written. That is outside of its limits 0.635 inch and 0.645 inch.");
assert.equal(said(0.02, -0.01), "The part is built with 0.625 inch, as written. That is not the middle of its limits 0.615 inch and 0.645 inch.");
assert.equal(said(0.01, 0.01), "The part is built with 0.625 inch, as written, not with its limit 0.635 inch.");
for (const none of [said(0.01, -0.01), said(0, 0), said(0, -0.003, { role: "reference" }), said(0, -0.003, { value: null }), asWritten({ value: 1, unit: "mm", tolerance: null })]) assert.equal(none, "");
// The reader has said it for two limits above each other.
assert.equal(said(0, -0.003, {}, ["Two limits stand here, .625 and .622. The part is built with .625, the other one is its tolerance."]), "");
console.log(`ok: ${cases.length} sizes get the general tolerance that the plugin gives them`);
