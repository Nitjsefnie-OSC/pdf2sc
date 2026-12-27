// Step 2 after a drawing was read (#31): one line says what is left, one press takes all that fit, what is not sure comes
// one after the other, and the tools for marking by hand are closed. On a phone and a desktop.
// Usage: node web/tests/calm.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { rm } from "node:fs/promises";
import { join } from "node:path";
import { scan } from "./files.mjs";
import { fits, sleep, test } from "./hands.mjs";

const drawing = (name) => new URL(`../../tests/drawings/${name}.pdf`, import.meta.url).pathname;
const PHONE = { width: 390, height: 844, scale: 3, mobile: true };
const open = async (h, file) => {
  await h.choose(file);
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
  await h.run(`document.querySelector('[data-step="2"]').click()`);
};
const add = (h) => h.run(`${h.id("dimension")}.requestSubmit()`);
const tools = (h) => h.run(`document.querySelector('[data-tool="length"]').checkVisibility()`);
const flagsOf = (h, words) => h.run(`(() => { const r = [...document.querySelectorAll("#list .row")].find((b) => b.innerText.includes(${JSON.stringify(words)})); return { signs: [...r.querySelectorAll(".flag b")].map((b) => b.textContent), text: r.innerText, dashed: getComputedStyle(r).borderLeftStyle }; })()`);

await test("one line and one press", PHONE, async (h) => {
  await open(h, drawing("01-plate"));
  assert.equal(await h.text("left"), "7 sizes read. Look at 1. The other 6 fit: confirm them with one press.");
  assert.equal(await h.text("title-2"), "2. Check the sizes");
  // The line and the button are on the first screen of a phone, without scrolling.
  const low = await h.run(`${h.id("confirm-all")}.getBoundingClientRect().bottom`);
  assert.ok(low <= 844, `the button ends at ${low}`);
  await fits(h, "read");
  await h.picture("1-read");

  // A question mark and a dashed line only where the page is not sure, and words at both.
  const calm = await flagsOf(h, "130 mm");
  assert.ok(!calm.signs.includes("?"), calm.signs.join());
  assert.match(calm.text, /not confirmed/);
  assert.equal(calm.dashed, "solid");
  const unsure = await flagsOf(h, "Ø32 mm");
  assert.equal(unsure.signs[0], "?");
  assert.match(unsure.text, /Not sure: .*not confirmed/s);
  assert.equal(unsure.dashed, "dashed");

  // One press, after the question with the values; then the one that is not sure opens by itself.
  await h.click("confirm-all");
  assert.match(await h.text("ask-text"), /100 ±0\.1/);
  await h.click("ask-yes");
  await h.says("6 sizes confirmed.");
  assert.equal(await h.text("left"), "6 of 7 confirmed. Look at 1.");
  assert.equal(await h.run(`${h.id("dimension")}.hidden`), false, "the next one is open");
  assert.equal(await h.run(`${h.id("value")}.value`), "Ø32");
  await h.picture("2-next");
  // Before the last press it is not confirmed, and step 3 says so in words.
  await h.click("to-3");
  assert.match(await h.text("summary"), /1 still open/);
  assert.match(await h.text("open-list"), /Ø32.*Not sure.*not confirmed/);
  assert.equal((await h.save()).dimensions.filter((d) => !d.confirmed).length, 1);
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await h.run(`document.querySelector("#list .row").click()`);
  await add(h);
  assert.equal(await h.text("left"), "All 7 are confirmed. Next: save.");
  await h.picture("3-all");
});

await test("the tools are closed when sizes were read", {}, async (h) => {
  await open(h, drawing("12-crowded"));
  assert.equal(await tools(h), false);
  assert.equal(await h.run(`document.querySelector("#by-tool summary").textContent`), "Add a size that is missing");
  assert.match(await h.text("left"), /^19 sizes read\. Look at \d+\./);
  await h.run(`document.querySelector("#by-tool summary").click()`);
  assert.equal(await tools(h), true);
  await h.click("another");
  // A press on "This is a size: mark it" opens them, so that what to press next is seen.
  await open(h, drawing("13-apart"));
  assert.equal(await tools(h), false);
  await h.run(`${h.id("others")}.open = true; [...document.querySelectorAll("#others-list button")].find((b) => /\\d/.test(b.textContent)).click()`);
  await h.click("take");
  assert.equal(await tools(h), true);
  await h.click("stop-mark");
  await h.click("another");
  // Nothing was read: they are open, and the line says why.
  await open(h, await h.file("nothing.png", scan(0).bytes));
  assert.equal(await tools(h), true);
  assert.equal(await h.text("left"), "No size was read. Mark the sizes by hand.");
  assert.equal(await h.text("title-2"), "2. Mark the dimensions");
  await h.picture("nothing");
});

await test("a size that does not fit is told in words", {}, async (h) => {
  await open(h, drawing("11-no-scale"));
  assert.match(await h.text("left"), /Look at 1\./);
  assert.match((await flagsOf(h, "200 mm")).text, /Does not fit/);
});

await test("the marked picture says what is not confirmed", {}, async (h) => {
  await open(h, drawing("01-plate"));
  await h.click("to-3");
  // The words stand below the drawing, so the picture is higher with them.
  const high = async () => {
    await rm(join(h.out, "drawing-marked.png"), { force: true });
    await h.click("save-picture");
    return (await h.downloaded("drawing-marked.png")).readUInt32BE(20);
  };
  const before = await high();
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await h.click("confirm-all");
  await h.click("ask-yes");
  await sleep(100);
  await add(h);
  assert.equal(await h.text("left"), "All 7 are confirmed. Next: save.");
  await h.click("to-3");
  assert.ok(before > (await high()), "a line says how many are not confirmed");
});

await test("large letters in the dark", PHONE, async (h) => {
  await h.send("Emulation.setEmulatedMedia", { features: [{ name: "prefers-color-scheme", value: "dark" }] });
  await h.run(`document.documentElement.style.fontSize = "200%"`);
  await sleep(200);
  for (const name of ["01-plate", "12-crowded"]) {
    await open(h, drawing(name));
    await fits(h, name);
    await h.run(`${h.id("left")}.scrollIntoView({ block: "center" })`);
    await h.picture(name);
    await h.click("another");
  }
});
