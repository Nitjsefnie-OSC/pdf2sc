// A saved work that is used on another drawing of the same page size, such as the next revision (#7): the lines, the
// projection and all else that belongs to the drawing are those of the one that is open now, and nothing that was
// confirmed on the old one is confirmed on the new one. The drawings are made up here.
// Usage: node web/tests/revision.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { pages, scan } from "./files.mjs";
import { sleep, test } from "./hands.mjs";

const j = JSON.stringify;
const K = 72 / 25.4;
const sha = (b) => createHash("sha256").update(b).digest("hex");

// A plate of 120 x 40 at 1:1. `sizes`: [how far up, how long, what it says]; `words`: the title block; `more`: edges.
const FONT = { resources: "/Font << /F1 4 0 R >>", more: ["<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>"] };
const put = (x, y, text) => `BT /F1 10 Tf ${x} ${y} Td (${text}) Tj ET`;
const sizeOf = ([y, long, text]) => {
  const [a, b] = [100, 100 + long * K];
  return `${a} ${y} m ${b} ${y} l S ${b} ${y} m ${b - 9} ${y + 1.5} l ${b - 9} ${y - 1.5} l f ${a} ${y} m ${a + 9} ${y + 1.5} l ${a + 9} ${y - 1.5} l f ${put((a + b) / 2 - 6, y + 3, text)}`;
};
const pdf = ({ sizes, words, more = "" }) => pages(1, ["1.4 w", `100 250 ${120 * K} ${40 * K} re S`, more, "0.5 w", ...sizes.map(sizeOf), ...words.map((t, i) => put(400, 80 - 14 * i, t))].join("\n"), FONT);
const SIZES = [[220, 120, "120"], [190, 80, "80"], [160, 45, "45"], [130, 30, "30"]];
const A = pdf({ sizes: SIZES, words: ["SCALE 1:1", "DIMENSIONS IN MM", "THIRD ANGLE PROJECTION", "REV A", "GENERAL TOLERANCES \\2610.3"] });
// One more edge, 80 is now 80.5 on the same line, 45 is gone, 60 is new, and the projection is the other one.
const B = pdf({ sizes: [SIZES[0], [190, 80, "80.5"], SIZES[3], [100, 60, "60"]], words: ["SCALE 1:1", "DIMENSIONS IN MM", "FIRST ANGLE PROJECTION", "REV B", "GENERAL TOLERANCES \\2610.1"], more: "200 250 m 200 363 l S" });
const INCH = pdf({ sizes: SIZES.map(([y, long]) => [y, long, (long / 25.4).toFixed(3)]), words: ["SCALE 1:1", "DIMENSIONS IN INCHES"] });
const BARE = pdf({ sizes: SIZES, words: ["REV C"] });
const SCAN = pages(1, "100 250 340 113 re S"); // no text: nothing can be read

const step = (h, n) => h.run(`document.querySelector('[data-step="${n}"]').click()`);
const asked = (h) => h.until(`${h.id("ask")}.open`, 20_000);
const opened = (h) => h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`);
const lines = (file) => file.drawing.lines?.reduce((n, l) => n + l.lines.length, 0) ?? null;
const save = async (h) => {
  await step(h, 3);
  return h.save();
};
// What the page itself writes for a drawing that is opened without a work.
const fresh = async (h, bytes) => {
  await h.load();
  await h.choose(await h.file("fresh.pdf", bytes));
  await opened(h);
  return save(h);
};
// The work on revision A: all confirmed, a name, a size by hand, and what the title block says.
async function workOnA(h) {
  await fresh(h, A);
  await step(h, 2);
  await h.click("confirm-all");
  await asked(h);
  await h.click("ask-yes");
  await sleep(100);
  await h.type("revision", "A");
  await h.type("part_name", "PLATE");
  const work = await save(h);
  assert.deepEqual([work.dimensions.length, work.dimensions.filter((d) => d.confirmed).length], [4, 4], "all is confirmed on A");
  assert.deepEqual([work.drawing.projection, work.drawing.unit, work.drawing.sha256], ["third", "mm", sha(A)]);
  const own = { ...work.dimensions[0], id: "d9", key: "00000000000000ff", name: "height", read_by: { who: "person", name: null }, confidence: null, other_readings: [], points: [[100, 37], [100, 150]], value: 40, text: "40" };
  return { ...work, dimensions: [...work.dimensions, own] };
}
async function use(h, work, bytes, yes = true) {
  await h.load();
  await h.choose(await h.file("other.pdf", bytes), await h.file("work.json", j(work)));
  await asked(h);
  const text = await h.text("ask-text");
  await h.click(yes ? "ask-yes" : "ask-no");
  if (yes) await opened(h);
  return text;
}
const none = (file, what) => assert.deepEqual(file.dimensions.filter((d) => d.confirmed).map((d) => d.text), [], `${what}: nothing is confirmed`);

await test("the lines are those of the drawing that is open", {}, async (h) => {
  const right = await fresh(h, B);
  const work = await workOnA(h);
  assert.notEqual(lines(work), lines(right), "the two drawings differ");
  const question = await use(h, work, B);
  const file = await save(h);
  assert.equal(file.drawing.sha256, sha(B));
  assert.deepEqual(file.drawing.lines, right.drawing.lines, "the lines of B, not of A");
  assert.equal(file.drawing.projection, "first");
  assert.match(question, /another drawing.*confirmed/);

  // Who had taken the lines out keeps them out, and can put those of B in.
  await use(h, { ...work, drawing: { ...work.drawing, lines: null } }, B);
  assert.equal((await save(h)).drawing.lines, null, "they stay out");
  await h.click("keep-lines");
  assert.deepEqual((await h.save()).drawing.lines, right.drawing.lines);

  // A drawing without lines that can be written.
  await use(h, work, SCAN);
  await step(h, 1);
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  const bare = await save(h);
  assert.deepEqual([bare.drawing.lines, bare.drawing.projection], [null, null]);
});

await test("what is confirmed on one revision is not on the next", {}, async (h) => {
  const work = await workOnA(h);
  await use(h, work, B);
  const told = await h.text("reading-more");
  assert.equal(await h.run(`${h.id("step-1")}.hidden`), false, "what has changed is told first");
  assert.match(told, /None of the 5 sizes and notes/);
  assert.match(told, /above the front view.*below the front view/i, "a changed projection is told");
  assert.match(told, /PLATE.*A/, "what was typed from the old title block is said once more");
  assert.match(told, /1 size or note of this drawing is not in your saved work: new/);
  assert.equal(await h.run(`!dispatchEvent(new Event("beforeunload", { cancelable: true }))`), true, "it counts as not saved");
  assert.match(told, /the general tolerance GENERAL TOLERANCES ±0\.3\. It is taken out/, "never that of the old drawing");
  await h.picture("told");
  await step(h, 2);
  const rows = await h.rows();
  const row = (text) => rows.find((r) => r.includes(text));
  assert.match(row("80 mm"), /saved work says 80 .*reads 80\.5/);
  assert.match(row("45 mm"), /not find it on this drawing/);
  assert.match(row("40 mm"), /Not confirmed.*another drawing/);
  assert.ok(rows.every((r) => /not confirmed/i.test(r)), rows.join("\n"));
  assert.equal(await h.text("confirm-all"), "Confirm all 2 that fit", "only what stands on B as in the work");
  // The one line of the calm page says it too, with the size that is new on B, and that one is in sight.
  assert.equal(await h.text("left"), "5 sizes in your list. Look at 3. The other 2 fit: confirm them with one press. Look at 1 place below the list, too.");
  assert.equal(await h.text("title-2"), "2. Check the sizes");
  assert.equal(await h.run(`${h.id("others")}.open`), true);
  assert.match(row("40 mm"), /\?Not sure: you marked it, but nobody has confirmed it on this drawing/);
  await h.picture("list");

  const file = await save(h);
  none(file, "B");
  const { title_block: block, scale } = file.drawing;
  assert.deepEqual([block.revision, block.part_name, block.scale !== null, file.drawing.file_name], ["B", null, true, null]);
  assert.deepEqual([file.drawing.general_tolerance.from, file.drawing.general_tolerance.rules[0].upper], ["drawing", 0.1], "that of B");
  assert.equal(scale.text, "120", "the scale is measured on a size that both say");
  assert.deepEqual(file.dimensions.map((d) => d.key), work.dimensions.map((d) => d.key), "the same parameters in the design");

  // Each of the others one by one: the next opens by itself.
  await step(h, 2);
  await h.click("confirm-all");
  await asked(h);
  await h.click("ask-yes");
  await sleep(100);
  await h.run(`[...document.querySelectorAll("#list .row")].find((r) => r.innerText.includes("45 mm")).click()`);
  assert.equal(await h.text("add"), "Yes, this is right");
  await h.run(`${h.id("dimension")}.requestSubmit()`);
  await sleep(200);
  assert.equal(await h.text("add"), "Yes, this is right", "the next one is open");
  assert.equal((await save(h)).dimensions.filter((d) => d.confirmed).length, 3);
});

await test("unit and scale of the old drawing", {}, async (h) => {
  const work = await workOnA(h);
  // Another unit: the numbers of A are no inches because B is in inches.
  await use(h, work, INCH);
  assert.match(await h.text("reading-more"), /millimeters.*inches/);
  const inch = await save(h);
  none(inch, "inches");
  assert.deepEqual([inch.drawing.unit, inch.drawing.unit_from, inch.drawing.projection], ["inch", "drawing", null]);
  assert.match(inch.drawing.scale.text, /4\.724|^\d/);
  assert.ok(Math.abs(inch.drawing.scale.distance / Math.hypot(inch.drawing.scale.to[0] - inch.drawing.scale.from[0], inch.drawing.scale.to[1] - inch.drawing.scale.from[1]) - 1 / 72) < 1e-4, "an inch is 72 points");
  await step(h, 2);
  assert.equal(await h.run(`${h.id("confirm-all")}.hidden`), true, "no number of A fits");

  // The longest size is only on the old drawing: it fits, and the scale is still not measured on it.
  await use(h, work, pdf({ sizes: SIZES.slice(1), words: ["SCALE 1:1", "DIMENSIONS IN MM"] }));
  assert.equal((await save(h)).drawing.scale.text, "80");

  // A drawing that names no unit, and a scan: one is filled in as for a new drawing, with its reason (#30), and nothing is
  // taken from A, though a person had chosen inches there. The scale is that of the new lengths, or is asked.
  const chosen = { ...work, drawing: { ...work.drawing, unit: "inch", unit_from: "person", scale: { ...work.drawing.scale, distance: 99, text: "99" } }, dimensions: work.dimensions.map((d) => ({ ...d, unit: d.unit && "inch" })) };
  for (const [name, bytes, why, from, scale] of [["bare", BARE, "Not on the drawing, please check.", "default", "120"], ["scan", SCAN, "As last time. The page cannot read it here, please check.", "last_time", null]]) {
    await use(h, chosen, bytes);
    assert.equal(await h.run(`document.querySelector('[name="unit"]:checked').value`), "mm", name);
    assert.equal(await h.text("unit-why"), why);
    assert.match(await h.text("reading-more"), /Your work was in inches\. This drawing does not settle its unit: millimeters are filled in, please check that below\. Your numbers stay/);
    assert.match(await h.text("scale-now"), scale ? /The scale is set: the marked length is 120 mm/ : /not set yet/);
    if (!scale) assert.match(await h.text("reading-more"), /set the scale again/);
    const filled = await save(h);
    none(filled, name);
    assert.deepEqual([filled.drawing.unit, filled.drawing.unit_from], ["mm", from], `${name}: nobody has chosen it for this drawing`);
    await step(h, 1);
    await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
    const { drawing, dimensions } = await save(h);
    assert.deepEqual([drawing.unit, drawing.unit_from, drawing.scale?.text ?? null, drawing.projection, dimensions.length], ["mm", "person", scale, null, 5]);
    assert.ok(dimensions.every((d) => d.unit === "mm"));
  }

  // The same for pictures.
  const picture = scan(0).bytes;
  const { width, height } = { width: 1650, height: 1275 };
  const onPicture = { ...work, drawing: { ...work.drawing, kind: "png", sha256: "1".repeat(64), lines: null, page: { number: 1, of: 1, width, height, unit: "px" } } };
  await use(h, onPicture, picture);
  assert.match(await h.text("reading-more"), /None of the 5 sizes and notes/);
  await step(h, 2);
  assert.ok((await h.rows()).every((r) => /not confirmed/i.test(r)));
});

await test("a work that is not used stays as it is", {}, async (h) => {
  const work = await workOnA(h);
  await use(h, work, B, false);
  await h.says("Your work still waits for its drawing");
  await h.choose(await h.file("a.pdf", A));
  await opened(h);
  assert.deepEqual(await save(h), work, "on its own drawing all is as it was, without a question");

  // Its own drawing comes while the other one is still being read: the work has not become that of the other one.
  await h.load();
  await h.choose(await h.file("work.json", j(work)));
  await h.says("Now drop its drawing here too");
  await h.run(`{
    const real = Worker.prototype.postMessage;
    Worker.prototype.postMessage = function (m, ...more) {
      if (m.call !== "read" || window.held) return real.call(this, m, ...more);
      window.held = true; // this answer never comes
    };
  }`);
  await h.choose(await h.file("other.pdf", B));
  await asked(h);
  await h.click("ask-yes");
  await h.until("window.held === true");
  await h.choose(await h.file("a.pdf", A));
  await opened(h);
  assert.equal(await h.run(`${h.id("ask")}.open`), false, "no question: it is the drawing of the work");
  assert.deepEqual(await save(h), work);
});
