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

// Pages with one length each and these words: made here, no real drawing. `box`: a rectangle in the form of PDF.
const plain = (words, box = "") => pages([words], box);
function pages(list, box = "") {
  const bodies = list.map((words) => `0.5 w 100 200 m 316 200 l S 100 200 m 108 201.4 l 108 198.6 l f 316 200 m 308 201.4 l 308 198.6 l f 100 190 m 100 260 l S 316 190 m 316 260 l S ${box}\n${words.map(([x, y, t]) => `BT /F1 11 Tf 1 0 0 1 ${x} ${y} Tm (${t}) Tj ET`).join("\n")}`);
  const parts = ["<</Type/Catalog/Pages 2 0 R>>", `<</Type/Pages/Kids[${list.map((_, i) => `${4 + 2 * i} 0 R`).join(" ")}]/Count ${list.length}>>`, "<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>",
    ...bodies.flatMap((body, i) => [`<</Type/Page/Parent 2 0 R/MediaBox[0 0 500 400]/Contents ${5 + 2 * i} 0 R/Resources<</Font<</F1 3 0 R>>>>>>`, `<</Length ${body.length}>>stream\n${body}\nendstream`])];
  let out = "%PDF-1.4\n";
  const at = parts.map((p, i) => {
    const place = out.length;
    out += `${i + 1} 0 obj${p}endobj\n`;
    return String(place).padStart(10, "0");
  });
  const table = out.length;
  return Buffer.from(`${out}xref\n0 ${parts.length + 1}\n0000000000 65535 f \n${at.map((a) => `${a} 00000 n \n`).join("")}trailer<</Size ${parts.length + 1}/Root 1 0 R>>\nstartxref\n${table}\n%%EOF\n`, "latin1");
}

await test("no general tolerance on the drawing: a choice, saved as assumed", {}, async (h) => {
  const drawing = await h.file("plain.pdf", plain([[195, 204, ".500"], [100, 60, "DIMENSIONS ARE IN INCHES"]]));
  await h.choose(drawing);
  await h.says("The page has read this drawing");
  await step(h, 2);
  assert.match(await h.text("general-text"), /^The page found no general tolerance on the drawing\. None is assumed\.$/);
  assert.equal(await h.run(`document.querySelectorAll('#general-offers [aria-pressed="true"]').length`), 0, "nothing is chosen before");
  assert.match((await h.rows())[0], /^1 \.500 inch Length/, "the decimals stay");
  assert.ok(!(await h.rows()).some((r) => /general tolerance/i.test(r)));
  await h.picture("none");
  await step(h, 3);
  assert.match(await h.text("general-saved"), /^The page found no general tolerance on the drawing\. None is assumed\.$/);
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
  assert.match(await h.text("general-text"), /given by you from the drawing: ±\.02/);
  assert.match((await h.rows())[0], /General tolerance ±0\.02 inch, on the drawing\./);

  // An assumed one belongs to its unit.
  await h.click("general-title");
  await offer(h, ".XXX ±.005");
  await step(h, 1);
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await step(h, 2);
  assert.match(await h.text("general-text"), /^The page found no general tolerance on the drawing\. None is assumed\. .*went away with the other unit\.$/);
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

await test("a sheet that contradicts itself: the person says which one counts", {}, async (h) => {
  await h.choose(await h.file("differ.pdf", plain([[195, 204, "76.20"], [100, 60, "DIMENSIONS IN MM"], [100, 340, "ALL TOLERANCES \\2610.05"], [100, 310, "TWO PLACE DECIMAL \\2610.5"]])));
  await h.says("The page has read this drawing");
  await step(h, 2);
  assert.match(await h.text("general-text"), /not sure about the general tolerance.*None is used/);
  assert.match(await h.text("general-doubts"), /ALL TOLERANCES ±0\.05: .*TWO PLACE DECIMAL ±0\.5: /);
  assert.equal(await h.run(`${h.id("general-typed")}.value`), "", "both together are no answer");
  await fits(h, "two sides");
  await h.picture("differ");
  await h.run(`document.querySelector("#general-doubts button").click()`);
  assert.match(await h.text("general-text"), /given by you from the drawing: ALL TOLERANCES ±0\.05/);
  assert.match((await h.rows())[0], /General tolerance ±0\.05 mm, on the drawing\./);
  await step(h, 3);
  assert.equal((await h.save()).drawing.general_tolerance.from, "person");
});

await test("another page of the file: what was typed stays, what page 1 says is offered", {}, async (h) => {
  const size = [[195, 204, "76.2"], [100, 60, "DIMENSIONS IN MM"]];
  const page = async (n) => {
    await h.run(`{ const e = ${h.id("page")}; e.value = "${n}"; e.dispatchEvent(new Event("change")); }`);
    if (await h.run(`${h.id("ask")}.open`)) await h.click("ask-yes"); // something was changed on this page
    await h.until(`${h.id("page")}.value === "${n}" && !document.querySelector(".panel").inert`);
    await step(h, 2);
  };
  await h.choose(await h.file("two.pdf", pages([[...size, [100, 340, "GENERAL TOLERANCES \\2610.3"]], size])));
  await h.says("The page has read this drawing");
  await step(h, 2);
  await h.click("general-title");
  await h.type("general-typed", "±0.07");
  await page(2);
  assert.match(await h.text("general-text"), /found no general tolerance on this page\. None is assumed\. Page 1 says: GENERAL TOLERANCES ±0\.3\./);
  assert.equal(await h.run(`${h.id("general-typed")}.value`), "±0.07", "typed and not used: it stays");
  assert.equal(await shown(h, "general-typed"), true);
  await h.picture("page-2");
  await offer(h, "page 1 of this file");
  assert.match((await h.rows())[0], /General tolerance ±0\.3 mm, on the drawing\./);
  // What the person says goes along to the next page too.
  await h.click("general-title");
  await h.type("general-typed", "±0.07");
  await h.run(`if (!${h.id("general-stands")}.checked) ${h.id("general-stands")}.click()`);
  await h.run(`${h.id("general-form")}.requestSubmit()`);
  await page(1);
  assert.match(await h.text("general-text"), /given by you from the drawing: ±0\.07\. But the drawing says: GENERAL TOLERANCES ±0\.3\./);
});

await test("a basic size that is marked by hand stays one", {}, async (h) => {
  await h.choose(await h.file("basic.pdf", plain([[195, 204, "76.2"], [100, 60, "DIMENSIONS IN MM"], [100, 40, "SCALE 1:1"], [100, 340, "GENERAL TOLERANCES \\2610.3"]], "190 201.5 32 13 re S")));
  await h.says("The page has read this drawing");
  await step(h, 2);
  assert.match((await h.rows())[0], /No general tolerance: a basic size is exact\./);
  await h.run(`document.querySelector("#list .row").click()`);
  await h.click("delete");
  await h.click("ask-yes");
  await h.says("is deleted");
  await h.run(`document.querySelector('[data-tool="length"]').click()`);
  await h.press([100, 200]);
  await h.press([316, 200]);
  await h.click("offer");
  assert.equal(await h.run(`${h.id("role")}.value`), "basic");
  assert.equal(await shown(h, "role"), true, "what was taken is in sight");
  await h.click("add");
  await h.says("Added");
  assert.match((await h.rows())[0], /No general tolerance: a basic size is exact\./);
});

await test("a saved work from before, or with another value, is told", {}, async (h) => {
  const words = [[195, 204, "76.2"], [100, 60, "DIMENSIONS IN MM"], [100, 40, "SCALE 1:1"], [100, 340, "GENERAL TOLERANCES \\2610.3"]];
  const again = async (name, bytes, change) => {
    const drawing = await h.file(`${name}.pdf`, bytes);
    await h.choose(drawing);
    await h.says("The page has read this drawing");
    await step(h, 3);
    const saved = await h.save();
    change(saved);
    await h.click("another");
    await h.choose(drawing, await h.file(`${name}-changed.pdf2sc.json`, JSON.stringify(saved)));
    await h.until(`!${h.id("work")}.hidden`);
    await step(h, 2);
  };
  // From before the general tolerance: it holds none, and does not say that the size stands in a box.
  await again("old", plain(words, "190 201.5 32 13 re S"), ({ drawing, dimensions }) => {
    delete drawing.general_tolerance;
    for (const d of dimensions) delete d.role;
  });
  await h.click("general-use");
  assert.match((await h.rows())[0], /No general tolerance: a basic size is exact\./);
  await step(h, 3);
  assert.equal((await h.save()).dimensions[0].role, "basic", "the plugin has to know it too");
  await h.click("another");
  // A value in the file that is not the one of the drawing.
  await again("other", plain(words), ({ drawing }) => Object.assign(drawing.general_tolerance.rules[0], { upper: 5, lower: -5 }));
  assert.match(await h.text("general-text"), /from your saved work: ±5\. But the drawing says: GENERAL TOLERANCES ±0\.3\./);
  assert.match((await h.rows())[0], /General tolerance ±5 mm, from your saved work, not what the page reads on the drawing\./);
  await h.picture("other");
  await step(h, 3);
  assert.match(await h.text("general-saved"), /But the drawing says: GENERAL TOLERANCES ±0\.3\./);
  await step(h, 2);
  await h.click("general-use");
  assert.match((await h.rows())[0], /General tolerance ±0\.3 mm, on the drawing\./);
});
