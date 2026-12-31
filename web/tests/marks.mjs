// Marking by hand (#32): the order side, corner, side; what to press next stands under the button and beside the
// pointer; a line runs to the pointer; one press back; the number stays free; a near number is offered. With a mouse,
// fingers and keys. Usage: node web/tests/marks.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { join } from "node:path";
import { fits, plate, sleep, test } from "./hands.mjs";

const PHONE = { width: 390, height: 844, scale: 3, mobile: true };
const tool = (h, t) => h.run(`document.querySelector('[data-tool="${t}"]').click()`);
const box = (h, id) => h.run(`(({ left, top, right, bottom }) => ({ left, top, right, bottom }))(${h.id(id)}.getBoundingClientRect())`);
// The hand is on the mouse: it has moved, over the buttons, before it comes to the drawing.
const withMouse = (h) => h.mouse("mouseMoved", [1000, 60], { button: "none" });
const shown = (h, id) => h.run(`${h.id(id)}.checkVisibility({ visibilityProperty: true })`);
const lit = (h, id) => h.run(`[...document.querySelectorAll("#${id} .now text")].map((e) => e.textContent).join()`);
const turned = ([x, y], degrees, r) => [x + r * Math.cos((degrees * Math.PI) / 180), y + r * Math.sin((degrees * Math.PI) / 180)];
const CORNER = [60, 40];
const [ONE, OTHER] = [turned(CORNER, 0, 55), turned(CORNER, 144, 55)];
const between = (a, b, t) => [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])];
const along = (a, b) => Array.from({ length: 21 }, (_, i) => between(a, b, 0.3 + i * 0.02));

// How many of the places, in millimeters on the plate, have the purple of a mark that is being set.
async function purple(h, places) {
  let n = 0;
  for (const p of places) {
    const [r, g, b] = await h.color(plate(...p));
    if (r > 60 && r < 130 && g < 90 && b > 130) n += 1;
  }
  return n;
}

async function move(h, place) {
  await h.mouse("mouseMoved", await h.at(plate(...place)), { button: "none" });
  await h.still();
}

// The step is said in both places, for the eyes and for a screen reader, with its press lit.
const STEPS = ["Press one side of the angle, far from its corner.", "Press the corner.", "Press the other side."];
async function step(h, n) {
  const words = STEPS[n - 1];
  await h.until(`${h.id("hint")}.textContent === ${JSON.stringify(`${words} (${n} of 3)`)}`, 5000);
  for (const id of ["guide", "tip"]) {
    assert.equal(await h.text(`${id}-text`), words);
    assert.equal(await lit(h, id), String(n), `${id}: press ${n} is lit`);
  }
  assert.equal(await h.run(`${h.id("hint")}.getAttribute("role")`), "status");
  assert.equal(await shown(h, "guide"), true);
}

// All three points are set: 144 is offered for what a hand can set, and is in the field only after a press.
async function offer(h) {
  assert.deepEqual([await shown(h, "guide"), await shown(h, "tip")], [false, false], "nothing is left to press");
  assert.match(await h.text("offer"), /^(14[34]\.\d+° measured: 144°\?|144° measured\. Take it\?)$/);
  assert.equal(await h.run(`${h.id("value")}.value`), "", "nothing is filled in by itself");
  assert.equal(await h.text("name-example"), "(slope of the side)");
}

await test("an angle with a mouse", {}, async (h) => {
  await h.example();
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await withMouse(h);
  await tool(h, "angle");
  await step(h, 1);
  // Under the button that was pressed.
  assert.equal(await h.run(`${h.id("guide")}.previousElementSibling.dataset.tool`), "angle");
  const button = await h.run(`document.querySelector('[data-tool="angle"]').getBoundingClientRect().bottom`);
  const under = (await box(h, "guide")).top - button;
  assert.ok(under >= 0 && under < 24, `the guide is ${under} px under its button`);
  // Beside the pointer, and not under it.
  assert.equal(await shown(h, "tip"), false, "the pointer is not on the drawing yet");
  for (const place of [[118, 78], [0, 0], ONE]) {
    await move(h, place);
    const at = await h.at(plate(...place));
    const { left, top, right, bottom } = await box(h, "tip");
    const away = Math.hypot(Math.max(left - at[0], 0, at[0] - right), Math.max(top - at[1], 0, at[1] - bottom));
    assert.ok(away > 10 && away < 60, `the tip is ${away} px from the pointer`);
  }
  await h.picture("1-side");
  await h.press(plate(...ONE));
  await step(h, 2);
  const far = [60, 74];
  await move(h, far);
  assert.ok((await purple(h, along(ONE, far))) > 4, "a line runs from the last point to the pointer");
  await h.picture("2-corner");
  // The tip leaves the points free.
  const tip = await box(h, "tip");
  const [x, y] = await h.at(plate(...ONE));
  assert.ok(x < tip.left || x > tip.right || y < tip.top || y > tip.bottom, "the tip covers the last point");
  // A press that cannot be taken is told where the person looks.
  await h.press(plate(-47, 40));
  for (const id of ["guide-text", "tip-text"]) assert.match(await h.text(id), /beside the drawing/);
  // One press back takes one point away.
  await h.press(plate(...far));
  await step(h, 3);
  await h.click("one-back");
  await step(h, 2);
  await h.click("one-back");
  await step(h, 1);
  assert.equal(await shown(h, "one-back"), false);
  await move(h, far);
  assert.equal(await purple(h, along(ONE, far)), 0, "no line without a point");

  await h.press(plate(...ONE));
  await h.press(plate(...CORNER));
  await move(h, OTHER);
  await h.picture("3-other-side");
  await h.press(plate(...OTHER));
  await offer(h);
  await h.picture("4-offer");
  // Where the number of an angle stands, between its sides, nothing of the mark lies.
  const inside = [15, 20, 25, 30].flatMap((r) => [40, 60, 72, 84, 100].map((a) => turned(CORNER, a, r)));
  assert.equal(await purple(h, inside), 0, "the mark covers the place of the number");
  await h.click("offer");
  assert.equal(await h.run(`${h.id("value")}.value`), "144");
  assert.match(await h.text("measured"), /That fits/);
  assert.equal(await shown(h, "offer"), false);
  assert.equal(await h.run("document.activeElement.id"), "add");
  await h.key("Enter");
  await h.says("Added 1: Angle 144°.");
  await h.picture("5-added");

  // The file has the corner first, as before, and opens as before.
  await h.click("to-3");
  const saved = await h.save();
  for (const [i, place] of [CORNER, ONE, OTHER].entries()) {
    const [[x, y], p] = [plate(...place), saved.dimensions[0].points[i]];
    assert.ok(Math.hypot(p[0] - x, p[1] - y) < 2, `point ${i} is at ${p}`);
  }
  await h.load();
  await h.choose(join(h.out, h.as()), h.askew);
  await h.says("Choose what you want to mark.");
  assert.deepEqual(await h.rows(), ["1 144° Angle"], "it still fits");
});

await test("each kind has its guide", {}, async (h) => {
  await h.example();
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await withMouse(h);
  await h.click("set-scale");
  assert.equal(await shown(h, "guide"), true);
  await h.picture("scale");
  await h.press(plate(0, 0));
  await h.press(plate(120, 0));
  await h.type("distance", "120");
  await h.run(`${h.id("scale-form")}.requestSubmit()`);
  await h.click("to-2");
  const round = [90, 210, 330].map((a) => turned([60, 40], a, 15));
  const curve = [5, 45, 85].map((a) => turned([112, 72], a, 8));
  const kinds = [
    ["length", [[15, 65], [105, 65]], "(plate length)", /measured: 90 mm\?$|^90 mm measured\. Take it\?$/],
    ["diameter", round, "(bolt hole)", /measured: 30 mm\?$|^30 mm measured\. Take it\?$/],
    ["radius", curve, "(corner of the plate)", /measured: 8 mm\?$|^8 mm measured\. Take it\?$/],
    ["note", [[-25, -50]], null, null],
  ];
  for (const [kind, places, example, offered] of kinds) {
    await tool(h, kind);
    assert.equal(await h.run(`${h.id("guide")}.previousElementSibling.dataset.tool`), kind);
    for (const [i, p] of places.entries()) {
      assert.equal(await lit(h, "guide"), String(i + 1));
      await move(h, p);
      if (i === places.length - 1) await h.picture(kind);
      await h.press(plate(...p));
    }
    if (example) assert.equal(await h.text("name-example"), example);
    if (offered) assert.match(await h.text("offer"), offered);
    else assert.equal(await shown(h, "offer"), false);
    if (kind === "length") assert.equal(await purple(h, along(...places)), 0, "the middle of a length is free for its number");
    await h.picture(`${kind}-form`);
    await h.click("cancel");
  }
  await tool(h, "absent");
  assert.deepEqual([await h.text("name-example"), await shown(h, "guide"), await shown(h, "offer")], ["(plate thickness)", false, false]);
});

await test("an angle with fingers", PHONE, async (h) => {
  await h.example();
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await h.run(`document.querySelector('[data-tool="angle"]').scrollIntoView({ block: "center" })`);
  await tool(h, "angle");
  for (const [i, place] of [ONE, CORNER, OTHER].entries()) {
    await step(h, i + 1);
    // At the upper edge of the drawing, both in view.
    const [tip, view, guide] = [await box(h, "tip"), await box(h, "view"), await box(h, "guide")];
    assert.ok(tip.top >= 0 && tip.bottom <= view.top + 1 && view.top - tip.bottom < 16 && view.bottom <= 844, `the tip is at ${JSON.stringify([tip, view])}`);
    // A browser scrolls by whole pixels, so an edge can be a part of one farther.
    assert.ok(guide.top >= view.bottom && guide.bottom < 845, `the guide is at ${JSON.stringify([guide, view])}`);
    await fits(h, `step ${i + 1}`);
    await h.picture(`phone-${i + 1}`);
    await h.tap(plate(...place));
    if (i === 0) {
      await h.click("one-back");
      await step(h, 1);
      await h.tap(plate(...place));
    }
  }
  await offer(h);
  await fits(h, "offer");
  await h.picture("phone-4-offer");
  await h.click("offer");
  await h.run(`${h.id("dimension")}.requestSubmit()`);
  assert.deepEqual(await h.rows(), ["1 144° Angle"]);
  // With letters twice as large the drawing scrolls: it comes back into sight with what to press.
  await h.run(`document.documentElement.style.fontSize = "200%"`);
  await sleep(200);
  await h.run(`document.querySelector('[data-tool="angle"]').scrollIntoView({ block: "center" })`);
  await tool(h, "angle");
  await h.still();
  assert.ok((await box(h, "tip")).top >= -1 && (await box(h, "view")).top < 700, "large letters: the tip and the drawing are in sight");
  await fits(h, "large letters");
  await h.picture("phone-5-large");
});

await test("an angle with keys only", {}, async (h) => {
  await h.example();
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await withMouse(h);
  await h.tabTo(`e.dataset.tool === "angle"`);
  await h.key("Enter");
  assert.equal(await h.run("document.activeElement.id"), "view");
  await step(h, 1);
  await h.walk(plate(...ONE));
  await step(h, 2);
  assert.equal(await shown(h, "tip"), true, "the tip is beside the cross");
  await h.walk(plate(...CORNER));
  await step(h, 3);
  await h.key("Backspace");
  await step(h, 2);
  await h.walk(plate(60, 74));
  await h.picture("keys");
  await h.key("Backspace");
  await h.walk(plate(...CORNER));
  await h.walk(plate(...OTHER));
  await offer(h);
  await h.tabTo(`e.id === "offer"`);
  await h.key("Enter");
  await h.key("Enter"); // the focus is on "Add"
  await h.says("Added 1: Angle 144°.");
});

await test("the mouse after the keys", {}, async (h) => {
  await h.example();
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await move(h, [60, 74]);
  await tool(h, "length");
  await h.key("Enter"); // the cross, in the middle
  await h.key("Enter"); // the first point
  await h.key("ArrowRight");
  const start = [421, 297.5];
  const place = [100, 60];
  await move(h, place);
  const to = plate(...place);
  let n = 0;
  for (let t = 0.3; t < 0.75; t += 0.02) {
    const [r, g, b] = await h.color(between(start, to, t));
    if (r > 60 && r < 130 && g < 90 && b > 130) n += 1;
  }
  assert.ok(n > 4, "the line runs to the mouse, not to the cross");
  const [x, y] = await h.at(to);
  const { left, top, right, bottom } = await box(h, "tip");
  const away = Math.hypot(Math.max(left - x, 0, x - right), Math.max(top - y, 0, y - bottom));
  assert.ok(away > 10 && away < 60, `the tip is ${away} px from the mouse`);
});

// The page has read 100 ±0.1. The person deletes it and marks its line by hand: the tolerance is not lost.
await test("a number that was read is offered with its tolerance", {}, async (h) => {
  await h.choose(new URL("../../tests/drawings/01-plate.pdf", import.meta.url).pathname);
  await h.says("The page has read this drawing");
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await h.run(`[...document.querySelectorAll("#list .row")].find((b) => b.innerText.includes("±0.1") && b.innerText.includes("100")).click()`);
  await h.click("delete");
  await h.click("ask-yes");
  await h.says("is deleted");
  await tool(h, "length");
  await h.press([172.9, 439.4]);
  await h.press([455.6, 438.7]);
  assert.match(await h.text("offer"), /100 mm ±0\.1(\?| measured\. Take it\?)$/);
  assert.deepEqual(await h.run(`["value", "tolerance"].map((id) => document.getElementById(id).value)`), ["", ""], "nothing is filled in by itself");
  await h.picture("offer");
  await h.click("offer");
  assert.deepEqual(await h.run(`["value", "tolerance", "count"].map((id) => document.getElementById(id).value)`), ["100", "±0.1", "1"]);
  assert.equal(await shown(h, "tolerance"), true, "what was taken is in sight");
  await h.picture("taken");
  await h.click("add");
  await h.says("Added");
  assert.ok((await h.rows()).some((r) => /100 mm ±0\.1 Length$/.test(r)), "the row has its tolerance");
});

// The offer that was taken belongs to the wrong line. The marks go to another line, and what the first offer put into the
// fields goes; what the person typed there stays.
await test("a second offer takes the place of the first", {}, async (h) => {
  const fields = () => h.run(`["value", "tolerance", "count", "words"].map((id) => document.getElementById(id).value)`);
  const [hundred, wide] = [[[172.5, 439], [456, 439]], [[130, 457], [498.5, 457]]];
  await h.choose(new URL("../../tests/drawings/01-plate.pdf", import.meta.url).pathname);
  await h.says("The page has read this drawing");
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  for (const own of [false, true]) {
    await tool(h, "length");
    for (const p of hundred) await h.press(p);
    await h.click("offer");
    assert.deepEqual(await fields(), ["100", "±0.1", "1", ""]);
    if (own) await h.type("tolerance", "±0.3");
    await h.type("value", "");
    await h.click("move");
    for (const i of [1, 0]) await (await h.dragTo(hundred[i], wide[i]))();
    assert.match(await h.text("offer"), /130 mm(\?| measured\. Take it\?)$/);
    await h.click("offer");
    assert.deepEqual(await fields(), ["130", own ? "±0.3" : "", "1", ""]);
    await h.click("add");
    await h.says("Added");
  }
  const mine = (await h.rows()).filter((r) => /130 mm/.test(r) && !/Read by/.test(r)).map((r) => r.replace(/^\d+ /, ""));
  assert.deepEqual(mine, ["130 mm Length General tolerance ±0.3 mm, in the title block.", "130 mm ±0.3 Length"]);
});

// The marks of a size that was read go to another line (#44): the tolerance that the page read beside the first number
// belongs to that number, and nobody has confirmed it. What the person typed stays.
await test("an offer takes the place of what was read beside another number", {}, async (h) => {
  const fields = () => h.run(`["value", "tolerance", "count", "words"].map((id) => document.getElementById(id).value)`);
  const [hundred, wide] = [[[172.5, 439], [456, 439]], [[130, 457], [498.5, 457]]];
  await h.choose(new URL("../../tests/drawings/01-plate.pdf", import.meta.url).pathname);
  await h.says("The page has read this drawing");
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await h.run(`[...document.querySelectorAll("#list .row")].find((b) => b.innerText.includes("±0.1") && b.innerText.includes("100")).click()`);
  assert.deepEqual(await fields(), ["100", "±0.1", "1", ""]);
  await h.type("words", "MINE");
  await h.type("value", "");
  await h.click("move");
  for (const i of [1, 0]) await (await h.dragTo(hundred[i], wide[i]))();
  assert.match(await h.text("offer"), /130 mm(\?| measured\. Take it\?)$/);
  // In a narrow window with large letters the offer does not stick out.
  await h.size(320, 568, 2, true);
  await h.run(`document.documentElement.style.fontSize = "200%"`);
  await sleep(200);
  await h.run(`${h.id("offer")}.scrollIntoView({ block: "center" })`);
  await h.picture("narrow");
  await fits(h, "an offer in 320 px");
  await h.click("offer");
  assert.deepEqual(await fields(), ["130", "", "1", "MINE"]);
});

// Since version 2 of the file, what the drawing says beside a number has a field of its own (#7).
await test("the words of an offer are no name", {}, async (h) => {
  await h.choose(new URL("../../tests/drawings/01-plate.pdf", import.meta.url).pathname);
  await h.says("The page has read this drawing");
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  await tool(h, "diameter");
  for (const p of [[349, 262], [322, 336], [272, 276]]) await h.press(p);
  assert.match(await h.text("offer"), /Ø32 \(H7\)\?$/);
  await h.click("offer");
  assert.deepEqual(await h.run(`["value", "words", "name"].map((id) => document.getElementById(id).value)`), ["Ø32", "H7", ""]);
  await h.click("add");
  await h.says("Added");
  await h.run(`document.querySelector('[data-step="3"]').click()`);
  const mine = (await h.save()).dimensions.filter((d) => d.read_by.who === "person");
  assert.deepEqual(mine.map((d) => [d.text, d.words, d.name]), [["Ø32", "H7", null]]);
});
