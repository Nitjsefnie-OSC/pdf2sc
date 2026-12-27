// The title block and the general tolerance of a scan (#6, #56): a letter can be misread there, so nothing is filled in by
// itself. The page shows what it read, the person takes it, and what was taken or typed stays when the scan is turned.
// Usage: node web/tests/scan-title.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { fits, sleep, test } from "./hands.mjs";
import { paintIn, pngOf } from "./scan-hands.mjs";

const PLATE = new URL("../../tests/drawings/01-plate.pdf", import.meta.url).pathname;
const step = (h, n) => h.run(`document.querySelector('[data-step="${n}"]').click()`);
const value = (h, id) => h.run(`${h.id(id)}.value`);
const press = (h, where, words) => h.run(`[...document.querySelectorAll("${where} button")].find((b) => b.textContent.includes(${JSON.stringify(words)})).click()`);
const open = async (h) => {
  await h.choose(await h.file("plate.png", pngOf(await paintIn(h, await readFile(PLATE), "pdf", 200))));
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`, 130_000);
};
const saved = async (h) => {
  await step(h, 3);
  await sleep(100);
  await h.click("save-sizes");
  return JSON.parse(await h.downloaded("drawing.pdf2sc.json"));
};
const FIELDS = ["part_name", "drawing_number", "revision", "material"];

await test("nothing of a scan's title block or general tolerance is taken by itself", {}, async (h) => {
  await open(h);
  assert.doesNotMatch(await h.text("reading-more"), /The general tolerance of the drawing is read/);
  assert.match(await h.text("reading-more"), /written into none of them: ±0\.3/);
  await step(h, 2);
  for (const id of FIELDS) assert.equal(await value(h, id), "", `${id} is not filled in`);
  assert.match(await h.text("material-offers"), /^Not sure\. On the drawing stands:.*S235/);
  assert.equal(await h.text("general-text"), "The page is not sure about the general tolerance on the drawing. None is used.");
  assert.match(await h.text("general-doubts"), /^TOLERANCES ±0\.3: read from a scan, compare each digit with the picture\./);
  assert.ok((await h.rows()).some((r) => /General tolerance: not clear which one the drawing gives here/.test(r)));
  const { drawing } = await saved(h);
  assert.equal(drawing.general_tolerance, undefined);
  for (const id of FIELDS) assert.equal(drawing.title_block[id], null, `${id} is not in the file`);
});

await test("what the person takes from a scan stays when it is turned", { width: 390, height: 844, scale: 2, mobile: true }, async (h) => {
  await open(h);
  await step(h, 2);
  await fits(h, "what a scan says for all sizes");
  await press(h, "#general-doubts", "Use this one");
  assert.match(await h.text("general-text"), /^General tolerance, given by you from the drawing: TOLERANCES ±0\.3\.$/);
  await press(h, "#material-offers", "S235");
  // Typed and not used yet: it does not stop the new reading, and is still there after it.
  await h.type("general-typed", "±0.4");
  await step(h, 1);
  await h.click("turn-right");
  await h.click("turn-right");
  await step(h, 3);
  assert.match(await h.text("general-saved"), /^General tolerance, given by you/, "also while it is read again");
  await h.until(`/^The page has read the drawing again/.test(${h.id("status")}.textContent) && !${h.id("view")}.inert`, 130_000);
  await step(h, 2);
  assert.equal(await value(h, "general-typed"), "±0.4");
  assert.equal(await value(h, "material"), "S235");
  const { drawing } = await saved(h);
  assert.deepEqual(drawing.general_tolerance, { from: "person", text: "TOLERANCES ±0.3", standard: null, rules: [{ for: "all", places: null, upper: 0.3, lower: -0.3 }] });
  assert.equal(drawing.title_block.material, "S235");
});

await test("a scan without sizes says that it cannot tell, and not that there is none", {}, async (h) => {
  // A page of nothing but paper.
  await h.choose(await h.file("paper.png", pngOf({ w: 800, h: 600, g: new Uint8Array(480_000).fill(250) })));
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`, 130_000);
  await step(h, 2);
  assert.equal(await h.text("general-text"), "The page cannot read here whether the drawing gives a general tolerance. None is used.");
});
