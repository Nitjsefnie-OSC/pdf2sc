// The tags on the drawing (#31): the value as it stands there, a sign only where the page is not sure, and never over
// a number of the drawing. On the fourteen drawings of tests/drawings, as large as on a phone and on a desktop.
// Usage: node web/tests/tags.mjs <built page>. Original code, no packages.

import assert from "node:assert/strict";
import { readdir, readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { app, from, mayConfirm, newWork, propose } from "./sheet.mjs";

const plainly = (name) => import(pathToFileURL(resolve(process.argv[2], name)).href);
const warn = console.warn;
console.warn = () => {}; // pdf.js misses the canvas of a browser, which reading does not need
const pdfjs = await plainly("pdf.min.mjs");
console.warn = warn;
pdfjs.GlobalWorkerOptions.workerSrc = pathToFileURL(resolve(process.argv[2], "pdf.worker.min.mjs")).href;
const [{ content }, { readPage }, { drawMarks }, { apply, viewMatrix }, { doubt }, { showShort }] = [await from("content.js"), await from("read.js"), await from("paint.js"), await from("geometry.js"), await from("judge.js"), await from("values.js")];

const folder = new URL("../../tests/drawings/", import.meta.url);
async function open(name) {
  const doc = await pdfjs.getDocument({ data: new Uint8Array(await readFile(new URL(name, folder))), verbosity: 0 }).promise;
  const page = await doc.getPage(1);
  const { width, height } = page.getViewport({ scale: 1 });
  const found = await content(page, pdfjs.OPS, await doc.getOptionalContentConfig());
  const texts = found.texts.map((t) => ({ ...t, at: [...t.at], along: [...t.along] })); // as they are in the file
  const result = readPage(found, { width, height });
  await doc.loadingTask.destroy();
  const work = newWork({ sha256: "0".repeat(64), kind: "pdf", pages: 1 }, 1, { width, height, unit: "pt" });
  propose(work, result);
  app.work = work;
  return { work, texts, reading: app.reading };
}

// Draws the marks as the page does and writes down what is written and how many lines are dashed.
function draw({ work, reading }, [w, h], more = 1, chosen = null) {
  const written = [];
  let dashed = 0;
  const own = { measureText: (t) => ({ width: t.length * 9 }), fillText: (t) => written.push(t), setLineDash: (d) => { dashed += d.length > 0; } };
  const c = new Proxy(own, { get: (o, k) => o[k] ?? (() => {}), set: () => true });
  const { page, turn } = work.drawing;
  const lies = Math.abs(turn) % 180 === 90;
  const zoom = Math.min(w / (lies ? page.height : page.width), h / (lies ? page.width : page.height)) * 0.96 * more;
  const m = viewMatrix(turn, zoom, [page.width / 2, page.height / 2], [w / 2, h / 2]);
  const { others, joined = [] } = reading.result;
  const labels = drawMarks(c, m, work, { chosen, room: [w, h], places: reading.places, avoid: [...others.map((o) => o.box), ...joined], reading });
  return { labels, written, dashed, m };
}

// The box of the letters of a text on the screen; without a pixel at each side.
function letters({ at: [x, y], along: [u, v], width, height }, m) {
  const p = [[0, 0], [width, 0], [width, 0.7 * height], [0, 0.7 * height]].map(([a, b]) => apply(m, [x + a * u + b * v, y + a * v - b * u]));
  const [xs, ys] = [p.map((q) => q[0]), p.map((q) => q[1])];
  return [Math.min(...xs) + 1, Math.min(...ys) + 1, Math.max(...xs) - 1, Math.max(...ys) - 1];
}

const PHONE = [364, 386];
const DESK = [830, 760];
const SIGN = / [?!≠]$/;
let failed = 0;
async function check(name, body) {
  try {
    await body();
  } catch (e) {
    failed += 1;
    console.error(`${name}: ${e.message.split("\n").slice(0, 14).join("\n   ")}`);
  }
}

const names = (await readdir(folder)).filter((n) => n.endsWith(".pdf")).sort();
const drawings = new Map();
for (const name of names) drawings.set(name.slice(0, 2), { name, ...(await open(name)) });

await check("the value as on the drawing, a sign only at a doubt", () => {
  const { written, dashed } = draw(drawings.get("01"), DESK);
  assert.deepEqual([...written].sort(), ["100", "130", "15", "4x Ø9", "50", "80", "Ø32 ?"].sort());
  assert.equal(dashed, 1, "only the line of the doubt is dashed");
});

await check("short, and with the signs of the drawing", () => {
  const short = (kind, text, value, more = {}) => showShort({ kind, text, value, count: 1, unit: kind === "angle" ? "degree" : "mm", ...more });
  assert.equal(short("length", "120 mm", 120), "120");
  assert.equal(short("length", "12,5", 12.5), "12,5");
  assert.equal(short("length", "3 7/16", 3.4375, { unit: "inch" }), "3 7/16");
  assert.equal(short("diameter", "9", 9, { count: 4 }), "4x Ø9");
  assert.equal(short("radius", "R8", 8), "R8");
  assert.equal(short("angle", "45", 45), "45°");
  assert.equal(short("angle", "45° 30'", 45.5), "45° 30'");
  assert.equal(short("length", null, null), "no value");
  assert.equal(short("note", "ALL HOLES DRILLED THROUGH", null), "ALL HOLES DRILLED...");
});

await check("a sign at each doubt and at nothing else", () => {
  for (const { name, work, reading } of drawings.values()) {
    const { written, labels } = draw({ work, reading }, DESK, 1);
    const unsure = work.dimensions.filter((d) => labels.has(d.id) && doubt(d, work.drawing, reading)).length;
    assert.equal(written.filter((t) => SIGN.test(t)).length, unsure, `${name}: ${written.join(", ")}`);
  }
});

await check("no tag over a number of the drawing", () => {
  for (const drawing of drawings.values()) {
    for (const [view, size, more] of [["phone", PHONE, 1], ["phone, nearer", PHONE, 2.5], ["desktop", DESK, 1], ["desktop, nearer", DESK, 2.5]]) {
      for (const chosen of [null, ...drawing.work.dimensions.map((d) => d.id)]) {
        const { labels, m } = draw(drawing, size, more, chosen);
        for (const t of drawing.texts.filter(({ text }) => text.trim())) {
          const [x0, y0, x1, y1] = letters(t, m);
          if (x1 < 0 || y1 < 0 || x0 > size[0] || y0 > size[1]) continue;
          for (const [id, { x, y, w, h }] of labels) {
            assert.ok(x + w / 2 <= x0 || x - w / 2 >= x1 || y + h / 2 <= y0 || y - h / 2 >= y1, `${drawing.name}, ${view}: the tag of ${id} covers "${t.text}"`);
          }
        }
      }
    }
  }
});

await check("on a phone each doubt has its tag, and so has nearly each size", () => {
  for (const { name, work, reading } of drawings.values()) {
    const { labels } = draw({ work, reading }, PHONE);
    for (const d of work.dimensions) if (doubt(d, work.drawing, reading)) assert.ok(labels.has(d.id), `${name}: ${d.text} has no tag`);
    assert.ok(labels.size >= 0.9 * work.dimensions.length, `${name}: ${labels.size} of ${work.dimensions.length}`);
  }
});

await check("the chosen one has its tag, also when all its words have no room", () => {
  for (const { name, work, reading } of drawings.values()) {
    for (const d of work.dimensions) assert.ok(draw({ work, reading }, PHONE, 1, d.id).labels.has(d.id), `${name}: ${d.text}`);
  }
});

await check("what is not sure is said at one place", () => {
  const { work, reading } = drawings.get("01");
  const { drawing, dimensions } = work;
  const good = dimensions.find((d) => d.text === "130");
  const sign = (change, r = reading) => doubt({ ...good, ...change }, drawing, r)?.sign ?? null;
  assert.equal(sign({}), null, "read, joined and fits: not confirmed yet is no doubt");
  assert.equal(sign({ confirmed: true }), null);
  assert.equal(sign({ confidence: 0.5 }), "?", "hard to read");
  assert.equal(sign({ doubtful: true }), "?");
  assert.equal(sign({ other_readings: ["180"] }), "?", "two readings");
  assert.equal(sign({ value: 150, text: "150" }), "≠", "does not fit");
  assert.equal(sign({ value: null, text: null }), "!", "no value");
  assert.equal(sign({ points: [] }), "!", "not joined");
  assert.equal(sign({ name: "H7" }), "?", "a word that can change it");
  assert.equal(sign({}, null), "?", "not read on this drawing");
  assert.equal(sign({ confirmed: true, value: 150, text: "150" }), "≠", "a confirmed one that does not fit");
  // One press takes no size that has a sign.
  for (const { work: w, reading: r } of drawings.values()) {
    app.reading = r;
    for (const d of w.dimensions) assert.equal(mayConfirm(d, w.drawing), d.kind !== "note" && !doubt(d, w.drawing, r), `${d.text}`);
  }
});

if (failed) process.exit(1);
console.log("the tags on the drawing: ok");
