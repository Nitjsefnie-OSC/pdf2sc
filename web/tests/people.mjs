// The page for people (#2): a phone and a tablet with fingers, keys only, a turned scan, light and dark,
// large text, high contrast. Usage: node web/tests/people.mjs <built page> <folder> [chrome]
// Original code, no packages.

import assert from "node:assert/strict";
import { scan } from "./files.mjs";
import { plate, sleep, test } from "./hands.mjs";

const near = (a, b, by) => assert.ok(Math.abs(a - b) <= by, `${a} is not ${b}`);
const PHONE = { width: 390, height: 844, scale: 3, mobile: true };
const submit = (h, form) => h.run(`${h.id(form)}.requestSubmit()`);
const unit = (h, u) => h.run(`document.querySelector('[name="unit"][value="${u}"]').click()`);
const tool = (h, t) => h.run(`document.querySelector('[data-tool="${t}"]').click()`);

// Nothing sticks out to the side, and what one presses is as large as a finger (44 px).
async function fits(h, where) {
  assert.ok((await h.wide()) <= 0, `${where}: the page is ${await h.wide()} px too wide`);
  const small = await h.run(`[...document.querySelectorAll("button, select, input:not(.covered), summary, .choice")].filter((e) => e.checkVisibility() && !e.closest(".choice > *") && !(e.matches("input") && e.closest(".choice"))).filter((e) => e.getBoundingClientRect().height < 43.5 || e.getBoundingClientRect().width < 43.5).map((e) => e.id || e.textContent)`);
  assert.deepEqual(small, [], `${where}: too small for a finger`);
}

async function withFingers(h, name) {
  await fits(h, `${name}, first screen`);
  await h.picture(`${name}-1-start`);
  await h.click("example");
  await h.says("Turn the drawing upright");
  await unit(h, "mm");
  await h.click("set-scale");
  await h.tap(plate(0, 0));
  await h.tap(plate(120, 0));
  await h.type("distance", "120");
  await submit(h, "scale-form");
  await h.says("The scale is set.");
  await fits(h, `${name}, step 1`);
  await h.picture(`${name}-2-scale`);
  await h.click("to-2");
  // Two fingers zoom and set no point.
  await tool(h, "length");
  const [a, b] = [await h.at(plate(50, 70)), await h.at(plate(70, 70))];
  const before = await h.run(`${h.id("view")}.dataset.matrix`);
  await h.touch("touchStart", [a, b]);
  for (let i = 1; i <= 5; i += 1) await h.touch("touchMove", [[a[0] - 10 * i, a[1]], [b[0] + 10 * i, b[1]]]);
  await h.touch("touchEnd", []);
  await h.still();
  assert.notEqual(await h.run(`${h.id("view")}.dataset.matrix`), before, "two fingers zoom");
  assert.match(await h.text("hint"), /1 of 2/, "two fingers set no point");
  await h.click("zoom-fit");
  await h.tap(plate(0, 0));
  await h.tap(plate(0, 80));
  await h.type("value", "80");
  assert.match(await h.text("measured"), /That fits/);
  // A finger moves a point, with the magnifier.
  const from = await h.at(plate(0, 80));
  await h.touch("touchStart", [from]);
  for (let i = 1; i <= 5; i += 1) await h.touch("touchMove", [[from[0] + 2 * i, from[1] + 6 * i]]);
  await h.picture(`${name}-3-finger`);
  await h.touch("touchEnd", []);
  await h.still();
  assert.match(await h.text("measured"), /does not fit/);
  await submit(h, "dimension");
  await h.says("Does not fit");
  await fits(h, `${name}, step 2`);
  await h.picture(`${name}-4-list`);
  await h.run(`document.querySelector("#list .row").click()`);
  await fits(h, `${name}, change`);
  await h.picture(`${name}-5-change`);
  await h.click("to-3");
  await fits(h, `${name}, step 3`);
  await h.picture(`${name}-6-save`);
}

await test("a phone of 390 px", PHONE, (h) => withFingers(h, "phone"));
await test("a tablet", { width: 820, height: 1180, scale: 2, mobile: true }, (h) => withFingers(h, "tablet"));

await test("keys only", {}, async (h) => {
  const { key, tabTo } = h;
  const focus = (id) => tabTo(`e.id === "${id}"`);
  // Moves the cross to a point of the page with the arrow keys, in large and small steps.
  const walk = async (point) => {
    if (!h.cross) { // the first Enter shows the cross in the middle
      await key("Enter");
      h.cross = await h.run(`(() => { const c = ${h.id("view")}, b = c.getBoundingClientRect(); return [b.left + c.clientLeft + c.clientWidth / 2, b.top + c.clientTop + c.clientHeight / 2]; })()`);
    }
    const to = await h.at(point);
    for (const [i, less, more] of [[0, "ArrowLeft", "ArrowRight"], [1, "ArrowUp", "ArrowDown"]]) {
      const way = Math.round(to[i] - h.cross[i]);
      for (let n = 0; n < Math.floor(Math.abs(way) / 10); n += 1) await key(way < 0 ? less : more);
      for (let n = 0; n < Math.abs(way) % 10; n += 1) await key(way < 0 ? less : more, true);
      h.cross[i] += way;
    }
    await key("Enter");
    await h.still();
  };
  const write = async (text) => {
    for (const c of text) await key(c);
  };
  await focus("file");
  await h.picture("keys-1-field");
  await focus("example");
  await key("Enter");
  await h.says("Turn the drawing upright");
  assert.equal(await h.run("document.activeElement.id"), "title-1");
  await tabTo(`e.name === "unit"`);
  await key(" ");
  assert.equal(await h.run(`document.querySelector('[name="unit"]:checked').value`), "mm");
  await focus("set-scale");
  await key("Enter");
  assert.equal(await h.run("document.activeElement.id"), "view", "the keys are on the drawing");
  await walk(plate(0, 0));
  await h.says("(2 of 2)");
  await h.picture("keys-2-cross");
  await key("Backspace");
  await h.says("(1 of 2)");
  await walk(plate(0, 0));
  await walk(plate(120, 0));
  await write("120");
  await key("Enter");
  await h.says("The scale is set.");
  await key("Enter"); // the focus is on "Next"
  await tabTo(`e.dataset.tool === "diameter"`);
  await key("Enter");
  h.cross = null;
  for (const a of [90, 210, 330]) await walk(plate(60 + 15 * Math.cos((a * Math.PI) / 180), 40 + 15 * Math.sin((a * Math.PI) / 180)));
  await write("30");
  assert.match(await h.text("measured"), /That fits/);
  await key("Enter");
  await h.says("Added 1: Diameter Ø30 mm.");
  await tabTo(`e.dataset.id === "d1"`);
  await key("Enter");
  await focus("doubtful");
  await key(" ");
  await focus("add");
  await key("Enter");
  assert.match((await h.rows())[0], /Not sure/);
  await focus("to-3");
  await key("Enter");
  await focus("save-work");
  await key("Enter");
  const file = JSON.parse(await h.downloaded("drawing.pdf2sc.json"));
  assert.equal(file.dimensions[0].doubtful, true);
  assert.equal(file.dimensions[0].value, 30);
});

await test("a turned scan", {}, async (h) => {
  const { bytes, at } = scan(2);
  await h.choose(await h.file("scan.png", bytes));
  await h.says("Turn the drawing upright");
  await h.click("straighten");
  await h.press(at(-1.4, 1));
  await h.press(at(1.4, 1));
  await h.says("Straightened");
  near(await h.run(`${h.id("turn")}.valueAsNumber`), -2, 0.35);
  await unit(h, "inch");
  await h.click("set-scale");
  await h.press(at(-1.5, 0.2));
  await h.press(at(1.5, 0.2));
  await h.type("distance", "3");
  await submit(h, "scale-form");
  await h.click("to-2");
  await tool(h, "diameter");
  for (const a of [0.3, 2.4, 4.5]) await h.press(at(0.5 * Math.cos(a), 0.5 * Math.sin(a)));
  await h.type("value", '1"');
  assert.match(await h.text("measured"), /That fits/);
  await submit(h, "dimension");
  await h.picture("scan");
  const blue = async () => {
    const [r, , b] = await h.color(at(0.5, 0));
    assert.ok(b > 150 && r < 90, "the mark lies on the hole");
  };
  await blue();
  await h.wheel(at(0.5, 0), -500);
  await blue();
  await h.picture("scan-zoomed");
});

await test("dark, large text, high contrast", PHONE, async (h) => {
  const media = (features) => h.send("Emulation.setEmulatedMedia", { features });
  await media([{ name: "prefers-color-scheme", value: "dark" }]);
  const dark = await h.run("getComputedStyle(document.body).backgroundColor");
  assert.equal(dark, "rgb(21, 24, 28)");
  await h.picture("dark-1-start");
  await h.run(`document.documentElement.style.fontSize = "200%"`); // as when the browser's letters are set twice as large
  await sleep(200);
  await fits(h, "large text, first screen");
  await h.picture("large-1-start");
  await h.click("example");
  await h.says("Turn the drawing upright");
  await fits(h, "large text, step 1");
  await h.picture("large-2-scale");
  await h.click("to-2");
  await tool(h, "absent");
  await h.type("name", "thickness of the plate");
  await h.click("unreadable");
  await fits(h, "large text, step 2");
  await h.run(`document.querySelector("#list .row").click()`);
  await fits(h, "large text, change");
  await h.picture("large-3-change");
  // The buttons for the zoom do not lie on the drawing, and the drawing leaves room for the form.
  const over = await h.run(`(() => { const [a, b] = [${h.id("view")}, ${h.id("zoom-in")}].map((e) => e.getBoundingClientRect()); return b.top < a.bottom; })()`);
  assert.equal(over, false, "large text: the zoom buttons cover the drawing");
  const stays = await h.run(`getComputedStyle(document.querySelector(".stage")).position`);
  assert.notEqual(stays, "sticky", "large text: the drawing scrolls away and leaves room");
  await h.run("scrollTo(0, 0)");
  await h.picture("large-4-drawing");
  await h.run(`document.documentElement.style.fontSize = ""`);
  await h.size(1280, 900);
  await h.picture("dark-2-change");
  await media([{ name: "prefers-color-scheme", value: "light" }, { name: "prefers-contrast", value: "more" }]);
  await h.picture("contrast");
});
