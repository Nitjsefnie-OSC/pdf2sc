// The page's own example (#151), as a new person goes through it: open it, confirm all, save. With a mouse, on a phone with a
// finger, and with keys only. tools/roundtrip/test_example.py gives the saved files to the plugin, which has to build the part.
// Usage: node web/tests/example.mjs <built page> <folder> [chrome] [test]. Original code, no packages.

import assert from "node:assert/strict";
import { fits, test } from "./hands.mjs";

// Where a control is in the window, after it is brought into sight, and that nothing covers it.
async function middle(h, id) {
  await h.until(`${h.id(id)}.checkVisibility() && !${h.id(id)}.disabled && !${h.id(id)}.closest("[inert]")`);
  await h.run(`${h.id(id)}.scrollIntoView({ block: "center" })`);
  await h.still();
  const at = await h.run(`(({ left, top, width, height }) => [left + width / 2, top + height / 2])(${h.id(id)}.getBoundingClientRect())`);
  assert.equal(await h.run(`${h.id(id)}.contains(document.elementFromPoint(${at}))`), true, `${id} is covered`);
  return at;
}

const HANDS = {
  mouse: async (h, id) => {
    const at = await middle(h, id);
    await h.mouse("mousePressed", at);
    await h.mouse("mouseReleased", at);
  },
  finger: async (h, id) => {
    await h.touch("touchStart", [await middle(h, id)]);
    await h.touch("touchEnd", []);
  },
  keys: async (h, id) => {
    await h.until(`${h.id(id)}.checkVisibility() && !${h.id(id)}.disabled && !${h.id(id)}.closest("[inert]")`);
    await h.tabTo(`e.id === "${id}"`);
    await h.key("Enter");
  },
};

async function way(h, hand) {
  const press = (id) => HANDS[hand](h, id);
  const look = async (name) => {
    await fits(h, name);
    await h.run("scrollTo(0, 0)");
    await h.picture(name);
  };
  await press("example");
  await h.says("The page has read this drawing");
  assert.equal(await h.run(`${h.id("turn")}.valueAsNumber`), 0, "it lies straight");
  await look("1-example");
  await press("to-2");
  const n = (await h.rows()).length;
  assert.equal(await h.text("left"), `All ${n} sizes are read, and they fit. Confirm them with one press.`);
  await look("2-read");
  await press("confirm-all");
  await h.until(`${h.id("ask")}.open`);
  await press("ask-yes");
  await h.until(`!${h.id("ask")}.open`);
  await press("to-3");
  assert.match(await h.text("summary"), new RegExp(`^${n} dimensions, none of them open\\.`));
  await h.until(`${h.id("for-part")}.textContent === "The SolidCraft plugin can build this part."`);
  await look("3-save");
  await press("save-work");
  const work = JSON.parse(await h.downloaded("the example.pdf2sc.json"));
  assert.equal(work.dimensions.length, n);
  assert.ok(work.dimensions.every((d) => d.confirmed));
}

await test("the example with a mouse", {}, (h) => way(h, "mouse"));
await test("the example on a phone", { width: 390, height: 844, scale: 2, mobile: true }, (h) => way(h, "finger"));
await test("the example with keys only", {}, (h) => way(h, "keys"));
