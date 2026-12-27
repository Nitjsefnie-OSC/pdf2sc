// One tap does one thing (#32): what comes under a finger while it sets a point, takes a mark or moves one is not
// pressed by the same tap, on phones held upright and sideways. The browser makes the clicks here, as on a phone:
// they are counted. Usage: node web/tests/taps.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { plate, sleep, test } from "./hands.mjs";

const phone = (width, height) => ({ width, height, scale: 2, mobile: true });
const ENDS = [[172.9, 439.4], [455.6, 438.7]]; // of 100 ±0.1 in 01-plate.pdf
const values = (h) => h.run(`["value", "tolerance", "count", "name"].map((id) => document.getElementById(id).value)`);
const zoom = (h) => h.run(`${h.id("view")}.dataset.matrix.split(",").slice(0, 4).join()`);
const tool = (h, t) => h.run(`document.querySelector('[data-tool="${t}"]').click()`);
const toDrawing = (h) => h.run(`document.querySelector(".stage").scrollIntoView({ block: "start" })`);

// What the browser itself clicks from now on, beside the drawing; the clicks that a script makes are not trusted.
const count = (h) => h.run(`window.clicks = []; addEventListener("click", (e) => { if (e.isTrusted && e.target.id !== "view") window.clicks.push(e.target.id || e.target.tagName); }, true)`);
async function noClick(h, where) {
  await sleep(500); // a browser can send the click of a tap late
  assert.deepEqual(await h.run("window.clicks.splice(0)"), [], `${where}: the tap on the drawing pressed something else, too`);
}

async function finger(h, at) {
  await h.touch("touchStart", [at]);
  await h.touch("touchEnd", []);
}

// A real tap in the middle of a control.
async function tapOn(h, id) {
  await h.run(`${h.id(id)}.scrollIntoView({ block: "center" })`);
  await h.still();
  await finger(h, await h.run(`(({ left, top, width, height }) => [left + width / 2, top + height / 2])(${h.id(id)}.getBoundingClientRect())`));
  await sleep(300);
}

async function lastTap(h) {
  await h.choose(new URL("../../tests/drawings/01-plate.pdf", import.meta.url).pathname);
  await h.says("The page has read this drawing");
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await count(h);
  await tool(h, "length");
  await h.still();
  const before = await zoom(h);
  for (const [i, end] of ENDS.entries()) {
    await h.tap(end);
    await noClick(h, `point ${i + 1}`);
  }
  assert.equal(await zoom(h), before, "the drawing keeps its size");
  assert.deepEqual(await values(h), ["", "", "1", ""], "nothing is filled in by the tap that sets the last point");
  assert.equal(await h.run(`${h.id("doubtful")}.checked`), false);
  assert.match(await h.text("offer"), /100 mm ±0\.1(\?| measured\. Take it\?)$/);
  await h.picture("offer");
  // A tap of its own takes the offer.
  await tapOn(h, "offer");
  assert.deepEqual(await values(h), ["100", "±0.1", "1", ""]);
}

await test("the last tap, sideways", phone(844, 390), lastTap);
await test("the last tap, small and sideways", phone(667, 375), lastTap);
await test("the last tap, upright", phone(375, 667), lastTap);
await test("the last tap, small and upright", phone(360, 640), lastTap);

// The other things that a tap on the drawing brings up: the form of the scale, the form of a mark, a question.
async function otherTaps(h) {
  await h.example();
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await count(h);
  await h.click("set-scale");
  for (const p of [[0, 0], [120, 0]]) {
    await h.tap(plate(...p));
    await noClick(h, "the known length");
  }
  assert.equal(await h.run("document.activeElement.id"), "distance");
  await h.type("distance", "120");
  await h.run(`${h.id("scale-form")}.requestSubmit()`);
  await h.click("to-2");
  await tool(h, "length");
  for (const p of [[15, 65], [105, 65]]) await h.tap(plate(...p));
  await noClick(h, "a length");
  await h.type("value", "90");
  await h.run(`${h.id("dimension")}.requestSubmit()`);
  await h.says("Added 1");
  // A mark: its form opens.
  await toDrawing(h);
  await h.tap(plate(30, 65));
  await noClick(h, "a mark");
  assert.equal(await h.text("form-title"), "Change 1. Length");
  // A point that is moved so little that a browser still takes it for a tap.
  await toDrawing(h);
  const [x, y] = await h.at(plate(105, 65));
  await h.touch("touchStart", [[x, y]]);
  await h.touch("touchMove", [[x + 8, y]]);
  await h.touch("touchEnd", []);
  await noClick(h, "a point that is moved");
  // A question, over the whole page: the tap that asks it does not answer it.
  await h.type("value", "91");
  await toDrawing(h);
  for (const [right, down] of [[0.15, 0.95], [0.3, 0.95], [0.5, 0.7], [0.75, 0.7]]) { // not on the zoom buttons
    await h.still();
    await finger(h, await h.run(`(({ left, top, width, height }) => [left + width * ${right}, top + height * ${down}])(${h.id("view")}.getBoundingClientRect())`));
    await noClick(h, "a question");
    assert.equal(await h.run(`${h.id("ask")}.open`), true, "the question waits for its answer");
    await h.click("ask-no");
  }
  assert.equal(await h.run(`${h.id("value")}.value`), "91");
}
await test("other taps, sideways", phone(844, 390), otherTaps);
await test("other taps, upright", phone(390, 844), otherTaps);

// A tap on the drawing ends the typing in a field, as a click of the mouse does.
await test("a tap ends the typing", phone(390, 844), async (h) => {
  await h.example();
  await h.run(`${h.id("distance")}.closest("form").hidden = false`);
  await h.run(`${h.id("distance")}.focus({ preventScroll: true })`);
  await h.tap(plate(60, 40));
  await sleep(300);
  assert.equal(await h.run("document.activeElement.id"), "view");
});

// A narrow window with a mouse and a touch screen: the first touch does not move what it presses.
await test("a finger after the mouse", { width: 700, height: 900 }, async (h) => {
  await h.example();
  await h.send("Emulation.setTouchEmulationEnabled", { enabled: true });
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  for (const p of [[60, 40], [62, 42]]) await h.mouse("mouseMoved", await h.at(plate(...p)), { button: "none" });
  await tool(h, "length");
  await h.still();
  const top = () => h.run(`${h.id("view")}.getBoundingClientRect().top`);
  const at = await h.at(plate(15, 65));
  const before = await top();
  await h.touch("touchStart", [at]);
  await h.still();
  assert.equal(await top(), before, "nothing moves while the finger is down");
  await h.touch("touchEnd", []);
  await h.still();
  assert.equal(await h.text("guide-text"), "Press its other end.");
  assert.equal(await h.run(`${h.id("tip")}.classList.contains("docked")`), true, "the next step stands at the edge of the drawing");
  await tapOn(h, "stop-mark");
  assert.equal(await h.run(`${h.id("guide")}.checkVisibility()`), false, "Cancel is what was pressed");
});
