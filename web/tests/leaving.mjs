// What a person has typed is never lost without a question (#2): each way out of a form, the title block,
// other drawings and saved works, closing the tab. And the ways to stop: Cancel, starting without a saved
// work. Usage: node web/tests/leaving.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { plate, sleep, test } from "./hands.mjs";

const asked = (h) => h.run(`${h.id("ask")}.open`);
const step = (h, n) => h.run(`document.querySelector('[data-step="${n}"]').click()`);
const tool = (h, t) => h.run(`document.querySelector('[data-tool="${t}"]').click()`);
const row = (h, n) => h.run(`document.querySelectorAll("#list .row")[${n}].click()`);
const add = (h) => h.run(`${h.id("dimension")}.requestSubmit()`);
const example = (h) => h.askew;

// Does what would lose something: the page asks; "Go back" keeps all of it, also what stands in the field.
async function keeps(h, what, leave, field, value) {
  await leave();
  await h.until(`${h.id("ask")}.open`, 5000).catch(() => assert.fail(`${what}: no question, and "${value}" is lost`));
  await h.click("ask-no");
  await sleep(100);
  assert.equal(await h.run(`${h.id(field)}.checkVisibility() && ${h.id(field)}.value`), value, `${what}: "${value}" is still there`);
}

async function lose(h, leave) {
  await leave();
  await h.until(`${h.id("ask")}.open`, 5000);
  await h.click("ask-yes");
  await sleep(100);
}

// Closing the tab: the page's answer to the browser's question.
const closing = (h) => h.run(`!dispatchEvent(new Event("beforeunload", { cancelable: true }))`);

async function start(h) {
  await h.example();
  assert.equal(await closing(h), false, "nothing is done yet");
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await h.click("set-scale");
  await h.press(plate(0, 0));
  await h.press(plate(120, 0));
  await h.type("distance", "120");
}

await test("leaving a form", {}, async (h) => {
  await start(h);
  await keeps(h, "step 2 from the scale", () => step(h, 2), "distance", "120");
  await keeps(h, "straighten from the scale", () => h.click("straighten"), "distance", "120");
  await keeps(h, "another length", () => h.click("set-scale"), "distance", "120");
  await keeps(h, "Cancel of the scale", () => h.click("scale-cancel"), "distance", "120");
  await h.run(`${h.id("scale-form")}.requestSubmit()`);
  await h.says("The scale is set.");
  await h.click("to-2");
  assert.equal(await asked(h), false, "nothing is typed: no question");
  for (const [y, value] of [[0, "120"], [80, "120"]]) {
    await tool(h, "length");
    await h.press(plate(0, y));
    await h.press(plate(120, y));
    await h.type("value", value);
    await add(h);
  }

  const ways = (own) => ({
    "Next: save": () => h.click("to-3"),
    "step 1": () => step(h, 1),
    "another row": () => row(h, own === 0 ? 1 : 0),
    "a tool": () => tool(h, "diameter"),
    "a size that is not there": () => tool(h, "absent"),
    "a mark on the drawing": () => h.press(plate(30, own === 0 ? 80 : 0)),
    "beside the marks": () => h.press(plate(60, 60)),
    "Escape": async () => {
      await h.run(`${h.id("view")}.focus()`);
      await h.key("Escape");
    },
    "Cancel": () => h.click("cancel"),
    "another drawing": () => h.click("another"),
    "a file that is dropped": () => h.choose(example(h)),
  });
  // A change of dimension 1: another number, then one end dragged. The old one is never saved in silence.
  await row(h, 0);
  await h.type("value", "125");
  for (const [what, leave] of Object.entries(ways(0))) await keeps(h, what, leave, "value", "125");
  await keeps(h, "its own row", () => row(h, 0), "value", "125");
  assert.equal(await closing(h), true, "closing the tab asks");
  await h.click("to-3");
  await h.until(`${h.id("ask")}.open`);
  assert.match(await h.text("ask-text"), /your change of dimension 1 \(125\)/);
  await h.picture("question");
  assert.equal(await h.run("document.activeElement.id"), "ask-no", "Enter goes back and loses nothing");
  await h.click("ask-no");
  await add(h);
  assert.match((await h.rows())[0], /125 mm.*Corrected, was 120/);

  // Only a point is moved, or only one of the other fields is changed: this counts too.
  await row(h, 1);
  await h.click("move");
  await (await h.dragTo(plate(120, 80), plate(100, 80)))();
  await keeps(h, "a moved point", () => h.click("to-3"), "value", "120");
  await lose(h, () => h.click("cancel"));
  for (const [field, value] of [["name", "width"], ["tolerance", "+0.1 0"], ["count", "3"], ["in-view", "kind:top"]]) {
    await row(h, 1);
    await h.run(`${h.id("more")}.open = true`);
    await h.type(field, value);
    await keeps(h, field, () => h.click("to-3"), field, value);
    await lose(h, () => h.click("to-3"));
    await step(h, 2);
  }
  assert.equal((await h.rows())[1], "2 120 mm Length");

  // A new dimension, a note, and the number that "I cannot read it" would drop.
  await tool(h, "length");
  await h.press(plate(0, 20));
  await h.press(plate(120, 20));
  await h.type("value", "121");
  for (const [what, leave] of Object.entries(ways(0))) await keeps(h, `new, ${what}`, leave, "value", "121");
  await keeps(h, "I cannot read it", () => h.click("unreadable"), "value", "121");
  await lose(h, () => h.click("cancel"));
  await tool(h, "note");
  await h.press(plate(60, 60));
  await h.type("note", "M8");
  await keeps(h, "a note", () => h.click("to-3"), "note", "M8");
  await lose(h, () => h.click("to-3"));
  assert.equal(await h.run(`${h.id("step-3")}.hidden`), false, "after a yes the page goes on");
  const saved = await h.save();
  assert.equal(saved.dimensions.length, 2);
  assert.equal(saved.dimensions[0].value, 125);
  assert.equal(await closing(h), false, "all is saved");
  assert.match(await h.text("hash-note"), /always holds a fingerprint of your drawing \(its hash\).*file name is in it only if you want/);
  assert.match(saved.drawing.sha256, /^[0-9a-f]{64}$/);

  // Nothing changed since: another drawing opens without a question.
  await h.click("another");
  assert.equal(await asked(h), false);
  await h.says("Drop your next drawing");
});

await test("title block, saved work and Cancel", {}, async (h) => {
  await h.example();
  // Cancel for each thing that takes points, in both steps.
  for (const [n, begin, stop] of [[1, "straighten", "stop-straighten"], [1, "set-scale", "stop-scale"], [2, null, "stop-mark"]]) {
    await step(h, n);
    if (begin) await h.click(begin);
    else await tool(h, "angle");
    await h.press(plate(20, 20));
    assert.equal(await h.run(`${h.id(stop)}?.checkVisibility() ?? false`), true, `${stop} is there while points are set`);
    if (n === 1 && begin === "straighten") await h.picture("cancel");
    await h.click(stop);
    assert.equal(await h.run(`${h.id(stop)}.hidden`), true);
    assert.equal(await h.run(`${h.id("view")}.classList.contains("set")`), false, `${stop} stops it`);
  }

  // Only the title block is filled: no dimension, no scale.
  assert.equal(await closing(h), false);
  await h.run(`{ const e = ${h.id("material")}; e.value = "BRASS"; e.dispatchEvent(new Event("input", { bubbles: true })); }`); // still in the field
  assert.equal(await closing(h), true, "closing the tab asks");
  await h.click("another");
  await h.until(`${h.id("ask")}.open`, 5000);
  await h.click("ask-no");
  await h.choose(example(h));
  await h.until(`${h.id("ask")}.open`, 5000);
  await h.click("ask-no");
  await h.click("to-3");
  const saved = await h.save();
  assert.equal(saved.drawing.title_block.material, "BRASS");
  await h.click("another");
  assert.equal(await asked(h), false, "it is saved");

  // A saved work that waits for its drawing can be put away.
  const work = join(h.out, h.as());
  await h.choose(work);
  await h.says("Now drop its drawing here too.");
  await h.picture("waiting");
  assert.equal(await h.run(`${h.id("without")}?.checkVisibility() ?? false`), true, "there is a way out");
  await h.click("without");
  assert.equal(await h.run(`${h.id("without")}.hidden`), true);
  await h.choose(example(h));
  await h.says("The page has read this drawing");
  await step(h, 2);
  assert.equal(await h.run(`${h.id("material")}.value`), "STEEL", "a new work has what stands on the drawing");

  // More files than one drawing and its work: said, and none is opened.
  await h.click("another");
  await h.choose(example(h), work, work, example(h), work);
  await h.says("These are 5 files.");
  assert.equal(await h.run(`${h.id("work")}.hidden`), true);
  await h.choose(example(h), work);
  await h.says("Turn the drawing upright");
});

// A file system takes 255 bytes. With a longer name Chrome saved nothing, and the page said that all is saved (#193).
await test("a drawing with a very long name", {}, async (h) => {
  const bytes = await readFile(new URL("../../tests/drawings/01-plate.pdf", import.meta.url));
  for (const [long, kept] of [["n".repeat(240), "n".repeat(120)], ["\u00e4".repeat(120), "\u00e4".repeat(60)]]) {
    await h.choose(await h.file(`${long}.pdf`, bytes));
    await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
    await h.click("to-3");
    h.stem = kept;
    assert.ok((await h.save()).dimensions.length > 0);
    assert.equal(await closing(h), false, "it is saved, and the file is there");
    await h.click("another");
  }
});

await test("the unit is changed", {}, async (h) => {
  await start(h);
  await h.type("distance", "120 mm");
  await h.run(`${h.id("scale-form")}.requestSubmit()`);
  await h.says("The scale is set.");
  assert.match(await h.text("scale-now"), /marked length is 120 mm\./);
  await h.click("to-2");
  await tool(h, "length");
  await h.press(plate(0, 0));
  await h.press(plate(120, 0));
  await h.type("value", "120 mm");
  await add(h);
  assert.deepEqual(await h.rows(), ["1 120 mm Length"]);
  await step(h, 1);
  await h.run(`document.querySelector('[name="unit"][value="inch"]').click()`);
  await h.still();
  assert.equal(await asked(h), false, "one press, and one press back");
  assert.match(await h.text("scale-now"), /its text says 120 mm, the value is 120 inch/);
  await h.click("to-2");
  assert.match((await h.rows())[0], /Does not fit: the text says 120 mm, the value is 120 inch/);
  await h.picture("unit");
  await h.click("to-3");
  assert.match(await h.text("summary"), /1 still open.*scale does not fit/);
});

await test("leaving what the page has read", {}, async (h) => {
  await h.choose(new URL("../../tests/drawings/01-plate.pdf", import.meta.url).pathname);
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
  // Step 1: a known length is typed, and nothing else is done yet: the readings go without a question, but not what is typed.
  const known = async () => {
    await h.click("set-scale");
    await h.press([100, 100]);
    await h.press([300, 100]);
    await h.type("distance", "77");
  };
  await known();
  await keeps(h, "Put the readings away", () => h.click("by-hand"), "distance", "77");
  await lose(h, () => h.click("scale-cancel"));
  // The scale can still be put back.
  await h.click("to-3");
  const { from, to } = (await h.save()).drawing.scale;
  await step(h, 1);
  const now = await h.text("scale-now");
  await h.click("change-scale");
  await (await h.dragTo(from, [from[0] + (to[0] - from[0]) / 4, from[1] + (to[1] - from[1]) / 4]))();
  await h.says("The scale has changed");
  await known();
  await keeps(h, "Put the scale back", () => h.click("undo-scale"), "distance", "77");
  await lose(h, () => h.click("undo-scale"));
  assert.equal(await h.run(`${h.id("scale-form")}.hidden`), true, "no form is left without its points");
  assert.equal(await h.text("scale-now"), now);

  // Step 2: a correction is typed, and "Confirm all" is pressed before it is kept.
  await step(h, 2);
  const round = (await h.rows()).findIndex((r) => r.includes("Ø32"));
  await row(h, round);
  await h.type("value", "Ø33");
  await keeps(h, "Confirm all that fit", () => h.click("confirm-all"), "value", "Ø33");
  // "Go back" at the second question, too.
  await lose(h, () => h.click("confirm-all"));
  assert.match(await h.text("ask-text"), /100 ±0\.1/);
  await h.click("ask-no");
  assert.equal(await h.run(`${h.id("value")}.value`), "Ø33", "nothing was confirmed, and nothing is lost");
  await add(h);
  await h.click("cancel");
  await h.click("confirm-all");
  assert.match(await h.text("ask-text"), /^Have you looked/, "all is kept: only the question with the values");
  await h.click("ask-yes");
  await h.click("to-3");
  const { dimensions } = await h.save();
  assert.deepEqual(dimensions.filter((d) => d.kind === "diameter" && d.count === 1).map((d) => [d.value, d.confirmed]), [[33, true]]);
});
