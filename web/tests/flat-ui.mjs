// A person with a clean picture of a flat part (#31): open it, look at each size, type the thickness, press. And what the page
// asks when a size is missing, wrong or not clear. The drawings are painted here (flat-paint.mjs).
// Usage: node web/tests/flat-ui.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { join } from "node:path";
import { png } from "./files.mjs";
import { HOLES, paint, PLATE } from "./flat-paint.mjs";
import { fits, sleep, test } from "./hands.mjs";

const pngOf = ({ w, h, g }) => {
  const rows = Buffer.alloc((w + 1) * h);
  for (let y = 0; y < h; y += 1) rows.set(g.subarray(y * w, (y + 1) * w), y * (w + 1) + 1);
  return png(w, h, rows);
};
const other = (by) => ({ ...PLATE, sizes: PLATE.sizes.map(by).filter(Boolean) });
// A picture with numbers only does not prove which way is up, so the page asks (decision 5); words such as THRU prove it.
const open = async (h, part, asks = true) => {
  await h.choose(await h.file("part.png", pngOf(paint(part).pic)));
  if (asks) {
    await h.until(`${h.id("way")}.open`, 130_000);
    await h.click("way-yes");
  }
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert && !${h.id("way")}.open`, 130_000);
  assert.equal(await h.run(`${h.id("flat-check")}.hidden`), false, "the step Check is there");
};
const rows = (h) => h.run(`[...document.querySelectorAll("#flat-list button")].map((b) => [...b.children].map((s) => s.textContent).join(" | "))`);
const way = (h) => h.run(`document.querySelector("#path-steps [aria-current]").textContent`);
const pressed = (h, words) => h.run(`[...document.querySelectorAll("#flat-choices button")].find((b) => b.textContent === ${JSON.stringify(words)}).click()`);
const asked = async (h) => ((await h.run(`${h.id("flat-ask")}.hidden`)) ? null : h.text("flat-question"));
const entered = async (h, text) => {
  await h.type("flat-value", text);
  await h.run(`${h.id("flat-form")}.requestSubmit()`);
};
const row = (h, text) => h.run(`[...document.querySelectorAll("#flat-list button")].find((b) => b.textContent.startsWith(${JSON.stringify(text)})).click()`);
const focus = (h) => h.run("document.activeElement.id");
const canGet = (h) => h.run(`${h.id("flat-ok")}.checkVisibility()`);
// Looks at the sizes one by one, as long as nothing else is asked: how many there were.
const look = async (h) => {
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
const saved = async (h) => {
  const name = await h.text("flat-name");
  assert.match(name, /^part-[0-9a-z]{5}\.pdf2sc\.json$/);
  return JSON.parse(await h.downloaded(name));
};
const texts = ({ dimensions }) => dimensions.map((d) => d.text).sort();

async function whole(h) {
  assert.match(await way(h), /Open/);
  await open(h, PLATE);
  assert.match(await way(h), /Check/);
  assert.equal(await h.text("flat-sum"), "10 sizes read from this picture. Look at each one. 3 more follow from them.");
  const list = await rows(h);
  assert.ok(list.includes("80 mm | total width | ? Look at it"), list.join("\n"));
  assert.ok(list.includes("44 mm | upper edge | = Worked out | = 80 - 36"), list.join("\n"));
  await h.picture("1-check");
  await fits(h, "the step Check");
  // Letters twice as large, also on the smallest phone.
  if (await h.run("innerWidth < 400")) for (const wide of [390, 320]) {
    await h.size(wide, 844, 1, true);
    await h.run(`document.documentElement.style.fontSize = "200%"`);
    await sleep(200);
    assert.ok((await h.wide()) <= 0, `large letters at ${wide}: ${await h.wide()} px too wide`);
    if (wide === 320) await h.run(`${h.id("flat-list")}.scrollIntoView()`);
    await h.picture(`1-large-${wide}`);
    await h.run(`document.documentElement.style.fontSize = ""`);
    await h.size(390, 844, 1, true);
    await h.run("scrollTo(0, 0)");
  }
  assert.equal(await look(h), 10, "each size of a picture needs its own look");
  assert.equal(await asked(h), null, "nothing else is asked");
  assert.match(await h.text("flat-sum"), /^10 sizes read from this picture\. You have looked at each one\./);
  assert.equal(await h.text("flat-lacks"), "Still missing: the thickness.");
  await h.picture("2-looked");

  // Without the thickness nothing is saved.
  await h.click("flat-ok");
  assert.match(await h.text("flat-thick-error"), /^Say how thick/);
  await h.type("flat-thick", "10");
  assert.equal(await h.text("flat-lacks"), "The part will be 80 x 58 x 10 mm.");
  await h.until(`${h.id("flat-answer")}.textContent.startsWith("The SolidCraft plugin can build this part.")`);
  await h.click("flat-ok");
  const file = await saved(h);
  const first = await h.text("flat-name");
  assert.deepEqual(texts(file), ["10", "12", "135°", "14", "20", "33.94", "36", "44", "58", "80", "9"].sort());
  assert.ok(file.dimensions.every((d) => d.confirmed));
  assert.deepEqual([file.drawing.unit, file.drawing.kind, file.drawing.file_name, file.drawing.lines[0].lines.length], ["mm", "png", null, 8]);
  assert.match(await way(h), /Get the part/);
  assert.match(await h.text("flat-part"), /SolidCraft.*Sizes from a drawing.*Build the part/s);
  await h.picture("3-part");
  await fits(h, "the step Get the part");

  // Back in the list a size is corrected; the new file has another name, and says what stood there.
  await h.click("flat-return");
  await row(h, "9 mm");
  assert.match(await asked(h), /^The height between corners is 9 mm\. Is another size right\?$/);
  await entered(h, "8");
  if (/looks different/.test((await asked(h)) ?? "")) await pressed(h, "All sizes are right");
  await h.click("flat-ok");
  const again = (await saved(h)).dimensions.find((d) => d.text === "8");
  assert.deepEqual([again.value, again.corrected_from, again.key], [8, { text: "9", value: 9 }, file.dimensions.find((d) => d.text === "9").key]);
  assert.notEqual(await h.text("flat-name"), first);
}
await test("open, look, thickness, press", {}, whole);
await test("the same on a phone", { width: 390, height: 844, mobile: true }, whole);

await test("a flat part with holes", {}, async (h) => {
  await open(h, HOLES, false);
  assert.ok((await rows(h)).some((r) => /^4x Ø9 mm \| .* \| \? Look at it$/.test(r)), (await rows(h)).join("\n"));
  await h.picture("1-holes");
  await look(h);
  // The holes are drawn in line, and no size says that they are.
  assert.match(await asked(h), /^Do these holes stand in line/);
  assert.equal(await h.text("flat-lacks"), "Still missing: your answer to the question above and the thickness.");
  await h.picture("2-in-line");
  await pressed(h, "Yes, in line");
  await look(h);
  assert.equal(await asked(h), null);
  await h.type("flat-thick", "10");
  await h.click("flat-ok");
  const file = await saved(h);
  assert.match(await h.text("flat-saved"), /The part is 90 x 60 x 10 mm, with 4 corners and 5 holes\./);
  assert.deepEqual(file.dimensions.filter((d) => d.kind === "diameter").map((d) => [d.value, d.count ?? 1]).sort((a, b) => a[0] - b[0]), [[9, 4], [20, 1]]);
  assert.equal(file.drawing.lines[0].arcs.length, 5);
  await h.picture("3-part");
});

await test("a flat part with open questions", { width: 390, height: 844, mobile: true }, async (h) => {
  // 36 is blurred and nothing repeats it, 14 is wrong, and 80 is blurred but follows from others.
  await open(h, other((s, i) => (i === 0 ? { ...s, hide: "smear" } : i === 2 ? { ...s, say: "19" } : i === 1 ? { ...s, hide: "smear" } : s)));
  await h.picture("1-asked");
  await fits(h, "a question on a phone");
  assert.match(await asked(h), /^This reads 19 mm, but the other sizes give 14 mm \(58 - .*\)\. Which one is right\?/);
  assert.equal(await h.run(`document.querySelectorAll("#flat-piece canvas").length`), 1, "the piece of the picture stands beside it");
  assert.equal(await canGet(h), false, "no part while a question is open");
  await pressed(h, "14 mm, as the others say");
  await look(h);
  assert.match(await asked(h), /^The upper edge is missing: its number cannot be read, and it does not follow from the others\. How long is it\? In the picture it measures about 36 mm\.$/);
  assert.match(await h.text("flat-lacks"), /^Still missing: 1 size and the thickness\.$/);
  await entered(h, "abc");
  assert.notEqual(await h.text("flat-error"), "");
  await entered(h, "36");
  await look(h);
  assert.equal(await asked(h), null);
  assert.ok((await rows(h)).some((r) => /^80 mm \| total width \| = Worked out \| = 12 \+ 44 \+/.test(r)));
  await h.run(`document.querySelector('[name="flat-unit"][value="inch"]').click()`);
  assert.ok((await rows(h)).some((r) => r.startsWith("44 inch")));
  await h.type("flat-thick", "3/8");
  await h.click("flat-ok");
  const file = await saved(h);
  assert.deepEqual([file.drawing.unit, file.dimensions.find((d) => d.name === "thickness").value], ["inch", 0.375]);
  assert.match(file.dimensions.find((d) => d.kind === "note").text, /could not be read.*it is 80 =/);
  assert.equal(file.dimensions.find((d) => d.text === "14").corrected_from.text, "19");
});

await test("a flat part by hand", {}, async (h) => {
  await open(h, PLATE);
  await h.click("flat-hand");
  await sleep(100);
  assert.deepEqual(await h.run(`["flat-check", "path-steps", "step-1", "by-hand-steps"].map((id) => document.getElementById(id).hidden)`), [true, true, false, false]);
  // Before saving it hears that this is no part yet, and there is a way back that leads to one.
  await h.click("to-2");
  await h.click("to-3");
  assert.match(await h.text("for-part"), /^For a part this is not enough\. You have confirmed 0 of \d+ sizes\..*how thick it is.*go back to its list/);
  await h.click("to-list");
  assert.match(await way(h), /Check/);
  assert.equal((await rows(h)).length, 13);
  await look(h);
  await h.type("flat-thick", "10");
  await h.click("flat-ok");
  assert.equal((await saved(h)).drawing.lines[0].lines.length, 8);
  await h.click("flat-return");
  await h.click("flat-hand");
  await sleep(100);
  await h.click("another");
  assert.match(await way(h), /Open/);
});

// In step 2 of the way by hand: opens the row with this value, types into one field, and confirms it.
const byHand = async (h, value, field, text) => {
  await h.click("to-2");
  await h.run(`[...document.querySelectorAll("#list .row")].find((b) => b.querySelector(".v").textContent === ${JSON.stringify(value)}).click()`);
  await h.until(`!${h.id("dimension")}.hidden`);
  await h.type(field, text);
  await h.click("add");
  await sleep(100);
};
const toList = async (h) => {
  await h.click("to-3");
  await sleep(100);
  await h.click("to-list");
  await sleep(100);
};
async function handAndBack(h) {
  await open(h, PLATE);
  await look(h);
  await h.type("flat-thick", "10");
  await h.click("flat-hand");
  await h.until(`${h.id("ask")}.open`);
  await h.click("ask-yes");
  await sleep(100);
  // The list says 9 and the person has agreed; corrected by hand, it is 8 in the list and in the file.
  await byHand(h, "9 mm", "value", "8");
  await toList(h);
  assert.equal(await h.run(`${h.id("ask")}.open`), false, "nothing is lost, so nothing is asked");
  assert.match(await h.text("status"), /^Taken over from your work by hand: Length 9, now 8\.$/);
  assert.ok((await rows(h)).some((r) => /^8 mm \| .* You said$/.test(r)), (await rows(h)).join("\n"));
  await h.picture("1-taken-over");
  await fits(h, "back in the list");
  if (/looks different/.test((await asked(h)) ?? "")) await pressed(h, "All sizes are right");
  await h.click("flat-ok");
  const file = await saved(h);
  assert.ok(!file.dimensions.some((d) => d.text === "9"));
  const eight = file.dimensions.find((d) => d.text === "8");
  assert.deepEqual([eight.value, eight.confirmed, eight.corrected_from], [8, true, { text: "9", value: 9 }]);

  // What the list cannot hold is named, and the person decides.
  await h.click("flat-return");
  await h.click("flat-hand");
  await sleep(100);
  await byHand(h, "20 mm", "words", "TYP");
  await toList(h);
  assert.match(await h.text("ask-text"), /^The list cannot take over all that you did by hand\. Only there: Length 20, now 20 \(TYP\)\./);
  await h.picture("2-asked");
  await h.click("ask-no");
  await sleep(100);
  assert.equal(await h.run(`${h.id("flat-check")}.hidden`), true);
  await h.click("to-list");
  await h.click("ask-yes");
  await sleep(100);
  assert.match(await way(h), /Check/);
  if (/looks different/.test((await asked(h)) ?? "")) await pressed(h, "All sizes are right");
  await h.click("flat-ok");
  await saved(h);
  // The file does not have that, so the work by hand is still not saved.
  await h.click("another");
  await h.until(`${h.id("ask")}.open`);
  assert.match(await h.text("ask-text"), /^Your work is not saved\./);
  await h.click("ask-no");
}
await test("a size corrected by hand goes into the list", {}, handAndBack);
await test("the same way back on a phone", { width: 390, height: 844, mobile: true }, handAndBack);

await test("the thickness is typed first, and then the unit is changed (#215)", {}, async (h) => {
  const unit = (to) => h.run(`document.querySelector('[name="flat-unit"][value="${to}"]').click()`);
  const field = () => h.run(`${h.id("flat-thick")}.value`);
  await open(h, PLATE);
  await look(h);
  await h.type("flat-thick", "10");
  await unit("inch");
  assert.equal(await field(), "0.3937008");
  assert.equal(await h.text("status"), "The thickness that you typed is as thick as before: 0.3937008 inch.");
  assert.equal(await h.text("flat-lacks"), "The part will be 80 x 58 x 0.3937 inch.");
  await h.picture("1-inch");
  await unit("mm");
  assert.equal(await field(), "10", "the way back gives what was typed");
  // Typed again it is another one, and what is no number stays as it stands there.
  await unit("inch");
  await h.type("flat-thick", "1/2");
  await unit("mm");
  assert.equal(await field(), "12.7");
  for (const text of ["", "abc"]) {
    await h.type("flat-thick", text);
    await unit("inch");
    assert.equal(await field(), text);
    await unit("mm");
  }
  for (const [text, from, mm] of [["10", "mm", "10"], ["10", "inch", "254"], ["254", "inch", "6451.6"]]) { // the same text in another unit
    await h.type("flat-thick", "");
    await unit(from);
    await h.type("flat-thick", text);
    for (const to of ["inch", "mm"]) await unit(to);
    assert.equal(await field(), mm);
  }
  // The unit is changed in the steps by hand: the list says it when the person comes back.
  await h.type("flat-thick", "10");
  await h.click("flat-hand");
  if (await h.run(`${h.id("ask")}.open`)) await h.click("ask-yes");
  await sleep(100);
  await h.run(`document.querySelector('[name="unit"][value="inch"]').click()`);
  await toList(h);
  assert.equal(await field(), "0.3937008");
  assert.match(await h.text("status"), /The thickness that you typed is as thick as before: 0\.3937008 inch\.$/);
  await h.click("flat-ok");
  const thick = (await saved(h)).dimensions.find((d) => d.name === "thickness");
  assert.deepEqual([thick.value, thick.unit], [0.3937008, "inch"]);
});

await test("a thickness that stands on the drawing keeps its number in another unit (#215)", {}, async (h) => {
  // A dimension beside the part, which fits no edge.
  await open(h, { ...PLATE, holes: [{ at: [90, 30], d: 0 }, { at: [100, 30], d: 0 }], sizes: [...PLATE.sizes, { x: [8, 9], off: 50, say: "8" }] });
  assert.match(await asked(h), /^Here stands "8", and the page cannot tell what it measures\./);
  await pressed(h, "It is the thickness");
  assert.equal(await h.run(`${h.id("flat-thick")}.value`), "8");
  await h.run(`document.querySelector('[name="flat-unit"][value="inch"]').click()`);
  assert.equal(await h.run(`${h.id("flat-thick")}.value`), "8");
  assert.doesNotMatch(await h.text("status"), /as thick as before/);
});

await test("a tolerance stays when the number is corrected", {}, async (h) => {
  await open(h, other((s, i) => (i === 0 ? { ...s, say: "36±0.1" } : s)));
  await look(h);
  await row(h, "36 ±0.1 mm");
  assert.match(await h.text("flat-keeps"), /^Its tolerance ±0\.1 stays/);
  await h.picture("1-tolerance");
  await entered(h, "36.0");
  assert.ok((await rows(h)).some((r) => r.startsWith("36.0 ±0.1 mm")), (await rows(h)).join("\n"));
  await row(h, "36.0 ±0.1 mm");
  await entered(h, "36 ±0");
  assert.ok((await rows(h)).some((r) => r.startsWith("36 mm")), (await rows(h)).join("\n"));
});

await test("a flat part with a number that is typed and not taken", {}, async (h) => {
  await open(h, PLATE);
  // An answer beside another number in the field is no answer: nothing is thrown away.
  await h.type("flat-value", "37");
  const question = await asked(h);
  await pressed(h, "Yes, this is right");
  assert.deepEqual([await asked(h), await h.run(`${h.id("flat-value")}.value`), await focus(h)], [question, "37", "flat-value"]);
  assert.match(await h.text("flat-error"), /^"37" stands here and is not taken yet/);
  await row(h, "44 mm");
  await h.run(`document.querySelector('[name="flat-unit"][value="inch"]').click()`);
  await h.run(`document.querySelector('[name="flat-unit"][value="mm"]').click()`);
  assert.deepEqual([await asked(h), await h.run(`${h.id("flat-value")}.value`)], [question, "37"]);
  await h.type("flat-value", "");
  await look(h);
  await h.type("flat-thick", "10");
  await row(h, "9 mm");
  await h.type("flat-value", "8");
  await h.click("flat-ok");
  assert.equal(await h.run(`${h.id("flat-part")}.hidden`), true, "nothing is saved before the person has seen it");
  if (/looks different/.test((await asked(h)) ?? "")) await pressed(h, "All sizes are right");
  assert.ok((await rows(h)).some((r) => /^8 mm \| .* You said$/.test(r)), (await rows(h)).join("\n"));

  // A size that was taken away stands below the list, and comes back with one press.
  const said = () => h.run(`[...document.querySelectorAll("#flat-said span")].map((e) => e.textContent)`);
  await row(h, "58 mm");
  await pressed(h, "Take back what I said");
  await pressed(h, "It is no size of this part");
  assert.ok((await said()).includes('"58" is no size of this part'));
  assert.match(await h.text("flat-sum"), /1 left out\.$/);
  await h.picture("1-left-out");
  await h.run(`[...document.querySelectorAll("#flat-said li")].find((li) => li.textContent.includes("58")).querySelector("button").click()`);
  assert.match(await asked(h), /^Is this 58 mm\?/);
  await pressed(h, "It is no size of this part");
  if (/looks different/.test((await asked(h)) ?? "")) await pressed(h, "All sizes are right");
  await h.click("flat-ok");
  const file = await saved(h);
  assert.deepEqual(file.dimensions.filter((d) => ["8", "9", "58"].includes(d.text)).map((d) => d.text), ["8"]);
  assert.match(file.dimensions.find((d) => d.kind === "note").text, /^"58" is no size/);
  assert.match(await h.text("flat-saved"), /Left out, as you said: "58"\.$/);

  // The saved file is the part, also when it is opened again: the page does not send the person back for more.
  const name = await h.text("flat-name");
  await h.load();
  await h.choose(join(h.out, "part.png"), join(h.out, name));
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`, 130_000);
  await h.click("to-3");
  await h.until(`${h.id("for-part")}.textContent.startsWith("The SolidCraft plugin can build this part. ")`);
  assert.match(await h.text("for-part"), /To change a size, press it in step 2\./);
  assert.doesNotMatch(await h.text("step-3"), /no place on the drawing|Mark the place/);
  await h.picture("2-again");
  if (!(await h.run(`${h.id("to-list")}.hidden`))) {
    await h.click("to-list");
    assert.match(await h.text("ask-text"), /^The list starts again from the picture\./);
    await h.click("ask-no");
    assert.equal(await h.run(`${h.id("flat-check")}.hidden`), true);
  }
});

await test("a second drawing straight from the list of a flat part", {}, async (h) => {
  await open(h, PLATE);
  // The same plate with another size and a ring in a ring: the page makes no list of it.
  const next = { ...other((s, i) => (i === 0 ? { ...s, say: "37" } : s)), rings: [{ at: [40, 30], d: 14 }, { at: [40, 30], d: 8 }] };
  await h.choose(await h.file("second.png", pngOf(paint(next).pic)));
  await h.until(`${h.id("way")}.open`, 130_000);
  await h.click("way-yes");
  await h.until(`${h.id("flat-check")}.hidden && !${h.id("view")}.inert`, 130_000);
  await h.click("to-3");
  assert.match(await h.text("for-part"), /^No part can be made from this file\./);
  assert.equal(await h.run(`${h.id("to-list")}.hidden`), true, "no way back to the list of another drawing");
  // The same when the second one is a PDF.
  await h.click("another");
  await open(h, PLATE);
  await h.click("example");
  await h.until(`${h.id("flat-check")}.hidden && !${h.id("view")}.inert && !${h.id("step-1")}.hidden`, 130_000);
  await h.click("to-3");
  assert.equal(await h.run(`${h.id("to-list")}.hidden`), true);
});
