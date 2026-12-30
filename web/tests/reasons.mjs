// Each reason for which the reader takes a text as no size has its line in the list of step 2 (#163): what the page counts there
// and does not list, nobody can look at or take as a size by hand. The reasons are taken from the source of the reader, so a new
// one is asked for here too. Usage: node web/tests/reasons.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { app, from, leftOut } from "./sheet.mjs";

const source = await readFile(new URL("../../reader/page/src/sheet.rs", import.meta.url), "utf8");
const table = source.match(/^fn why\(why: Why\)[^]*?^\}/m)?.[0] ?? "";
const reasons = new Set([...table.matchAll(/=> "(\w+)"/g), ...source.matchAll(/"why": "(\w+)"/g)].map((m) => m[1]));
for (const known of ["title", "outside", "line", "comment"]) assert.ok(reasons.has(known), `${known} is not found in the source of the reader`);
// It stands in the size that has taken it, and the reader hands it over as nothing else (reader/src/sizes/read.rs).
reasons.delete("joined");

// As much of a browser as the list needs.
const element = () => ({
  children: [],
  append(...more) { this.children.push(...more); },
  replaceChildren(...all) { this.children = all; },
});
const places = new Map();
globalThis.document = {
  createElement: element,
  getElementById: (id) => places.get(id) ?? places.set(id, element()).get(id),
};

const { showOthers } = await from("proposals.js");
const others = [...reasons].map((why) => ({ why, text: `35 ${why}`, box: [] }));
app.reading = { result: { others }, absent: [] };
showOthers();
const list = places.get("others-list").children;
const shown = list.flatMap((box) => box.children.map((button) => button.textContent));
assert.deepEqual(shown.sort(), others.map((o) => o.text).sort(), "each text that is not taken as a size is in the list");
assert.equal(shown.length - 1, leftOut().length, "as many as the page says, and the line without a number");
assert.ok(list.filter((_, i) => i % 2 === 0).every((head) => head.textContent), "each reason in words");
console.log(`The ${reasons.size} reasons of the reader for a text that is no size: each has its line in the list.`);
