// The title block and the general tolerance in the browser (#56): what the example says is filled in and said at each size,
// and on a drawing without one the person chooses, and it is saved as assumed.
// Usage: node web/tests/general.mjs <built page> <folder for pictures> [chrome] [test]. Original code, no packages.

import assert from "node:assert/strict";
import { join } from "node:path";
import { fits, test } from "./hands.mjs";

const shown = (h, name) => h.run(`${h.id(name)}?.checkVisibility() ?? false`);
const offer = (h, words) => h.run(`[...document.querySelectorAll("#general-offers button, #title-open .texts button")].find((b) => b.textContent.includes(${JSON.stringify(words)})).click()`);
const step = (h, n) => h.run(`document.querySelector('[data-step="${n}"]').click()`);

await test("the example gives its general tolerance and its material", {}, async (h) => {
  await h.click("example");
  await h.says("The page has read this drawing");
  assert.match(await h.text("reading-more"), /The general tolerance of the drawing is read: TOLERANCES ±0\.2 IF NOT GIVEN/);
  await step(h, 2);
  assert.match(await h.text("general-text"), /^General tolerance, from the drawing: TOLERANCES ±0\.2 IF NOT GIVEN\.$/);
  const rows = await h.rows();
  assert.ok(rows.some((r) => /120 mm Length General tolerance ±0\.2 mm, (in the title block|on the drawing)\./.test(r)), rows.join("\n"));
  assert.ok(rows.filter((r) => /10 mm ±0\.1/.test(r)).every((r) => !/General tolerance/.test(r)), "its own wins");
  // Filled in and closed: one line says it. What is not sure stays open, with the words of the drawing.
  assert.match(await h.text("title-summary"), /^From the title block: .*material STEEL/);
  assert.equal(await shown(h, "material"), false);
  assert.equal(await h.run(`${h.id("part_name")}.value`), "");
  assert.equal(await shown(h, "part_name"), true);
  await offer(h, "COVER PLATE");
  assert.equal(await h.run(`${h.id("part_name")}.value`), "COVER PLATE");
  assert.equal(await h.text("part_name-from"), "From the drawing");
  await h.run(`${h.id("title-open")}.scrollIntoView()`);
  await h.picture("title");
  await fits(h, "step 2");
  // Another value than the one of the drawing: said as assumed, and one press goes back.
  await h.click("general-title");
  await offer(h, "ISO 2768-f");
  assert.match(await h.text("general-text"), /ASSUMED, not on the drawing: ISO 2768-f\. But the drawing says: TOLERANCES ±0\.2/);
  assert.ok((await h.rows()).some((r) => /ASSUMED ±0\.15 mm, from ISO 2768-f: not on the drawing\./.test(r)));
  await h.click("general-use");
  await step(h, 3);
  assert.match(await h.text("general-saved"), /^General tolerance, from the drawing: /);
  const saved = await h.save();
  assert.deepEqual(saved.drawing.general_tolerance, { from: "drawing", text: "TOLERANCES ±0.2 IF NOT GIVEN", standard: null, rules: [{ for: "all", places: null, upper: 0.2, lower: -0.2 }] });
  assert.deepEqual([saved.drawing.title_block.part_name, saved.drawing.title_block.material], ["COVER PLATE", "STEEL"]);
  assert.ok(saved.dimensions.filter((d) => d.value === 120).every((d) => d.tolerance === null), "it changes no size");
});

// A page with one length and nothing else: made here, no real drawing.
function plain(words) {
  const text = words.map(([x, y, t]) => `BT /F1 11 Tf 1 0 0 1 ${x} ${y} Tm (${t}) Tj ET`).join("\n");
  const body = `0.5 w 100 200 m 316 200 l S 100 200 m 108 201.4 l 108 198.6 l f 316 200 m 308 201.4 l 308 198.6 l f 100 190 m 100 260 l S 316 190 m 316 260 l S\n${text}`;
  const parts = ["<</Type/Catalog/Pages 2 0 R>>", "<</Type/Pages/Kids[3 0 R]/Count 1>>", "<</Type/Page/Parent 2 0 R/MediaBox[0 0 500 400]/Contents 4 0 R/Resources<</Font<</F1 5 0 R>>>>>>", `<</Length ${body.length}>>stream\n${body}\nendstream`, "<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>"];
  let out = "%PDF-1.4\n";
  const at = parts.map((p, i) => {
    const place = out.length;
    out += `${i + 1} 0 obj${p}endobj\n`;
    return String(place).padStart(10, "0");
  });
  const table = out.length;
  return Buffer.from(`${out}xref\n0 6\n0000000000 65535 f \n${at.map((a) => `${a} 00000 n \n`).join("")}trailer<</Size 6/Root 1 0 R>>\nstartxref\n${table}\n%%EOF\n`, "latin1");
}

await test("no general tolerance on the drawing: a choice, saved as assumed", {}, async (h) => {
  const drawing = await h.file("plain.pdf", plain([[195, 204, ".500"], [100, 60, "DIMENSIONS ARE IN INCHES"]]));
  await h.choose(drawing);
  await h.says("The page has read this drawing");
  await step(h, 2);
  assert.match(await h.text("general-text"), /^No general tolerance on the drawing\. None is assumed\.$/);
  assert.equal(await h.run(`document.querySelectorAll('#general-offers [aria-pressed="true"]').length`), 0, "nothing is chosen before");
  assert.match((await h.rows())[0], /^1 \.500 inch Length/, "the decimals stay");
  assert.ok(!(await h.rows()).some((r) => /general tolerance/i.test(r)));
  await h.picture("none");
  await step(h, 3);
  assert.match(await h.text("general-saved"), /^No general tolerance on the drawing\. None is assumed\.$/);
  let saved = await h.save();
  assert.equal("general_tolerance" in saved.drawing, false);
  assert.equal(saved.dimensions[0].text, ".500");

  // One press opens the choice, one takes it.
  await step(h, 2);
  await h.click("general-title");
  await fits(h, "the choice");
  await h.picture("choice");
  await offer(h, ".XXX ±.005");
  assert.match(await h.text("general-text"), /ASSUMED, not on the drawing: \.XX ±\.01 \.XXX ±\.005/);
  assert.match((await h.rows())[0], /ASSUMED ±0\.005 inch, from \.XXX: not on the drawing\./);
  await step(h, 3);
  assert.match(await h.text("general-saved"), /ASSUMED/);
  saved = await h.save();
  assert.deepEqual([saved.drawing.general_tolerance.from, saved.dimensions[0].tolerance], ["assumed", null]);

  // Opened again: it is still called assumed, and nothing is added.
  await h.click("another");
  await h.choose(drawing, join(h.out, "drawing.pdf2sc.json"));
  await h.until(`!${h.id("work")}.hidden`);
  await step(h, 2);
  assert.match(await h.text("general-text"), /ASSUMED/);

  // Typed by the person: wrong words are refused, what is typed and not used is not lost in silence.
  await h.click("general-title");
  await h.type("general-typed", "about .01");
  await h.run(`${h.id("general-form")}.requestSubmit()`);
  assert.match(await h.text("general-error"), /not understood: about/);
  await h.type("general-typed", "±.02");
  await step(h, 3);
  assert.match(await h.text("general-saved"), /You typed ±\.02 for it in step 2, and have not used it yet/);
  assert.equal(await h.run(`(() => { const e = new Event("beforeunload", { cancelable: true }); dispatchEvent(e); return e.defaultPrevented; })()`), true, "closing the tab asks");
  await step(h, 2);
  await h.run(`if (!${h.id("general-stands")}.checked) ${h.id("general-stands")}.click()`);
  await h.run(`${h.id("general-form")}.requestSubmit()`);
  assert.match(await h.text("general-text"), /typed by you from the drawing: ±\.02/);
  assert.match((await h.rows())[0], /General tolerance ±0\.02 inch, on the drawing\./);

  // An assumed one belongs to its unit.
  await h.click("general-title");
  await offer(h, ".XXX ±.005");
  await step(h, 1);
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await step(h, 2);
  assert.match(await h.text("general-text"), /^No general tolerance on the drawing\. None is assumed\. .*went away with the other unit\.$/);
});

await test("a doubt about the general tolerance is asked", {}, async (h) => {
  await h.size(390, 844, 2, true);
  await h.choose(await h.file("doubt.pdf", plain([[195, 204, "76.2"], [100, 60, "DIMENSIONS IN MM"], [100, 340, "HOLE TOLERANCE \\2610.05"]])));
  await h.says("The page has read this drawing");
  await step(h, 2);
  assert.match(await h.text("general-text"), /not sure about the general tolerance.*None is used/);
  assert.match(await h.text("general-doubts"), /HOLE TOLERANCE ±0\.05: it holds words that the page does not know/);
  assert.equal(await h.run(`${h.id("general-typed")}.value`), "HOLE TOLERANCE ±0.05");
  assert.equal(await shown(h, "general-typed"), true);
  await fits(h, "a phone");
  await h.picture("doubt");
});
