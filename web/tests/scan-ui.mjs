// A person with a scan (#5, #6): the page reads it, each number stands beside its piece of the picture and is marked, the
// scale is asked, nothing can be confirmed in one go, and the saved work says that a scan was read.
// Usage: node web/tests/scan-ui.mjs <built page> <folder> [chrome]. Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { deflateSync } from "node:zlib";
import { pages } from "./files.mjs";
import { fits, sleep, test } from "./hands.mjs";
import { paintIn, pngOf } from "./scan-hands.mjs";
import { greyed } from "./scan-worse.mjs";

const drawing = (name) => new URL(`../../tests/drawings/${name}.pdf`, import.meta.url).pathname;
const open = async (h, file) => {
  await h.choose(file);
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`, 130_000);
};

// The page paints a drawing by itself, and that picture becomes the scan: {w, h, g}.
const scanOf = async (h, name, dpi) => paintIn(h, await readFile(drawing(name)), "pdf", dpi);
const pieces = (h) => h.run(`[...document.querySelectorAll("#list .row")].map((b) => { const c = b.querySelector("canvas.piece"); if (!c) return null; const { data } = c.getContext("2d").getImageData(0, 0, c.width, c.height); return { w: c.width, h: c.height, high: c.getBoundingClientRect().height, dark: data.filter((v, i) => i % 4 === 0 && v < 110).length }; })`);

await test("a scan is read and compared", {}, async (h) => {
  const file = await h.file("scan.png", pngOf(greyed(await scanOf(h, "04-tolerances", 200))));
  await open(h, file);
  const says = await h.text("reading-text");
  assert.match(says, /^\d+ sizes and notes read from this scan.*None is confirmed.*A scan can be misread: compare each number with its piece of the picture\./);
  assert.match(await h.text("reading-more"), /What the page cannot do on a scan: read handwriting/);
  assert.match(await h.text("scale-now"), /not set yet/, "the scale is never set by itself");
  await h.picture("1-scan-scale");
  await fits(h, "step 1 of a scan");
  // The scale is one press of the person. The unit is filled in and says why (#30).
  assert.match(await h.text("unit-why"), /please check/);
  assert.match(await h.text("use-lines"), /^Set the scale from the lengths/);
  await h.click("use-lines");
  await h.says("The scale is set.");

  await h.click("to-2");
  const rows = await h.rows();
  assert.ok(rows.length >= 6, rows.join("\n"));
  for (const r of rows) assert.match(r, /Read from a scan, not confirmed: compare it with the picture/);
  assert.equal(await h.run(`${h.id("confirm-all")}.hidden`), true, "no size of a scan is confirmed together with others");
  // As calm as a PDF: one line says what is left, one line in each row that it is from a scan, and the tools are closed.
  assert.match(await h.text("left"), new RegExp(`^${rows.length} sizes(?: and notes)? read from this scan\\. Look at ${rows.length}\\.`));
  assert.ok(!/one press/.test(await h.text("left")));
  assert.equal(await h.run(`${h.id("by-tool")}.open`), false);
  for (const r of rows) assert.equal(r.match(/not confirmed/g).length, 1, r);
  for (const p of await pieces(h)) assert.ok(p && p.w > 30 && p.high >= 30 && p.dark > 20, `a piece of the picture with ink: ${JSON.stringify(p)}`);
  await h.picture("2-scan-list");
  await h.run(`document.querySelector("#list .row").click()`);
  assert.ok(await h.run(`document.querySelector("#doubt-piece canvas").getBoundingClientRect().height`) >= 40, "the piece is seen in the form too");
  assert.match(await h.text("doubt-text"), /^Read from a scan: .*Compare each digit, the decimal point/);
  await h.picture("3-scan-one");
  await fits(h, "a size of a scan");

  // Saved: read by the reader of scans, not sure, not confirmed; one that the person looked at is confirmed.
  await h.run(`${h.id("dimension")}.requestSubmit()`);
  await sleep(100);
  await h.click("to-3");
  if (await h.run(`${h.id("ask")}.open`)) await h.click("ask-yes");
  await h.click("save-sizes"); // the small file; the one with the picture is tested in pictures.mjs
  const saved = JSON.parse(await h.downloaded("drawing.pdf2sc.json"));
  assert.equal(saved.dimensions.filter((d) => d.confirmed).length, 1);
  assert.ok(saved.dimensions.every((d) => d.read_by.name === "pdf2sc scan reader 1" && d.confidence < 0.8), JSON.stringify(saved.dimensions[0]));

  // Opened again, the pieces are there again and nothing is added.
  await h.click("another");
  await h.says("Drop your next drawing");
  await h.choose(file, await h.file("work.json", Buffer.from(JSON.stringify(saved))));
  await h.until(`!${h.id("work")}.hidden && !${h.id("view")}.inert`, 130_000);
  assert.equal((await h.rows()).length, saved.dimensions.length);
  assert.ok((await pieces(h)).filter(Boolean).length >= saved.dimensions.length - 1);
});

await test("a scan inside a PDF, on a telephone", { width: 390, height: 844, scale: 2, mobile: true }, async (h) => {
  const { w, h: high, g } = await scanOf(h, "01-plate", 200);
  const image = [`/Type /XObject /Subtype /Image /Width ${w} /Height ${high} /ColorSpace /DeviceGray /BitsPerComponent 8 /Filter /FlateDecode`, deflateSync(g)];
  const [pw, ph] = [Math.round((w * 72) / 200), Math.round((high * 72) / 200)];
  // As in a book: the page has a text of its own under the drawing.
  const paper = `q ${pw} 0 0 ${ph} 0 0 cm /I Do Q BT /F1 10 Tf 300 6 Td (Figure 3. A plate) Tj ET`;
  await open(h, await h.file("scan.pdf", pages(1, paper, { box: `0 0 ${pw} ${ph}`, resources: "/XObject << /I 4 0 R >> /Font << /F1 5 0 R >>", more: [image, "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>"] })));
  assert.match(await h.text("reading-text"), /read from this scan/);
  await fits(h, "a scan on a telephone");
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  assert.ok((await pieces(h)).every((p) => p && p.dark > 20));
  await h.run(`document.querySelector("#list .row").click()`);
  await fits(h, "one size on a telephone");
  await h.picture("telephone");
  // The person marks a size that the page did not find, as before.
  await h.click("cancel");
  await h.run(`document.querySelector('[data-tool="absent"]').click()`);
  await h.type("name", "thickness");
  await h.click("unreadable");
  assert.ok((await h.rows()).some((r) => /thickness/.test(r)));
});

await test("a scan that cannot be read", {}, async (h) => {
  // The text recognition is broken: the page says so, and all works by hand.
  await h.send("Page.addScriptToEvaluateOnNewDocument", { source: `{ const own = Worker; window.Worker = class extends own { postMessage(m, ...rest) { if (m?.call === "scan") m.args.letters = new ArrayBuffer(8); super.postMessage(m, ...rest); } }; }` });
  await h.load();
  await open(h, await h.file("broken.png", pngOf(await scanOf(h, "01-plate", 100))));
  assert.match(await h.text("reading-text"), /^This is a scan or a picture\. The page could not read it\..*Mark the sizes by hand/);
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  assert.deepEqual(await h.rows(), []);
});
