// A person with a clean picture of a flat part (#31): open it, look at the list, type the thickness, press. And what the page
// asks when a size is missing, wrong or not clear. The drawings are painted here (flat-paint.mjs).
// Usage: node web/tests/flat-ui.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { png } from "./files.mjs";
import { paint, PLATE } from "./flat-paint.mjs";
import { fits, sleep, test } from "./hands.mjs";

const pngOf = ({ w, h, g }) => {
  const rows = Buffer.alloc((w + 1) * h);
  for (let y = 0; y < h; y += 1) rows.set(g.subarray(y * w, (y + 1) * w), y * (w + 1) + 1);
  return png(w, h, rows);
};
const other = (by) => ({ ...PLATE, sizes: PLATE.sizes.map(by).filter(Boolean) });
const open = async (h, part) => {
  await h.choose(await h.file("part.png", pngOf(paint(part).pic)));
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`, 130_000);
  assert.equal(await h.run(`${h.id("flat-check")}.hidden`), false, "the step Check is there");
};
const rows = (h) => h.run(`[...document.querySelectorAll("#flat-list button")].map((b) => [...b.children].map((s) => s.textContent).join(" | "))`);
const way = (h) => h.run(`document.querySelector("#way [aria-current]").textContent`);
const pressed = (h, words) => h.run(`[...document.querySelectorAll("#flat-choices button")].find((b) => b.textContent === ${JSON.stringify(words)}).click()`);
const asked = async (h) => ((await h.run(`${h.id("flat-ask")}.hidden`)) ? null : h.text("flat-question"));
// The file that the browser has just saved.
const saved = async (h) => {
  const name = await h.text("flat-name");
  assert.match(name, /^part-[0-9a-z]{5}\.pdf2sc\.json$/);
  return JSON.parse(await h.downloaded(name));
};
const texts = ({ dimensions }) => dimensions.map((d) => d.text).sort();

await test("open, look, thickness, press", {}, async (h) => {
  assert.match(await way(h), /Open/);
  await open(h, PLATE);
  assert.match(await way(h), /Check/);
  assert.match(await h.text("flat-sum"), /^13 sizes: 10 read, 3 worked out\./);
  assert.equal(await asked(h), null, "nothing is asked");
  const list = await rows(h);
  assert.ok(list.includes("80 mm | total width | ✓ Read"), list.join("\n"));
  assert.ok(list.includes("44 mm | upper edge | = Worked out | = 80 - 36"), list.join("\n"));
  assert.equal(await h.text("flat-lacks"), "Still missing: the thickness.");
  await h.picture("1-check");
  await fits(h, "the step Check");

  // Without the thickness nothing is saved.
  await h.click("flat-ok");
  assert.match(await h.text("flat-thick-error"), /^Say how thick/);
  await h.type("flat-thick", "10");
  assert.equal(await h.text("flat-lacks"), "The part will be 80 x 58 x 10 mm.");
  await h.click("flat-ok");
  const file = await saved(h);
  const name = await h.text("flat-name");
  assert.deepEqual(texts(file), ["10", "12", "135°", "14", "20", "33.94", "36", "44", "58", "80", "9"].sort());
  assert.ok(file.dimensions.every((d) => d.confirmed));
  assert.deepEqual([file.drawing.unit, file.drawing.kind, file.drawing.file_name, file.drawing.lines[0].lines.length], ["mm", "png", null, 8]);
  assert.match(await way(h), /Get the part/);
  assert.match(await h.text("flat-part"), /SolidCraft.*Sizes from a drawing.*Build the part/s);
  await h.picture("2-part");
  await fits(h, "the step Get the part");

  // Back in the list a size is corrected; the new file has another name, and says what stood there.
  await h.click("flat-return");
  await h.run(`[...document.querySelectorAll("#flat-list button")].find((b) => b.textContent.startsWith("9 mm")).click()`);
  assert.match(await asked(h), /^The height between corners is 9 mm\. Is another size right\?$/);
  await h.type("flat-value", "8");
  await h.run(`${h.id("flat-form")}.requestSubmit()`);
  if (/looks different/.test((await asked(h)) ?? "")) await pressed(h, "All sizes are right");
  await h.click("flat-ok");
  const again = (await saved(h)).dimensions.find((d) => d.text === "8");
  assert.deepEqual([again.value, again.corrected_from, again.key], [8, { text: "9", value: 9 }, file.dimensions.find((d) => d.text === "9").key]);
  assert.notEqual(await h.text("flat-name"), name);
});

await test("a flat part with open questions", { width: 390, height: 844, mobile: true }, async (h) => {
  // 36 is blurred and nothing repeats it, 14 is wrong, and 80 is blurred but follows from others.
  await open(h, other((s, i) => (i === 0 ? { ...s, hide: "smear" } : i === 2 ? { ...s, say: "19" } : i === 1 ? { ...s, hide: "smear" } : s)));
  await h.picture("1-asked");
  await fits(h, "a question on a phone");
  assert.match(await asked(h), /^This reads 19 mm, but the other sizes give 14 mm \(58 - .*\)\. Which one is right\?$/);
  assert.equal(await h.run(`document.querySelectorAll("#flat-piece canvas").length`), 1, "the piece of the picture stands beside it");
  await h.click("flat-ok");
  assert.match(await h.text("hint"), /^First answer the question/);
  await pressed(h, "14 mm, as the others say");
  assert.match(await asked(h), /^The upper edge is missing: its number cannot be read, and it does not follow from the others\. How long is it\? In the picture it measures about 36 mm\.$/);
  assert.match(await h.text("flat-lacks"), /^Still missing: 1 size and the thickness\.$/);
  await h.type("flat-value", "abc");
  await h.run(`${h.id("flat-form")}.requestSubmit()`);
  assert.notEqual(await h.text("flat-error"), "");
  await h.type("flat-value", "36");
  await h.run(`${h.id("flat-form")}.requestSubmit()`);
  assert.equal(await asked(h), null);
  assert.ok((await rows(h)).some((r) => /^80 mm \| total width \| = Worked out \| = 12 \+ 44 \+/.test(r)));
  await h.run(`document.querySelector('[name="flat-unit"][value="inch"]').click()`);
  assert.ok((await rows(h)).some((r) => r.startsWith("44 inch")));
  await h.type("flat-thick", "3/8");
  await h.click("flat-ok");
  const file = await saved(h);
  assert.deepEqual([file.drawing.unit, file.dimensions.find((d) => d.name === "thickness").value], ["inch", 0.375]);
  assert.match(file.dimensions.find((d) => d.kind === "note").text, /could not be read.*it is 80 =/);
  assert.deepEqual(file.dimensions.find((d) => d.text === "14").corrected_from, { text: "19", value: null });
});

await test("a flat part by hand", {}, async (h) => {
  await open(h, PLATE);
  await h.click("flat-hand");
  await sleep(100);
  assert.deepEqual(await h.run(`["flat-check", "way", "step-1", "by-hand-steps"].map((id) => document.getElementById(id).hidden)`), [true, true, false, false]);
  // Before saving it hears that this is no part yet, and there is a way back that leads to one.
  await h.click("to-2");
  await h.click("to-3");
  assert.match(await h.text("for-part"), /^For a part this is not enough\. You have confirmed 0 of \d+ sizes\..*how thick it is.*go back to its list/);
  await h.click("to-list");
  assert.match(await way(h), /Check/);
  assert.equal((await rows(h)).length, 13);
  await h.type("flat-thick", "10");
  await h.click("flat-ok");
  assert.equal((await saved(h)).drawing.lines[0].lines.length, 8);
  await h.click("flat-return");
  await h.click("flat-hand");
  await sleep(100);
  await h.click("another");
  assert.match(await way(h), /Open/);
});
