// What the browser tests of the list of a flat part do with it (#31): open a painted drawing, look at each size, go to the steps by
// hand and back. Original code, no packages.

import assert from "node:assert/strict";
import { png } from "./files.mjs";
import { paint, PLATE } from "./flat-paint.mjs";
import { sleep } from "./hands.mjs";

export const pngOf = ({ w, h, g }) => {
  const rows = Buffer.alloc((w + 1) * h);
  for (let y = 0; y < h; y += 1) rows.set(g.subarray(y * w, (y + 1) * w), y * (w + 1) + 1);
  return png(w, h, rows);
};
export const other = (by) => ({ ...PLATE, sizes: PLATE.sizes.map(by).filter(Boolean) });
// A picture with numbers only does not prove which way is up, so the page asks (decision 5); words such as THRU prove it.
export const open = async (h, part, asks = true) => {
  await h.choose(await h.file("part.png", pngOf(paint(part).pic)));
  if (asks) {
    await h.until(`${h.id("way")}.open`, 130_000);
    await h.click("way-yes");
  }
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert && !${h.id("way")}.open`, 130_000);
  assert.equal(await h.run(`${h.id("flat-check")}.hidden`), false, "the step Check is there");
};
export const rows = (h) => h.run(`[...document.querySelectorAll("#flat-list button")].map((b) => [...b.children].map((s) => s.textContent).join(" | "))`);
export const way = (h) => h.run(`document.querySelector("#path-steps [aria-current]").textContent`);
export const pressed = (h, words) => h.run(`[...document.querySelectorAll("#flat-choices button")].find((b) => b.textContent === ${JSON.stringify(words)}).click()`);
export const asked = async (h) => ((await h.run(`${h.id("flat-ask")}.hidden`)) ? null : h.text("flat-question"));
export const entered = async (h, text) => {
  await h.type("flat-value", text);
  await h.run(`${h.id("flat-form")}.requestSubmit()`);
};
export const row = (h, text) => h.run(`[...document.querySelectorAll("#flat-list button")].find((b) => b.textContent.startsWith(${JSON.stringify(text)})).click()`);
export const focus = (h) => h.run("document.activeElement.id");
export const canGet = (h) => h.run(`${h.id("flat-ok")}.checkVisibility()`);
// Looks at the sizes one by one, as long as nothing else is asked: how many there were.
export const look = async (h) => {
  let n = 0;
  while (/Compare each digit with the picture\./.test((await asked(h)) ?? "")) {
    assert.equal(await h.run(`document.querySelectorAll("#flat-piece canvas").length`), 1, "the piece of the picture stands beside it");
    assert.equal(await canGet(h), false, "one button for the next step");
    await pressed(h, "Yes, this is right");
    assert.match(await focus(h), /^flat-(question|sum)$/, "the keys go on at what is new");
    n += 1;
    assert.ok(n < 40);
  }
  return n;
};
// The file that the browser has just saved.
export const saved = async (h) => {
  const name = await h.text("flat-name");
  assert.match(name, /^part-[0-9a-z]{5}\.pdf2sc\.json$/);
  return JSON.parse(await h.downloaded(name));
};
export const texts = ({ dimensions }) => dimensions.map((d) => d.text).sort();

// In step 2 of the way by hand: opens the row with this value, types into one field, and confirms it.
export const byHand = async (h, value, field, text) => {
  await h.click("to-2");
  await h.run(`[...document.querySelectorAll("#list .row")].find((b) => b.querySelector(".v").textContent === ${JSON.stringify(value)}).click()`);
  await h.until(`!${h.id("dimension")}.hidden`);
  await h.type(field, text);
  await h.click("add");
  await sleep(100);
};
export const toList = async (h) => {
  await h.click("to-3");
  await sleep(100);
  await h.click("to-list");
  await sleep(100);
};
