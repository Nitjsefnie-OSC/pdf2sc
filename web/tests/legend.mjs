// What the colors on the drawing mean, and that nothing on it asks for a hand when none is needed (#139): on a phone and a
// desktop, light, dark and in high contrast. Usage: node web/tests/legend.mjs <built page> <folder> [chrome]
// Original code, no packages.

import assert from "node:assert/strict";
import { pages } from "./files.mjs";
import { fits, sleep, test } from "./hands.mjs";

const PHONE = { width: 390, height: 844, scale: 3, mobile: true };
const example = async (h) => {
  await h.click("example");
  await h.says("The page has read this drawing");
  await h.still();
};
const step = (h, n) => h.run(`document.querySelector('[data-step="${n}"]').click()`);
const media = async (h, features) => {
  await h.send("Emulation.setEmulatedMedia", { features: Object.entries(features).map(([name, value]) => ({ name, value })) });
  await sleep(200);
};

// The example as a person sees it first, for a look: step 1 and step 2.
async function look(h, name) {
  await example(h);
  await fits(h, `${name}, step 1`);
  await h.picture(`${name}-step-1`);
  await step(h, 2);
  await fits(h, `${name}, step 2`);
  await h.picture(`${name}-step-2`);
}
await test("the example on a phone in the light", PHONE, async (h) => {
  await media(h, { "prefers-color-scheme": "light" });
  await look(h, "light");
});
await test("the example on a phone in the dark", PHONE, async (h) => {
  await media(h, { "prefers-color-scheme": "dark" });
  await look(h, "dark");
});

const drawing = (name) => new URL(`../../tests/drawings/${name}.pdf`, import.meta.url).pathname;
const open = async (h, name) => {
  await h.choose(drawing(name));
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
  await h.still();
};
const legend = async (h) => {
  await h.still();
  return h.run(`${h.id("legend")}.hidden ? [] : [...${h.id("legend")}.children].map((li) => li.textContent)`);
};
const grips = async (h) => {
  await h.still();
  return JSON.parse(await h.run(`${h.id("view")}.dataset.grips`));
};
// How many pixels of the drawing have the purple of what a person sets or moves.
const purple = (h) => h.run(`(() => {
  const c = ${h.id("view")}, { data } = c.getContext("2d").getImageData(0, 0, c.width, c.height);
  let n = 0;
  for (let i = 0; i < data.length; i += 4) if (data[i] < 125 && data[i + 1] < 75 && data[i + 2] > 130) n += 1;
  return n;
})()`);
const scaleOf = async (h) => {
  await step(h, 3);
  const { scale } = (await h.save()).drawing;
  await step(h, 1);
  return scale;
};
const SET = "1. Unit and scale are set: nothing to do here";
const [BLUE, RED, BROWN] = ["Blue: read from the drawing", "Red, dashed: please look", "Brown: the one you chose"];
const DRAG = "Purple: drag to set the scale";

await test("the legend has only what is on the drawing", PHONE, async (h) => {
  await example(h);
  assert.deepEqual(await legend(h), [BLUE], "all fits: nothing is red, chosen or to be dragged");
  await h.click("another");
  await open(h, "01-plate");
  assert.deepEqual(await legend(h), [BLUE, RED], "one is in doubt");
  await step(h, 2);
  await h.run(`document.querySelector("#list .row.open").click()`);
  assert.deepEqual(await legend(h), [BLUE, BROWN], "the only one in doubt is the chosen one");
  await h.picture("chosen");
  await h.click("move");
  assert.deepEqual(await legend(h), [BLUE, BROWN, "Purple: drag to move the mark"]);
  await fits(h, "moving");
  await h.picture("moving");
  await h.click("move");
  assert.deepEqual(await legend(h), [BLUE, BROWN]);

  // By hand: nothing is there, then the places that were pressed, then a size that the person made.
  await h.click("another");
  await h.example();
  assert.deepEqual(await legend(h), []);
  await step(h, 2);
  await h.run(`document.querySelector('[data-tool="length"]').click()`);
  assert.deepEqual(await legend(h), [], "nothing is pressed yet");
  await h.tap([200, 200]);
  assert.deepEqual(await legend(h), ["Purple: the places you pressed"]);
  await h.tap([400, 200]);
  await h.type("value", "70");
  await h.run(`${h.id("dimension")}.requestSubmit()`);
  const [own, ...rest] = await legend(h);
  assert.match(own, /^(Blue: marked by you|Red, dashed: please look)$/);
  assert.deepEqual(rest, []);
});

await test("nothing asks for a hand when the scale was read", PHONE, async (h) => {
  await example(h);
  assert.equal(await h.text("title-1"), SET);
  assert.doesNotMatch(await h.text("hint"), /Look at|set the scale/);
  assert.equal(await h.run(`${h.id("scale-help")}.hidden`), true);
  assert.deepEqual([await grips(h), await purple(h)], [[], 0], "no line and no squares");

  // They come with a press, a finger drags one, and the scale can be put back.
  const now = await h.text("scale-now");
  const { from, to } = await scaleOf(h);
  assert.deepEqual(await grips(h), []);
  await h.click("change-scale");
  assert.equal((await grips(h)).length, 2);
  assert.ok((await purple(h)) > 0);
  assert.deepEqual(await legend(h), [BLUE, DRAG]);
  await h.says("Drag a square");
  await fits(h, "changing");
  await h.picture("changing");
  const [x, y] = await h.at(to);
  await h.touch("touchStart", [[x, y]]);
  for (const n of [1, 2, 3, 4]) await h.touch("touchMove", [[x - 15 * n, y]]);
  await h.touch("touchEnd", []);
  await h.says("The scale has changed");
  assert.notEqual(await h.text("scale-now"), now);
  assert.equal(await h.text("title-1"), "1. Straighten and set the scale", "it is no more what the drawing says");
  await h.click("change-scale");
  assert.deepEqual([await grips(h), await purple(h)], [[], 0], "Done changing takes them away");
  assert.equal(await h.text("change-scale"), "Change the scale");
  await h.click("undo-scale");
  assert.deepEqual([await h.text("scale-now"), await h.text("title-1")], [now, SET]);
  assert.deepEqual((await scaleOf(h)).from, from);

  // Another known length: its two places and its number.
  await h.click("set-scale");
  assert.equal(await h.run(`${h.id("change-scale")}.hidden`), true, "one thing at a time");
  await h.tap(from);
  await h.tap(to);
  assert.equal((await grips(h)).length, 2);
  await h.type("distance", "240");
  await h.run(`${h.id("scale-form")}.requestSubmit()`);
  await h.says("The scale is set.");
  assert.deepEqual(await grips(h), [], "it is set, and asks for nothing more");
  assert.equal((await scaleOf(h)).distance, 240);
});

await test("the keys change the scale", {}, async (h) => {
  await example(h);
  const before = await scaleOf(h);
  await h.tabTo(`e.id === "change-scale"`);
  await h.key("Enter");
  await h.still();
  assert.equal(await h.run("document.activeElement.id"), "view");
  assert.match(await h.text("status"), /arrows move/);
  await h.key("ArrowLeft");
  await h.says("The scale has changed");
  await h.key("Enter"); // the other end
  await h.key("ArrowRight");
  await h.picture("keys");
  await h.key("Escape");
  await h.still();
  assert.equal(await h.run("document.activeElement.id"), "change-scale", "Escape ends it and loses nothing");
  assert.deepEqual(await grips(h), []);
  const after = await scaleOf(h);
  assert.ok(after.from[0] < before.from[0] && after.to[0] > before.to[0], JSON.stringify([before, after]));
  // The cross of the keys is purple too, and the legend says what it is.
  await h.run(`${h.id("view")}.focus()`);
  await h.key("ArrowRight");
  assert.equal((await legend(h)).at(-1), "Purple: the arrow keys move this cross");
});

await test("a scale or a unit in doubt still asks", {}, async (h) => {
  // No unit on the drawing, and one length that does not fit; then a title block that the lengths do not fit.
  for (const [name, set] of [["11-no-scale", true], ["07-printed-smaller", false]]) {
    await open(h, name);
    assert.equal(await h.text("title-1"), "1. Straighten and set the scale", name);
    assert.match(await h.text("hint"), /Look at the unit and the scale/);
    assert.deepEqual(await grips(h), []);
    assert.equal(await h.run(`${h.id("change-scale")}.hidden`), !set);
    assert.equal(await h.run(`${h.id("scale-help")}.hidden`), set);
    await h.click("another");
  }
});

await test("another scale than the title block says still asks", {}, async (h) => {
  // One length of 200 points and SCALE 1:2: no second length can check it.
  const text = (x, y, words) => `BT /F1 10 Tf ${x} ${y} Td (${words}) Tj ET`;
  const line = "1 w 100 200 m 300 200 l S 300 200 m 291 201.5 l 291 198.5 l f 100 200 m 109 201.5 l 109 198.5 l f";
  const font = { resources: "/Font << /F1 4 0 R >>", more: ["<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"] };
  const file = await h.file("words.pdf", pages(1, [text(185, 203, "200"), text(350, 60, "ALL DIMENSIONS IN MILLIMETERS"), text(350, 40, "SCALE 1:2"), line].join(" "), font));
  const bring = async (...files) => {
    await h.choose(...files);
    await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
    await h.still();
  };
  const ASKS = "1. Straighten and set the scale";
  const asks = async (where) => {
    assert.equal(await h.text("title-1"), ASKS, where);
    await step(h, 2);
    await step(h, 1);
    assert.equal(await h.text("title-1"), ASKS, `${where}, after step 2`);
    assert.match(await h.text("hint"), /Look at the unit and the scale/, where);
    assert.match(await h.text("reading-text"), /The title block says 1:2, but the scale that is set is another one/, where);
  };
  await bring(file);
  assert.equal(await h.text("title-1"), ASKS, "no line has checked the title block");

  // One end is dragged to the middle: now it is twice what the title block says.
  const { from, to } = await scaleOf(h);
  await h.click("change-scale");
  await (await h.dragTo(to, [(from[0] + to[0]) / 2, to[1]]))();
  await h.says("The scale has changed");
  await asks("a dragged end");
  await h.picture("another-scale");

  // An own length far from the title block, also from the saved file; then one that says the same as it.
  const known = async (number) => {
    await h.click("set-scale");
    await h.press([100, 200]);
    await h.press([300, 200]);
    await h.type("distance", number);
    await h.run(`${h.id("scale-form")}.requestSubmit()`);
    await h.says("The scale is set.");
  };
  await known("2000");
  await asks("an own length");
  await step(h, 3);
  const saved = await h.file("saved.json", Buffer.from(JSON.stringify(await h.save())));
  await h.click("another");
  await h.says("Drop your next drawing");
  await bring(file, saved);
  await step(h, 1);
  await asks("opened again");
  await known("141.1"); // 200 points at 1:2
  assert.equal(await h.text("title-1"), SET);
});

await test("large letters leave room for the form", PHONE, async (h) => {
  await open(h, "01-plate");
  await step(h, 2);
  await h.run(`document.querySelector("#list .row").click()`);
  await h.click("move");
  assert.ok((await legend(h)).length > 1);
  // [does the drawing stay on top, the pixels left under it when the form is scrolled to]
  const room = async () => {
    await h.run(`${h.id("dimension")}.scrollIntoView({ block: "start" })`);
    await h.still();
    return h.run(`[document.documentElement.classList.contains("over"), innerHeight - Math.max(0, document.querySelector(".stage").getBoundingClientRect().bottom)]`);
  };
  const [over, left] = await room();
  assert.ok(over && left > 250, `letters of the usual size: ${over}, ${left} px`);
  await h.run(`document.documentElement.style.fontSize = "150%"`);
  await sleep(200);
  const [still, more] = await room();
  assert.ok(!still && more > 400, `large letters: ${still}, ${more} px`);
  await fits(h, "large letters");
  await h.picture("large-letters");
});

await test("the legend in high contrast and for a screen reader", PHONE, async (h) => {
  await open(h, "01-plate");
  const { nodes } = await h.send("Accessibility.getFullAXTree");
  const named = (name) => nodes.find((n) => !n.ignored && n.name?.value === name);
  assert.equal(named("What the colors mean")?.role.value, "list");
  const view = nodes.find((n) => n.name?.value?.startsWith("The drawing. Arrow keys"));
  for (const words of [BLUE, RED]) assert.ok(view.description.value.includes(words), view.description.value);
  // The signs differ without color, and have those of the drawing on white paper in each theme.
  const signs = () => h.run(`[...document.querySelectorAll("#legend svg")].map((s) => [getComputedStyle(s).backgroundColor, getComputedStyle(s.firstChild).stroke, getComputedStyle(s.firstChild).strokeDasharray])`);
  const own = await signs();
  assert.deepEqual(own.map(([paper]) => paper), ["rgb(255, 255, 255)", "rgb(255, 255, 255)"]);
  assert.deepEqual(own.map(([, , dash]) => dash === "none"), [true, false]);
  for (const [name, features] of Object.entries({
    dark: { "prefers-color-scheme": "dark" },
    contrast: { "prefers-contrast": "more" },
    "contrast-dark": { "prefers-contrast": "more", "prefers-color-scheme": "dark" },
    forced: { "forced-colors": "active", "prefers-color-scheme": "dark" },
  })) {
    await media(h, features);
    assert.deepEqual(await signs(), own, name);
    await h.picture(name);
  }
  await h.run(`document.documentElement.style.fontSize = "200%"`);
  await sleep(200);
  await fits(h, "large letters");
  await h.picture("large");
});
