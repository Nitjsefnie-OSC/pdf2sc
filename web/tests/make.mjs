// Save for SolidCraft (#189), as somebody who sees the page for the first time: drop the drawing, answer what is missing, save.
// Each press is counted, with a mouse at 1440 and a finger at 390. tools/roundtrip/test_saved.py opens the saved files in
// SolidCraft. Usage: node web/tests/make.mjs <built page> <folder> [chrome] [test]. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdir, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { fits, sleep, test } from "./hands.mjs";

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
  await h.downloaded(h.as());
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
  assert.equal(await visible(h, "make-unused"), false, "the unit comes first");
  await h.picture("unit");
  await h.run(`document.querySelector("#make-choices button").click()`);
  assert.match(await settled(h, now), /^How thick is the part\?/);
  assert.equal(await h.text("make-label"), "Thickness in millimeters");
  assert.match(await h.run(`${h.id("make-unused")}.innerText`), /"3 SIDES"/);
});

await test("a picture has the steps by hand", WIDE, async (h) => {
  await h.choose(root("tests/public/v-jaw.png"));
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
  assert.equal(await visible(h, "make"), false);
  assert.equal(await visible(h, "step-1"), true);
});

// What a person has typed or not read is not passed over.
async function python(h, script) {
  assert.equal(spawnSync("python3", ["-I", root(script), h.out]).status, 0);
  for (const old of await files(h)) await rm(join(h.out, old)); // of a run before
}
const press = (h, text) => h.run(`[...document.querySelectorAll("#list .row")].find((r) => r.querySelector(".v").textContent === ${JSON.stringify(text)}).click()`);
const closing = (h) => h.run("!dispatchEvent(new Event('beforeunload', { cancelable: true }))");
async function hold(h) {
  const enter = { key: "Enter", code: "Enter", windowsVirtualKeyCode: 13 };
  for (let i = 0; i < 15; i += 1) {
    await h.send("Input.dispatchKeyEvent", { type: "keyDown", text: "\r", autoRepeat: i > 0, ...enter });
    await sleep(60);
  }
  await h.send("Input.dispatchKeyEvent", { type: "keyUp", ...enter });
}
const files = async (h) => (await readdir(h.out)).filter((n) => n.endsWith(".sc"));

await test("a text that no size has stands beside the button", PHONE, async (h) => {
  await python(h, "web/tests/unused.py");
  for (const [name, words] of Object.entries(JSON.parse(await readFile(join(h.out, "unused.json"), "utf8")))) {
    await h.choose(join(h.out, `${name}.pdf`));
    await h.until(`${h.id("view")}.inert`); // it opens
    const now = await settled(h);
    assert.equal(await visible(h, "make-unused"), Boolean(words), `${name}: ${now}`);
    if (words) assert.ok((await h.run(`${h.id("make-unused")}.innerText`)).includes(words), `${name}: ${await h.text("make-unused")}`);
    if (name.startsWith("thick-")) {
      assert.match(now, /^How thick is the part\? The page found one view, and no size for this\./);
      assert.equal(now.includes(`On the drawing stands: "${words}".`), Boolean(words), now);
    } else assert.equal(now, "can", name);
    if (["thick-1", "holes-1"].includes(name)) await h.picture(name);
  }
  for (const [i, words] of JSON.parse(await readFile(join(h.out, "materials.json"), "utf8")).entries()) {
    await h.choose(join(h.out, `material-${i + 1}.pdf`));
    await h.until(`${h.id("view")}.inert`);
    assert.match(await settled(h), new RegExp(`(?:The material on the drawing|On the drawing stands): "[^"]*${words}"\\.$`));
  }
  await fits(h, "the last one");
});

await test("a thickness that a hole contradicts", PHONE, async (h) => {
  await python(h, "web/tests/unused.py");
  for (const deep of [30, 10]) {
    await h.choose(join(h.out, `deep-${deep}.pdf`));
    if (deep === 10) { // the thickness of the first one is not saved
      await h.until(`${h.id("ask")}.open`);
      await h.click("ask-yes");
    }
    await h.until(`${h.id("view")}.inert`);
    const now = await settled(h);
    assert.match(now, /^How thick is the part\?/);
    await h.type("make-value", "10");
    await h.run(`${h.id("make-form")}.requestSubmit()`);
    assert.match(await settled(h, now), new RegExp(`^No part can be made from this drawing yet: sizes that do not add up \\(thickness 10, but the hole Ø12 says .*${deep}.*: `));
    assert.equal(await visible(h, "make-save"), false);
    await h.picture(`deep-${deep}`);
  }
  // The button leads to the number that was typed, and a right one makes the part.
  await h.click("make-to-size");
  assert.equal(await h.run(`${h.id("value")}.value`), "10");
  await h.type("value", "40");
  await h.click("add");
  await h.until(`${h.id("make-said")}.textContent === "The part: 100 x 60 x 40 mm"`);
  await fits(h, "the last one");
});

await test("a change that is typed and not kept", WIDE, async (h) => {
  await python(h, "plugin/importer/ci/sheets.py");
  await h.choose(join(h.out, "bar.pdf"));
  assert.equal(await settled(h), "can");
  await h.click("to-2");
  await press(h, "80 mm");
  await h.type("value", "85");
  await h.click("make-save");
  await h.until(`${h.id("ask")}.open`);
  assert.match(await h.text("ask-text"), /not kept yet: your change of dimension \d+ \(85\)/);
  await h.click("ask-no");
  assert.equal(await h.run(`${h.id("value")}.value`), "85");
  assert.deepEqual(await files(h), []);
  await h.click("make-save");
  await h.until(`${h.id("ask")}.open`);
  // No, and Save again at once: the browser says a moment later that the first window is closed. That is no answer to the second.
  await h.run(`${h.id("ask-no")}.click(); ${h.id("make-save")}.click()`);
  await sleep(300);
  await h.until(`${h.id("ask")}.open`);
  await h.click("ask-yes");
  await h.downloaded("bar.sc");
  await h.until(`${h.id("make-done")}.checkVisibility()`);
  assert.equal(await visible(h, "dimension"), false, "the form is closed");
  // An answer to a question asks in the same way.
  await h.choose(drawing("01-plate"));
  await h.until(`${h.id("make-question")}.checkVisibility()`);
  const now = await settled(h);
  await h.press([300, 465]);
  await h.until(`${h.id("dimension")}.checkVisibility()`);
  const old = await h.run(`${h.id("value")}.value`);
  await h.type("value", "131");
  await h.type("make-value", "10");
  await h.run(`${h.id("make-form")}.requestSubmit()`);
  await h.until(`${h.id("ask")}.open`);
  await h.click("ask-no");
  assert.notEqual(old, "131");
  assert.deepEqual([await h.run(`${h.id("value")}.value`), await h.run(`${h.id("make-value")}.value`), await state(h)], ["131", "10", now]);
  assert.equal(await closing(h), true, "a number that is typed asks too");
});

await test("a key that is held down answers one question", WIDE, async (h) => {
  await h.choose(drawing("02-bracket"));
  let now = await settled(h);
  await h.run(`${h.id("make-value")}.focus()`);
  await h.key(".");
  await h.key("5");
  await hold(h);
  now = await settled(h, now);
  assert.match(now, /^Does the hole Ø\.750 go through\?/);
  assert.equal(await h.run("document.activeElement.id"), "make-question");
  // The first choice is one Tab away, and a held key takes only this one.
  await h.key("Tab");
  await hold(h);
  now = await settled(h, now);
  assert.match(now, /^How do the views stand/);
});

await test("a held key does not save", WIDE, async (h) => {
  await python(h, "web/tests/unused.py");
  await h.choose(join(h.out, "thick-nowhere.pdf"));
  assert.match(await settled(h), /^How thick/);
  await h.run(`${h.id("make-value")}.focus()`);
  await h.key("9");
  await hold(h);
  assert.equal(await h.text("make-said"), "The part: 100 x 60 x 9 mm");
  assert.equal(await h.run("document.activeElement.id"), "make-said");
  assert.deepEqual(await files(h), []);
});

await test("a picture behind the sheet does not take the part away", WIDE, async (h) => {
  await python(h, "web/tests/unused.py");
  await h.choose(join(h.out, "noise.pdf"));
  assert.equal(await settled(h), "can");
  await h.click("make-save");
  const saved = await h.downloaded("noise.sc");
  const png = saved.indexOf(Buffer.from([0x89, 0x50, 0x4e, 0x47]));
  const size = saved.indexOf("IEND", png) + 8 - png;
  assert.ok(png > 0 && size <= 16 * 1024 * 1024 && size > 4 * 1024 * 1024, `${size} bytes`);
  console.log(`the picture in the file: ${saved.readUInt32BE(png + 16)} x ${saved.readUInt32BE(png + 20)} pixels, ${size} bytes`);
});

await test("what was checked by hand is not saved with the part", WIDE, async (h) => {
  await python(h, "plugin/importer/ci/sheets.py");
  await h.choose(join(h.out, "bar.pdf"));
  assert.equal(await settled(h), "can");
  await h.click("make-save");
  await h.downloaded("bar.sc");
  await h.until(`${h.id("make-done")}.checkVisibility()`);
  assert.deepEqual([await visible(h, "make-keep"), await closing(h)], [false, false], "nothing was done by hand");
  await h.click("to-2");
  await press(h, "80 mm");
  await h.click("add");
  await h.click("make-save"); // at once: the page has not looked at the change yet
  await h.until(`${h.id("make-keep")}.checkVisibility()`);
  await sleep(400);
  assert.equal(await visible(h, "make-keep"), true, "it stays");
  assert.equal(await closing(h), true, "the page asks before a confirmed size is lost");
  await h.picture("not-saved");
  await h.click("to-3");
  await h.save();
  assert.equal(await closing(h), false);
});

await test("a strange thickness is asked once more", WIDE, async (h) => {
  await h.choose(drawing("01-plate"));
  const now = await settled(h);
  for (const strange of ["1000000", "0.001"]) {
    await h.type("make-value", strange);
    await h.run(`${h.id("make-form")}.requestSubmit()`);
    await h.until(`${h.id("ask")}.open`);
    assert.equal(await h.text("ask-text"), `The largest size on the drawing is 130 mm. Is the part really ${strange} mm thick?`);
    await h.click("ask-no");
    assert.equal(await state(h), now);
  }
});
