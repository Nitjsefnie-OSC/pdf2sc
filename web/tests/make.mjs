// Save for SolidCraft (#189), as somebody who sees the page for the first time: drop the drawing, answer what is missing, save.
// Each press is counted, with a mouse at 1440 and a finger at 390. tools/roundtrip/test_saved.py opens the saved files in
// SolidCraft. Usage: node web/tests/make.mjs <built page> <folder> [chrome] [test]. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdir, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { fits, test } from "./hands.mjs";

const root = (name) => fileURLToPath(new URL(`../../${name}`, import.meta.url));
const drawing = (name) => root(`tests/drawings/${name}.pdf`);
const WIDE = { width: 1440, height: 900, closed: true };
const PHONE = { width: 390, height: 844, scale: 2, mobile: true, closed: true };

// A person who presses what is in sight: nothing covers it, and it is counted.
function person(h, finger) {
  const p = { presses: 0, typed: 0 };
  p.press = async (what) => {
    const e = `document.querySelector(${JSON.stringify(what)})`;
    await h.until(`${e}?.checkVisibility() && !${e}.disabled && !${e}.closest("[inert]")`);
    await h.run(`${e}.scrollIntoView({ block: "center" })`);
    await h.still();
    const at = await h.run(`(({ left, top, width, height }) => [left + width / 2, top + height / 2])(${e}.getBoundingClientRect())`);
    assert.equal(await h.run(`${e}.contains(document.elementFromPoint(${at}))`), true, `${what} is covered`);
    p.presses += 1;
    if (finger) {
      await h.touch("touchStart", [at]);
      await h.touch("touchEnd", []);
    } else {
      await h.mouse("mousePressed", at);
      await h.mouse("mouseReleased", at);
    }
  };
  p.type = async (text) => {
    for (const key of text) await h.key(key);
    p.typed += 1;
  };
  return p;
}

const visible = (h, id) => h.run(`${h.id(id)}.checkVisibility()`);
const state = (h) => h.run(`${h.id("make-save")}.checkVisibility() ? (${h.id("make-save")}.disabled ? ${h.id("make-question")}.textContent : "can") : ${h.id("make-said")}.textContent`);
async function settled(h, before = null) {
  await h.until(`!/^(Looking|Making)/.test(${h.id("make-said")}.textContent) && !${h.id("work")}.hidden && !${h.id("view")}.inert`);
  if (before !== null) await h.until(`${h.id("make-ask")}.hidden || ${h.id("make-question")}.textContent !== ${JSON.stringify(before)}`);
  return state(h);
}

// `answers`: [part of the question, what is typed, or {press: part of the button}].
async function way(h, file, answers, measures, finger = false) {
  const p = person(h, finger);
  const look = async (name) => {
    await fits(h, name);
    await h.picture(name);
  };
  await h.choose(file);
  let now = await settled(h);
  assert.equal(await visible(h, "step-1"), false, "the steps by hand are closed");
  await look("1-opened");
  for (const [i, [words, answer]] of answers.entries()) {
    assert.ok(now.includes(words), `question ${i + 1}: ${now}`);
    if (typeof answer === "string") {
      await p.press("#make-value");
      await p.type(answer);
      await h.key("Enter");
    } else {
      const n = await h.run(`[...document.querySelectorAll("#make-choices button")].findIndex((b) => b.textContent.includes(${JSON.stringify(answer.press)}))`);
      assert.ok(n >= 0, answer.press);
      await p.press(`#make-choices button:nth-child(${n + 1})`);
    }
    now = await settled(h, now);
    await look(`2-after-answer-${i + 1}`);
  }
  assert.equal(now, "can");
  assert.equal(await h.text("make-said"), `The part: ${measures}`);
  await p.press("#make-save");
  const name = file.split("/").at(-1).replace(/\.pdf$/, ".sc");
  const saved = await h.downloaded(name);
  assert.equal(saved.subarray(0, 2).toString(), "PK");
  await h.until(`${h.id("make-done")}.checkVisibility()`);
  await look("3-saved");
  assert.equal(await h.text("make-name"), name);
  assert.equal(await h.run("(() => { const e = new Event('beforeunload', { cancelable: true }); dispatchEvent(e); return e.defaultPrevented; })()"), false, "the page can be closed");
  // The drawing as it is in the file, for who looks at the pictures.
  const png = saved.indexOf(Buffer.from([0x89, 0x50, 0x4e, 0x47]));
  await writeFile(join(h.out, "4-in-the-file.png"), saved.subarray(png, saved.indexOf("IEND", png) + 8));
  await writeFile(join(h.out, "way.json"), JSON.stringify({ name, measures, presses: p.presses, typed: p.typed }));
  console.log(`${name}: ${p.presses} presses and ${p.typed} numbers after the drawing is open`);
  return p;
}

const PLATE = [["How thick is the part?", "10"], ["Is this in the middle of its view: the hole Ø32 and the distance 50?", { press: "Yes" }]];
const BRACKET = [["from the lower edge of the front view", ".5"], ["Does the hole Ø.750 go through?", { press: "Yes" }], ["How do the views stand", { press: "third angle" }], ["from the left edge of the view from the right", "1"]];

await test("a plate at 1440", WIDE, (h) => way(h, drawing("01-plate"), PLATE, "130 x 80 x 10 mm"));
await test("a plate at 390", PHONE, (h) => way(h, drawing("01-plate"), PLATE, "130 x 80 x 10 mm", true));
await test("a bracket at 1440", WIDE, (h) => way(h, drawing("02-bracket"), BRACKET, "6 x 4.5 x 2 in"));
await test("a bracket at 390", PHONE, (h) => way(h, drawing("02-bracket"), BRACKET, "6 x 4.5 x 2 in", true));
await test("a shop sheet at 1440", WIDE, (h) => way(h, drawing("15-shop-sheet"), [], "5 x 1.75 x 3 in"));
await test("a shop sheet at 390", PHONE, (h) => way(h, drawing("15-shop-sheet"), [], "5 x 1.75 x 3 in", true));

// Sheets that need no answer (plugin/importer/ci/sheets.py).
async function made(h, name, measures) {
  const done = spawnSync("python3", ["-I", root("plugin/importer/ci/sheets.py"), h.out], { encoding: "utf8" });
  assert.equal(done.status, 0, done.stderr);
  const { presses } = await way(h, join(h.out, `${name}.pdf`), [], measures);
  assert.equal(presses, 1, "drop, look, save");
}
await test("the made plate", WIDE, (h) => made(h, "plate", "100 x 60 x 8 mm"));
await test("the made angle bar", WIDE, (h) => made(h, "bar", "80 x 40 x 20 mm"));
await test("the made block", WIDE, (h) => made(h, "block", "90 x 30 x 40 mm"));
await test("the made pin", WIDE, (h) => made(h, "pin", "90 x 30 x 30 mm"));
await test("the made bush", WIDE, (h) => made(h, "bush", "50 x 40 x 40 mm"));

// The way before there was a button for the part: the same sheet, up to the file for the plugin.
await test("a shop sheet by the longer way", WIDE, async (h) => {
  const p = person(h, false);
  await h.choose(drawing("15-shop-sheet"));
  await settled(h);
  await p.press("#all-steps > summary");
  p.presses = 0; // there was nothing to open before
  if (await visible(h, "to-2")) await p.press("#to-2");
  await p.press("#confirm-all");
  await p.press("#ask-yes");
  await h.says("sizes confirmed");
  for (let i = 0; i < 60 && await visible(h, "dimension"); i += 1) {
    await p.press("#add");
    await h.still();
  }
  await p.press("#to-3");
  await h.until(`!/^(Looking|$)/.test(${h.id("for-part")}.textContent)`);
  await p.press("#save-work");
  await h.downloaded("drawing.pdf2sc.json");
  console.log(`the shop sheet by the longer way: ${p.presses} presses on the page, and then the plugin`);
});

await test("what else a person can answer", WIDE, async (h) => {
  const p = person(h, false);
  await h.choose(drawing("01-plate"));
  let now = await settled(h);
  await p.press("#make-value");
  await p.type("0");
  await h.key("Enter");
  await h.until(`${h.id("make-error")}.textContent === "The value must be more than 0."`);
  await h.type("make-value", "10");
  await h.key("Enter");
  now = await settled(h, now);
  await p.press("#make-choices button:last-child");
  now = await settled(h, now);
  assert.match(now, /^How far is the marked place from the/, "who says no is asked where it is");
  await h.picture("place");
  // A number that the lines contradict is not taken; the right ones make the part.
  await p.press("#make-value");
  await p.type("23");
  await h.key("Enter");
  assert.equal(await h.text("make-error"), "The lines of the drawing say something else than 23. Check your number.");
  for (const right of ["65", "40", "15"]) {
    await h.type("make-value", right);
    await h.key("Enter");
    now = await settled(h, now);
  }
  assert.equal(now, "can");
  assert.equal(await h.text("make-said"), "The part: 130 x 80 x 10 mm");
  assert.deepEqual((await readdir(h.out)).filter((n) => n.endsWith(".sc")), []);
});

await test("a size is a press away", WIDE, async (h) => {
  await h.choose(drawing("02-bracket"));
  await settled(h);
  assert.equal(await visible(h, "all-steps") && await visible(h, "step-2"), false);
  await h.press([180, 462]); // on the line of 6.000
  await h.until(`${h.id("dimension")}.checkVisibility()`);
  assert.equal(await h.run(`${h.id("value")}.value`), "6.000");
  await h.picture("size");
});

await test("a size that does not fit makes no part", WIDE, async (h) => {
  assert.equal(spawnSync("python3", ["-I", root("plugin/importer/ci/sheets.py"), h.out]).status, 0);
  await h.choose(join(h.out, "bar.pdf"));
  assert.equal(await settled(h), "can");
  await h.click("to-2");
  const change = async (from, to) => {
    await h.run(`[...document.querySelectorAll("#list .row")].find((r) => r.querySelector(".v").textContent === "${from} mm").click()`);
    await h.type("value", to);
    await h.click("add");
  };
  await change(20, 25);
  await h.until(`${h.id("make-said")}.textContent.startsWith("No part can be made")`);
  assert.equal(await visible(h, "make-save"), false);
  await h.picture("does-not-fit");
  await change(25, 20);
  await h.until(`${h.id("make-said")}.textContent === "The part: 80 x 40 x 20 mm"`);
});

await test("an unknown unit is the first question", WIDE, async (h) => {
  await h.choose(drawing("11-no-scale"));
  const now = await settled(h);
  assert.match(now, /^Are the sizes in millimeters or in inches\?/);
  await h.picture("unit");
  await h.run(`document.querySelector("#make-choices button").click()`);
  assert.match(await settled(h, now), /^How thick is the part\?/);
  assert.equal(await h.text("make-label"), "Thickness in millimeters");
});

await test("a picture has the steps by hand", WIDE, async (h) => {
  await h.choose(root("tests/public/v-jaw.png"));
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
  assert.equal(await visible(h, "make"), false);
  assert.equal(await visible(h, "step-1"), true);
});
