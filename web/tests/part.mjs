// What the tests of the button for the part share (#189): make.mjs and passed-over.mjs. Original code.

import assert from "node:assert/strict";
import { fileURLToPath } from "node:url";

export const root = (name) => fileURLToPath(new URL(`../../${name}`, import.meta.url));
export const drawing = (name) => root(`tests/drawings/${name}.pdf`);
export const WIDE = { width: 1440, height: 900, closed: true };
export const PHONE = { width: 390, height: 844, scale: 2, mobile: true, closed: true };

// A person who presses what is in sight: nothing covers it, and it is counted.
export function person(h, finger) {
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

export const visible = (h, id) => h.run(`${h.id(id)}.checkVisibility()`);
// "can" only for a part: without one the same button saves its views and sizes (#201).
export const state = (h) => h.run(`${h.id("make-save")}.checkVisibility() && !${h.id("make-instead")}.textContent ? (${h.id("make-save")}.disabled ? ${h.id("make-question")}.textContent : "can") : ${h.id("make-said")}.textContent`);
export async function settled(h, before = null) {
  await h.until(`!/^(Looking|Making)/.test(${h.id("make-said")}.textContent) && !${h.id("work")}.hidden && !${h.id("view")}.inert`);
  if (before !== null) await h.until(`${h.id("make-ask")}.hidden || ${h.id("make-question")}.textContent !== ${JSON.stringify(before)}`);
  return state(h);
}
