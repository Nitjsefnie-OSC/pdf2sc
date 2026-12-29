// Save for SolidCraft (#189): what stands on the sheet and is not used, what a person has typed, and what nobody has read yet is
// not passed over. Usage: node web/tests/passed-over.mjs <built page> <folder> [chrome] [test]. Original code, no packages.

import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readdir, readFile, rm } from "node:fs/promises";
import { join } from "node:path";
import { fits, sleep, test } from "./hands.mjs";
import { drawing, PHONE, root, settled, state, visible, WIDE } from "./part.mjs";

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
      assert.equal(["On the drawing stands", "The material on the drawing"].some((s) => now.includes(`${s}: "${words}".`)), Boolean(words), now);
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
    const then = await settled(h, now);
    await h.picture(`deep-${deep}`);
    if (deep === 10) { // just as deep: it goes through, and that is a point to check
      assert.equal(then, "can");
      assert.match(await h.text("make-sizes"), /Ø12.*the hole Ø12 goes through: with X 10 DEEP it is as deep as the part is thick/);
      break;
    }
    assert.match(then, /^No part can be made from this drawing yet: a hole that is deeper than the part is thick \(Ø12: X 30 DEEP, the part is 10 thick\)\.$/);
    assert.match(await h.text("make-instead"), /It is no finished part, and its name says so\./);
    // The button leads to the number that was typed, and a right one makes the part.
    await h.click("make-to-size");
    assert.equal(await h.run(`${h.id("value")}.value`), "10");
    await h.type("value", "40");
    await h.click("add");
    await h.until(`${h.id("make-said")}.textContent === "The part: 100 x 60 x 40 mm"`);
  }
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
  await python(h, "web/tests/no_scale.py");
  await h.choose(join(h.out, "no-scale-bracket.pdf"));
  let now = await settled(h);
  await h.run(`${h.id("make-value")}.focus()`);
  await h.key(".");
  await h.key("5");
  await hold(h);
  now = await settled(h, now);
  assert.match(now, /^How do the views stand/);
  assert.equal(await h.run("document.activeElement.id"), "make-question");
  // The first choice is one Tab away, and a held key takes only this one.
  await h.key("Tab");
  await hold(h);
  now = await settled(h, now);
  assert.match(now, /from the left edge of the view from the right/);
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
