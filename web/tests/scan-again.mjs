// A scan that the person turns is read again (#6). Unit, scale and confirmed sizes stay, also after a stop and from a saved
// work; what differs is said; nothing that is typed gets lost. The unit is read from the scan here, and not chosen by hand.
// Usage: node web/tests/scan-again.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { rm } from "node:fs/promises";
import { join } from "node:path";
import { sleep, test } from "./hands.mjs";
import { HEAD_DOWN, paintIn, pngOf, sheetOf } from "./scan-hands.mjs";

const PLATE = { level: [120, 75, 43], upright: [60, 34], words: [[600, 380, 14, "MATERIAL STEEL"]] };
const INCHES = { ...PLATE, words: [[600, 410, 14, "ALL DIMENSIONS IN INCHES"], ...PLATE.words] };
const ALL = [34, 43, 60, 75, 120];
const FILE = "drawing.pdf2sc.json";

const scan = async (h, name, what) => h.file(name, pngOf(await paintIn(h, sheetOf(what), "pdf", 200)));
const ready = (h) => h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`, 130_000);
const step = (h, n) => h.run(`document.querySelector('[data-step="${n}"]').click()`);
const unitNow = (h) => h.run(`document.querySelector('[name="unit"]:checked').value`);
const numbers = async (h) => {
  await step(h, 2);
  const texts = await h.run(`[...document.querySelectorAll("#list .row .v")].map((e) => e.textContent.trim())`);
  return texts.map((t) => Number.parseFloat(t)).sort((a, b) => a - b);
};
const saved = async (h) => {
  await rm(join(h.out, FILE), { force: true });
  await step(h, 3);
  await sleep(100);
  await h.click("save-sizes");
  return JSON.parse(await h.downloaded(FILE));
};
const confirm = async (h, value) => {
  await step(h, 2);
  await h.run(`[...document.querySelectorAll("#list .row")].find((r) => r.querySelector(".v").textContent.includes("${value}")).click()`);
  await h.run(`${h.id("dimension")}.requestSubmit()`);
  await sleep(100);
};
const half = async (h) => {
  await step(h, 1);
  await h.click("turn-right");
  await h.click("turn-right");
};
const readAgain = (h) => h.until(`/^The page has read the drawing again/.test(${h.id("status")}.textContent) && !${h.id("view")}.inert`, 130_000);
const inInches = async (h) => {
  const path = await scan(h, "inches.png", INCHES);
  await h.choose(path);
  await ready(h);
  assert.equal(await unitNow(h), "inch");
  assert.equal(await h.text("unit-why"), "As the page read it from the scan, please check.");
  await h.click("use-lines");
  await h.says("The scale is set.");
  return path;
};

await test("unit, scale and a confirmed size stay when a scan is read again", {}, async (h) => {
  await inInches(h);
  await confirm(h, 75);
  const before = await saved(h);
  const sure = before.dimensions.filter((d) => d.confirmed);
  assert.deepEqual(sure.map((d) => [d.value, d.unit]), [[75, "inch"]]);
  for (const turned of ["on its head", "and back"]) {
    await half(h);
    await readAgain(h);
    assert.equal(await unitNow(h), "inch", turned);
    const now = await saved(h);
    assert.deepEqual(now.dimensions.filter((d) => d.confirmed), sure, `${turned}: not a letter of it is another one`);
    assert.deepEqual([now.drawing.unit, now.drawing.unit_from, now.drawing.scale], ["inch", "drawing", before.drawing.scale], turned);
    assert.ok(now.dimensions.every((d) => ["inch", "degree", null].includes(d.unit)), "what is new is in the unit of the drawing");
  }
  assert.deepEqual(await numbers(h), ALL);
});

await test("unit, scale and a confirmed size stay when the second reading is stopped", {}, async (h) => {
  // The worker gets its second order late, as if the sheet were full of letters.
  const source = `{
    const own = Worker;
    let n = 0;
    window.Worker = class extends own {
      postMessage(m, ...rest) {
        if (m?.call === "scan") n += 1;
        setTimeout(() => super.postMessage(m, ...rest), m?.call === "scan" && n > 1 ? 60_000 : 0);
      }
    };
  }`;
  await h.send("Page.addScriptToEvaluateOnNewDocument", { source });
  await h.load();
  await inInches(h);
  await confirm(h, 75);
  const before = await saved(h);
  await step(h, 1);
  await h.click("turn-right");
  await h.until(`!${h.id("reading-now")}.hidden`, 30_000);
  await h.click("stop-reading");
  await ready(h);
  const now = await saved(h);
  assert.deepEqual(now.dimensions, before.dimensions.filter((d) => d.confirmed));
  assert.deepEqual([now.drawing.unit, now.drawing.scale], ["inch", before.drawing.scale]);
});

await test("a saved work of a scan is read again when it is turned", {}, async (h) => {
  const path = await inInches(h);
  const before = await saved(h);
  assert.equal(before.dimensions.filter((d) => !d.confirmed).length, 5);
  await h.load();
  await h.choose(path, join(h.out, FILE));
  await ready(h);
  assert.deepEqual(await numbers(h), ALL);
  await half(h);
  assert.deepEqual(await numbers(h), [], "what was read the other way up is gone at once, also from a file");
  await readAgain(h);
  const { drawing } = await saved(h);
  assert.deepEqual([drawing.unit, drawing.scale], ["inch", before.drawing.scale]);
  await half(h);
  await readAgain(h);
  assert.deepEqual(await numbers(h), ALL, "each is there once");
});

await test("a new reading that says something else is said, and changes nothing", {}, async (h) => {
  // Upright it says inches, on its head millimeters.
  const words = [...INCHES.words, [800, 520, 14, "ALL DIMENSIONS IN MM", HEAD_DOWN], [800, 550, 14, "MATERIAL IRON", HEAD_DOWN]];
  await h.choose(await scan(h, "both.png", { ...PLATE, words }));
  await h.until(`${h.id("way")}.open`, 130_000);
  const shown = () => h.run(`Number(${h.id("way-picture")}.dataset.turn)`);
  for (let i = 0; i < 4 && (await shown()) !== 0; i += 1) {
    const was = await shown();
    await h.click("way-right");
    await h.until(`Number(${h.id("way-picture")}.dataset.turn) !== ${was}`);
  }
  await h.click("way-yes");
  await ready(h);
  assert.equal(await unitNow(h), "inch");
  await confirm(h, 75);
  await half(h);
  await readAgain(h);
  assert.match(await h.text("status"), /now reads millimeters.*stays inches/);
  assert.equal(await unitNow(h), "inch");
  assert.match(await h.text("unit-why"), /now it reads millimeters.*Which one is right\?/i);
  await h.picture("another-unit");
  await step(h, 2);
  assert.ok((await h.rows()).some((r) => /75 inch/.test(r)));
  await step(h, 3);
  assert.match(await h.text("unit-saved"), /says millimeters/, "it is said before the work is saved");
  // The person answers.
  await step(h, 1);
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  assert.equal(await h.text("unit-why"), "You chose it.");
  const { dimensions } = await saved(h);
  assert.deepEqual(dimensions.filter((d) => d.confirmed).map((d) => [d.value, d.unit]), [[75, "mm"]]);
});

await test("what is typed is not lost when a scan is read again", {}, async (h) => {
  await h.choose(await scan(h, "plate.png", PLATE));
  await ready(h);
  await half(h);
  await step(h, 2);
  await h.run(`document.querySelector('[data-tool="absent"]').click()`);
  await h.type("name", "thickness");
  await sleep(6000);
  assert.equal(await h.run(`${h.id("dimension")}.hidden`), false, "the form is open");
  assert.equal(await h.run(`${h.id("name")}.value`), "thickness");
  assert.match(await h.text("status"), /reads the drawing again when/);
  await h.click("unreadable");
  await readAgain(h);
  assert.ok((await h.rows()).some((r) => /thickness/.test(r)), "it is in the list");
  // Neither is the first place of a new length.
  await half(h);
  await step(h, 2);
  await h.run(`document.querySelector('[data-tool="length"]').click()`);
  await h.press([300, 500]);
  await sleep(4000);
  await h.press([700, 500]);
  await h.until(`!${h.id("dimension")}.hidden`);
  await h.click("cancel");
  await readAgain(h);
});
