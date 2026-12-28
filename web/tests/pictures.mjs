// Pictures of all kinds, pasted and dropped, and the saved work that holds its picture (#29). All pictures
// are made up here. The clipboard of the computer is never touched: the browser tests hand the page an
// event, or a clipboard of their own. Usage: node web/tests/pictures.mjs <built page> <folder> [chrome]
// Original code, no packages.

import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { join } from "node:path";
import { read } from "../../format/check.js";
import { chunk, pages, png, scan } from "./files.mjs";
import { sleep, test } from "./hands.mjs";
import { AVIF, bmp, box, frame, gif, webpHead } from "./made-pictures.mjs";

const j = JSON.stringify;
const schema = async (n) => JSON.parse(await readFile(new URL(`../../format/pdf2sc-${n}.schema.json`, import.meta.url), "utf8"));
const schemas = { 1: await schema(1), 2: await schema(2) };
const CANNOT_READ = "The page cannot read the numbers in a picture: you mark each size and type its number";
const [W, H] = [240, 160];
const bytes = { png: png(W, H, frame(W, H, (dark) => (dark ? 0 : 255))), gif: gif(W, H, 1), bmp: bmp(W, H), avif: AVIF };

// The frame of the made-up plate stands where it was drawn, and the page has the size of the picture.
async function shown(h, kind) {
  await h.says(CANNOT_READ);
  await sleep(500); // until the drawing is sharp
  const [edge, inside] = [await h.color([20, 80]), await h.color([120, 80])];
  assert.ok(edge.every((c) => c < 110) && inside.every((c) => c > 240), `${kind}: the edge is ${edge}, the middle ${inside}`);
}

// Runs `body` in the page with `files`, which are [name, type, bytes].
const withFiles = (h, files, body) => h.run(`(async () => {
  const files = ${j(files.map(([name, type, b]) => [name, type, Buffer.from(b).toString("base64")]))}
    .map(([name, type, b]) => new File([Uint8Array.from(atob(b), (c) => c.charCodeAt(0))], name, { type }));
  ${body}
})()`);
const hand = (h, event, files, { text = "", at = "document.body" } = {}) => withFiles(h, files, `
  const data = new DataTransfer();
  for (const f of files) data.items.add(f);
  if (${j(text)}) data.setData("text/plain", ${j(text)});
  const e = ${event === "drop" ? "new DragEvent('drop', { dataTransfer: data, bubbles: true, cancelable: true })"
    : "new ClipboardEvent('paste', { clipboardData: data, bubbles: true, cancelable: true })"};
  ${at}.dispatchEvent(e);
  return e.defaultPrevented;`);

async function markOne(h) {
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  await h.click("set-scale");
  await h.press([20, 80]);
  await h.press([220, 80]);
  await h.type("distance", "100");
  await h.run(`${h.id("scale-form")}.requestSubmit()`);
  await h.says("The scale is set.");
  await h.click("to-2");
  await h.run(`document.querySelector('[data-tool="length"]').click()`);
  await h.press([120, 20]);
  await h.press([120, 140]);
  await h.type("value", "60");
  assert.match(await h.text("measured"), /That fits/);
  await h.run(`${h.id("dimension")}.requestSubmit()`);
  await h.says("Added 1: Length 60 mm.");
  await h.click("to-3");
}

await test("each kind of picture", {}, async (h) => {
  const inPage = (type) => h.run(`(async () => {
    const c = new OffscreenCanvas(${W}, ${H}), x = c.getContext("2d");
    x.fillStyle = "#fff"; x.fillRect(0, 0, ${W}, ${H}); x.lineWidth = 4; x.strokeRect(20, 20, 200, 120);
    const b = new Uint8Array(await (await c.convertToBlob({ type: ${j(type)}, quality: 0.9 })).arrayBuffer());
    return btoa(String.fromCharCode(...b));
  })()`).then((b) => Buffer.from(b, "base64"));
  for (const kind of ["webp", "jpeg"]) bytes[kind] = await inPage(`image/${kind}`);
  assert.equal(bytes.webp.subarray(8, 12).toString("latin1"), "WEBP");
  for (const [kind, b] of Object.entries(bytes)) {
    await h.load();
    // The name says nothing: what a file is stands in its bytes.
    await h.choose(await h.file(`${kind}-picture.dat`, b));
    await shown(h, kind);
    assert.equal(await h.run(`${h.id("first-only")}.hidden`), true, `${kind}: one picture`);
    if (kind === "webp") await h.picture("webp");
  }
  await h.load();
  await h.choose(await h.file("two.gif", gif(W, H, 2)));
  await shown(h, "the first picture of a GIF");
  assert.equal(await h.run(`${h.id("first-only")}.checkVisibility()`), true, "more pictures are not left out in silence");
  await h.picture("gif-with-two-pictures");
  // A moving PNG (#36), whose second picture is all white; and one whose first picture is not a part of the film.
  const control = (n) => {
    const b = Buffer.alloc(26);
    [n, W, H].forEach((x, i) => b.writeUInt32BE(x, 4 * i));
    b.writeUInt16BE(50, 20);
    return chunk("fcTL", b);
  };
  const next = png(W, H, frame(W, H, () => 255)).subarray(41, -16);
  const moving = (own) => Buffer.concat([bytes.png.subarray(0, 33), chunk("acTL", Buffer.from([0, 0, 0, own ? 2 : 1, 0, 0, 0, 0])), ...(own ? [control(0)] : []),
    bytes.png.subarray(33, -12), control(own ? 1 : 0), chunk("fdAT", Buffer.concat([Buffer.from([0, 0, 0, own ? 2 : 1]), next])), bytes.png.subarray(-12)]);
  for (const own of [true, false]) {
    await h.load();
    await h.choose(await h.file("moving.png", moving(own)));
    if (own) await shown(h, "the first picture of a moving PNG");
    else await h.says(CANNOT_READ);
    assert.equal(await h.run(`${h.id("first-only")}.checkVisibility()`), true, `a moving PNG says that only one picture is used (${own})`);
  }
});

await test("pictures that are refused", {}, async (h) => {
  const refuse = async (name, b, message) => {
    await h.run(`${h.id("status")}.textContent = ""`);
    await h.choose(await h.file(name, b));
    await h.says(message);
    assert.equal(await h.run(`${h.id("work")}.hidden && ${h.id("status")}.classList.contains("bad")`), true, name);
  };
  const ispe = (w, hh) => box("meta", Buffer.alloc(4), box("iprp", box("ipco", box("ispe", Buffer.alloc(4), w, hh))));
  const heic = (w, hh) => Buffer.concat([box("ftyp", "heic", 0, "mif1", "heic"), ispe(w, hh), Buffer.alloc(40)]);
  await refuse("phone.heic", heic(400, 300), "Your browser cannot show this HEIC picture. Open it in a program that shows it and save or export it there as PNG or JPEG");
  await h.picture("heic");
  await refuse("large.heic", heic(60_000, 60_000), "too large: 60000 x 60000 pixels");
  await refuse("film.mp4", Buffer.concat([box("ftyp", "isom", 0, "mp42"), Buffer.alloc(40)]), "This is a video file.");
  await refuse("large.webp", webpHead(16_000_000, 9000), "too large: 16000000 x 9000 pixels. The page opens up to 64 million pixels.");
  await refuse("large.gif", gif(60_000, 60_000, 0), "too large: 60000 x 60000 pixels");
  await refuse("large.bmp", bmp(W, H, [50_000, -50_000]), "too large: 50000 x 50000 pixels");
  const wide = Buffer.from(AVIF);
  wide.writeUInt32BE(50_000, wide.indexOf("ispe") + 8);
  wide.writeUInt32BE(50_000, wide.indexOf("ispe") + 12);
  await refuse("large.avif", wide, "too large: 50000 x 50000 pixels");
  for (const [name, b] of [["cut.webp", webpHead(100, 100)], ["empty.gif", gif(W, H, 0)]]) await refuse(name, b, "This picture is damaged");
  await refuse("cut-short.webp", webpHead(100, 100).subarray(0, 20), "This WebP picture is damaged.");
  await refuse("cut-short.avif", AVIF.subarray(0, 60), "This AVIF picture is damaged.");
  await refuse("no-size.bmp", bmp(W, H, [0, 0]), "This BMP picture is damaged.");
  const much = Buffer.alloc(33 * 1024 * 1024);
  bytes.bmp.copy(much);
  await refuse("much.bmp", much, "This file has 33 MB. The page opens up to 32 MB.");
  await refuse("BM.txt", Buffer.from("BMX bikes and more"), "This is not a PDF, and no picture that the page knows.");
});

await test("paste and drop", {}, async (h) => {
  // With the keys. Nothing in the clipboard, or only text, is said and not left in silence.
  await hand(h, "paste", [], { text: "120 mm" });
  await h.says("There is no picture in the clipboard.");
  assert.equal(await hand(h, "paste", [["image.png", "image/png", bytes.png]]), true);
  await shown(h, "pasted");
  await h.picture("pasted");
  await markOne(h);
  // Text that is pasted into a field stays the browser's own matter, also when a picture comes with it.
  await h.run(`document.querySelector('[data-step="2"]').click()`);
  assert.equal(await hand(h, "paste", [], { text: "drawing 7", at: h.id("part_name") }), false);
  assert.equal(await hand(h, "paste", [["image.png", "image/png", bytes.png]], { text: "7", at: h.id("part_name") }), false);
  assert.equal((await h.rows()).length, 1);
  // A second picture does not take the place of work that is not saved without a question.
  await hand(h, "paste", [["image.png", "image/png", scan(0).bytes]]);
  await h.until(`${h.id("ask")}.open`);
  await hand(h, "paste", [["image.png", "image/png", bytes.png]]); // nothing happens behind the question
  await h.click("ask-no");
  await sleep(300);
  assert.equal((await h.rows()).length, 1);

  // Dropped anywhere, also while another drawing is open. Saved first: else the browser asks before it leaves.
  await h.click("to-3");
  await h.save("pasted picture.pdf2sc-work.json");
  await h.load();
  await hand(h, "drop", [["plate.gif", "image/gif", bytes.gif]]);
  await shown(h, "dropped");
  await hand(h, "drop", [["plate.bmp", "image/bmp", bytes.bmp]], { at: h.id("view") });
  await shown(h, "dropped on the first one");
  await hand(h, "drop", [], { text: "https://example.invalid/a.png" });
  await h.says("No file came with this. If it is a picture on a web page, copy the picture and paste it here");

  // With the button, from a clipboard that the test has made.
  await h.load();
  const clipboard = (read) => withFiles(h, [["", "image/png", bytes.png]], `Object.defineProperty(navigator, "clipboard", { configurable: true, value: { read: async () => { ${read} } } });`);
  const press = () => h.click("paste");
  assert.equal(await h.run(`${h.id("paste")}.checkVisibility()`), true);
  await clipboard(`throw new DOMException("no", "NotAllowedError");`);
  await press();
  await h.says("The browser did not hand over what is in the clipboard. Press again and allow it");
  await clipboard(`return [new ClipboardItem({ "text/plain": new Blob(["7"], { type: "text/plain" }) })];`);
  await press();
  await h.says("There is no picture in the clipboard.");
  await clipboard(`return [new ClipboardItem({ "text/html": new Blob(["7"], { type: "text/html" }), "image/png": files[0] })];`);
  await press();
  await shown(h, "from the button");
  // A kind that the page refuses stands first (#36).
  await h.load();
  await clipboard(`return [{ types: ["image/svg+xml", "image/png"], getType: async (type) => (type === "image/png" ? files[0] : new Blob(["<svg/>"], { type })) }];`);
  await press();
  await shown(h, "the PNG and not the SVG");
});

// A pasted PDF is a file on the computer: when its sizes are saved, nothing is lost (#36).
await test("a pasted PDF", {}, async (h) => {
  const leaves = () => h.run(`!dispatchEvent(new Event("beforeunload", { cancelable: true }))`);
  await hand(h, "paste", [["plate.pdf", "application/pdf", pages(1, "20 20 200 120 re S")]]);
  await h.until(`!${h.id("work")}.hidden`);
  await h.run(`document.querySelector('[name="unit"][value="mm"]').click()`);
  assert.equal(await leaves(), true);
  await h.click("to-3");
  await h.click("save-work");
  await h.says("Your work is saved. Keep the file together with your drawing.");
  assert.equal(await leaves(), false, "a pasted PDF counts as saved");
});

await test("the saved work holds the picture", {}, async (h) => {
  await hand(h, "paste", [["image.png", "image/png", bytes.png]]);
  await shown(h, "pasted");
  await markOne(h);
  assert.equal(await h.run(`${h.id("together")}.checkVisibility() && !${h.id("alone")}.checkVisibility()`), true);
  await h.picture("save");
  const leaves = () => h.run(`!dispatchEvent(new Event("beforeunload", { cancelable: true }))`);

  // Only the sizes: the file of dimensions as it always was. The pasted picture would be lost, so the work is not saved yet.
  await h.click("save-sizes");
  await h.says("The sizes are saved, without the picture. You pasted this picture");
  const { file: sizes, problems } = read(await h.downloaded("pasted picture.pdf2sc.json"), schemas);
  assert.equal(problems, undefined);
  assert.equal(await leaves(), true, "the page asks before the pasted picture is lost");

  const whole = await h.save("pasted picture.pdf2sc-work.json");
  await h.says("Your work is saved, with the picture in it.");
  assert.equal(await leaves(), false);
  assert.deepEqual(whole.work, sizes);
  assert.deepEqual(Buffer.from(whole.picture, "base64"), bytes.png, "the picture is in the file, byte by byte");

  // One file opens it again, and saves the same again.
  const path = join(h.out, "pasted picture.pdf2sc-work.json");
  await h.load();
  await h.choose(path);
  await h.says("Choose what you want to mark.");
  assert.deepEqual(await h.rows(), ["1 60 mm Length"]);
  await sleep(500);
  assert.ok((await h.color([20, 40])).every((c) => c < 110), "the picture is there");
  await h.click("to-3");
  assert.deepEqual(await h.save("pasted picture.pdf2sc-work.json"), whole);

  // One from before version 2 of the format (#7) opens too, and is saved in version 2.
  const before = structuredClone(whole);
  before.work.version = 1;
  for (const key of ["projection", "lines"]) delete before.work.drawing[key];
  for (const d of before.work.dimensions) for (const key of ["words", "belongs_to"]) delete d[key];
  await h.load();
  await h.choose(await h.file("before.json", j(before)));
  await h.says("Choose what you want to mark.");
  await h.click("to-3");
  assert.deepEqual(await h.save("before.pdf2sc-work.json"), whole);

  // A damaged one, one with another picture, and one of a later version are refused.
  const refuse = async (change, message) => {
    const copy = structuredClone(whole);
    change(copy);
    await h.load();
    await h.choose(await h.file("broken.json", j(copy)));
    await h.says(message);
    assert.equal(await h.run(`${h.id("work")}.hidden`), true);
  };
  await refuse((f) => { f.picture = png(W, H, frame(W, H, () => 255)).toString("base64"); }, "the picture in it is not the one that its marks were made on");
  await refuse((f) => { f.picture = f.picture.slice(0, 7); }, "picture: is missing or damaged");
  await refuse((f) => { f.picture = Buffer.from("%PDF-1.7").toString("base64"); }, "picture: is missing or damaged");
  await refuse((f) => { f.version = 2; }, "only version 1 of a work with its picture is known here");
  await refuse((f) => { f.more = 1; }, "more: is not part of this format");
  await refuse((f) => { f.work.dimensions[0].value = -1; }, "dimensions[0].value: must be more than 0");
  await refuse((f) => { f.work.drawing.lines = "none"; }, "drawing.lines: must be array or null");
  // A number that is too large is not turned into "no value", and nesting without end is not met with silence (#36).
  const text = async (name, t, message) => {
    await h.load();
    await h.choose(await h.file(name, t));
    await h.says(message);
  };
  assert.ok(j(whole).includes('"value":60') && j(whole).includes('"confidence":null'));
  await text("huge.json", j(whole).replace('"value":60', '"value":1e999'), "dimensions[0].value: is too large a number");
  await text("sure.json", j(whole).replace('"confidence":null', '"confidence":1e999'), "dimensions[0].confidence: is too large a number");
  const deep = "[".repeat(200_000) + "]".repeat(200_000);
  await text("deep.json", `{"format":"pdf2sc-work","version":1,"work":${deep},"picture":""}`, "is no work of this page that can be opened");
  await text("deeper.json", j({ ...whole, work: { ...whole.work, dimensions: 7 } }).replace('"dimensions":7', `"dimensions":${deep}`), "is no work of this page that can be opened");
  await h.load();
  await h.choose(await h.file("half.json", j(whole).slice(0, 900)));
  await h.says("is damaged, perhaps a part of it is missing");

  // A WebP file with its sizes beside it, as with a PDF.
  await h.load();
  await h.choose(await h.file("plate.avif", AVIF));
  await shown(h, "avif");
  await markOne(h);
  await h.run(`${h.id("keep-name")}.click()`);
  await h.click("save-sizes");
  const beside = JSON.parse(await h.downloaded("plate.pdf2sc.json"));
  assert.deepEqual([beside.drawing.kind, beside.drawing.file_name], ["avif", "plate.avif"]);
  assert.equal(await leaves(), false, "the picture is still in its own file");
  await h.load();
  await h.choose(join(h.out, "plate.pdf2sc.json"), join(h.out, "plate.avif"));
  await h.says("Choose what you want to mark.");
  assert.equal((await h.rows()).length, 1);
});
