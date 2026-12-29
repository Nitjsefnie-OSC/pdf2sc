// Step 2 after a drawing was read (#31): one line says what is left, one press takes all that fit, what is not sure comes
// one after the other, and the tools for marking by hand are closed. On a phone and a desktop.
// Usage: node web/tests/calm.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { rm } from "node:fs/promises";
import { join, resolve } from "node:path";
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

// The plugin builds no part from a confirmed size that has no place on the drawing: step 3 says it, and leads back (#97).
await test("a confirmed size without a place", {}, async (h) => {
  const file = drawing("01-plate");
  await open(h, file);
  await h.click("confirm-all");
  await h.click("ask-yes");
  await sleep(100);
  await add(h);
  await h.click("to-3");
  assert.match(await h.text("summary"), /^7 dimensions, none of them open\./);
  assert.equal(await h.run(`${h.id("open-list")}.children.length`), 0);
  // Three sizes more without a place: a length, a radius, and one that is only for reference.
  const work = await h.save();
  const more = [["length", "12", 12, null], ["radius", "R7", 7, null], ["length", "33", 33, "REF"]];
  work.dimensions.push(...more.map(([kind, text, value, words], i) => ({ ...work.dimensions[0], id: `more-${i}`, key: undefined, kind, text, value, words, count: 1, tolerance: null, points: [], confirmed: true, doubtful: false, corrected_from: null })));
  await h.click("another");
  await h.choose(await h.file("more.pdf2sc.json", JSON.stringify(work)), file);
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert && document.querySelectorAll("#list .row").length === 10`);
  await h.click("to-3");
  assert.match(await h.text("summary"), /^10 dimensions, all confirmed\. 2 confirmed sizes have no place on the drawing: mark them before you build the part\./);
  assert.equal(await h.run(`${h.id("summary")}.classList.contains("good")`), false);
  const said = () => h.run(`[...${h.id("open-list")}.children].map((li) => li.textContent)`);
  assert.deepEqual(await said(), [
    "8. Length 12 mm: It has no place on the drawing, so the part cannot be built from it. Mark the place of 8",
    "9. Radius R7 mm: It has no place on the drawing, so the part cannot be built from it, unless a single round there fits it. Mark the place of 9",
  ]);
  await h.picture("no-place");
  // The way back: the size is open in step 2, and the button that marks its place has the focus.
  await h.run(`document.querySelector("#open-list button").click()`);
  await h.until(`!${h.id("step-2")}.hidden`);
  assert.equal(await h.run(`${h.id("value")}.value`), "12");
  assert.equal(await h.run("document.activeElement.id"), "place");
  await h.click("place");
  await h.press([200, 200]);
  await h.press([240, 200]);
  await add(h);
  await h.click("to-3");
  assert.match(await h.text("summary"), / 1 confirmed size has no place on the drawing: mark it before/);
  assert.match((await said()).at(-1), /^9\. Radius R7/);
});

// All sizes are confirmed, and nothing says how far the holes are from the left: that is no good news (#148).
await test("all are confirmed and a hole has no place", {}, async (h) => {
  const file = resolve(process.argv[2], "example.pdf");
  const good = () => h.run(`${h.id("summary")}.classList.contains("good")`);
  const answered = () => h.until(`!/^(Looking|$)/.test(${h.id("for-part")}.textContent)`);
  await open(h, file);
  await h.click("confirm-all");
  await h.click("ask-yes");
  await sleep(100);
  while (await h.run(`!${h.id("dimension")}.hidden`)) {
    await add(h);
    await sleep(100);
  }
  await h.click("to-3");
  await answered();
  assert.equal(await h.text("for-part"), "The SolidCraft plugin can build this part.");
  assert.match(await h.text("summary"), /^9 dimensions, none of them open\.(?!.*lacks)/);
  assert.equal(await good(), true);
  const work = await h.save();
  const fromLeft = ({ kind, value, points }) => kind === "length" && value === 15 && Math.abs(points[0][1] - points[1][1]) < 1;
  work.dimensions = work.dimensions.filter((d) => !fromLeft(d));
  assert.equal(work.dimensions.length, 8);
  await h.click("another");
  await h.choose(await h.file("less.pdf2sc.json", JSON.stringify(work)), file);
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert && document.querySelectorAll("#list .row").length === 8`);
  await h.click("to-3");
  await answered();
  assert.match(await h.text("for-part"), /^The SolidCraft plugin cannot build this part: a place without a size/);
  assert.match(await h.text("summary"), /^8 dimensions, none of them open\..* But the part lacks something: read the line below\.$/);
  assert.equal(await good(), false);
  await h.picture("lacks-a-place");
});

await test("the marked picture says what is not confirmed", {}, async (h) => {
  await open(h, drawing("01-plate"));
  await h.click("to-3");
  // The words stand below the drawing, so the picture is higher with them.
  const high = async () => {
    await rm(join(h.out, h.as("-marked.png")), { force: true });
    await h.click("save-picture");
    return (await h.downloaded(h.as("-marked.png"))).readUInt32BE(20);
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
