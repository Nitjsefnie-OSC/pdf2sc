// From the list of a flat part to the steps by hand and back, when the reading has changed in between (#150).
// Usage: node web/tests/flat-hand.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { asked, byHand, entered, look, open, row, rows, toList, way } from "./flat-hands.mjs";
import { PLATE } from "./flat-paint.mjs";
import { sleep, test } from "./hands.mjs";

const isAsked = (h) => h.run(`${h.id("ask")}.open`);
const toHand = async (h) => {
  await h.click("flat-hand");
  await sleep(100);
  assert.equal(await isAsked(h), false, "the answers stay in the list, so nothing is asked");
};
const inList = async (h, start) => (await rows(h)).find((r) => r.startsWith(start));

await test("a tolerance by hand does not take back the number of the list", {}, async (h) => {
  await open(h, PLATE);
  await look(h);
  await row(h, "9 mm");
  await entered(h, "8");
  await toHand(h);
  await byHand(h, "9 mm", "tolerance", "±0.1");
  await toList(h);
  assert.equal(await isAsked(h), false);
  assert.match(await h.text("status"), /^Asked again, because the list had another number: Length 9, now 9 ±0\.1\./);
  assert.match(await asked(h), /^Is this 9 ±0\.1 mm\?/);
  assert.match(await inList(h, "9 ±0.1 mm"), /Look at it$/);
});

await test("a correction by hand stays after the proposals are taken away", {}, async (h) => {
  await open(h, PLATE);
  await toHand(h);
  await byHand(h, "9 mm", "value", "8");
  await h.run(`document.querySelector('[data-step="1"]').click()`);
  await h.click("by-hand");
  await h.until(`${h.id("ask")}.open`);
  await h.click("ask-yes");
  await sleep(100);
  await toList(h);
  const question = await h.text("ask-text");
  assert.match(question, /Only there: deleted: /, "what is not in the steps by hand any more is named");
  assert.doesNotMatch(question, /9, now 8/);
  await h.click("ask-yes");
  await sleep(100);
  assert.match(await way(h), /Check/);
  assert.match(await h.text("status"), /^Taken over from your work by hand: Length 9, now 8\./);
  assert.match(await inList(h, "8 mm"), /You said$/);
});

await test("turned and turned back, each size is still the same one", {}, async (h) => {
  await open(h, PLATE);
  await toHand(h);
  await h.click("to-2");
  await h.run(`[...document.querySelectorAll("#list .row")].find((b) => b.querySelector(".v").textContent === "58 mm").click()`);
  await h.until(`!${h.id("dimension")}.hidden`);
  await h.click("add");
  await sleep(100);
  await h.run(`document.querySelector('[data-step="1"]').click()`);
  for (const [turn, there] of [["turn-right", "90"], ["turn-left", "0"]]) {
    await h.click(turn);
    assert.equal(await h.run(`${h.id("turn")}.value`), there);
    await h.until(`${h.id("status")}.textContent.startsWith("The page has read the drawing again")`, 130_000);
  }
  await toList(h);
  assert.equal(await isAsked(h), false, (await isAsked(h)) ? await h.text("ask-text") : "");
  assert.match(await h.text("status"), /^Taken over from your work by hand: Length 58\.$/);
  assert.match(await inList(h, "58 mm"), /Right$/);
  assert.equal((await rows(h)).length, 13);
});

await test("the answers in the list stay while the person marks by hand", {}, async (h) => {
  await open(h, PLATE);
  await look(h);
  await row(h, "9 mm");
  // Only what is typed and not taken gets lost.
  await h.type("flat-value", "7");
  await h.click("flat-hand");
  await h.until(`${h.id("ask")}.open`);
  assert.equal(await h.text("ask-text"), "This is not kept yet: a size in the list (7). Leave it and lose it?");
  await h.click("ask-no");
  await h.type("flat-value", "");
  await toHand(h);
  assert.equal(await isAsked(h), false);
  await toList(h);
  assert.equal(await isAsked(h), false);
  assert.ok((await rows(h)).every((r) => !/Look at it/.test(r)), "each answer is still there");
  // Another drawing would take them away, also from the steps by hand.
  await toHand(h);
  await h.click("another");
  await h.until(`${h.id("ask")}.open`);
  assert.match(await h.text("ask-text"), /^Your work is not saved\./);
  await h.click("ask-no");
});
